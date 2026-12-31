use super::manifest::{field, resource_hash};
use super::planner::normalize;
use super::{
    failure, plan_definitions, DefinitionManifest, DefinitionOptions, DefinitionPayload,
    DefinitionPlan, DefinitionSession, DefinitionSnapshot, DefinitionState, DefinitionStore,
    Result,
};
use crate::{Client, Error, Operation, Params, Payload};
use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;

pub trait DefinitionRemote: Send + Sync {
    fn models(&self) -> impl Future<Output = Result<BTreeSet<String>>> + Send;
    fn list(&self, kind: &str) -> impl Future<Output = Result<Vec<DefinitionPayload>>> + Send;
    fn mutate(
        &self,
        kind: &str,
        action: &str,
        target: &str,
        payload: Option<DefinitionPayload>,
    ) -> impl Future<Output = Result<Option<DefinitionPayload>>> + Send;
}

impl DefinitionRemote for Client {
    async fn models(&self) -> Result<BTreeSet<String>> {
        #[derive(serde::Deserialize)]
        struct Catalog {
            data: Vec<Model>,
        }
        #[derive(serde::Deserialize)]
        struct Model {
            id: String,
        }
        let response: Catalog = self
            .json(Operation::ListModels, Params::default(), Payload::None)
            .await?;
        Ok(response
            .data
            .into_iter()
            .map(|m| m.id)
            .filter(|id| !id.is_empty())
            .collect())
    }

    async fn list(&self, kind: &str) -> Result<Vec<DefinitionPayload>> {
        let operation = match kind {
            "tool" => Operation::ListProjectTools,
            "agent" => Operation::ListAgents,
            "team" => Operation::ListTeams,
            _ => return Err(failure("unknown resource type")),
        };
        Ok(self
            .json(operation, Params::default(), Payload::None)
            .await?)
    }

    async fn mutate(
        &self,
        kind: &str,
        action: &str,
        target: &str,
        payload: Option<DefinitionPayload>,
    ) -> Result<Option<DefinitionPayload>> {
        let operation = match (kind, action) {
            ("tool", "create") => Operation::CreateProjectTool,
            ("tool", "update") => Operation::UpdateProjectTool,
            ("tool", "delete") => Operation::DeleteProjectTool,
            ("agent", "create") => Operation::CreateAgent,
            ("agent", "update") => Operation::UpdateAgent,
            ("agent", "delete") => Operation::DeleteAgent,
            ("team", "create") => Operation::CreateTeam,
            ("team", "update") => Operation::UpdateTeam,
            ("team", "delete") => Operation::DeleteTeam,
            _ => return Err(failure("unknown definition mutation")),
        };
        let mut params = Params::default();
        if action != "create" {
            let path_key = match kind {
                "tool" => "name",
                "agent" => "agent_id",
                _ => "team_id",
            };
            params.path.insert(path_key.into(), target.into());
        }
        if action == "delete" {
            self.empty(operation, params, Payload::None).await?;
            return Ok(None);
        }
        let mut payload = payload.ok_or_else(|| failure("missing mutation payload"))?;
        if kind == "tool" && action == "update" {
            payload.remove("name");
            payload.remove("kind");
        }
        Ok(Some(
            self.json(operation, params, Payload::json(payload)?)
                .await?,
        ))
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DefinitionOutcome {
    pub id: String,
    pub outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DefinitionReport {
    pub format_version: &'static str,
    pub status: &'static str,
    pub manifest_ready: bool,
    pub plan: DefinitionPlan,
    pub results: Vec<DefinitionOutcome>,
}

pub struct Definitions<'a, R: DefinitionRemote> {
    pub remote: &'a R,
    pub store: &'a dyn DefinitionStore,
    pub scope: &'a str,
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

fn intended_payload(
    kind: &str,
    desired: Option<&DefinitionPayload>,
    state: &DefinitionSnapshot,
) -> Result<Option<DefinitionPayload>> {
    let Some(mut out) = desired.cloned() else {
        return Ok(None);
    };
    if kind == "team" {
        let agent_id = |key: &str| {
            state
                .resources
                .get(&format!("agent:{key}"))
                .filter(|s| s.status == "applied" && !s.remote_id.is_empty())
                .map(|s| Value::from(s.remote_id.clone()))
                .ok_or_else(|| failure("unresolved applied agent"))
        };
        out.insert(
            "orchestrator_id".into(),
            agent_id(field(&out, "orchestrator_id"))?,
        );
        if let Some(items) = out.get_mut("members").and_then(Value::as_array_mut) {
            for item in items {
                let member = item
                    .as_object_mut()
                    .ok_or_else(|| failure("invalid team member"))?;
                let key = member
                    .get("agent_definition_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                member.insert("agent_definition_id".into(), agent_id(key)?);
            }
        }
    }
    Ok(Some(out))
}

fn api_status(e: &(dyn std::error::Error + Send + Sync + 'static)) -> Option<u16> {
    match e.downcast_ref::<Error>() {
        Some(Error::Api { status, .. }) => Some(*status),
        _ => None,
    }
}

impl<R: DefinitionRemote> Definitions<'_, R> {
    async fn prepare(
        &self,
        manifest: &DefinitionManifest,
        state: &DefinitionSnapshot,
        options: DefinitionOptions,
    ) -> Result<DefinitionPlan> {
        manifest.validate(Some(&self.remote.models().await?))?;
        let mut remote = BTreeMap::new();
        for kind in ["tool", "agent", "team"] {
            remote.insert(kind.into(), self.remote.list(kind).await?);
        }
        plan_definitions(manifest, state, &remote, options)
    }

    pub fn state(&self) -> Result<DefinitionSnapshot> {
        self.store.acquire(self.scope)?.load()
    }

    pub fn require_synchronized(&self, manifest: &DefinitionManifest) -> Result<()> {
        if self.state()?.ready_hash != manifest.hash()? {
            return Err(failure("definitions are not synchronized"));
        }
        Ok(())
    }

    pub fn lookup(
        &self,
        manifest: &DefinitionManifest,
        kind: &str,
        key: &str,
    ) -> Result<DefinitionState> {
        let state = self.state()?;
        if state.ready_hash != manifest.hash()? {
            return Err(failure("definitions are not synchronized"));
        }
        state
            .resources
            .get(&format!("{kind}:{key}"))
            .cloned()
            .ok_or_else(|| failure("unknown managed definition"))
    }

    pub async fn plan(
        &self,
        manifest: &DefinitionManifest,
        options: DefinitionOptions,
    ) -> Result<DefinitionPlan> {
        let session = self.store.acquire(self.scope)?;
        self.prepare(manifest, &session.load()?, options).await
    }

    pub async fn sync(
        &self,
        manifest: &DefinitionManifest,
        options: DefinitionOptions,
    ) -> Result<DefinitionReport> {
        let session = self.store.acquire(self.scope)?;
        self.sync_locked(manifest, options, session).await
    }

    pub async fn ensure(
        &self,
        manifest: &DefinitionManifest,
        mode: &str,
        ttl: std::time::Duration,
    ) -> Result<()> {
        match mode {
            "deploy" | "manual" | "off" => return Ok(()),
            "lazy" => {}
            _ => return Err(failure("unknown definitions readiness mode")),
        }
        let session = self.store.acquire(self.scope)?;
        let state = session.load()?;
        let fresh = chrono::DateTime::parse_from_rfc3339(&state.ready_at)
            .ok()
            .and_then(|at| Utc::now().signed_duration_since(at).to_std().ok())
            .is_some_and(|age| age < ttl);
        if state.ready_hash == manifest.hash()? && fresh {
            return Ok(());
        }
        if !self
            .sync_locked(manifest, DefinitionOptions::default(), session)
            .await?
            .manifest_ready
        {
            return Err(failure("definitions synchronization was not confirmed"));
        }
        Ok(())
    }

    async fn sync_locked(
        &self,
        manifest: &DefinitionManifest,
        options: DefinitionOptions,
        mut session: Box<dyn DefinitionSession + '_>,
    ) -> Result<DefinitionReport> {
        let mut state = session.load()?;
        if !options.dry_run {
            state.invalidate();
            session.save(&state)?;
        }
        let plan = self.prepare(manifest, &state, options).await?;
        let blocked = plan.operations.iter().any(|op| op.blocking);
        let mut report = DefinitionReport {
            format_version: "1",
            status: if blocked {
                "blocked"
            } else if plan.options.dry_run {
                "dry_run"
            } else {
                "succeeded"
            },
            manifest_ready: false,
            plan,
            results: Vec::new(),
        };
        if blocked || report.plan.options.dry_run {
            report
                .results
                .extend(report.plan.operations.iter().map(|op| DefinitionOutcome {
                    id: op.id.clone(),
                    outcome: if blocked { "skipped" } else { "pending" },
                    http_status: None,
                }));
            return Ok(report);
        }
        let reverse = BTreeMap::new();
        let mut all_applied = true;
        for op in &report.plan.operations {
            let mut outcome = DefinitionOutcome {
                id: op.id.clone(),
                outcome: "skipped",
                http_status: None,
            };
            if report.status != "succeeded" {
                report.results.push(outcome);
                continue;
            }
            if op.action == "none" {
                if op.classification == "unchanged" {
                    if let (Some(s), Some(desired)) =
                        (state.resources.get_mut(&op.id), op.desired.as_ref())
                    {
                        s.last_applied = normalize(op.kind, op.observed.as_ref(), &reverse);
                        s.desired_hash = resource_hash(op.kind, &op.local_key, desired)?;
                        s.remote_marker = op.remote_marker.clone();
                        s.updated_at = now();
                        session.save(&state)?;
                    }
                }
                report.results.push(outcome);
                continue;
            }
            if op.action == "forget" {
                state.resources.remove(&op.id);
                session.save(&state)?;
                outcome.outcome = "succeeded";
                report.results.push(outcome);
                continue;
            }
            let mut intended = intended_payload(op.kind, op.desired.as_ref(), &state)?;
            let previous = state.resources.get(&op.id).cloned();
            let expected = normalize(op.kind, intended.as_ref(), &reverse);
            let differed = normalize(op.kind, op.observed.as_ref(), &reverse) != expected;
            let action = if op.action == "recreate" {
                "create"
            } else if op.action == "adopt"
                && differed
                && report.plan.options.overwrite_drift
                && !previous.as_ref().is_some_and(|s| s.status == "ambiguous")
            {
                "update"
            } else {
                op.action
            };
            // Declarative omission restores none. HTTP update omission
            // preserves existing policy, so explicitly clear a removed one.
            if op.kind == "tool" && action == "update" {
                if let Some(payload) = intended.as_mut() {
                    if !payload.contains_key("pii")
                        && normalize("tool", op.observed.as_ref(), &reverse)
                            .is_some_and(|p| p.contains_key("pii"))
                    {
                        payload.insert("pii".into(), serde_json::json!({}));
                    }
                }
            }
            let target = if action == "create" {
                intended
                    .as_ref()
                    .map(|p| field(p, "name"))
                    .unwrap_or_default()
            } else if op.kind == "tool" {
                &op.remote_name
            } else {
                &op.remote_id
            };
            let mut actual = op.observed.clone();
            let desired_hash = op
                .desired
                .as_ref()
                .map(|p| resource_hash(op.kind, &op.local_key, p))
                .transpose()?
                .unwrap_or_default();
            if action != "adopt" {
                if target.is_empty() {
                    return Err(failure("missing exact remote identity"));
                }
                let pending = DefinitionState {
                    kind: op.kind.into(),
                    local_key: op.local_key.clone(),
                    remote_id: op.remote_id.clone(),
                    remote_name: intended
                        .as_ref()
                        .map(|p| field(p, "name"))
                        .unwrap_or(&op.remote_name)
                        .into(),
                    desired_hash: desired_hash.clone(),
                    last_applied: previous.as_ref().and_then(|s| s.last_applied.clone()),
                    remote_marker: op.remote_marker.clone(),
                    status: "ambiguous".into(),
                    intended: intended.clone(),
                    pending_action: action.into(),
                    updated_at: now(),
                };
                state.resources.insert(op.id.clone(), pending);
                session.save(&state)?;
                match self
                    .remote
                    .mutate(op.kind, action, target, intended.clone())
                    .await
                {
                    Ok(response) => actual = response,
                    Err(e) if action == "delete" && api_status(&*e) == Some(404) => actual = None,
                    Err(e) => {
                        outcome.http_status = api_status(&*e);
                        if matches!(outcome.http_status, Some(400..=499))
                            && outcome.http_status != Some(408)
                        {
                            if let Some(previous) = previous {
                                state.resources.insert(op.id.clone(), previous);
                            } else {
                                state.resources.remove(&op.id);
                            }
                            session.save(&state)?;
                            report.status = "failed";
                        } else {
                            let recovered = match self.remote.list(op.kind).await {
                                Ok(list) => {
                                    let id_field = if action == "create" || op.kind == "tool" {
                                        "name"
                                    } else {
                                        "id"
                                    };
                                    let mut matching =
                                        list.into_iter().filter(|p| field(p, id_field) == target);
                                    let first = matching.next();
                                    if matching.next().is_none()
                                        && (action == "delete" && first.is_none()
                                            || action != "delete"
                                                && first.is_some()
                                                && normalize(op.kind, first.as_ref(), &reverse)
                                                    == expected)
                                    {
                                        Some(first)
                                    } else {
                                        None
                                    }
                                }
                                Err(_) => None,
                            };
                            match recovered {
                                Some(resource) => actual = resource,
                                None => report.status = "ambiguous",
                            }
                        }
                    }
                }
            }
            if report.status != "succeeded" {
                outcome.outcome = report.status;
                report.results.push(outcome);
                continue;
            }
            if action == "delete" {
                state.resources.remove(&op.id);
            } else {
                let actual =
                    actual.ok_or_else(|| failure("missing authoritative mutation result"))?;
                let name = field(&actual, "name");
                let id = field(&actual, "id");
                if name.is_empty() || (op.kind != "tool" && id.is_empty()) {
                    return Err(failure("missing authoritative remote identity"));
                }
                let normalized = normalize(op.kind, Some(&actual), &reverse);
                all_applied &= normalized == expected;
                state.resources.insert(
                    op.id.clone(),
                    DefinitionState {
                        kind: op.kind.into(),
                        local_key: op.local_key.clone(),
                        remote_id: id.into(),
                        remote_name: name.into(),
                        remote_marker: field(&actual, "updated_at").into(),
                        desired_hash,
                        last_applied: normalized,
                        status: "applied".into(),
                        updated_at: now(),
                        ..DefinitionState::default()
                    },
                );
            }
            session.save(&state)?;
            outcome.outcome = "succeeded";
            report.results.push(outcome);
        }
        if report.status == "succeeded" && report.plan.options.scope == "all" && all_applied {
            state.ready_hash.clone_from(&report.plan.manifest_hash);
            state.ready_at = now();
            session.save(&state)?;
            report.manifest_ready = true;
        }
        Ok(report)
    }
}
