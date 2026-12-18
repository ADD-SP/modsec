use modsec::{Engine, Header, Outcome, Request};
use std::path::PathBuf;

// These are permanent, private inert author fixtures, not modified official
// tests. Native observations were captured with pristine Appendix A v3.0.17.
#[test]
fn count_target_updates_replay_original_native_observations() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../verification/count-target-updates");
    let uris = std::fs::read_to_string(root.join("uris.txt")).unwrap();
    for case in [
        "ARGS-count-1",
        "ARGS-count-2",
        "ARGS_GET-count-1",
        "ARGS_GET-count-2",
        "ARGS_POST-count-1",
        "ARGS_POST-count-2",
    ] {
        let source = std::fs::read_to_string(
            root.join(format!("../appended-args-semantics/inputs/{case}.conf")),
        )
        .unwrap();
        let rules = Engine.load(&source).unwrap();
        for form in [false, true] {
            let mode = if form { "form" } else { "query" };
            let native =
                std::fs::read_to_string(root.join(format!("after/{case}.{mode}.native.out")))
                    .unwrap();
            assert_eq!(native.lines().next(), Some("LOAD|OK"));
            let native_transactions: Vec<_> = native.split("TX|").skip(1).collect();
            assert_eq!(native_transactions.len(), uris.lines().count());
            for (uri, expected) in uris.lines().zip(native_transactions) {
                let headers = [Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }];
                let body = uri.split_once('?').map_or("", |(_, body)| body);
                let request = if form {
                    Request::with_uri(b"POST", b"/f")
                        .with_headers(&headers)
                        .with_request_body(body.as_bytes())
                } else {
                    Request::with_uri(b"GET", uri.as_bytes())
                };
                let mut tx = rules.transaction(request);
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                let actual: Vec<_> = tx
                    .messages()
                    .iter()
                    .zip(tx.message_contexts())
                    .flat_map(|(m, c)| {
                        [
                            format!(
                                "KEEP|{}|{}|{}|{}",
                                c.phase,
                                m.rule_id,
                                m.message.as_deref().unwrap_or(""),
                                m.logdata.as_deref().unwrap_or("")
                            ),
                            format!(
                                "META|{}|{}|{}|",
                                c.phase,
                                m.rule_id,
                                match m.message_severity() {
                                    modsec::Severity::Numeric(value) => value,
                                    other => panic!("unexpected severity: {other:?}"),
                                }
                            ),
                        ]
                    })
                    .collect();
                let wanted: Vec<_> = expected
                    .lines()
                    .filter(|line| line.starts_with("KEEP|") || line.starts_with("META|"))
                    .collect();
                assert_eq!(actual, wanted, "{case}/{mode}/{uri}");
                for key in ["count", "last", "walk", "snap"] {
                    let observed = format!(
                        "TXREAD|{key}|{}",
                        String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or(b""))
                    );
                    assert!(
                        expected.lines().any(|line| line == observed),
                        "{case}/{mode}/{uri}: {observed}"
                    );
                }
            }
        }
    }
}

#[test]
fn count_target_updates_replay_native_operator_variants_and_captures() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../verification/count-target-updates");
    let uris = std::fs::read_to_string(root.join("variant-uris.txt")).unwrap();
    for entry in std::fs::read_dir(root.join("captures/inputs")).unwrap() {
        let path = entry.unwrap().path();
        let case = path.file_stem().unwrap().to_str().unwrap();
        let rules = Engine
            .load(&std::fs::read_to_string(&path).unwrap())
            .unwrap();
        for form in [false, true] {
            let mode = if form { "form" } else { "query" };
            let native = std::fs::read_to_string(
                root.join(format!("captures/native/{case}.{mode}.native.out")),
            )
            .unwrap();
            let expected_transactions: Vec<_> = native.split("TX|").skip(1).collect();
            assert_eq!(expected_transactions.len(), uris.lines().count());
            for (uri, expected) in uris.lines().zip(expected_transactions) {
                let headers = [Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }];
                let request = if form {
                    Request::with_uri(b"POST", b"/f")
                        .with_headers(&headers)
                        .with_request_body(
                            uri.split_once('?').map_or("", |(_, body)| body).as_bytes(),
                        )
                } else {
                    Request::with_uri(b"GET", uri.as_bytes())
                };
                let mut tx = rules.transaction(request);
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                let actual: Vec<_> = tx
                    .messages()
                    .iter()
                    .zip(tx.message_contexts())
                    .map(|(message, context)| {
                        format!(
                            "KEEP|{}|{}|{}|{}",
                            context.phase,
                            message.rule_id,
                            message.message.as_deref().unwrap_or(""),
                            message.logdata.as_deref().unwrap_or("")
                        )
                    })
                    .collect();
                let wanted: Vec<_> = expected
                    .lines()
                    .filter(|line| line.starts_with("KEEP|"))
                    .collect();
                assert_eq!(actual, wanted, "{case}/{mode}/{uri}");
                for key in ["count", "last", "walk", "snap"] {
                    let actual = format!(
                        "TXREAD|{key}|{}",
                        String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or(b""))
                    );
                    assert!(
                        expected.lines().any(|line| line == actual),
                        "{case}/{mode}/{uri}: {actual}"
                    );
                }
                for message in tx
                    .messages()
                    .iter()
                    .filter(|message| message.rule_id == 879501)
                {
                    assert_eq!(message.tags, ["orchard".to_owned()]);
                }
            }
        }
    }
}

#[test]
fn count_target_updates_reject_unimplemented_and_malformed_combinations() {
    for (target, operator, extra, addition) in [
        ("&ARGS", "!@rx .", "", "ARGS:fruit"),
        ("&ARGS", "@rx .", ",multiMatch", "ARGS:fruit"),
        ("&ARGS", "@rx .", "", "!ARGS:fruit"),
        ("&ARGS", "@rx .", "", "ARGS:/(/"),
        ("&ARGS", "@rx .", "", "REQUEST_HEADERS:X-Fruit"),
        (
            "&ARGS",
            "@rx .",
            ",setvar:RESOURCE.fruit=pear",
            "ARGS:fruit",
        ),
        ("&TX:fruit", "@rx .", "", "ARGS:fruit"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"{operator}\" \"id:981001,phase:1,pass,log,msg:fruit{extra}\"\nSecRuleUpdateTargetByMsg fruit \"{addition}\"\n"
        );
        assert!(
            Engine.load(&source).is_err(),
            "must not silently accept {source}"
        );
    }
}
