//! The Trunk root schema: an arrived schema at `<trunk>/_root.md` scopes `_root`
//! even without a separate membership event.

use bonsai_projection::fold::fold;
use bonsai_projection::schema::{schema_for, store_schema};
use bonsai_substrate::cas::Cas;
use bonsai_substrate::log::{AppendResult, Log};
use serde_json::json;

fn open(name: &str) -> (Log, Cas) {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "bonsai-rs-schema-root-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    let cas = Cas::local(p.join("cas"));
    let log = Log::new(p.join("log.db"), cas.clone());
    (log, cas)
}

fn accept(r: AppendResult) -> String {
    match r {
        AppendResult::Accept(a) => a.event.hash,
        AppendResult::Reject(rej) => panic!("expected accept: {:?}", rej.reason),
    }
}

fn arrive_schema(log: &mut Log, cas: &Cas, text: &str, uri: &str) -> String {
    let digest = cas.put(text.as_bytes());
    accept(log.append(
        &json!({"type": "artifact-arrived", "payload": {"sha256": digest, "size": text.len(), "kind": "schema", "source_uri": uri}}),
        "human",
    ));
    digest
}

#[test]
fn a_root_uri_schema_scopes_root_without_filing() {
    let (mut log, cas) = open("unfiled");
    let digest = arrive_schema(&mut log, &cas, "# root schema\n", "demo/_root.md");
    let folded = fold(&log, None);
    let filing = schema_for(&folded, "_root")
        .expect("no ambiguity")
        .expect("schema found by URI");
    assert_eq!(filing.head, digest);
    assert_eq!(
        store_schema(&folded)
            .expect("no ambiguity")
            .expect("store schema")
            .head,
        digest
    );
}

#[test]
fn a_nested_uri_is_not_the_root() {
    let (mut log, cas) = open("nested");
    arrive_schema(&mut log, &cas, "# topic schema\n", "demo/topic/_root.md");
    let folded = fold(&log, None);
    assert!(
        schema_for(&folded, "_root")
            .expect("no ambiguity")
            .is_none()
    );
}

#[test]
fn a_filed_root_schema_is_not_duplicated_by_its_uri() {
    let (mut log, cas) = open("filed");
    let digest = arrive_schema(&mut log, &cas, "# root schema\n", "demo/_root.md");
    accept(log.append(
        &json!({"type": "topic-create", "payload": {"id": "_root"}}),
        "human",
    ));
    accept(log.append(
        &json!({"type": "fact-added", "payload": {"kind": "membership", "claim": json!(["_root", digest]).to_string(), "value": digest}}),
        "human",
    ));
    let folded = fold(&log, None);
    let filing = schema_for(&folded, "_root")
        .expect("no ambiguity")
        .expect("one filing");
    assert_eq!(filing.head, digest);
}
