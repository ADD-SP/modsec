use modsec::{Engine, Header, Outcome, Request};

const EMPTY: &[u8] = b"sum=;all=;herb=;seed=;missing=;file=;name=";
const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../verification/files-size-lifecycle/"
);

fn ids(phase: u64, total: u64, herb: u64, sizes: &[u64]) -> Vec<u64> {
    let base = phase * 100;
    let mut result = vec![base, base + 11, base + 20 + total, base + 30 + herb];
    for size in [0, 3, 4, 5, 9, 12] {
        if sizes.contains(&size) {
            result.push(base + 60 + size);
        }
    }
    result
}

#[test]
fn size_snapshots_counts_duplicates_and_isolation_follow_native_lifecycle() {
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=garden",
    }];
    // Expectations independently observed via native public API, not inferred
    // from the Rust implementation. Empty scalar is distinct from a zero file.
    type SizeCase<'a> = (&'a str, &'a [u8], u64, u64, &'a [u64]);
    let cases: &[SizeCase<'_>] = &[
        (
            "single",
            b"sum=4;all=4;herb=4;seed=;missing=;file=leaf.txt;name=herb",
            1,
            1,
            &[4],
        ),
        (
            "duplicate",
            b"sum=9;all=4;herb=5;seed=;missing=;file=sprig.txt;name=herb",
            2,
            2,
            &[4, 5],
        ),
        (
            "case-duplicate",
            b"sum=9;all=4;herb=5;seed=;missing=;file=sprig.txt;name=herb",
            2,
            2,
            &[4, 5],
        ),
        (
            "mixed",
            b"sum=12;all=4;herb=5;seed=3;missing=;file=sprig.txt;name=herb",
            3,
            2,
            &[4, 5],
        ),
        (
            "zero",
            b"sum=0;all=0;herb=0;seed=;missing=;file=leaf.txt;name=herb",
            1,
            1,
            &[0],
        ),
        ("empty", EMPTY, 0, 0, &[]),
        ("text", EMPTY, 0, 0, &[]),
        ("empty-name", EMPTY, 0, 0, &[]),
        ("empty-filename", EMPTY, 0, 0, &[]),
    ];
    for access in ["On", "Off"] {
        let rules = Engine
            .load(&std::fs::read_to_string(format!("{ROOT}{access}.rules")).unwrap())
            .unwrap();
        for &(label, snapshot, total, herb, sizes) in cases {
            let body = std::fs::read(format!("{ROOT}{label}.body")).unwrap();
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body(&body),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.message_logdata_bytes(0), Some(EMPTY));
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                ids(1, 0, 0, &[])
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            let n = tx.messages().len();
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().len(),
                n,
                "{access}/{label}: no duplicate publication"
            );
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            let mut expected = ids(1, 0, 0, &[]);
            let mut offset = expected.len();
            if access == "On" {
                assert_eq!(
                    tx.message_logdata_bytes(offset),
                    Some(snapshot),
                    "{access}/{label}: body"
                );
                expected.extend(ids(2, total, herb, sizes));
                offset = expected.len();
            }
            assert_eq!(
                tx.message_logdata_bytes(offset),
                Some(snapshot),
                "{access}/{label}: retained"
            );
            expected.extend(ids(3, total, herb, sizes));
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                expected,
                "{access}/{label}"
            );
            let mut fresh = rules.transaction(Request::new("GET"));
            fresh.process_request_headers().unwrap();
            fresh.process_request_body().unwrap();
            fresh.process_response_headers().unwrap();
            let expected: Vec<_> = [1, 2, 3]
                .into_iter()
                .filter(|phase| access == "On" || *phase != 2)
                .flat_map(|p| ids(p, 0, 0, &[]))
                .collect();
            assert_eq!(
                fresh
                    .messages()
                    .iter()
                    .map(|m| m.rule_id)
                    .collect::<Vec<_>>(),
                expected
            );
            for (i, m) in fresh.messages().iter().enumerate() {
                if m.rule_id % 100 == 0 {
                    assert_eq!(fresh.message_logdata_bytes(i), Some(EMPTY));
                }
            }
        }
    }
}

#[test]
fn selected_size_macros_feed_later_tx_reads_and_error_paths_stay_explicit() {
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=garden",
    }];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecAction \"id:901,phase:2,pass,setvar:'tx.size=%{FILES_SIZES.herb}'\"\n",
        "SecRule TX:size \"@streq 5\" \"id:902,phase:3,pass,log,msg:'later',logdata:'%{TX.size};%{FILES_SIZES.HERB}'\"\n"
    )).unwrap();
    let body = std::fs::read(format!("{ROOT}duplicate.body")).unwrap();
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(&body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 902);
    assert_eq!(tx.message_logdata_bytes(0), Some(b"5;5".as_slice()));
    let mut invalid = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"ordinary incomplete form"),
    );
    invalid.process_request_headers().unwrap();
    // The integrated malformed-body completion policy comes from #1275.
    assert_eq!(invalid.process_request_body().unwrap(), Outcome::Continue);
    assert!(invalid.messages().is_empty());
    assert!(
        Engine
            .load("SecRule &FILES_COMBINED_SIZE_BAD \"@eq 1\" \"id:903,phase:2,pass\"\n")
            .is_err()
    );
    // Empty keyed macro is parsed but rejected explicitly when expanded.
    let bad = Engine
        .load("SecAction \"id:904,phase:2,pass,log,msg:'bad',logdata:'%{FILES_SIZES.}'\"\n")
        .unwrap();
    let mut tx = bad.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(matches!(
        tx.process_request_body(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::InvalidMacro(_)
        ))
    ));
}

#[test]
fn disabled_body_metadata_retains_completed_parts_at_local_bound() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess Off\n",
        "SecAction \"id:905,phase:3,pass,log,msg:'retained',logdata:'%{FILES_COMBINED_SIZE};%{FILES_SIZES.herb};%{FILES.herb};%{FILES_NAMES}'\"\n"
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=garden",
    }];
    for fields in [1, 10_000, 10_001] {
        // Only inert in-memory metadata; no file storage or actual uploads.
        let mut body = b"--garden\r\nContent-Disposition: form-data; name=\"herb\"; filename=\"leaf.txt\"\r\n\r\nleaf\r\n".to_vec();
        for _ in 1..fields {
            body.extend_from_slice(
                b"--garden\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nx\r\n",
            );
        }
        body.extend_from_slice(b"--garden--\r\n");
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(&body),
        );
        tx.process_request_headers().unwrap();
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        tx.process_response_headers().unwrap();
        assert_eq!(
            tx.message_logdata_bytes(0),
            Some(b"4;4;leaf.txt;herb".as_slice()),
            "{fields}"
        );
        assert_eq!(tx.messages().len(), 1);
    }
    // Preserve the existing disabled-inspection error publication policy.
    let mut malformed = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"ordinary incomplete form"),
    );
    malformed.process_request_headers().unwrap();
    assert_eq!(malformed.process_request_body().unwrap(), Outcome::Continue);
    malformed.process_response_headers().unwrap();
    assert_eq!(malformed.message_logdata_bytes(0), Some(b";;;".as_slice()));
}
