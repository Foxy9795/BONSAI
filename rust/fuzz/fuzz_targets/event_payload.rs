#![no_main]

use bonsai_substrate::events::{content_id, primary_reason, validate_event};
use bonsai_substrate::identity::canonical_json;
use libfuzzer_sys::fuzz_target;
use serde_json::Value;

/// The event types `validate_event` accepts.
const EVENT_TYPES: &[&str] = &[
    "artifact-arrived",
    "approval",
    "proposal-declined",
    "belief-added",
    "fact-added",
    "fact-replaced",
    "link",
    "edge",
    "withdraw",
    "rejected-claim",
    "sensitivity-mark",
    "topic-create",
    "policy-set",
];

fn check(type_: &str, payload: &Value) {
    // The structural validator must be total over arbitrary JSON payloads.
    let errors = validate_event(type_, payload);
    let _ = primary_reason(&errors);
    if errors.is_empty() {
        // A payload the validator accepts must also be canonicalizable and
        // have a content identity; the write gate relies on both.
        let _ = canonical_json(payload).expect("validated payload must be canonicalizable");
        let _ = content_id(type_, payload);
    }
}

fuzz_target!(|data: &[u8]| {
    // Arbitrary bytes must never panic the payload validator. A bare JSON
    // payload is fed to every event type; the wrapper shape
    // `{"type": "...", "payload": ...}` lets a corpus target one validator.
    let Ok(value) = serde_json::from_slice::<Value>(data) else {
        return;
    };

    if let Some(object) = value.as_object() {
        if let (Some(type_), Some(payload)) = (
            object.get("type").and_then(Value::as_str),
            object.get("payload"),
        ) {
            check(type_, payload);
            return;
        }
    }

    for type_ in EVENT_TYPES {
        check(type_, &value);
    }
});
