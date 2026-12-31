use super::manifest::{field, hash, named_set};
use super::{failure, DefinitionManifest, DefinitionPayload, DefinitionSnapshot, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionOptions {
    pub adopt: bool,
    pub overwrite_drift: bool,
    pub recreate_missing: bool,
    pub prune: bool,
    pub fail_on_drift: bool,
    pub dry_run: bool,
    pub scope: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub path: String,
    pub kind: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DefinitionOperation {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub local_key: String,
    pub classification: &'static str,
    pub action: &'static str,
    pub blocking: bool,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub reason_code: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub remote_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub remote_name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub remote_marker: String,
    pub destructive: bool,
    pub changes: Vec<Change>,
    #[serde(skip)]
    pub(crate) desired: Option<DefinitionPayload>,
    #[serde(skip)]
    pub(crate) observed: Option<DefinitionPayload>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DefinitionPlan {
    pub hash: String,
    pub manifest_hash: String,
    pub options: DefinitionOptions,
    pub operations: Vec<DefinitionOperation>,
}

pub(crate) fn normalize(
    kind: &str,
    payload: Option<&DefinitionPayload>,
    reverse: &BTreeMap<&str, &str>,
) -> Option<DefinitionPayload> {
    let mut q = payload?.clone();
    for key in [
        "id",
        "user_id",
        "project_id",
        "created_by_user_id",
        "created_at",
        "updated_at",
    ] {
        q.remove(key);
    }
    if kind == "tool" {
        if let Some(policy) = q.get_mut("pii").and_then(Value::as_object_mut) {
            for direction in ["input", "output"] {
                if policy
                    .get(direction)
                    .and_then(Value::as_object)
                    .is_some_and(serde_json::Map::is_empty)
                {
                    policy.remove(direction);
                }
            }
            if policy.is_empty() {
                q.remove("pii");
            }
        }
    }
    let optional: &[&str] = if kind == "agent" {
        for key in ["tools_enabled", "external_tools_enabled"] {
            if let Some(v) = q.get_mut(key) {
                *v = named_set(v);
            }
        }
        &[
            "description",
            "model",
            "tools_enabled",
            "external_tools_enabled",
            "permissions",
            "config",
        ]
    } else {
        &["description"]
    };
    q.retain(|key, v| {
        !optional.contains(&key.as_str())
            || !(v.is_null()
                || kind == "agent"
                    && (v.as_array().is_some_and(Vec::is_empty)
                        || v.as_object().is_some_and(serde_json::Map::is_empty)))
    });
    if kind == "team" {
        if let Some(local) = reverse.get(field(&q, "orchestrator_id")) {
            q.insert("orchestrator_id".into(), Value::from(*local));
        }
        if let Some(members) = q.get_mut("members").and_then(Value::as_array_mut) {
            for member in members.iter_mut().filter_map(Value::as_object_mut) {
                if let Some(local) = member
                    .get("agent_definition_id")
                    .and_then(Value::as_str)
                    .and_then(|id| reverse.get(id))
                {
                    member.insert("agent_definition_id".into(), Value::from(*local));
                }
                member.remove("name");
                member.remove("position");
            }
        }
    }
    Some(q)
}

fn diff(a: Option<&DefinitionPayload>, b: Option<&DefinitionPayload>) -> Vec<Change> {
    fn fields<'a>(
        a: impl Iterator<Item = (&'a String, &'a Value)>,
        b: impl Iterator<Item = (&'a String, &'a Value)>,
        prefix: &str,
        out: &mut Vec<Change>,
    ) {
        let a: BTreeMap<_, _> = a.collect();
        let b: BTreeMap<_, _> = b.collect();
        for key in a.keys().chain(b.keys()).copied().collect::<BTreeSet<_>>() {
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            let kind = match (a.get(key), b.get(key)) {
                (Some(x), Some(y)) if x == y => continue,
                (None, Some(_)) => "added",
                (Some(_), None) => "removed",
                (Some(Value::Object(x)), Some(Value::Object(y))) => {
                    fields(x.iter(), y.iter(), &path, out);
                    continue;
                }
                (Some(_), Some(_)) => "changed",
                (None, None) => unreachable!(),
            };
            out.push(Change { path, kind });
        }
    }
    let mut out = Vec::new();
    fields(
        a.into_iter().flatten(),
        b.into_iter().flatten(),
        "",
        &mut out,
    );
    out
}

pub fn plan_definitions(
    manifest: &DefinitionManifest,
    snapshot: &DefinitionSnapshot,
    remote: &BTreeMap<String, Vec<DefinitionPayload>>,
    mut options: DefinitionOptions,
) -> Result<DefinitionPlan> {
    if options.scope.is_empty() {
        options.scope = "all".into();
    }
    if !matches!(options.scope.as_str(), "all" | "tools" | "agents" | "teams") {
        return Err(failure("invalid definition scope"));
    }
    let reverse = snapshot
        .resources
        .values()
        .filter(|s| s.kind == "agent" && !s.remote_id.is_empty())
        .map(|s| (s.remote_id.as_str(), s.local_key.as_str()))
        .collect();
    let mut operations = Vec::new();
    for kind in ["tool", "agent", "team"] {
        if options.scope != "all" && options.scope != format!("{kind}s") {
            continue;
        }
        let desireds = manifest.resources(kind);
        let keys: BTreeSet<&str> = desireds
            .keys()
            .map(String::as_str)
            .chain(
                snapshot
                    .resources
                    .values()
                    .filter(|s| s.kind == kind)
                    .map(|s| s.local_key.as_str()),
            )
            .collect();
        for key in keys {
            let id = format!("{kind}:{key}");
            let desired = desireds.get(key);
            let old = snapshot.resources.get(&id);
            let mut candidates = remote
                .get(kind)
                .into_iter()
                .flatten()
                .filter(|r| match old {
                    Some(s)
                        if kind == "tool"
                            || (s.status == "ambiguous" && s.remote_id.is_empty()) =>
                    {
                        !s.remote_name.is_empty() && field(r, "name") == s.remote_name
                    }
                    Some(s) => !s.remote_id.is_empty() && field(r, "id") == s.remote_id,
                    None => desired.is_some_and(|d| field(d, "name") == field(r, "name")),
                });
            let observed = candidates.next();
            if candidates.next().is_some() {
                return Err(failure("ambiguous remote identity"));
            }
            let d = normalize(kind, desired, &reverse);
            let a = normalize(kind, old.and_then(|s| s.last_applied.as_ref()), &reverse);
            let r = normalize(kind, observed, &reverse);
            let (classification, mut action, mut blocking, mut reason) =
                if let Some(s) = old.filter(|s| s.status == "ambiguous") {
                    if s.pending_action == "delete" && observed.is_none() {
                        ("orphan_managed", "forget", false, "")
                    } else if observed.is_some()
                        && s.intended.is_some()
                        && normalize(kind, s.intended.as_ref(), &reverse) == r
                    {
                        ("unchanged", "adopt", false, "")
                    } else {
                        (
                            "conflict",
                            "none",
                            true,
                            "ambiguous_mutation_requires_reconciliation",
                        )
                    }
                } else if desired.is_none() {
                    (
                        "orphan_managed",
                        if options.prune { "delete" } else { "none" },
                        false,
                        "",
                    )
                } else if old.is_none() && observed.is_none() {
                    ("create", "create", false, "")
                } else if old.is_none() {
                    (
                        "adoption_required",
                        if options.adopt { "adopt" } else { "none" },
                        !options.adopt,
                        "",
                    )
                } else if observed.is_none() {
                    (
                        "missing_remote",
                        if options.recreate_missing {
                            "recreate"
                        } else {
                            "none"
                        },
                        !options.recreate_missing,
                        "",
                    )
                } else if d == r {
                    ("unchanged", "none", false, "")
                } else if a == r {
                    ("update", "update", false, "")
                } else if d == a {
                    (
                        "drift",
                        if options.overwrite_drift {
                            "update"
                        } else {
                            "none"
                        },
                        !options.overwrite_drift,
                        "",
                    )
                } else {
                    ("conflict", "none", true, "")
                };
            let destructive = action == "delete";
            if options.fail_on_drift && matches!(classification, "drift" | "conflict") {
                action = "none";
                blocking = true;
                reason = "fail_on_drift";
            }
            if blocking && reason.is_empty() {
                reason = classification;
            }
            let fallback = |name: &str, previous: fn(&super::DefinitionState) -> &str| {
                observed
                    .map(|v| field(v, name))
                    .or_else(|| old.map(previous))
                    .unwrap_or_default()
                    .into()
            };
            operations.push(DefinitionOperation {
                id,
                kind,
                local_key: key.into(),
                classification,
                action,
                blocking,
                reason_code: reason,
                destructive,
                remote_id: fallback("id", |s| &s.remote_id),
                remote_name: fallback("name", |s| &s.remote_name),
                remote_marker: fallback("updated_at", |s| &s.remote_marker),
                changes: diff(r.as_ref(), d.as_ref()),
                desired: desired.cloned(),
                observed: observed.cloned(),
            });
        }
    }
    operations.sort_by_key(|op| {
        let rank = match op.kind {
            "tool" => 0,
            "agent" => 1,
            _ => 2,
        };
        if op.action == "delete" {
            5 - rank
        } else {
            rank
        }
    });
    let manifest_hash = manifest.hash()?;
    let hash = hash(
        &serde_json::json!({"ManifestHash": manifest_hash, "Options":options, "Operations":operations}),
    )?;
    Ok(DefinitionPlan {
        hash,
        manifest_hash,
        options,
        operations,
    })
}
