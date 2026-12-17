use modsec::collections::GlobalCollection;
use modsec::{Engine, Outcome, Request};

const PAIRED_CONFIG: &str =
    include_str!("../../../../verification/gaps/evidence/global-unconditional-count/minimal.conf");
const PAIRED_URIS: &str = include_str!(
    "../../../../verification/gaps/evidence/global-unconditional-count/minimal-inputs.txt"
);
const REBIND_CONFIG: &str =
    include_str!("../../../../verification/gaps/evidence/global-unconditional-count/rebind.conf");

#[test]
fn unconditional_operator_on_literal_global_counts_checks_presence_and_keeps_effects() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &GLOBAL:apple \"@unconditionalMatch\" \"id:160101,phase:1,pass,log,msg:'marker'\"\nSecRule &GLOBAL:pear \"@unconditionalMatch\" \"id:160102,phase:1,pass,log,msg:'second'\"\n")
        .expect("literal GLOBAL unconditional count compiles");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = tx.messages();
    assert!(events.iter().any(|event| event.rule_id == 160101));
    assert!(events.iter().any(|event| event.rule_id == 160102));
}

#[test]
fn setvar_global_rhs_projects_absent_tx_as_empty_and_preserves_surrounding_literals() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:162390,phase:1,pass,nolog,initcol:global=fruit\"\n",
        "SecAction \"id:162391,phase:1,pass,nolog,setvar:GLOBAL.rind=raw-%{TX.unset}-tail\"\n",
        "SecRule &GLOBAL:rind \"@eq 1\" \"id:162392,phase:1,pass,log,msg:'raw=1;scalar='\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:162393,phase:1,pass,log,msg:'later-observed'\"\n",
        "SecRule &GLOBAL:plum \"@eq 0\" \"id:162394,phase:1,pass,log,msg:'count-control'\"\n",
    )).expect("ordinary literal GLOBAL setvar rules load");
    let namespace = GlobalCollection::new();
    let binding = namespace.bind();
    let configured = rules.with_global_state(&namespace);
    let mut tx = configured.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = tx.messages();
    assert!(events.iter().any(|event| event.rule_id == 162392));
    assert!(events.iter().any(|event| event.rule_id == 162393));
    assert!(events.iter().any(|event| event.rule_id == 162394));
    assert_eq!(
        binding.get_for("fruit", "rind").unwrap().as_deref(),
        Some(b"raw--tail".as_slice())
    );
}

#[test]
fn unconditional_count_distinguishes_absent_from_present_empty_and_populated() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:160110,phase:1,pass,nolog,initcol:global=fruit\"\n",
            "SecRule &GLOBAL:apple \"@unconditionalMatch\" \"id:160111,phase:1,pass,log,msg:'apple-present',setvar:TX.apple_count=%{MATCHED_VAR},logdata:'count=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME};copy=%{TX.apple_count}'\"\n",
            "SecRule &GLOBAL:pear \"@unconditionalMatch\" \"id:160112,phase:1,pass,log,msg:'pear-present',setvar:TX.pear_count=%{MATCHED_VAR},logdata:'count=%{MATCHED_VAR};name=%{MATCHED_VAR_NAME};copy=%{TX.pear_count}'\"\n",
            "SecRule &GLOBAL:apple \"@eq 1\" \"id:160115,phase:1,pass,log,msg:'apple-count-one'\"\n",
            "SecRule &GLOBAL:apple \"@eq 2\" \"id:160116,phase:1,pass,log,msg:'apple-count-miss'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:160117,phase:1,pass,log,msg:'retained',logdata:'apple_count=%{TX.apple_count};pear_count=%{TX.pear_count}'\"\n",
        ))
        .expect("literal GLOBAL count rules load");

    for (uri, apple, pear, expected) in [
        ("/absent", None, None, vec![160111, 160112, 160117]),
        (
            "/empty",
            Some(b"".as_slice()),
            None,
            vec![160111, 160112, 160115, 160117],
        ),
        (
            "/filled",
            Some(b"red".as_slice()),
            Some(b"plum".as_slice()),
            vec![160111, 160112, 160115, 160117],
        ),
    ] {
        let namespace = GlobalCollection::new();
        let binding = namespace.bind();
        if let Some(value) = apple {
            binding.set_for("fruit", "apple", value).unwrap();
        }
        if let Some(value) = pear {
            binding.set_for("fruit", "pear", value).unwrap();
        }
        let configured = rules.clone().with_global_state(&namespace);
        let mut tx = configured.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{uri}");
        let messages = tx.messages();
        let apple_count = if uri == "/absent" { "0" } else { "1" };
        let pear_count = if uri == "/filled" { "1" } else { "0" };
        for (rule_id, count, name, copy) in [
            (160111, apple_count, "GLOBAL:apple", apple_count),
            (160112, pear_count, "GLOBAL:pear", pear_count),
        ] {
            let message = messages
                .iter()
                .find(|message| message.rule_id == rule_id)
                .unwrap();
            assert_eq!(
                message.message.as_deref(),
                Some(if rule_id == 160111 {
                    "apple-present"
                } else {
                    "pear-present"
                })
            );
            assert_eq!(
                message.logdata.as_deref(),
                Some(format!("count={count};name={name};copy={copy}").as_str())
            );
        }
        let retained = messages
            .iter()
            .find(|message| message.rule_id == 160117)
            .unwrap();
        assert_eq!(
            retained.logdata.as_deref(),
            Some(format!("apple_count={apple_count};pear_count={pear_count}").as_str())
        );
    }
}

#[test]
fn unconditional_operator_does_not_expand_to_other_count_families() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule &TX:flag \"@unconditionalMatch\" \"id:160104,phase:1,pass\"\n")
        .expect_err("TX count keeps its existing operator restrictions");
    assert!(error.to_string().contains("TX count requires"));
}

#[test]
fn executes_the_same_minimal_native_config_and_uri_fixture() {
    let rules = Engine
        .load(PAIRED_CONFIG)
        .expect("paired native config loads");
    for uri in PAIRED_URIS.lines().filter(|line| !line.is_empty()) {
        let namespace = GlobalCollection::new();
        let configured = rules.clone().with_global_state(&namespace);
        let mut tx = configured.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let marker = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == 160100)
            .unwrap();
        assert_eq!(marker.message.as_deref(), Some("count marker"));
        assert_eq!(
            marker.logdata.as_deref(),
            Some("count=0;name=GLOBAL:label;copy=0")
        );
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.rule_id == 160101)
        );
        println!("uri={uri} outcome=Continue messages={:?}", tx.messages());
    }
}

#[test]
fn fresh_rebind_retains_marker_count_and_miss_control_behavior() {
    let rules = Engine.load(REBIND_CONFIG).expect("rebind fixture loads");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert!(ids.contains(&160110));
    assert!(ids.contains(&160113));
    assert!(!ids.contains(&160114));
    assert!(ids.contains(&160120));
    assert!(ids.contains(&160122));
    assert!(!ids.contains(&160123));
    assert!(!ids.contains(&160124));
    let rebound = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 160120)
        .unwrap();
    assert_eq!(rebound.message.as_deref(), Some("apple rebound marker"));
    assert_eq!(
        rebound.logdata.as_deref(),
        Some("count=0;name=GLOBAL:apple;copy=0;apple=")
    );
}
