use modsec::Engine;
use std::path::Path;

fn rule(value: &str) -> String {
    format!("SecRuleEngine On\nSecAction \"id:999001,phase:1,pass,log,setvar:TX.label={value}\"\n")
}

#[test]
fn ordinary_tx_literal_rejects_second_unquoted_equals_at_load() {
    let error = Engine.load(&rule("lychee=rambutan")).unwrap_err();
    assert!(error.to_string().contains("unquoted equals"), "{error}");
}

#[test]
fn macro_rhs_does_not_hide_an_extra_action_delimiter() {
    let source = "SecRuleEngine On\nSecAction \"id:999006,phase:1,pass,log,setvar:TX.trace=%{TX.seed}=%{TX.label}\"\n";
    let error = Engine.load(source).unwrap_err();
    assert!(error.to_string().contains("unquoted equals"), "{error}");
}

#[test]
fn quoted_rhs_extra_equals_is_rejected_in_rules_and_actions() {
    for source in [
        "SecRuleEngine On\nSecAction \"id:999008,phase:1,pass,log,setvar:TX.trace='lychee=guava'\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:999009,phase:1,pass,log,setvar:TX.trace='lychee=guava'\"\n",
        "SecRuleEngine On\nSecAction \"id:999010,phase:1,setvar:TX.trace='%{TX.seed}=%{TX.label}',pass,log\"\n",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unexpected admission: {source}"
        );
    }
}

#[test]
fn ordinary_macro_assignment_without_extra_equals_remains_accepted() {
    let source = "SecRuleEngine On\nSecAction \"id:999007,phase:1,pass,log,setvar:TX.trace=%{TX.seed}/%{TX.label}\"\n";
    assert!(Engine.load(source).is_ok());
}

#[test]
fn ordinary_tx_literal_colon_control_remains_accepted() {
    assert!(Engine.load(&rule("lychee:rambutan")).is_ok());
}

#[test]
fn whole_argument_quoted_assignment_control_remains_accepted() {
    let source =
        "SecRuleEngine On\nSecAction \"id:999002,phase:1,pass,log,setvar:'TX.label=lychee'\"\n";
    assert!(Engine.load(source).is_ok());
}

#[test]
fn extra_equals_rejected_in_rule_and_action_regardless_of_action_position() {
    // The assignment parser must apply the same literal-value rule whether
    // setvar is first or follows ordinary control actions, and in either
    // supported statement context.
    for source in [
        "SecRuleEngine On\nSecAction \"id:999003,phase:1,setvar:'TX.label=lychee=rambutan',pass,log\"\n",
        "SecRuleEngine On\nSecAction \"id:999004,phase:1,pass,log,setvar:'TX.label=lychee=rambutan'\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:999005,phase:1,setvar:'TX.label=lychee=rambutan',pass,log\"\n",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unexpected admission: {source}"
        );
    }
}

#[test]
fn public_rust_consumer_loads_the_same_physical_fixtures_as_native_probe() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/gaps/TX-ASSIGNMENT-EXTRA-EQUALS-001");
    let cases = [
        ("ordinary-extra-equals.conf", false),
        ("quoted-action-colon.conf", true),
        ("whole-quoted-simple.conf", true),
        ("argument-value-quoted.conf", false),
        ("whole-quoted-extra.conf", false),
    ];

    for (file, accepted) in cases {
        let source = std::fs::read_to_string(fixtures.join(file)).unwrap();
        let actual = Engine.load(&source).is_ok();
        assert_eq!(actual, accepted, "physical fixture {file}");
    }
}

#[test]
fn escaped_equals_preserve_literal_bytes_and_later_phase_readback() {
    use modsec::{Outcome, Request};

    for (value, expected) in [
        (r"lychee\=rambutan", r"lychee\=rambutan"),
        (r"lychee\=", r"lychee\="),
        (r"lychee\\\=rambutan", r"lychee\\\=rambutan"),
        (
            r"lychee\=rambutan/guava\=pear",
            r"lychee\=rambutan/guava\=pear",
        ),
        (r"%{TX.seed}/lychee\=rambutan", r"lychee/lychee\=rambutan"),
    ] {
        for quoted in [false, true] {
            for statement in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
                let operand = format!("TX.trace={value}");
                let operand = if quoted {
                    format!("'{operand}'")
                } else {
                    operand
                };
                let source = format!(
                    "SecRuleEngine On\nSecAction \"id:249700,phase:1,pass,nolog,setvar:TX.seed=lychee\"\n{statement} \"id:249701,phase:1,pass,nolog,setvar:{operand}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:249702,phase:3,pass,log,msg:readback,logdata:'[%{{TX.trace}}]'\"\n"
                );
                let rules = Engine.load(&source).unwrap();
                for method in [b"GET".as_slice(), b"POST", b"GET"] {
                    let expected = if statement == "SecAction" || method == b"GET" {
                        Some(expected.as_bytes())
                    } else {
                        None
                    };
                    let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
                    for phase in 1..=5 {
                        let outcome = match phase {
                            1 => tx.process_request_headers(),
                            2 => tx.process_request_body(),
                            3 => tx.process_response_headers(),
                            4 => tx.process_response_body(),
                            _ => tx.process_logging(),
                        };
                        assert_eq!(outcome.unwrap(), Outcome::Continue, "{source}");
                        assert_eq!(tx.tx_get("trace").unwrap(), expected, "{source}");
                    }
                    if method == b"GET" {
                        assert_eq!(tx.messages().len(), 1);
                        let message = &tx.messages()[0];
                        assert_eq!(message.rule_id, 249702);
                        assert_eq!(message.message.as_deref(), Some("readback"));
                        assert_eq!(
                            message.logdata,
                            Some(format!("[{}]", String::from_utf8_lossy(expected.unwrap())))
                        );
                    } else {
                        assert!(tx.messages().is_empty());
                    }
                }
            }
        }
    }
}

#[test]
fn escaped_equals_use_the_same_admission_in_defaults_and_action_updates() {
    use modsec::Request;

    for source in [
        "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log,setvar:'TX.trace=lychee\\=rambutan'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:249701\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:249701,phase:1,pass,nolog\"\nSecRuleUpdateActionById 249701 \"setvar:'TX.trace=lychee\\=rambutan'\"\n",
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("trace").unwrap(),
            Some(br"lychee\=rambutan".as_slice())
        );
    }
}

#[test]
fn even_backslashes_and_macro_adjacent_equals_remain_load_errors() {
    for value in [r"lychee\\=rambutan", r"%{TX.seed}\=rambutan"] {
        for operand in [format!("TX.trace={value}"), format!("'TX.trace={value}'")] {
            let source = format!(
                "SecRuleEngine On\nSecAction \"id:249701,phase:1,pass,nolog,setvar:{operand}\"\n"
            );
            let error = Engine.load(&source).unwrap_err();
            assert!(error.to_string().contains("unquoted equals"), "{error}");
        }
    }
}

#[test]
fn leading_escaped_equals_belong_to_destination_not_rhs() {
    use modsec::{Outcome, Request};

    for (value, key, expected) in [
        (r"\=lychee", r"trace=\=lychee", "1"),
        (r"\\\=lychee", r"trace=\\\=lychee", "1"),
        (r"\=", r"trace=\=", "1"),
        (r"\=lychee\=pear", r"trace=\=lychee\=pear", "1"),
        (r"\=lychee=pear", r"trace=\=lychee", "pear"),
        (r"\=lychee=%{TX.seed}", r"trace=\=lychee", "guava"),
        (r"\=%{TX.seed}", r"trace=\=guava", "1"),
    ] {
        for quoted in [false, true] {
            for statement in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
                let operand = format!("TX.trace={value}");
                let operand = if quoted {
                    format!("'{operand}'")
                } else {
                    operand
                };
                let source = format!(
                    "SecRuleEngine On\nSecAction \"id:266100,phase:1,pass,nolog,setvar:TX.seed=guava\"\n{statement} \"id:266101,phase:1,pass,nolog,setvar:{operand}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:266102,phase:3,pass,log,msg:readback,logdata:'[%{{TX.{key}}}]'\"\n"
                );
                if quoted && value == r"\=%{TX.seed}" {
                    assert!(Engine.load(&source).is_err(), "{source}");
                    continue;
                }
                let rules = Engine.load(&source).unwrap();
                for method in [b"GET".as_slice(), b"POST", b"GET"] {
                    let assigned = statement == "SecAction" || method == b"GET";
                    let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
                    for phase in 1..=5 {
                        let outcome = match phase {
                            1 => tx.process_request_headers(),
                            2 => tx.process_request_body(),
                            3 => tx.process_response_headers(),
                            4 => tx.process_response_body(),
                            _ => tx.process_logging(),
                        };
                        assert_eq!(outcome.unwrap(), Outcome::Continue, "{source}");
                        assert_eq!(tx.tx_get("trace").unwrap(), None, "{source}");
                        let entries = tx.readback(b"TX").unwrap().unwrap();
                        let found = entries
                            .iter()
                            .find(|entry| entry.key == Some(key.as_bytes()));
                        assert_eq!(
                            found.map(|entry| entry.bytes.as_ref()),
                            assigned.then_some(expected.as_bytes()),
                            "{source}"
                        );
                    }
                    if method == b"GET" {
                        assert_eq!(tx.messages().len(), 1);
                        assert_eq!(tx.messages()[0].rule_id, 266102);
                        assert_eq!(tx.messages()[0].logdata, Some(format!("[{expected}]")));
                    } else {
                        assert!(tx.messages().is_empty());
                    }
                    // Strict identifier-only host APIs keep their documented contract.
                    assert!(tx.tx_get(key).is_err());
                }
            }
        }
    }
}

#[test]
fn leading_equals_framing_is_shared_by_defaults_and_action_updates() {
    use modsec::Request;
    for source in [
        r#"SecRuleEngine On
SecDefaultAction "phase:1,pass,log,setvar:'TX.trace=\=lychee'"
SecRule REQUEST_METHOD "@streq GET" "id:266101"
"#,
        r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:266101,phase:1,pass,nolog"
SecRuleUpdateActionById 266101 "setvar:'TX.trace=\=lychee'"
"#,
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("trace").unwrap(), None);
        let entries = tx.readback(b"TX").unwrap().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, Some(br"trace=\=lychee".as_slice()));
        assert_eq!(entries[0].bytes.as_ref(), b"1");
    }
}

#[test]
fn leading_equals_boundary_errors_are_not_silently_accepted() {
    for value in [r"\\=lychee", r"\=lychee=", r"\=lychee=pear=guava"] {
        assert!(Engine.load(&rule(value)).is_err(), "{value}");
    }
}

#[test]
fn destination_framing_does_not_report_a_stale_identifier_assignment() {
    use modsec::{Observer, Request, TxAssignment};
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug)]
    struct Assignments(Arc<Mutex<Vec<String>>>);
    impl Observer for Assignments {
        fn on_phase(&self, _: modsec::PhaseEvent) {}
        fn on_tx_assignment(&self, event: TxAssignment<'_>) {
            self.0.lock().unwrap().push(event.name.to_owned());
        }
    }
    let events = Assignments(Arc::new(Mutex::new(Vec::new())));
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:266110,phase:1,pass,nolog,setvar:TX.trace=plum\"\n",
            "SecAction \"id:266111,phase:1,pass,nolog,setvar:TX.trace=\\=lychee\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("trace").unwrap(), Some(b"plum".as_slice()));
    let entries = tx.readback(b"TX").unwrap().unwrap();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .any(|entry| entry.key == Some(br"trace=\=lychee".as_slice())
                && entry.bytes.as_ref() == b"1")
    );
    // The observer intentionally reports only literal identifier assignments;
    // do not manufacture a second event for the unchanged TX.trace value.
    assert_eq!(*events.0.lock().unwrap(), ["trace"]);
}

#[test]
fn registered_rhs_provider_uses_the_real_operation_boundary() {
    use modsec::{EngineConfig, Request, Variable};
    #[derive(Debug)]
    struct Fruit;
    impl Variable for Fruit {
        fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
            (selector == b"FRUIT").then(|| vec![b"pear".to_vec()])
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:266120,phase:1,pass,nolog,setvar:'TX.trace=\\=lychee=%{FRUIT}'\"\n",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("trace").unwrap(), None);
    let entries = tx.readback(b"TX").unwrap().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].key, Some(br"trace=\=lychee".as_slice()));
    assert_eq!(entries[0].bytes.as_ref(), b"pear");
}

#[test]
fn signed_looking_literal_destinations_preserve_state_and_action_continuation() {
    use modsec::{Outcome, Request, state::StateError};

    for suffix in ["+2", "-3"] {
        for quoted in [false, true] {
            for statement in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
                let key = format!(r"sprig=\={suffix}");
                let mut source = String::from(
                    "SecRuleEngine On\nSecAuditEngine Off\nSecResponseBodyAccess On\n",
                );
                let steps: &[(u32, u8, &[String], &str)] = &[
                    (
                        269001,
                        1,
                        &[
                            format!("TX.{key}"),
                            "TX.counter=+2".into(),
                            "TX.leaf=pear".into(),
                        ],
                        "seed",
                    ),
                    (269003, 2, &[format!("TX.{key}=9")], "plain"),
                    (
                        269005,
                        2,
                        &[
                            format!("TX.{key}=+2"),
                            "TX.counter=-3".into(),
                            "TX.leaf=plum".into(),
                        ],
                        "relative",
                    ),
                    (269007, 3, &[format!("!TX.{key}")], "removed"),
                    (
                        269009,
                        4,
                        &[format!("TX.{key}=-3"), "TX.leaf=fig".into()],
                        "again",
                    ),
                    (269011, 5, &[format!("!TX.{key}")], "done"),
                ];
                for (id, phase, operations, label) in steps {
                    let actions = operations
                        .iter()
                        .map(|op| {
                            if quoted {
                                format!("setvar:'{op}'")
                            } else {
                                format!("setvar:{op}")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    source.push_str(&format!(
                        "{statement} \"id:{id},phase:{phase},pass,nolog,{actions}\"\n"
                    ));
                    source.push_str(&format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{},phase:{phase},pass,log,msg:{label},logdata:'[%{{TX.{key}}}]|[%{{TX.counter}}]|[%{{TX.leaf}}]'\"\n", id + 1));
                }
                let rules = Engine.load(&source).unwrap();
                for method in [b"GET".as_slice(), b"POST", b"GET"] {
                    let assigned = statement == "SecAction" || method == b"GET";
                    let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
                    for phase in 1..=5 {
                        let result = match phase {
                            1 => tx.process_request_headers(),
                            2 => tx.process_request_body(),
                            3 => tx.process_response_headers(),
                            4 => tx.process_response_body(),
                            _ => tx.process_logging(),
                        };
                        assert_eq!(result.unwrap(), Outcome::Continue, "{source}");
                        let entries = tx.readback(b"TX").unwrap().unwrap();
                        let expected: Option<&[u8]> = if assigned {
                            match phase {
                                1 => Some(b"1"),
                                2 => Some(b"11"),
                                4 => Some(b"-3"),
                                _ => None,
                            }
                        } else {
                            None
                        };
                        assert_eq!(
                            entries
                                .iter()
                                .find(|entry| entry.key == Some(key.as_bytes()))
                                .map(|v| v.bytes.as_ref()),
                            expected,
                            "{source}"
                        );
                        assert_eq!(tx.tx_get("sprig").unwrap(), None);
                        assert_eq!(
                            tx.tx_get("counter").unwrap(),
                            assigned.then_some(if phase == 1 { b"2".as_slice() } else { b"-1" })
                        );
                        assert_eq!(
                            tx.tx_get("leaf").unwrap(),
                            assigned.then_some(match phase {
                                1 => b"pear".as_slice(),
                                2 | 3 => b"plum",
                                _ => b"fig",
                            })
                        );
                    }
                    if method == b"GET" {
                        let expected = [
                            "[1]|[2]|[pear]",
                            "[9]|[2]|[pear]",
                            "[11]|[-1]|[plum]",
                            "[]|[-1]|[plum]",
                            "[-3]|[-1]|[fig]",
                            "[]|[-1]|[fig]",
                        ];
                        assert_eq!(
                            tx.messages()
                                .iter()
                                .map(|m| (m.rule_id, m.logdata.as_deref().unwrap()))
                                .collect::<Vec<_>>(),
                            expected
                                .iter()
                                .enumerate()
                                .map(|(i, data)| (269002 + i as u64 * 2, *data))
                                .collect::<Vec<_>>()
                        );
                    } else {
                        assert!(tx.messages().is_empty());
                    }
                    // Rule-language acceptance must not relax strict host APIs.
                    for name in [key.as_str(), "sprig+2"] {
                        assert!(matches!(tx.tx_get(name), Err(StateError::InvalidName(_))));
                        assert!(matches!(
                            tx.tx_set(name, b"host"),
                            Err(StateError::InvalidName(_))
                        ));
                        assert!(matches!(
                            tx.tx_remove(name),
                            Err(StateError::InvalidName(_))
                        ));
                    }
                }
            }
        }
    }
}
