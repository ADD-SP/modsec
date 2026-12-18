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
    // Native evidence: verification/tx-pattern-order/plural/. The singular
    // retained name is the final candidate; plural projection stays separate.
    let got = messages(&rules, b"/fruit").unwrap();
    assert_eq!(
        got[0].1.as_deref(),
        Some("TX:fruit_kiwi|TX:fruit_nectarine|pear")
    );
    assert_eq!(
        got[0].2.as_deref(),
        Some("TX:fruit_kiwi|TX:fruit_nectarine|pear")
    );
    assert_eq!(got[1].1.as_deref(), Some("later=;copy=TX:fruit_kiwi"));
}

#[test]
fn plural_matched_names_are_empty_without_match_and_unknown_macro_fails_at_load() {
    let miss = Engine.load("SecRuleEngine On\nSecRule TX:fruit_kiwi \"@streq pear\" \"id:93504,phase:1,pass,log,msg:'%{MATCHED_VARS_NAMES}'\"\n").unwrap();
    assert!(messages(&miss, b"/fruit").unwrap().is_empty());
    let invalid = Engine.load("SecRuleEngine On\nSecAction \"id:93506,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear\"\nSecRule TX:fruit_kiwi \"@streq pear\" \"id:93505,phase:1,pass,log,msg:'%{NOT_A_REAL_MACRO}'\"\n").unwrap_err();
    assert_eq!(invalid.kind(), modsec::LoadErrorKind::Syntax);
    assert!(
        invalid
            .to_string()
            .contains("unknown retained-text macro family")
    );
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

#[test]
fn updated_plural_metadata_preserves_match_and_miss_context_boundaries() {
    // Keep the ordinary local TX-label reference in this same file: its
    // declared message uses the same match but is not update-supplied.
    let ordinary = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:93520,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear\"\n",
        "SecRule TX:/^fruit_/ \"@streq pear\" \"id:93521,phase:1,pass,log,msg:'ordinary=%{MATCHED_VARS_NAMES}|%{MATCHED_VAR_NAME}',logdata:'ordinary-data=%{MATCHED_VARS_NAMES}'\"\n",
    )).unwrap();
    let got = messages(&ordinary, b"/fruit").unwrap();
    assert_eq!(
        got[0].1.as_deref(),
        Some("ordinary=TX:fruit_kiwi|TX:fruit_nectarine")
    );
    assert_eq!(got[0].2.as_deref(), Some("ordinary-data=TX:fruit_kiwi"));

    let updated = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:93522,phase:1,pass,nolog,setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear\"\n",
        "SecRule TX:/^fruit_/ \"@streq pear\" \"id:93523,phase:1,pass,log,setvar:TX.copy=%{MATCHED_VARS_NAMES}\"\n",
        "SecRuleUpdateActionById 93523 \"msg:'updated=%{MATCHED_VARS_NAMES}|%{MATCHED_VAR_NAME}',logdata:'updated-data=%{MATCHED_VARS_NAMES}'\"\n",
        "SecAction \"id:93524,phase:1,pass,log,msg:'copy=%{TX.copy}'\"\n",
        "SecRule TX:fruit_absent \"@streq pear\" \"id:93525,phase:1,pass,log\"\n",
        "SecRuleUpdateActionById 93525 \"msg:'miss=%{MATCHED_VARS_NAMES}'\"\n",
    )).unwrap();
    let got = messages(&updated, b"/fruit").unwrap();
    assert_eq!(
        got[0].1.as_deref(),
        Some("updated=TX:fruit_kiwi|TX:fruit_nectarine")
    );
    assert_eq!(got[0].2.as_deref(), Some("updated-data=TX:fruit_kiwi"));
    assert_eq!(got[1].1.as_deref(), Some("copy=TX:fruit_kiwi"));
    assert_eq!(
        got.len(),
        2,
        "missed rule and its updated message are not retained"
    );
    let fresh = messages(&updated, b"/fresh").unwrap();
    assert_eq!(
        fresh, got,
        "fresh transactions evaluate only their own seeded TX labels"
    );
}

#[test]
fn plural_action_copy_follows_selected_order_spelling_and_empty_selection() {
    // Public v3.0.17 controls: order changes the first selected name, updating
    // a duplicate key does not insert a new entry, and selectors see bare keys.
    for (seed, selector, expected) in [
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX:/^fruit_/",
            Some(("TX:fruit_kiwi", "TX:fruit_nectarine")),
        ),
        (
            "setvar:TX.fruit_nectarine=pear,setvar:TX.fruit_kiwi=pear",
            "TX:/^fruit_/",
            Some(("TX:fruit_nectarine", "TX:fruit_kiwi")),
        ),
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear,setvar:TX.fruit_kiwi=pear",
            "TX:/^fruit_/",
            Some(("TX:fruit_kiwi", "TX:fruit_nectarine")),
        ),
        (
            "setvar:TX.Fruit_Kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX:/^FRUIT_/",
            Some(("TX:Fruit_Kiwi", "TX:fruit_nectarine")),
        ),
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX:/^berry_/",
            None,
        ),
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX:/^TX:fruit_/",
            None,
        ),
        ("setvar:TX.other=pear", "TX:/^fruit_/", None),
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX",
            Some(("TX:fruit_kiwi", "TX:fruit_nectarine")),
        ),
        (
            "setvar:TX.fruit_kiwi=pear,setvar:TX.fruit_nectarine=pear",
            "TX:fruit_kiwi",
            Some(("TX:fruit_kiwi", "TX:fruit_kiwi")),
        ),
        (
            "setvar:TX.fruit_kiwi=plum,setvar:TX.fruit_nectarine=pear",
            "TX:/^fruit_/",
            Some(("TX:fruit_nectarine", "TX:fruit_nectarine")),
        ),
    ] {
        let source = format!(
            "SecRuleEngine On
SecAction \"id:93530,phase:1,pass,nolog,{seed}\"
SecRule {selector} \"@streq pear\" \"id:93531,phase:1,pass,log,msg:'%{{MATCHED_VARS_NAMES}}|%{{MATCHED_VAR_NAME}}',setvar:TX.copy=%{{MATCHED_VARS_NAMES}},setvar:TX.scalar=%{{MATCHED_VAR_NAME}},setvar:TX.rounds=+1\"
SecAction \"id:93532,phase:1,pass,log,msg:'copy=%{{TX.copy}};scalar=%{{TX.scalar}};rounds=%{{TX.rounds}};plural=%{{MATCHED_VARS_NAMES}}'\"
"
        );
        let rules = Engine.load(&source).unwrap();
        let got = messages(&rules, b"/fruit").unwrap();
        if let Some((first, last)) = expected {
            assert_eq!(got.len(), 2, "{seed}: {selector}");
            assert_eq!(
                got[0].1.as_deref(),
                Some(format!("{first}|{last}").as_str())
            );
            let rounds = if first == last { 1 } else { 2 };
            assert_eq!(
                got[1].1.as_deref(),
                Some(format!("copy={first};scalar={last};rounds={rounds};plural=").as_str()),
                "{seed}: {selector}"
            );
        } else {
            assert_eq!(got.len(), 1, "{seed}: {selector}");
            assert_eq!(got[0].1.as_deref(), Some("copy=;scalar=;rounds=;plural="));
        }
    }
}

#[test]
fn original_query_pattern_metadata_keeps_physical_key_after_message_target_addition() {
    // Public native v3.0.17 observations: verification/evidence/T2657-original-pattern/after/.
    // The decoded physical key supplies metadata; appended selectors still
    // supply singular/action context when both original and added targets match.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:81240,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty,setvar:TX.name=none\"\n",
        "SecRule ARGS_GET:/^box_/ \"@streq GUAVA\" \"id:81241,phase:1,pass,log,msg:'box-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}|%{MATCHED_VAR}',setvar:TX.name=%{MATCHED_VAR_NAME},setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR}\"\n",
        "SecRule TX:saved \"@rx .+\" \"id:81242,phase:2,pass,log,msg:'later-box',logdata:'%{TX.hits}|%{TX.saved}|%{TX.name}'\"\n",
        "SecRuleUpdateTargetByMsg 'box-label' \"ARGS_GET:reserve\"\n",
    )).unwrap();
    for (uri, names, later) in [
        (
            b"/box?box_%37=GUAVA".as_slice(),
            Some("ARGS_GET:box_7|ARGS_GET:box_7|GUAVA|GUAVA"),
            "1|GUAVA|ARGS_GET:box_7",
        ),
        (
            b"/box?box_7=FIG&box_8=GUAVA",
            Some("ARGS_GET:box_8|ARGS_GET:box_8|GUAVA|GUAVA"),
            "1|GUAVA|ARGS_GET:box_8",
        ),
        (
            b"/box?reserve=GUAVA",
            Some("ARGS_GET:reserve|ARGS_GET:reserve|GUAVA|GUAVA"),
            "1|GUAVA|ARGS_GET:reserve",
        ),
        (
            b"/box?box_7=GUAVA&reserve=GUAVA",
            Some("ARGS_GET:box_7|ARGS_GET:reserve|GUAVA|GUAVA"),
            "2|GUAVA|ARGS_GET:reserve",
        ),
        (
            b"/box?reserve=GUAVA&box_7=GUAVA",
            Some("ARGS_GET:box_7|ARGS_GET:reserve|GUAVA|GUAVA"),
            "2|GUAVA|ARGS_GET:reserve",
        ),
        (b"/box?box_7=FIG&reserve=FIG", None, "0|empty|none"),
        (b"/box", None, "0|empty|none"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), usize::from(names.is_some()), "{uri:?}");
        if let Some(names) = names {
            assert_eq!(tx.messages()[0].rule_id, 81241);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("box-label"));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some(names), "{uri:?}");
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let witness = tx.messages();
        let witness = witness.last().unwrap();
        assert_eq!(witness.rule_id, 81242);
        assert_eq!(witness.message.as_deref(), Some("later-box"));
        assert_eq!(witness.logdata.as_deref(), Some(later), "{uri:?}");
    }
}

#[test]
fn original_query_pattern_rejects_empty_message_target_update() {
    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:/^box_/ \"@streq GUAVA\" \"id:81243,phase:1,pass,log,msg:'box-label'\"\n",
            "SecRuleUpdateTargetByMsg 'box-label' \"\"\n",
        ))
        .unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
    assert!(
        error.to_string().contains("invalid target update list"),
        "{error}"
    );
}
