use modsec::{Engine, Outcome, Request};

#[test]
fn redirect_is_a_host_observation_and_status_order_is_irrelevant() {
    for actions in [
        "redirect:/fruit/pear,status:307",
        "status:307,redirect:/fruit/pear",
    ] {
        let rules = Engine
            .load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83001,phase:1,{actions}\"\n"))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: 307,
                rule_id: 83001,
                path: "/fruit/pear".to_owned()
            }
        );
    }
}

#[test]
fn redirect_defaults_to_302_and_does_not_leak_between_transactions() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83002,phase:1,redirect:/fruit/apple\"\n").unwrap();
    let mut hit = rules.transaction(Request::new("GET"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 302,
            rule_id: 83002,
            path: "/fruit/apple".to_owned()
        }
    );
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn redirect_status_selection_matches_v3_fallback_and_default_inheritance() {
    for (requested, expected) in [
        (301, 301),
        (307, 307),
        (200, 302),
        (300, 302),
        (308, 302),
        (403, 302),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83004,phase:1,redirect:/fruit/pear,status:{requested}\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: expected,
                rule_id: 83004,
                path: "/fruit/pear".to_owned()
            },
            "requested status {requested}"
        );
    }
    let rules = Engine.load("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,status:307\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83005,redirect:/fruit/pear\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 307,
            rule_id: 83005,
            path: "/fruit/pear".to_owned()
        }
    );
}

#[test]
fn redirect_accepts_inert_absolute_and_scheme_relative_destinations() {
    for destination in [
        "https://example.invalid/fruit",
        "//example.invalid/fruit",
        "fruit/pear",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83003,phase:1,redirect:{destination}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: 302,
                rule_id: 83003,
                path: destination.to_owned()
            }
        );
    }
}

#[test]
fn redirect_mode_gates_match_native_controls() {
    for (mode, expected) in [
        (
            "On",
            Outcome::Redirect {
                status: 302,
                rule_id: 83006,
                path: "/fruit/pear".to_owned(),
            },
        ),
        ("DetectionOnly", Outcome::Continue),
        ("Off", Outcome::Continue),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine {mode}\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83006,phase:1,redirect:/fruit/pear\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            expected,
            "mode {mode}"
        );
    }
}
