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
