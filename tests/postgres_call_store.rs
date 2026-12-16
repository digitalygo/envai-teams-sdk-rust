#![cfg(feature = "tooling-sql")]

use envai_teams_sdk::client_tools::{CallIdentity, CallState, CallStore};
use envai_teams_sdk::postgres_call_store::PostgresCallStore;
use std::sync::{Arc, Barrier};

#[test]
#[ignore = "requires an isolated PostgreSQL fixture with POSTGRES_CALL_STORE_SCHEMA applied"]
fn atomic_claims_and_reconciliation_survive_reopen() {
    let url = std::env::var("ENVAI_TEST_POSTGRES_DSN").expect("configure isolated fixture");
    let namespace = format!("fixture-{}", uuid::Uuid::new_v4().simple());
    let id = CallIdentity {
        chat_id: "chat".into(),
        call_id: "call".into(),
        turn_id: "turn".into(),
        task_id: Some("task".into()),
    };
    let barrier = Arc::new(Barrier::new(2));
    let results = std::thread::scope(|s| {
        let run = || {
            let store = PostgresCallStore::new(&url, &namespace).unwrap();
            barrier.wait();
            store.claim(&id).unwrap()
        };
        let a = s.spawn(run);
        let b = s.spawn(run);
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(results.into_iter().filter(|v| *v).count(), 1);
    let store = PostgresCallStore::new(&url, &namespace).unwrap();
    store.record(&id, CallState::Submitted).unwrap();
    assert!(!store.claim(&id).unwrap());
    store.record(&id, CallState::Ambiguous).unwrap();
    store.record(&id, CallState::Submitted).unwrap();
    assert_eq!(store.state(&id).unwrap(), Some(CallState::Ambiguous));
    let mut mismatched = id.clone();
    mismatched.task_id = None;
    assert!(store.claim(&mismatched).is_err());
    assert!(store.record(&mismatched, CallState::Resolved).is_err());
    store.record(&id, CallState::Resolved).unwrap();
    store.record(&id, CallState::Ambiguous).unwrap();
    let reopened = PostgresCallStore::new(&url, &namespace).unwrap();
    assert!(!reopened.claim(&id).unwrap());
    assert_eq!(reopened.state(&id).unwrap(), Some(CallState::Resolved));
}
