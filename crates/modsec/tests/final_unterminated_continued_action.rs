use modsec::{Engine, Outcome, Request};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "modsec-final-action-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const HISTORICAL: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76124,phase:1,deny,status:403\n";

fn assert_effect(rules: &modsec::RuleSet) {
    let outcome = rules
        .transaction(Request::new("POST"))
        .process_request_headers()
        .unwrap();
    assert_eq!(
        outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 76124
        }
    );
    let control = rules
        .transaction(Request::new("GET"))
        .process_request_headers()
        .unwrap();
    assert_eq!(control, Outcome::Continue);
}

#[test]
fn historical_continued_unterminated_action_loads_and_takes_effect_directly() {
    let rules = Engine
        .load(HISTORICAL)
        .expect("historical native-accepted fixture loads");
    assert_effect(&rules);
}

#[test]
fn historical_continued_unterminated_action_loads_and_takes_effect_from_include() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("child.conf"), HISTORICAL).unwrap();
    fs::write(fixture.0.join("main.conf"), "Include child.conf\n").unwrap();
    let rules = Engine
        .load_file(fixture.0.join("main.conf"))
        .expect("included fixture loads");
    assert_effect(&rules);
}

#[test]
fn continued_unterminated_action_preserves_message_and_tag_effects() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76126,phase:1,deny,status:403,msg:'ripe pear',tag:'fruit:pear'\n";
    let rules = Engine.load(source).expect("labeled continued rule loads");
    let mut transaction = rules.transaction(Request::new("POST"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 76126
        }
    );
    let messages = transaction.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].message.as_deref(), Some("ripe pear"));
    assert_eq!(messages[0].tags, ["fruit:pear"]);
}

#[test]
fn single_and_continued_final_action_delimiter_variants_load_and_take_effect() {
    for (index, (continued, newline)) in
        [(false, false), (false, true), (true, false), (true, true)]
            .into_iter()
            .enumerate()
    {
        let id = 76130 + index as u64;
        let continuation = if continued { " \\\n  " } else { " " };
        let newline = if newline { "\n" } else { "" };
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD{continuation}\"@streq POST\" \"id:{id},phase:1,deny,status:403{newline}"
        );
        let rules = Engine
            .load(&source)
            .expect("native-accepted terminal delimiter variant");
        let outcome = rules
            .transaction(Request::new("POST"))
            .process_request_headers()
            .unwrap();
        assert_eq!(
            outcome,
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
}

#[test]
fn continued_unterminated_action_does_not_accept_an_unknown_action() {
    let typo = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:76125,phase:1,deny,status:403,typo:1\n";
    let error = Engine
        .load(typo)
        .expect_err("unknown action remains invalid");
    assert!(
        error.to_string().contains("unsupported action `typo`"),
        "{error}"
    );
}
