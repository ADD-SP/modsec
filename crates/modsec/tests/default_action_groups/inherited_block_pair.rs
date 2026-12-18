use modsec::{Engine, Outcome, Request, RuleMessageDecision};

const SOURCE: &str = include_str!("../../../../verification/gaps/evidence/T2821/original/hit.conf");

#[test]
fn public_1339_inherited_block_post_get_reuses_one_ruleset() {
    let rules = Engine.load(SOURCE).unwrap();
    // Opposite orderings protect both positive and negative controls from
    // transaction-local intervention or message leakage.
    for method in ["POST", "GET", "GET", "POST"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/ordinary"));
        let expected = if method == "POST" {
            Outcome::Deny {
                status: 418,
                rule_id: 28001,
            }
        } else {
            Outcome::Continue
        };
        assert_eq!(tx.process_request_headers().unwrap(), expected, "{method}");
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert_eq!(messages.len(), 1, "{method}");
        assert_eq!(
            messages[0].rule_id,
            if method == "POST" { 28001 } else { 28002 }
        );
        assert_eq!(
            messages[0].message.as_deref(),
            Some(if method == "POST" {
                "paired block"
            } else {
                "after"
            })
        );
        let context = &tx.message_contexts()[0];
        assert_eq!(context.phase, 1);
        assert_eq!(
            context.status,
            if method == "POST" { Some(418) } else { None }
        );
        assert_eq!(
            context.decision,
            if method == "POST" {
                RuleMessageDecision::Deny
            } else {
                RuleMessageDecision::Ordinary
            }
        );
        println!(
            "method={method} request_headers={expected:?} message={:?} phase=1",
            messages[0]
        );
    }
}

#[test]
fn inherited_block_pair_controls_do_not_confuse_matching_with_disruption() {
    for (source, denies, ids) in [
        (SOURCE.replace(",block,", ","), false, vec![28001, 28002]),
        (
            SOURCE.replace("phase:1,deny,log", "phase:1,pass,log"),
            false,
            vec![28001, 28002],
        ),
        (SOURCE.replace(",block,", ",deny,"), true, vec![28001]),
        (
            SOURCE.replace("SecRuleEngine On", "SecRuleEngine DetectionOnly"),
            false,
            vec![28001, 28002],
        ),
    ] {
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/ordinary"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if denies {
                Outcome::Deny {
                    status: 418,
                    rule_id: 28001,
                }
            } else {
                Outcome::Continue
            }
        );
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            ids
        );
    }
}
