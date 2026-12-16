use modsec::{Engine, Outcome, Request};

type RetainedMessage = (u64, Option<String>, Option<String>);

fn messages(
    rules: &modsec::RuleSet,
    uri: &[u8],
) -> Result<Vec<RetainedMessage>, modsec::TransactionError> {
    let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
    assert_eq!(tx.process_request_headers()?, Outcome::Continue);
    Ok(tx
        .messages()
        .iter()
        .map(|m| (m.rule_id, m.message.clone(), m.logdata.clone()))
        .collect())
}

#[test]
fn plural_matched_names_expand_in_retained_message_and_logdata() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:93501,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear\"\nSecRule TX:/^fruit_/ \"@streq pear\" \"id:93502,phase:1,pass,log,msg:'%{MATCHED_VARS_NAMES}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}',setvar:TX.copy_name=%{MATCHED_VARS_NAMES}\"\nSecAction \"id:93503,phase:1,pass,log,msg:'later=%{MATCHED_VARS_NAMES};copy=%{TX.copy_name}'\"\n").unwrap();
    let got = messages(&rules, b"/fruit").unwrap();
    assert_eq!(
        got[0].1.as_deref(),
        Some("TX:fruit_kiwi|TX:fruit_kiwi|pear")
    );
    assert_eq!(
        got[0].2.as_deref(),
        Some("TX:fruit_kiwi|TX:fruit_kiwi|pear")
    );
    assert_eq!(got[1].1.as_deref(), Some("later=;copy=TX:fruit_nectarine"));
}

#[test]
fn plural_matched_names_are_empty_without_match_and_bad_macro_stays_error() {
    let miss = Engine.load("SecRuleEngine On\nSecRule TX:fruit_kiwi \"@streq pear\" \"id:93504,phase:1,pass,log,msg:'%{MATCHED_VARS_NAMES}'\"\n").unwrap();
    assert!(messages(&miss, b"/fruit").unwrap().is_empty());
    let invalid = Engine.load("SecRuleEngine On\nSecAction \"id:93506,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear\"\nSecRule TX:fruit_kiwi \"@streq pear\" \"id:93505,phase:1,pass,log,msg:'%{NOT_A_REAL_MACRO}'\"\n").unwrap();
    // Existing unknown macro diagnostics are preserved at runtime.
    assert!(messages(&invalid, b"/fruit").is_err());
}

#[test]
fn plural_name_message_and_rule_message_readback_share_current_match() {
    // RULE:msg reads this rule's declared template, while the retained
    // message expands the template with the current ordinary TX candidate.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:93510,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear\"\n",
        "SecRule TX:/^fruit_/ \"@streq pear\" \"id:93511,phase:1,pass,log\"\n",
        // Exercise the #820 update-action path with the same match context.
        "SecRuleUpdateActionById 93511 \"msg:'updated=%{MATCHED_VARS_NAMES}',logdata:'updated-data=%{MATCHED_VARS_NAMES}'\"\n",
        "SecRule RULE:msg \"@streq readback-label\" \"id:93512,phase:1,pass,log,msg:readback-label\"\n",
    )).unwrap();
    let got = messages(&rules, b"/fruit").unwrap();
    assert_eq!(got[0].1.as_deref(), Some("updated=TX:fruit_kiwi"));
    assert_eq!(got[0].2.as_deref(), Some("updated-data=TX:fruit_kiwi"));
    assert_eq!(got[1].1.as_deref(), Some("readback-label"));
}
