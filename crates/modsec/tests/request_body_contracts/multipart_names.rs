use modsec::{Engine, Header, Outcome, Request};

fn request(body: &'static [u8]) -> Request<'static> {
    Request::new("POST")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=fruit",
        }])
        .with_request_body(body)
}

const BODY: &[u8] = b"--fruit\r\nContent-Disposition: form-data; name=\"apple\"\r\n\r\npeach\r\n--fruit\r\nContent-Disposition: form-data; name=\"banana\"\r\n\r\n\r\n--fruit\r\nContent-Disposition: form-data; name=\"apple\"\r\n\r\npear\r\n--fruit\r\nContent-Disposition: form-data; name=\"cherry\"\r\n\r\nplum\r\n--fruit--\r\n";

#[test]
fn multipart_names_match_field_names_not_values_and_survive_later_phases() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &MULTIPART_NAME \"@eq 0\" \"id:218000,phase:1,setvar:tx.pre_body_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME \"@eq 4\" \"id:218001,phase:2,setvar:tx.name_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:apple \"@eq 2\" \"id:218002,phase:2,setvar:tx.apple_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:plum \"@eq 0\" \"id:218003,phase:2,setvar:tx.absent_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:banana \"@eq 1\" \"id:218004,phase:2,setvar:tx.empty_part_count=%{MATCHED_VAR}\"\n",
        "SecRule TX:apple_count \"@streq 2\" \"id:218005,phase:3,setvar:tx.keyed_readback=ok\"\n",
        "SecRule TX:absent_count \"@streq 0\" \"id:218006,phase:3,setvar:tx.absent_readback=ok\"\n",
        "SecRule TX:pre_body_count \"@streq 0\" \"id:218008,phase:3,setvar:tx.pre_body_readback=ok\"\n",
        "SecRule ARGS_POST:apple \"@streq peach\" \"id:218011,phase:3,deny,status:405\"\n",
        "SecRule ARGS_POST:missing \"@rx .*\" \"id:218012,phase:3,deny,status:408\"\n",
        "SecRule MULTIPART_NAME:apple \"@streq apple\" \"id:218009,phase:3,deny,status:406\"\n",
        "SecRule MULTIPART_NAME:missing \"@rx .*\" \"id:218010,phase:3,deny,status:407\"\n",
        "SecRule TX:name_count \"@streq 4\" \"id:218007,phase:3,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(BODY));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 218011
        }
    );

    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn enabled_text_names_are_already_available_through_host_argument_bytes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n",
            "SecRule &MULTIPART_NAME \"@ge 0\" \"id:255780,phase:3,pass,log,msg:'names=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    for body in [Some(BODY), None, Some(BODY)] {
        let mut tx = rules.transaction(body.map_or_else(|| Request::new("GET"), request));
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        for phase in [2, 3, 5] {
            if phase == 3 {
                assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            }
            if phase == 5 {
                assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            }
            if body.is_some() {
                let args = tx.request_body_arguments().unwrap();
                let pairs: Vec<_> = args
                    .iter()
                    .map(|arg| (arg.name.as_bytes(), arg.value.as_bytes()))
                    .collect();
                assert_eq!(
                    pairs,
                    vec![
                        (b"apple".as_slice(), b"peach".as_slice()),
                        (b"banana", b""),
                        (b"apple", b"pear"),
                        (b"cherry", b"plum"),
                    ]
                );
                assert_eq!(
                    args.iter()
                        .filter(|a| a.name.as_bytes() == b"apple")
                        .count(),
                    2
                );
                assert_eq!(
                    args.iter()
                        .filter(|a| a.name.as_bytes() == b"absent")
                        .count(),
                    0
                );
                assert!(tx.request_body_argument_part_headers(1).is_some());
                assert!(tx.request_body_argument_part_headers(args.len()).is_none());
            } else {
                assert!(tx.request_body_arguments().is_none());
                assert!(tx.request_body_argument_part_headers(0).is_none());
            }
        }
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(if body.is_some() { "names=4" } else { "names=0" })
        );
    }
}

/// Ordinary name projection follows native dictionary groups, while the typed
/// host view keeps physical field order. Repeating mint after sage distinguishes
/// group order from a naive "last physical field" implementation.
#[test]
fn all_match_text_name_projection_retains_group_identity_and_host_order() {
    let mut source =
        String::from("SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n");
    let selectors = [
        "MULTIPART_NAME",
        "MULTIPART_NAME:mint",
        "MULTIPART_NAME:sage",
        "ARGS_POST_NAMES",
        "ARGS_POST_NAMES:mint",
        "MULTIPART_NAME:absent",
        "ARGS_POST_NAMES:absent",
    ];
    for phase in [2, 3, 5] {
        for (index, selector) in selectors.iter().enumerate() {
            let family = selector.split(':').next().unwrap();
            source.push_str(&format!(
                "SecRule {selector} \"@rx .*\" \"id:{},phase:{phase},pass,log,msg:'p{phase}/{selector} selected=[%{{MATCHED_VAR}}] name=[%{{MATCHED_VAR_NAME}}] bare=[%{{{family}}}] keyed=[%{{{family}:mint}}]'\"\n",
                256500 + phase * 10 + index,
            ));
        }
    }
    let rules = Engine.load(&source).unwrap();
    let cases: &[&[(&str, &str)]] = &[
        &[("mint", "green"), ("sage", "")],
        &[("mint", "green"), ("sage", ""), ("mint", "fresh")],
        &[("sage", "")],
        &[
            ("mint", "green"),
            ("sage", ""),
            ("mint", "fresh"),
            ("rose", "pink"),
        ],
    ];
    // Reuse the immutable ruleset and repeat the first case after all variants.
    for fields in cases.iter().copied().chain(std::iter::once(cases[0])) {
        let mut body = String::new();
        for (name, value) in fields {
            body.push_str(&format!(
                "--fruit\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            ));
        }
        body.push_str("--fruit--\r\n");
        let headers = [Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=fruit",
        }];
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body.as_bytes()),
        );
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.request_body_arguments().is_none());
        let mut expected = Vec::new();
        let mut groups = Vec::new();
        for (name, _) in fields {
            if !groups.contains(name) {
                groups.push(*name);
            }
        }
        for phase in [2, 3, 5] {
            let outcome = match phase {
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                5 => tx.process_logging(),
                _ => unreachable!(),
            };
            assert_eq!(outcome.unwrap(), Outcome::Continue);
            let actual: Vec<_> = tx
                .request_body_arguments()
                .unwrap()
                .iter()
                .map(|arg| (arg.name.as_bytes(), arg.value.as_bytes()))
                .collect();
            let physical: Vec<_> = fields
                .iter()
                .map(|(name, value)| (name.as_bytes(), value.as_bytes()))
                .collect();
            assert_eq!(actual, physical);
            for selector in selectors {
                let (family, literal) = selector
                    .split_once(':')
                    .map_or((selector, None), |(family, key)| (family, Some(key)));
                let selected = if let Some(key) = literal {
                    if !groups.contains(&key) {
                        continue;
                    }
                    key
                } else {
                    groups.last().unwrap()
                };
                let keyed = if groups.contains(&"mint") { "mint" } else { "" };
                expected.push(format!(
                    "p{phase}/{selector} selected=[{selected}] name=[{family}:{selected}] bare=[{}] keyed=[{keyed}]",
                    fields[0].0,
                ));
            }
            let messages: Vec<_> = tx
                .messages()
                .iter()
                .map(|message| message.message.as_deref().unwrap())
                .collect();
            assert_eq!(messages, expected);
        }
    }
}
