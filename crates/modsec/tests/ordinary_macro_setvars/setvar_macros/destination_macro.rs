use modsec::{Engine, Outcome, Request};

#[test]
fn tx_destination_macro_is_expanded_at_each_action_execution() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99801,phase:1,pass,nolog,setvar:TX.kind=fruit\"\n",
            "SecAction \"id:99802,phase:1,pass,nolog,setvar:TX.fruit_apple=old\"\n",
            "SecAction \"id:99803,phase:1,pass,nolog,setvar:TX.%{TX.kind}_apple=ripe\"\n",
            "SecAction \"id:99804,phase:1,pass,nolog,setvar:TX.kind=pear\"\n",
            "SecAction \"id:99805,phase:1,pass,nolog,setvar:TX.%{TX.kind}_apple=plum\"\n",
            "SecRule TX:fruit_apple \"@streq ripe\" \"id:99806,phase:1,deny,status:451\"\n",
            "SecRule TX:pear_apple \"@streq plum\" \"id:99807,phase:1,deny,status:451\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 451,
                rule_id: 99806
            }
        );
        assert_eq!(tx.tx_get("fruit_apple").unwrap(), Some(b"ripe".as_slice()));
        assert_eq!(tx.tx_get("kind").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(tx.tx_get("pear_apple").unwrap(), Some(b"plum".as_slice()));
    }
}

#[test]
fn literal_destination_and_unknown_macro_controls() {
    let literal = Engine.load("SecRuleEngine On\nSecAction \"id:99811,phase:1,pass,nolog,setvar:TX.literal=value\"\nSecRule TX:literal \"@streq value\" \"id:99812,phase:1,deny,status:452\"\n").unwrap();
    let mut tx = literal.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 99812
        }
    );
    assert_eq!(tx.tx_get("literal").unwrap(), Some(b"value".as_slice()));
    let deletion = Engine.load("SecRuleEngine On\nSecAction \"id:99815,phase:1,pass,nolog,setvar:TX.apple=peach,setvar:!TX.apple\"\nSecRule TX:apple \"@streq peach\" \"id:99818,phase:1,deny,status:453\"\n").unwrap();
    let mut tx = deletion.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("apple").unwrap(), None);

    // A deleted value is transaction-local state: the next fresh transaction
    // starts without the key, and a literal selector cannot read it back.
    let mut fresh = deletion.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.tx_get("apple").unwrap(), None);
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99813,phase:1,pass,nolog,setvar:TX.%{TX.absent}_x=value\"\n",
            "SecAction \"id:99819,phase:1,pass,nolog,setvar:TX.%{TX.absent}_x=again\"\n"
        ))
        .unwrap();
    let mut tx = missing.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    // A missing TX component is empty, while the fixed nonempty suffix remains.
    assert_eq!(tx.tx_get("_x").unwrap(), Some(b"again".as_slice()));
    // Unrelated parser gaps remain intentionally outside this destination fix.
    assert!(Engine.load("SecRuleEngine On\nSecAction \"id:99814,phase:1,pass,nolog,setvar:!TX.%{TX.kind}\"\n").is_ok());
    assert!(Engine
        .load("SecRuleEngine On\nSecAction \"id:99817,phase:1,pass,nolog,setvar:TX.%{FRUIT:pear}=peach\"\n")
        .is_ok());
}

#[test]
fn non_tx_destination_does_not_use_tx_macro_expansion() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:99816,phase:1,pass,nolog,setvar:IP.%{TX.absent}=value\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(
        error.to_string().contains("invalid setvar action"),
        "non-TX destination should retain its unsupported-target error: {error}"
    );
}

#[test]
fn missing_tx_macros_in_ordinary_assignment_rhs_expand_to_empty() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99821,phase:1,pass,nolog,setvar:TX.present=fruit\"\n",
            "SecAction \"id:99822,phase:1,pass,nolog,setvar:TX.result=left%{TX.absent}middle%{TX.absent}right\"\n",
            "SecAction \"id:99823,phase:1,pass,nolog,setvar:TX.control=left%{TX.present}right\"\n",
            "SecAction \"id:99824,phase:1,pass,nolog,setvar:TX.empty=%{TX.absent}\"\n",
            "SecRule TX:result \"@streq leftmiddleright\" \"id:99825,phase:1,deny,status:454\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 454,
                rule_id: 99825
            }
        );
        assert_eq!(
            tx.tx_get("result").unwrap(),
            Some(b"leftmiddleright".as_slice())
        );
        assert_eq!(
            tx.tx_get("control").unwrap(),
            Some(b"leftfruitright".as_slice())
        );
        assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
    }
}

#[test]
fn current_rule_metadata_is_expanded_in_assignment_rhs_at_read_time() {
    // This is the exact physical fixture consumed by the paired v3.0.17 C++ client.
    let rules = Engine
        .load(include_str!(
            "../../../../../verification/gaps/T1460-rule-metadata-rhs/rules.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 99835,
        }
    );
    assert_eq!(
        tx.tx_get("message").unwrap(),
        Some(b"fruit=apple".as_slice())
    );
    assert_eq!(tx.tx_get("data").unwrap(), Some(b"picked=apple".as_slice()));
    let message = tx.messages().iter().find(|m| m.rule_id == 99833).unwrap();
    assert_eq!(message.message.as_deref(), Some("message-readback"));
    assert_eq!(message.logdata.as_deref(), Some("fruit=apple"));
    let logdata = tx.messages().iter().find(|m| m.rule_id == 99834).unwrap();
    assert_eq!(logdata.message.as_deref(), Some("logdata-readback"));
    assert_eq!(logdata.logdata.as_deref(), Some("picked=apple"));
}

#[test]
fn assignment_rhs_metadata_missing_nolog_nomatch_and_fresh_controls() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99841,phase:1,pass,nolog,setvar:TX.no_match=%{RULE:msg}|%{RULE:logdata}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99842,phase:1,pass,nolog,setvar:TX.without=%{RULE:msg}|%{RULE:logdata}\"\n",
        "SecRule TX:without \"@streq |\" \"id:99843,phase:1,pass,nolog,setvar:TX.read=ok\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("without").unwrap(), Some(b"|".as_slice()));
    assert_eq!(tx.tx_get("no_match").unwrap(), None);
    assert_eq!(tx.tx_get("read").unwrap(), Some(b"ok".as_slice()));
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.tx_get("without").unwrap(), None);
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("without").unwrap(), Some(b"|".as_slice()));
}

#[test]
fn secaction_logdata_assignment_readback_is_present_empty_but_secrule_is_declared() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:99861,phase:1,pass,nolog,setvar:TX.fruit=pear,logdata:'literal',setvar:TX.literal=%{RULE.logdata},setvar:TX.template=%{RULE:logdata}\"\n",
        "SecAction \"id:99863,phase:1,pass,nolog,logdata:'literal',setvar:TX.missing=%{RULE:logdata}-%{TX.absent}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99862,phase:1,pass,nolog,logdata:'fruit-apple',setvar:TX.rule=%{RULE:logdata}\"\n",
        "SecRule &TX:literal \"@eq 1\" \"id:99864,phase:1,pass,log,msg:empty-literal,logdata:'literal-copy=%{TX.literal}'\"\n",
        "SecRule &TX:template \"@eq 1\" \"id:99865,phase:1,pass,log,msg:empty-template,logdata:'template-copy=%{TX.template}'\"\n",
        "SecRule TX:missing \"@streq -\" \"id:99866,phase:1,pass,log,msg:missing-template,logdata:'missing-copy=%{TX.missing}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("literal").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("template").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("missing").unwrap(), Some(b"-".as_slice()));
    assert_eq!(tx.tx_get("rule").unwrap(), Some(b"fruit-apple".as_slice()));
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        vec![99864, 99865, 99866]
    );
    assert_eq!(tx.messages()[0].message.as_deref(), Some("empty-literal"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("literal-copy="));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("template-copy="));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("missing-copy=-"));

    // A new transaction starts without the prior transaction's TX assignments.
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("literal").unwrap(), Some(b"".as_slice()));
    assert_eq!(fresh.tx_get("missing").unwrap(), Some(b"-".as_slice()));
}

#[test]
fn rule_message_readback_projects_missing_tx_as_empty_without_losing_presence() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99851,phase:1,pass,nolog,msg:'fruit-%{TX.absent}',setvar:TX.read=%{RULE:msg}\"\n",
        "SecRule TX:read \"@streq fruit-\" \"id:99852,phase:1,pass,nolog,setvar:TX.marker=present\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99853,phase:1,pass,nolog,msg:'%{TX.absent}',setvar:TX.empty=%{RULE:msg}\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99855,phase:1,pass,nolog,setvar:TX.undeclared=%{RULE:msg}\"\n",
    )).unwrap();

    let mut missing_tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(
        missing_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        missing_tx.tx_get("read").unwrap(),
        Some(b"fruit-".as_slice())
    );
    assert_eq!(
        missing_tx.tx_get("marker").unwrap(),
        Some(b"present".as_slice())
    );

    let mut empty = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.tx_get("empty").unwrap(), Some(b"".as_slice()));

    let mut undeclared = rules.transaction(Request::with_uri(b"PUT", b"/fruit"));
    assert_eq!(
        undeclared.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        undeclared.tx_get("undeclared").unwrap(),
        Some(b"".as_slice())
    );
}
