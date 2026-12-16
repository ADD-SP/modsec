use modsec::{ConfigSource, Engine, Header, Outcome, Request};

const RULE: &str = "SecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:986400,msg:'late'\"\n";
const DEFAULT: &str = "SecDefaultAction \"pass,log,t:lowercase\"\n";

#[test]
fn late_phase_one_default_applies_to_preceding_ordinary_rule() {
    let rules = Engine.load(&format!("SecRuleEngine On\n{RULE}{DEFAULT}" )).unwrap();
    let headers = [Header { name: b"X-Fruit", value: b"KiWi" }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("late"));
}

#[test]
fn late_default_is_available_across_composed_ordinary_units() {
    let rules = Engine.load_sources_composed(&[
        ConfigSource::new("rule.conf", &format!("SecRuleEngine On\n{RULE}")),
        ConfigSource::new("defaults.conf", DEFAULT),
    ]).unwrap();
    let headers = [Header { name: b"X-Fruit", value: b"KiWi" }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("late"));
}
