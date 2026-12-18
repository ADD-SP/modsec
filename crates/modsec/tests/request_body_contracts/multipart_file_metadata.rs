use modsec::{Engine, Header, Outcome, Request};

fn body(label: &str) -> Vec<u8> {
    format!(
        "--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"apricot.txt\"\r\nContent-Type: text/plain\r\n\r\n{label}\r\n--fruit--\r\n"
    ).into_bytes()
}

#[test]
fn ordinary_file_metadata_survives_body_and_later_readback_without_reading_files() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule &FILES:fruit \"@eq 0\" \"id:250900,phase:1,pass,log,msg:'before metadata'\"\n",
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250901,phase:2,pass,log,msg:'fruit metadata'\"\n",
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250902,phase:3,pass,log,msg:'later metadata'\"\n",
        "SecAction \"id:250903,phase:3,pass,log,msg:'readback',logdata:'file=%{FILES.fruit};missing=%{FILES.missing};name=%{FILES_NAMES};size=%{FILES_SIZES.fruit}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    for label in ["plum", ""] {
        let bytes = body(label);
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit")
                .with_headers(&headers)
                .with_request_body(&bytes),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        println!("label={label:?} body_messages={}", tx.messages().len());
        assert_eq!(tx.messages().len(), 2, "body metadata match");
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 4, "later metadata match and readback");
        assert_eq!(tx.message_text_bytes(1), Some(b"fruit metadata".as_slice()));
        assert_eq!(tx.message_text_bytes(2), Some(b"later metadata".as_slice()));
        assert_eq!(
            tx.message_logdata_bytes(3),
            Some(format!("file=apricot.txt;missing=;name=fruit;size={}", label.len()).as_bytes()),
        );
    }
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    fresh.process_response_headers().unwrap();
    assert_eq!(fresh.messages().len(), 2);
    assert_eq!(
        fresh.message_logdata_bytes(1),
        Some(b"file=;missing=;name=;size=".as_slice())
    );
}

#[test]
fn ordinary_text_field_does_not_become_file_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule &FILES \"@eq 0\" \"id:250910,phase:2,pass,log,msg:'no file metadata'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers).with_request_body(
        b"--fruit\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\nplum\r\n--fruit--\r\n",
    ));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
}

// Expected snapshots and rule IDs were observed through unmodified v3.0.17's
// public transaction API; fixtures and exact commands live beside the evidence.
#[test]
fn multipart_processor_owns_files_publication_and_duplicate_resolution() {
    use modsec::UploadMetadata;
    let rules = Engine
        .load(include_str!(
            "../../../../verification/files-host-metadata/probe.rules"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let host = [
        UploadMetadata {
            field_name: b"fruit",
            file_name: b"host.txt",
        },
        UploadMetadata {
            field_name: b"host-only",
            file_name: b"host.txt",
        },
    ];
    let cases: &[(&str, &[u8], &str, &[u64])] = &[
        (
            "ordinary",
            include_bytes!("../../../../verification/files-host-metadata/ordinary.body"),
            "file=first.txt;all=first.txt;name=fruit",
            &[211, 221, 231, 240],
        ),
        (
            "duplicate",
            include_bytes!("../../../../verification/files-host-metadata/duplicate.body"),
            "file=second.txt;all=first.txt;name=fruit",
            &[212, 222, 232, 240, 241],
        ),
        (
            "case duplicate",
            include_bytes!("../../../../verification/files-host-metadata/case-duplicate.body"),
            "file=second.txt;all=first.txt;name=fruit",
            &[212, 222, 232, 240, 241],
        ),
        (
            "same filename",
            include_bytes!("../../../../verification/files-host-metadata/same-filename.body"),
            "file=first.txt;all=first.txt;name=fruit",
            &[212, 221, 232, 240],
        ),
        (
            "zero byte file",
            include_bytes!("../../../../verification/files-host-metadata/empty-file.body"),
            "file=first.txt;all=first.txt;name=fruit",
            &[211, 221, 231, 240],
        ),
        (
            "empty filename",
            include_bytes!("../../../../verification/files-host-metadata/empty-filename.body"),
            "file=;all=;name=",
            &[210, 220, 230],
        ),
        (
            "empty name",
            include_bytes!("../../../../verification/files-host-metadata/empty-name.body"),
            "file=;all=;name=",
            &[210, 220, 230],
        ),
        (
            "text field",
            include_bytes!("../../../../verification/files-host-metadata/text.body"),
            "file=;all=;name=",
            &[210, 220, 230],
        ),
        (
            "empty multipart",
            include_bytes!("../../../../verification/files-host-metadata/empty.body"),
            "file=;all=;name=",
            &[210, 220, 230],
        ),
    ];
    for (label, bytes, snapshot, body_ids) in cases {
        for labels in [&host[..], &[][..]] {
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body(bytes)
                    .with_upload_metadata(labels),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
            assert_eq!(ids, [100, 110, 120, 130], "{label}: no early host metadata");
            assert_eq!(
                tx.message_logdata_bytes(0),
                Some(b"file=;all=;name=".as_slice())
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.message_logdata_bytes(4),
                Some(snapshot.as_bytes()),
                "{label}"
            );
            let ids: Vec<_> = tx.messages()[5..].iter().map(|m| m.rule_id).collect();
            assert_eq!(ids, *body_ids, "{label}: processor count and matches");
            let after_body = tx.messages().len();
            // Once finalized, metadata is retained without a second parse or
            // duplicate publication when the host repeats a phase call.
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), after_body);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.message_logdata_bytes(after_body),
                Some(snapshot.as_bytes()),
                "{label}: later lifecycle"
            );
            let ids: Vec<_> = tx.messages()[after_body + 1..]
                .iter()
                .map(|m| m.rule_id)
                .collect();
            let expected: Vec<_> = body_ids.iter().map(|id| id + 100).collect();
            assert_eq!(ids, expected);
        }
        let mut fresh = rules.transaction(Request::new("GET"));
        fresh.process_request_headers().unwrap();
        fresh.process_request_body().unwrap();
        fresh.process_response_headers().unwrap();
        let ids: Vec<_> = fresh.messages().iter().map(|m| m.rule_id).collect();
        assert_eq!(
            ids,
            [100, 110, 120, 130, 200, 210, 220, 230, 300, 310, 320, 330],
            "{label}: transaction isolation"
        );
    }
}

#[test]
fn multipart_host_metadata_does_not_bypass_disabled_or_failed_processing() {
    use modsec::UploadMetadata;
    let host = [UploadMetadata {
        field_name: b"fruit",
        file_name: b"host.txt",
    }];
    let bytes = include_bytes!("../../../../verification/files-host-metadata/ordinary.body");
    let incomplete = include_bytes!("../../../../verification/files-host-metadata/incomplete.body");
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    for (access, body) in [("Off", bytes.as_slice()), ("On", incomplete.as_slice())] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRequestBodyAccess {access}\nSecRule &FILES \"@eq 0\" \"id:251000,phase:1,pass,log,msg:'absent'\"\nSecRule &FILES \"@eq 0\" \"id:251001,phase:2,pass,log,msg:'absent'\"\nSecAction \"id:251002,phase:3,pass,log,msg:'snapshot',logdata:'file=%{{FILES.fruit}}'\"\n")).unwrap();
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body)
                .with_upload_metadata(&host),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        let result = tx.process_request_body();
        if access == "Off" {
            assert_eq!(result.unwrap(), Outcome::Continue);
            // With access disabled this engine does not execute phase 2.
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(
                tx.message_logdata_bytes(1),
                Some(b"file=first.txt".as_slice())
            );
        } else {
            // #1275 completes enabled malformed multipart processing with
            // empty collections. An unfinished part must not publish host labels.
            assert_eq!(result.unwrap(), Outcome::Continue);
            assert!(!tx.request_body_error());
            assert_eq!(tx.request_body_processor_error(), None);
            assert!(tx.request_body_error_message().is_none());
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 3);
            assert_eq!(tx.message_logdata_bytes(2), Some(b"file=".as_slice()));
        }
    }
}

#[test]
fn disabled_body_inspection_finalizes_files_and_retains_parser_failure_status() {
    use modsec::UploadMetadata;
    let rules = Engine
        .load(include_str!(
            "../../../../verification/files-host-metadata/off-status.rules"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let host = [UploadMetadata {
        field_name: b"fruit",
        file_name: b"host.txt",
    }];
    for (body, expected, failed) in [
        (
            include_bytes!("../../../../verification/files-host-metadata/ordinary.body").as_slice(),
            b"error=0;processor=0;file=first.txt".as_slice(),
            false,
        ),
        (
            include_bytes!("../../../../verification/files-host-metadata/incomplete.body")
                .as_slice(),
            b"error=1;processor=1;file=".as_slice(),
            true,
        ),
    ] {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body)
                .with_upload_metadata(&host),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
        assert_eq!(tx.request_body_error(), failed);
        assert_eq!(tx.request_body_processor_error(), Some(failed));
        assert_eq!(tx.request_body_error_message().is_some(), failed);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.message_logdata_bytes(0), Some(expected));
    }
}

#[test]
fn garden_file_metadata_accepts_lf_and_crlf_framing_across_lifecycle() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/files-host-metadata/garden.rules"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=gardenboundary",
    }];
    for body in [
        include_bytes!("../../../../verification/files-host-metadata/garden-lf.multipart")
            .as_slice(),
        include_bytes!("../../../../verification/files-host-metadata/garden-crlf.multipart")
            .as_slice(),
    ] {
        // Empty file contents must preserve the same filename/name metadata.
        let empty = body.windows(4).position(|w| w == b"mint").unwrap();
        let mut empty_body = body.to_vec();
        empty_body.drain(empty..empty + 4);
        for bytes in [body, empty_body.as_slice()] {
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body(bytes),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.message_logdata_bytes(0), Some(b"phase1=".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert!(!tx.request_body_error());
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(
                tx.message_logdata_bytes(1),
                Some(b"phase2=leaf.txt;names=garden".as_slice())
            );
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 3);
            assert_eq!(
                tx.message_logdata_bytes(2),
                Some(b"phase3=leaf.txt;names=garden".as_slice())
            );
        }
    }
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages().len(), 3);
    for (i, expected) in [
        b"phase1=".as_slice(),
        b"phase2=;names=".as_slice(),
        b"phase3=;names=".as_slice(),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(fresh.message_logdata_bytes(i), Some(expected));
    }
}
