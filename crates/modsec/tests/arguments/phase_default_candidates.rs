//! Phase-default assignments are full-match effects, not candidate effects.
use modsec::{Engine, Outcome, Request};

#[test]
fn original_case_collision_counter_and_redirect_metadata() {
    let source = include_str!(
        "../../../../verification/phase-default-candidate-effects/inputs/active-log.conf"
    );
    let rules = Engine.load(source).unwrap();
    for (method, steps) in [
        (b"GET".as_slice(), b"3".as_slice()),
        (b"POST", b"4"),
        (b"GET", b"3"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(
            method,
            b"/library?notice=maple&NOTICE=birch",
        ));
        let outcome = tx.process_request_headers().unwrap();
        if method == b"POST" {
            assert!(
                matches!(outcome, Outcome::Redirect { status: 307, ref path, .. } if path == "/dispatch/POST")
            );
            let message = tx
                .retained_messages()
                .iter()
                .find(|m| m.rule_id == 292013)
                .unwrap();
            assert_eq!(
                message.logdata.as_deref(),
                Some("selected=maple;capture=maple;order=willow;steps=4")
            );
            assert_eq!(message.tags, ["route-cedar", "route-cedar"]);
        } else {
            assert_eq!(outcome, Outcome::Continue);
        }
        assert_eq!(tx.tx_get("steps").unwrap(), Some(steps));
        assert_eq!(tx.tx_get("selected").unwrap(), Some(b"maple".as_slice()));
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"maple".as_slice()));
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("steps").unwrap(), Some(steps));
    }
}

#[test]
fn defaults_commit_once_while_declared_actions_replay_candidates() {
    for selector in ["ARGS:leaf", "ARGS_GET:leaf", "ARGS:/^leaf$/", "ARGS_GET"] {
        let source = format!(
            r#"SecRuleEngine On
SecDefaultAction "phase:1,pass,log,setvar:tx.defaults=+1,setvar:tx.snapshot=%{{tx.hits}}"
SecRule {selector} "@rx ^([a-z]+)$" "id:292501,phase:1,pass,capture,setvar:tx.hits=+1,setvar:tx.path=%{{tx.path}}/%{{TX.1}},msg:'leaf',logdata:'%{{tx.hits}}|%{{tx.defaults}}'"
"#
        );
        let rules = Engine.load(&source).unwrap();
        for (uri, hits) in [
            ("/tree?leaf=oak&LEAF=elm", Some("2")),
            ("/tree?leaf=oak", Some("1")),
            ("/tree?leaf=", None),
            ("/tree", None),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("hits").unwrap(),
                hits.map(str::as_bytes),
                "{selector} {uri}"
            );
            assert_eq!(
                tx.tx_get("defaults").unwrap(),
                hits.map(|_| b"1".as_slice()),
                "{selector} {uri}"
            );
            assert_eq!(tx.tx_get("snapshot").unwrap(), hits.map(str::as_bytes));
        }
    }
    assert!(
        Engine
            .load(
                r#"SecDefaultAction "phase:1,pass,setvar:tx.counter="
SecRule ARGS:leaf "@rx [" "id:292502,phase:1,pass"
"#
            )
            .is_err()
    );
}

#[test]
fn identical_assignment_bytes_and_late_defaults_keep_distinct_provenance() {
    let declaration = r#"SecRule ARGS:leaf "@rx ^([a-z]+)$" "id:292505,phase:1,pass,capture,setvar:tx.steps=+1,setvar:tx.path=%{tx.path}/%{TX.1}""#;
    let defaults =
        r#"SecDefaultAction "phase:1,pass,log,setvar:tx.steps=+1,setvar:tx.final=%{tx.path}""#;
    for source in [
        format!("{defaults}\n{declaration}"),
        format!("{declaration}\n{defaults}"),
    ] {
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/tree?leaf=oak&LEAF=elm"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("steps").unwrap(), Some(b"3".as_slice()));
        assert_eq!(tx.tx_get("path").unwrap(), Some(b"/elm/oak".as_slice()));
        assert_eq!(tx.tx_get("final").unwrap(), Some(b"/elm/oak".as_slice()));
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"oak".as_slice()));
    }
}
