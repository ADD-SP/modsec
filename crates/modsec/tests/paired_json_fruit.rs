use modsec::{Engine, Header, Outcome, Request};
use std::{fs, path::PathBuf};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../verification/paired-json-fruit/fixtures")
}

#[test]
fn shared_json_fixtures_have_positive_and_no_label_controls() {
    type Case<'a> = (&'a str, &'a [u8], &'a str, Option<(u64, u16, &'a str)>);
    let root = fixtures();
    let rules = fs::read_to_string(root.join("rules.conf")).unwrap();
    let engine = Engine.load(&rules).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let cases: [Case<'_>; 5] = [
        (
            "object-and-query",
            b"/fruit?apple=query",
            "object.body",
            Some((901002, 418, "json apple red")),
        ),
        (
            "query-positive",
            b"/fruit?apple=query",
            "query.body",
            Some((901003, 419, "query apple query")),
        ),
        (
            "object-no-label",
            b"/fruit?pear=gold",
            "object-no-label.body",
            None,
        ),
        (
            "array-labels",
            b"/fruit",
            "array.body",
            Some((901004, 420, "array zero plum")),
        ),
        (
            "array-no-label",
            b"/fruit?pear=gold",
            "array-no-label.body",
            None,
        ),
    ];
    for (name, uri, file, expected) in cases {
        let body = fs::read(root.join(file)).unwrap();
        let mut tx = engine.transaction(
            Request::with_uri(b"POST", uri)
                .with_headers(&headers)
                .with_request_body(&body),
        );
        let phase1 = tx.process_request_headers().unwrap();
        assert_eq!(phase1, Outcome::Continue, "{name}: phase 1");
        let actual = tx.process_request_body().unwrap();
        match expected {
            Some((rule_id, status, _)) => {
                assert_eq!(actual, Outcome::Deny { status, rule_id }, "{name}")
            }
            None => assert_eq!(actual, Outcome::Continue, "{name}"),
        }
        let messages = tx.messages();
        let matched: Vec<_> = messages.iter().map(|m| m.rule_id).collect();
        match expected {
            Some((id, _, expected_message)) => {
                let message = messages.iter().find(|m| m.rule_id == id).unwrap();
                assert!(matched.contains(&id), "{name}: {matched:?}");
                assert!(message.message.is_some(), "{name}: retained message");
                assert_eq!(message.message.as_deref(), Some(expected_message), "{name}");
                assert_eq!(tx.messages().len(), 1, "{name}: public messages");
            }
            None => assert!(matched.is_empty(), "{name}: {matched:?}"),
        }
    }
}
