use modsec::{Engine, Header, Outcome, Request};

#[test]
fn original_multipart_no_files_limit() {
    let source = include_str!("../../../../verification/T2991/original.rules");
    let body = include_bytes!("../../../../verification/T2991/original.body");
    let rules = Engine.load(source).unwrap();
    assert_eq!(
        rules.request_body_policy().declared_no_files_limit,
        Some(80)
    );
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=0000",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let result = tx.process_request_body().unwrap();
    println!("phase2={result:?} messages={:?}", tx.messages());
    assert_eq!(
        tx.request_body_error_message(),
        Some("Request body excluding files is bigger than the maximum expected.")
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("Request body excluding files is bigger than the maximum expected.")
    );
    assert_eq!(
        result,
        Outcome::Deny {
            status: 400,
            rule_id: 200002
        }
    );
}

#[test]
fn request_body_error_logdata_macro_is_case_insensitive_and_transaction_local() {
    let source = include_str!("../../../../verification/T2991/original.rules");
    let body = include_bytes!("../../../../verification/T2991/original.body");
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=0000",
    }];
    for (spelling, expected) in [
        (
            "reqbody_error_msg",
            "Request body excluding files is bigger than the maximum expected.",
        ),
        (
            "ReqBody_Error_Msg",
            "Request body excluding files is bigger than the maximum expected.",
        ),
        (
            "REQBODY_ERROR_MSG",
            "Request body excluding files is bigger than the maximum expected.",
        ),
    ] {
        let rules = Engine
            .load(&source.replace("reqbody_error_msg", spelling))
            .unwrap();
        // A failing transaction expands the diagnostic, while a fresh transaction
        // on the same immutable ruleset must not inherit it.
        let mut failed = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        failed.process_request_headers().unwrap();
        failed.process_request_body().unwrap();
        assert_eq!(
            failed.messages()[0].logdata.as_deref(),
            Some(expected),
            "{spelling}"
        );
        let mut normal = rules.transaction(Request::new("GET"));
        normal.process_request_headers().unwrap();
        normal.process_request_body().unwrap();
        assert!(normal.messages().is_empty(), "{spelling}");
        assert_eq!(normal.request_body_error_message(), None, "{spelling}");
    }
}

#[test]
fn native_multipart_matrix_retains_fields_and_counts_headers_not_file_bytes() {
    let observations = include_str!("../../../../verification/T2991/native.txt");
    let mut count = 0;
    for row in observations.split("CASE ").skip(2) {
        let mut observations = row.lines();
        let case = observations.next().unwrap();
        let (config, fixture) = case.split_once('/').unwrap();
        let mut parts = config.split('-');
        let mode = parts.next().unwrap();
        let access = parts.next().unwrap();
        let limit: usize = parts.next().unwrap().parse().unwrap();
        let body = std::fs::read(format!(
            "{}/../../verification/T2991/{fixture}.body",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let rules = Engine.load(&format!(
            "SecRuleEngine {mode}\nSecRequestBodyAccess {access}\nSecRequestBodyNoFilesLimit {limit}\n\
             SecAction \"id:299101,phase:2,pass,log,msg:'snapshot',logdata:'error=%{{REQBODY_ERROR}};inbound=%{{INBOUND_DATA_ERROR}};processor=%{{REQBODY_PROCESSOR_ERROR}};arg=%{{ARGS:fruit}};file=%{{FILES:upload}};size=%{{FILES_COMBINED_SIZE}}'\"\n\
             SecRule REQBODY_ERROR \"!@eq 0\" \"id:299102,phase:2,deny,status:400,log,msg:'body error'\"\n"
        )).unwrap();
        assert_eq!(
            rules.request_body_policy().declared_no_files_limit,
            Some(limit)
        );
        let headers = [Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=fruit",
        }];
        // Reuse one immutable ruleset across fresh transactions.
        for _ in 0..2 {
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body(&body),
            );
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Continue,
                "{case}"
            );
            let lines: Vec<_> = observations.clone().collect();
            let failed = lines.iter().any(|s| s.starts_with("error=1 "));
            let denied = lines.contains(&"intervention=1 status=400");
            assert_eq!(
                tx.process_request_body().unwrap(),
                if denied {
                    Outcome::Deny {
                        status: 400,
                        rule_id: 299102,
                    }
                } else {
                    Outcome::Continue
                },
                "{case}"
            );
            assert_eq!(tx.request_body_error(), failed, "{case}");
            assert_eq!(tx.request_body_error_message().is_some(), failed, "{case}");
            assert_eq!(tx.request_body(), Some(body.as_slice()));
            if mode != "Off" {
                assert_eq!(
                    tx.request_body_processor_error(),
                    if failed { None } else { Some(false) },
                    "{case}"
                );
            }
            if let Some(expected) = lines
                .iter()
                .find_map(|line| line.strip_prefix("rule=snapshot data="))
            {
                assert_eq!(
                    tx.message_logdata_bytes(0),
                    Some(expected.as_bytes()),
                    "{case}"
                );
                let args = tx.request_body_arguments().unwrap();
                assert_eq!(args[0].value.as_bytes(), b"pear");
            } else {
                assert!(tx.messages().is_empty(), "{case}");
            }
        }
        count += 1;
    }
    assert_eq!(count, 324);
}

#[test]
fn reduced_text_only_case_reports_policy_error_without_processor_failure() {
    let rules = Engine
        .load(include_str!("../../../../verification/T2991/reduced.rules"))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(include_bytes!(
                "../../../../verification/T2991/reduced.body"
            )),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 400,
            rule_id: 299103
        }
    );
    assert!(tx.request_body_error());
    assert_eq!(tx.request_body_processor_error(), None);
    assert_eq!(
        tx.request_body_error_message(),
        Some("Request body excluding files is bigger than the maximum expected.")
    );
    assert_eq!(
        tx.request_body_arguments().unwrap()[0].value.as_bytes(),
        b"pear"
    );
    for invalid in ["-1", "pear", "1.5"] {
        assert!(
            Engine
                .load(&format!("SecRequestBodyNoFilesLimit {invalid}"))
                .is_err()
        );
    }
}
