use envai_teams_sdk::tooling::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/tooling-golden.json")).unwrap()
}

fn payload(v: &Value) -> Option<DefinitionPayload> {
    (!v.is_null()).then(|| serde_json::from_value(v.clone()).unwrap())
}

#[derive(Default)]
struct Remote {
    by_kind: Mutex<BTreeMap<String, Vec<DefinitionPayload>>>,
    mutations: Mutex<Vec<String>>,
    lose_receipt: bool,
}

impl DefinitionRemote for Remote {
    async fn models(&self) -> Result<BTreeSet<String>> {
        Ok(BTreeSet::new())
    }

    async fn list(&self, kind: &str) -> Result<Vec<DefinitionPayload>> {
        Ok(self
            .by_kind
            .lock()
            .unwrap()
            .get(kind)
            .cloned()
            .unwrap_or_default())
    }

    async fn mutate(
        &self,
        kind: &str,
        action: &str,
        target: &str,
        payload: Option<DefinitionPayload>,
    ) -> Result<Option<DefinitionPayload>> {
        self.mutations.lock().unwrap().push(action.to_owned());
        let mut resources = self.by_kind.lock().unwrap();
        let items = resources.entry(kind.into()).or_default();
        if action != "create" {
            items.retain(|p| p.get("name").and_then(Value::as_str) != Some(target));
        }
        let output = payload.map(|mut p| {
            p.insert("id".into(), json!("twl_echo"));
            p.insert("updated_at".into(), json!("2026-01-01T00:00:00Z"));
            items.push(p.clone());
            p
        });
        if self.lose_receipt {
            return Err(std::io::Error::other("simulated lost response").into());
        }
        Ok(output)
    }
}

#[test]
fn jcs_hashes_match_the_published_cross_language_vectors() {
    for case in fixture()["hash_vectors"].as_array().unwrap() {
        let manifest =
            DefinitionManifest::compile(&serde_json::to_vec(&case["document"]).unwrap()).unwrap();
        assert_eq!(manifest.hash().unwrap(), case["sha256"]);
    }
}

#[test]
fn duplicate_definition_keys_are_refused() {
    assert!(DefinitionManifest::compile(
        br#"{"format_version":"1","tools":{},"tools":{},"agents":{},"teams":{}}"#
    )
    .is_err());
}

#[tokio::test]
async fn reconciles_all_public_tooling_vectors() {
    let overrides: Value =
        serde_json::from_str(include_str!("fixtures/safety-overrides.json")).unwrap();
    for case in fixture()["planner_reconciler_cases"].as_array().unwrap() {
        let mut desired = DefinitionManifest::default();
        if let Some(p) = payload(&case["desired"]) {
            desired.tools.insert("echo".into(), p);
        }
        let store = MemoryDefinitionStore::default();
        let mut state = DefinitionSnapshot::default();
        if let Some(p) = payload(&case["last_applied"]) {
            state.resources.insert(
                "tool:echo".into(),
                DefinitionState {
                    kind: "tool".into(),
                    local_key: "echo".into(),
                    remote_id: "twl_echo".into(),
                    remote_name: "echo".into(),
                    status: "applied".into(),
                    last_applied: Some(p),
                    ..DefinitionState::default()
                },
            );
            store.acquire("test").unwrap().save(&state).unwrap();
        }
        let remote = Remote::default();
        if let Some(mut p) = payload(&case["remote"]) {
            p.insert("id".into(), json!("twl_echo"));
            p.insert("updated_at".into(), json!("2026-01-01T00:00:00Z"));
            remote
                .by_kind
                .lock()
                .unwrap()
                .insert("tool".into(), vec![p]);
        }
        let definitions = Definitions {
            remote: &remote,
            store: &store,
            scope: "test",
        };
        let o = &case["options"];
        let options = DefinitionOptions {
            adopt: o["adopt"].as_bool().unwrap_or(false),
            overwrite_drift: o["overwriteDrift"].as_bool().unwrap_or(false),
            recreate_missing: o["recreateMissing"].as_bool().unwrap_or(false),
            prune: o["prune"].as_bool().unwrap_or(false),
            dry_run: o["dryRun"].as_bool().unwrap_or(false),
            scope: o["scope"].as_str().unwrap_or_default().into(),
            ..DefinitionOptions::default()
        };
        let report = definitions.sync(&desired, options).await.unwrap();
        let expected = &case["expected"];
        let ready = overrides["overrides"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["case_id"] == case["id"])
            .and_then(|o| o["expected"]["manifest_ready"].as_bool())
            .unwrap_or(expected["manifest_ready"].as_bool().unwrap());
        assert_eq!(report.manifest_ready, ready, "{}", case["id"]);
        assert_eq!(report.status, expected["report_status"]);
        let operations = expected["operations"].as_array().unwrap();
        assert_eq!(report.plan.operations.len(), operations.len());
        for (actual, expected) in report.plan.operations.iter().zip(operations) {
            assert_eq!(actual.classification, expected["classification"]);
            assert_eq!(actual.action, expected["action"]);
            assert_eq!(actual.blocking, expected["blocking"]);
        }
        let outcomes = report.results.iter().map(|r| r.outcome).collect::<Vec<_>>();
        assert_eq!(json!(outcomes), expected["outcomes"]);
        assert_eq!(
            remote.mutations.lock().unwrap().len(),
            expected["mutation_calls"].as_array().unwrap().len()
        );
    }
}

#[tokio::test]
async fn a_lost_create_receipt_is_reconciled_without_a_replay() {
    let desired = DefinitionManifest::compile(
        &serde_json::to_vec(&fixture()["hash_vectors"][0]["document"]).unwrap(),
    )
    .unwrap();
    let remote = Remote {
        lose_receipt: true,
        ..Remote::default()
    };
    let mem = MemoryDefinitionStore::default();
    let definitions = Definitions {
        remote: &remote,
        store: &mem,
        scope: "test",
    };
    assert!(
        definitions
            .sync(&desired, DefinitionOptions::default())
            .await
            .unwrap()
            .manifest_ready
    );
    assert_eq!(&*remote.mutations.lock().unwrap(), &["create"]);
}

#[test]
fn scoped_file_stores_are_atomic_and_serialize() {
    let temp = tempfile::tempdir().unwrap();
    let store = FileDefinitionStore {
        directory: temp.path().join("state"),
    };
    let mut lease = store.acquire("sample").unwrap();
    assert!(store.acquire("sample").is_err());
    let state = DefinitionSnapshot {
        ready_hash: "example".into(),
        ..DefinitionSnapshot::default()
    };
    lease.save(&state).unwrap();
    assert_eq!(
        store.acquire("other").unwrap().load().unwrap(),
        DefinitionSnapshot::default()
    );
    drop(lease);
    assert_eq!(store.acquire("sample").unwrap().load().unwrap(), state);
}

#[tokio::test]
async fn tool_policy_clear_and_empty_defaults_reconcile() {
    let store = MemoryDefinitionStore::default();
    let remote = Remote::default();
    let defs = Definitions {
        remote: &remote,
        store: &store,
        scope: "tool-pii",
    };
    let mut m = DefinitionManifest::default();
    let tool:DefinitionPayload=serde_json::from_value(json!({"name":"echo","kind":"client","description":"fixture","parameters":{"type":"object"},"timeout_seconds":30,"pii":{"output":{"/response":"required"}}})).unwrap();
    m.tools.insert("echo".into(), tool);
    defs.sync(&m, DefinitionOptions::default()).await.unwrap();
    m.tools.get_mut("echo").unwrap().remove("pii");
    defs.sync(&m, DefinitionOptions::default()).await.unwrap();
    {
        let mut resources = remote.by_kind.lock().unwrap();
        let actual = &mut resources.get_mut("tool").unwrap()[0];
        assert_eq!(actual["pii"], json!({}));
        actual.insert("pii".into(), json!({"input":{},"output":{}}));
    }
    let before = remote.mutations.lock().unwrap().len();
    defs.sync(&m, DefinitionOptions::default()).await.unwrap();
    assert_eq!(remote.mutations.lock().unwrap().len(), before);
    m.tools
        .get_mut("echo")
        .unwrap()
        .insert("pii".into(), Value::Null);
    assert!(defs.sync(&m, DefinitionOptions::default()).await.is_err());
}
