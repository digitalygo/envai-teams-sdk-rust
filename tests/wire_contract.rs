use envai_teams_sdk::wire::WireEvent;
use serde_json::Value;

#[test]
fn shared_event_corpus_accepts_valid_frames() {
    let events: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/events-valid.json")).unwrap();
    assert_eq!(events.len(), 9);
    for value in events {
        let wire = WireEvent::decode(&value)
            .unwrap_or_else(|error| panic!("event {}: {error}", value["type"]));
        assert_eq!(wire.kind, value["type"].as_str().unwrap());
        assert_eq!(wire.data, value["data"]);
    }
}

#[test]
fn shared_event_corpus_rejects_invalid_frames() {
    let events: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/events-invalid.json")).unwrap();
    assert_eq!(events.len(), 5);
    for case in events {
        assert!(
            WireEvent::decode(&case["event"]).is_err(),
            "accepted {}",
            case["name"]
        );
    }
}

#[test]
fn task_event_keeps_outer_identity_and_unknown_inner_payload() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/sdk-parity-accepted.json")).unwrap();
    let case = corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "sse.task_event.unknown_inner_type")
        .unwrap();
    let frame = case["routes"][1]["responses"][0]["sse"]["frames"][0]
        .as_str()
        .unwrap();
    let wire_json = frame.strip_prefix("data: ").unwrap().trim();
    let mut event: Value = serde_json::from_str(wire_json).unwrap();
    event["data"]["event_payload"]["task_id"] = "task_inner".into();
    let wire = WireEvent::decode(&event).unwrap();
    let task = wire.task_event().unwrap();
    assert_eq!(task.task_id, "cmpl_01j5abcdefghjkmnpqrstvwxy2");
    assert_eq!(task.origin_turn_id, "cmpl_01j5abcdefghjkmnpqrstvwxy1");
    assert_eq!(task.inner_kind, "agent.future.inner");
    assert_eq!(task.inner_data["task_id"], "task_inner");
}
