use modsec::{Engine, Header, Outcome, Request};

#[test]
fn resource_and_argument_name_effects_coexist_without_replay_cross_talk() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRequestBodyAccess On\n",
        "SecAction \"id:79701,phase:1,pass,nolog,initcol:resource=fruit\"\n",
        "SecAction \"id:79706,phase:1,pass,nolog,setvar:RESOURCE.label=fruit,setvar:TX.resource_hits=0,setvar:TX.arg_hits=0\"\n",
        "SecRule RESOURCE:label \"@streq fruit\" \"id:79702,phase:1,pass,nolog,setvar:TX.resource_hits=+1\"\n",
        "SecRule ARGS_NAMES \"@streq peach\" \"id:79703,phase:2,pass,nolog,t:none,t:lowercase,setvar:TX.arg_hits=+1\"\n",
        "SecRule TX:resource_hits \"@eq 1\" \"id:79704,phase:3,pass,log,msg:fruit,logdata:'resource=%{TX.resource_hits}'\"\n",
        "SecRule TX:arg_hits \"@eq 5\" \"id:79705,phase:3,pass,log,msg:fruit,logdata:'args=%{TX.arg_hits}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket?PeAcH=pear&PeAcH=plum&PeAcH=fig")
            .with_headers(&headers)
            .with_request_body(b"PeAcH=pear&PeAcH=plum"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"TX:resource_hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"1"
    );
    assert_eq!(
        tx.readback(b"TX:arg_hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"5"
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [79704, 79705]
    );
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("resource=1"));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("args=5"));

    let mut negative = rules.transaction(
        Request::with_uri(b"POST", b"/basket?Pear=pear")
            .with_headers(&headers)
            .with_request_body(b"Fig=plum"),
    );
    negative.process_request_headers().unwrap();
    negative.process_request_body().unwrap();
    assert_eq!(
        negative.readback(b"TX:resource_hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"1"
    );
    assert_eq!(
        negative.readback(b"TX:arg_hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"0"
    );
    negative.process_response_headers().unwrap();
    assert_eq!(
        negative
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [79704]
    );
}

#[test]
fn resource_setvar_rhs_expands_bound_resource_member_colon_and_dot() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78190,phase:1,pass,nolog,initcol:resource=fruit\"\n",
        "SecAction \"id:78191,phase:1,pass,nolog,setvar:RESOURCE.pulp=11\"\n",
        "SecAction \"id:78192,phase:2,pass,nolog,setvar:RESOURCE.juice=%{RESOURCE:pulp},setvar:RESOURCE.juice_dot=%{resource.PULP}\"\n",
        "SecRule RESOURCE:juice \"@streq 11\" \"id:78193,phase:3,pass,log,msg:'juice=11'\"\n",
        "SecRule RESOURCE:juice_dot \"@streq 11\" \"id:78194,phase:3,pass,log,msg:'juice_dot=11'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "78193")
    );
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "78194")
    );
    let resource = tx.bind_resource("fruit").unwrap();
    assert_eq!(
        resource.get("juice").unwrap().as_deref(),
        Some(b"11".as_slice())
    );
    assert_eq!(
        resource.get("juice_dot").unwrap().as_deref(),
        Some(b"11".as_slice())
    );
}

#[test]
fn resource_binding_is_transaction_local_and_only_activates_on_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99001,phase:1,initcol:resource=fruit-apple,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99002,phase:1,initcol:resource=fruit-pear,pass,nolog\"\n",
    )).unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.resource_collection_key(), None);
    let mut first = rules.transaction(Request::new("POST"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.resource_collection_key(), Some("fruit-apple"));
    assert_eq!(
        first
            .bind_resource(first.resource_collection_key().unwrap())
            .unwrap()
            .key(),
        "fruit-apple"
    );
    let mut other = rules.transaction(Request::new("PUT"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(other.resource_collection_key(), Some("fruit-pear"));
}

#[test]
fn resource_binding_rejects_empty_literal_but_accepts_computed_key() {
    let source = "SecRuleEngine On\nSecAction \"id:99010,phase:1,initcol:resource=,pass,nolog\"\n";
    assert!(Engine.load(source).is_err(), "accepted empty literal key");
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99011,phase:1,setvar:tx.key=lime,initcol:resource=fruit-%{TX.key}-basket,pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit-lime-basket"));
}

#[test]
fn computed_resource_key_rejects_non_tx_macros() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99012,phase:1,initcol:resource=%{REQUEST_METHOD},pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
    assert_eq!(tx.resource_collection_key(), None);
}

#[test]
fn computed_resource_key_accepts_hyphenated_tx_rule_names() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:99013,phase:1,setvar:tx.fruit-label=red,initcol:resource=fruit-%{TX.fruit-label},pass,nolog\"\n",
        "SecAction \"id:99014,phase:1,setvar:tx.fruit-label=ripe,initcol:resource=%{TX.fruit-label}--basket,pass,nolog\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("ripe--basket"));
}

#[test]
fn computed_resource_key_expands_absent_tx_label_to_empty_without_changing_tx_errors() {
    for (id, reference) in [
        (99015, "%{TX.missing}"),
        (99016, "%{REQUEST_HEADERS:X-Label}"),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:{id},phase:1,initcol:resource={reference},pass,nolog\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.resource_collection_key(), Some(""));
    }
}

#[test]
fn empty_resource_selection_reads_and_writes_the_unbound_fruit_scope() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:99018,phase:1,setvar:RESOURCE.seed=fig,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:99019,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Label},pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99024,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Label},pass,nolog\"\n",
            "SecRule RESOURCE:seed \"@streq fig\" \"id:99020,phase:1,pass,log,msg:'seed',logdata:'seed=%{RESOURCE:seed}'\"\n",
            "SecRule &RESOURCE:seed \"@eq 1\" \"id:99021,phase:1,pass,log,msg:'count-one'\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99022,phase:1,setvar:RESOURCE.seed=lemon,pass,nolog\"\n",
            "SecRule RESOURCE:seed \"@streq lemon\" \"id:99023,phase:2,pass,log,msg:'later-lemon'\"\n",
        ))
        .unwrap();
    let empty_header = [Header {
        name: b"X-Label",
        value: b"",
    }];

    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    let mut selected = rules.transaction(Request::new("GET").with_headers(&empty_header));
    assert_eq!(
        selected.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(selected.resource_collection_key(), Some(""));
    assert!(
        selected
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99020")
    );
    assert!(
        selected
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99021")
    );
    assert!(
        selected
            .messages()
            .iter()
            .any(|m| m.logdata.as_deref() == Some("seed=fig"))
    );

    let mut selected_writer = rules.transaction(Request::new("PUT").with_headers(&empty_header));
    assert_eq!(
        selected_writer.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        selected_writer.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert!(
        selected_writer
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99023")
    );
    let mut unselected_reader = rules.transaction(Request::new("GET"));
    assert_eq!(
        unselected_reader.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        unselected_reader.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert!(
        unselected_reader
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99023")
    );
}

#[test]
fn absent_tx_resource_key_selects_empty_readback_without_missing_variable_error() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:99025,phase:1,setvar:RESOURCE.seed=fig,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:99026,phase:1,initcol:resource=%{TX.missing},pass,nolog\"\n",
            "SecRule RESOURCE:seed \"@streq fig\" \"id:99027,phase:1,pass,log,msg:'seed',logdata:'seed=%{RESOURCE:seed}'\"\n",
            "SecRule &RESOURCE:seed \"@eq 1\" \"id:99028,phase:1,pass,log,msg:'count-one'\"\n",
        ))
        .unwrap();
    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(reader.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(reader.resource_collection_key(), Some(""));
    assert!(
        reader
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99027")
    );
    assert!(
        reader
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "99028")
    );
}

#[test]
fn same_action_resource_assignment_keeps_empty_readback() {
    let rules = Engine.load(concat!(
  "SecRuleEngine On\n",
  "SecAction \"id:78101,phase:1,pass,log,initcol:resource=fruit,setvar:resource.fruit=plum\"\n",
  "SecRule RESOURCE:fruit \"@streq plum\" \"id:78102,phase:1,pass,log,msg:'fruit readback plum'\"\n",
  "SecRule RESOURCE:fruit \"@streq mango\" \"id:78103,phase:1,pass,log,msg:'fruit readback mango'\"\n",
 )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit"));
    let messages = tx.messages();
    assert!(!messages.iter().any(|m| m.rule_id.to_string() == "78102"));
    assert!(!messages.iter().any(|m| m.rule_id.to_string() == "78103"));
}

#[test]
fn retained_logdata_expands_bound_resource_members_and_missing_controls() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78101,phase:1,pass,log,initcol:resource=fruit,setvar:resource.fruit=plum\"\n",
        "SecAction \"id:78105,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78105")
            .unwrap()
            .logdata
            .as_deref(),
        Some("fruit=")
    );
}

#[test]
fn retained_logdata_expands_qualified_resource_dot_alias_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78111,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78112,phase:1,pass,log,setvar:resource.label=plum\"\n",
        "SecAction \"id:78113,phase:1,pass,log,msg:'readback',logdata:'label=%{RESOURCE.label};colon=%{RESOURCE:label};absent=%{RESOURCE.missing}'\"\n",
        "SecRule RESOURCE:label \"@streq plum\" \"id:78114,phase:1,pass,log,msg:'later readback'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    let retained = messages
        .iter()
        .find(|m| m.rule_id.to_string() == "78113")
        .unwrap();
    assert_eq!(
        retained.logdata.as_deref(),
        Some("label=plum;colon=plum;absent=")
    );
    assert!(messages.iter().any(|m| m.rule_id.to_string() == "78114"));
}

#[test]
fn resource_logdata_dot_alias_is_empty_when_unbound() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:78115,phase:1,pass,log,msg:'unbound',logdata:'dot=%{RESOURCE.label};colon=%{RESOURCE:label}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let message = tx
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "78115")
        .unwrap();
    assert_eq!(message.logdata.as_deref(), Some("dot=;colon="));
}

#[test]
fn unknown_retained_logdata_macro_family_remains_a_typed_load_error() {
    let error = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:78116,phase:1,pass,log,logdata:'%{OTHER.label}'\"\n",
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unknown retained-text macro family")
    );
}

#[test]
fn retained_logdata_reads_committed_resource_and_preserves_absent_or_changed_values() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78201,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78202,phase:1,pass,log,setvar:resource.fruit=plum\"\n",
        "SecAction \"id:78203,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit};absent=%{RESOURCE:missing}'\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let logdata = tx
            .messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78203")
            .unwrap()
            .logdata
            .as_deref();
        assert_eq!(logdata, Some("fruit=plum;absent="));
    }
    let changed = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:78211,phase:1,pass,log,initcol:resource=fruit\"\n",
        "SecAction \"id:78212,phase:1,pass,log,setvar:resource.fruit=mango\"\n",
        "SecAction \"id:78213,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit}'\"\n",
    )).unwrap();
    let mut tx = changed.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "78213")
            .unwrap()
            .logdata
            .as_deref(),
        Some("fruit=mango")
    );
}

#[test]
fn later_action_assignment_remains_visible_in_two_transactions() {
    let rules = Engine
        .load(concat!(
  "SecRuleEngine On\n",
  "SecAction \"id:79201,phase:1,pass,log,initcol:resource=fruit\"\n",
  "SecAction \"id:79202,phase:1,pass,log,setvar:resource.fruit=plum\"\n",
  "SecRule RESOURCE:fruit \"@streq plum\" \"id:79204,phase:1,pass,log,msg:'fruit plum'\"\n",
  "SecRule RESOURCE:fruit \"@streq mango\" \"id:79205,phase:1,pass,log,msg:'fruit mango'\"\n",
  "SecRule RESOURCE:fruit \"@streq ''\" \"id:79206,phase:1,pass,log,msg:'fruit empty'\"\n",
 ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79204")
        );
        assert!(
            !tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79205")
        );
        assert!(
            !tx.messages()
                .iter()
                .any(|m| m.rule_id.to_string() == "79206")
        );
    }
}

#[test]
fn unbound_resource_assignments_persist_separately_from_later_bound_collection() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:79300,phase:1,pass,log,msg:'unbound snapshot',logdata:'fruit=%{RESOURCE:fruit};juice=%{RESOURCE:juice}'\"\n",
        "SecAction \"id:79301,phase:1,pass,nolog,setvar:RESOURCE.fruit=plum\"\n",
        "SecAction \"id:79302,phase:2,pass,nolog,setvar:RESOURCE.juice=%{RESOURCE:fruit},setvar:RESOURCE.juice_dot=%{RESOURCE.fruit}\"\n",
        "SecAction \"id:79303,phase:3,initcol:resource=fruit-box,pass,nolog\"\n",
        "SecAction \"id:79304,phase:3,setvar:TX.literal=pear,setvar:TX.copy=%{TX.literal},setvar:RESOURCE.fruit=peach,pass,nolog\"\n",
        "SecRule RESOURCE:fruit \"@streq peach\" \"id:79305,phase:3,pass,log,msg:'fruit visible'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit-box"));
    let hidden = tx
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "79300")
        .unwrap();
    assert_eq!(hidden.logdata.as_deref(), Some("fruit=;juice="));
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "79305")
    );
    assert_eq!(
        tx.bind_resource("fruit-box")
            .unwrap()
            .get("fruit")
            .unwrap()
            .as_deref(),
        Some(b"peach".as_slice())
    );
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    let snapshot = fresh
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "79300")
        .unwrap();
    assert_eq!(snapshot.logdata.as_deref(), Some("fruit=plum;juice=plum"));
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    let malformed=Engine.load("SecRuleEngine On\nSecAction \"id:79302,phase:1,pass,log,initcol:resource=fruit,setvar:resource.bad-name=plum\"\n").unwrap();
    let mut tx = malformed.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
}

#[test]
fn bound_resource_literal_relative_updates_are_arithmetic_and_shared() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:79401,phase:1,initcol:resource=fruit,pass,nolog\"\n",
        "SecAction \"id:79402,phase:1,setvar:RESOURCE.count=5,pass,nolog\"\n",
        "SecAction \"id:79403,phase:1,setvar:RESOURCE.count=+2,pass,nolog\"\n",
        "SecAction \"id:79404,phase:1,setvar:RESOURCE.count=-1,pass,nolog\"\n",
        "SecRule RESOURCE:count \"@streq 6\" \"id:79405,phase:1,pass,log,msg:'count',logdata:'count=%{RESOURCE:count}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id.to_string() == "79405")
            .unwrap()
            .logdata
            .as_deref(),
        Some("count=6")
    );
    let mut rebound = rules.transaction(Request::new("GET"));
    assert_eq!(
        rebound.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(
        rebound
            .messages()
            .iter()
            .any(|m| m.rule_id.to_string() == "79405")
    );
}

#[test]
fn relative_resource_update_uses_zero_for_missing_empty_and_nonnumeric_current() {
    for (seed, expected) in [(None, "2"), (Some("plum"), "2")] {
        let mut rules = String::from(
            "SecRuleEngine On\nSecAction \"id:79501,phase:1,initcol:resource=fruit,pass,nolog\"\n",
        );
        if let Some(seed) = seed {
            rules.push_str(&format!(
                "SecAction \"id:79502,phase:1,setvar:resource.count={seed},pass,nolog\"\n"
            ));
        }
        rules.push_str("SecAction \"id:79503,phase:1,setvar:resource.count=+2,pass,nolog\"\nSecAction \"id:79504,phase:1,pass,log,msg:'read',logdata:'count=%{RESOURCE:count}'\"\n");
        let rules = Engine.load(&rules).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(format!("count={expected}").as_str())
        );
    }
}

#[test]
fn tx_expanded_sign_operand_is_relative_but_expansion_only_sign_is_plain() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:79511,phase:1,initcol:resource=fruit,setvar:tx.step=2,pass,nolog\"\n",
        "SecAction \"id:79512,phase:1,setvar:resource.count=5,pass,nolog\"\n",
        "SecAction \"id:79513,phase:1,setvar:resource.count=+%{TX.step},pass,nolog\"\n",
        "SecAction \"id:79514,phase:1,pass,log,msg:'read',logdata:'count=%{RESOURCE:count}'\"\n",
        "SecAction \"id:79515,phase:1,setvar:resource.label=%{TX.step},pass,nolog\"\n",
        "SecAction \"id:79516,phase:1,pass,log,msg:'plain',logdata:'label=%{RESOURCE:label}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let data: Vec<_> = tx
        .messages()
        .iter()
        .map(|m| m.logdata.as_deref().unwrap())
        .collect();
    assert_eq!(data, ["count=7", "label=2"]);
}

#[test]
fn resource_member_count_tracks_bound_member_presence_not_value_bytes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:79401,phase:1,initcol:resource=fruit,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79402,phase:1,pass,log,msg:'present-empty'\"\n",
            "SecAction \"id:79403,phase:1,setvar:resource.label=plum,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79404,phase:1,pass,log,msg:'overwritten'\"\n",
            "SecRule &RESOURCE:missing \"@eq 0\" \"id:79407,phase:1,pass,log,msg:'missing'\"\n",
            "SecRule &RESOURCE:label \"@eq 2\" \"id:79408,phase:1,pass,log,msg:'wrong-count'\"\n",
        ))
        .unwrap();
    let seed = rules.transaction(Request::new("GET"));
    seed.bind_resource("fruit")
        .unwrap()
        .set("label", b"")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids = tx
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["79402", "79404", "79407"]);
    // A fresh transaction not bound by initcol has no visible RESOURCE member.
    let fresh_rules = Engine
        .load("SecRuleEngine On\nSecRule &RESOURCE:label \"@eq 0\" \"id:79409,phase:1,pass,log\"\n")
        .unwrap();
    let mut fresh = fresh_rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        fresh
            .messages()
            .iter()
            .map(|m| m.rule_id.to_string())
            .collect::<Vec<_>>(),
        ["79409"]
    );
    drop(fresh_rules);
}

#[test]
fn resource_member_count_tracks_unbound_values_without_crossing_bound_buckets() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:79411,phase:1,setvar:resource.juice=plum,pass,nolog\"\n",
        "SecRule &RESOURCE:juice \"@eq 1\" \"id:79412,phase:1,pass,log,msg:'unbound-present'\"\n",
        "SecAction \"id:79413,phase:1,initcol:resource=fruit,pass,nolog\"\n",
        "SecRule &RESOURCE:juice \"@eq 0\" \"id:79414,phase:1,pass,log,msg:'selected-bucket-empty'\"\n",
        "SecAction \"id:79415,phase:1,setvar:resource.juice=pear,pass,nolog\"\n",
        "SecRule &RESOURCE:juice \"@eq 1\" \"id:79416,phase:1,pass,log,msg:'selected-bucket-present'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids = tx
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["79412", "79414", "79416"]);

    // A new transaction starts unbound and reads the retained unbound member,
    // not the separately selected `fruit` bucket.
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    let ids = fresh
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["79412", "79416"]);
}

#[test]
fn header_selected_resource_keeps_unbound_values_separate_from_empty_bucket() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:79421,phase:1,setvar:RESOURCE.label=plum,pass,nolog\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79422,phase:1,pass,log,msg:'unbound-present'\"\n",
            "SecRule REQUEST_HEADERS:X-Basket \"@streq header-basket\" \"id:79423,phase:1,initcol:resource=header-basket,pass,nolog\"\n",
            "SecRule &RESOURCE:label \"@eq 0\" \"id:79424,phase:1,pass,log,msg:'selected-empty'\"\n",
            "SecRule RESOURCE:label \"@streq plum\" \"id:79425,phase:1,pass,log,msg:'unbound-leaked'\"\n",
            "SecAction \"id:79426,phase:1,setvar:RESOURCE.label=pear,pass,nolog\"\n",
            "SecRule RESOURCE:label \"@streq pear\" \"id:79427,phase:1,pass,log,msg:'selected-value'\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79428,phase:1,pass,log,msg:'selected-present'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"X-Basket",
        value: b"header-basket",
    }];
    let mut selected = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        selected.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(selected.resource_collection_key(), Some("header-basket"));
    assert_eq!(
        selected
            .messages()
            .iter()
            .map(|m| m.rule_id.to_string())
            .collect::<Vec<_>>(),
        ["79422", "79424", "79427", "79428"]
    );

    // A separate transaction without the selector sees the unbound value, not
    // the selected bucket's `pear`; a selected but empty bucket is distinct.
    let mut unbound = rules.transaction(Request::new("GET"));
    assert_eq!(
        unbound.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(unbound.resource_collection_key(), None);
    assert_eq!(
        unbound
            .messages()
            .iter()
            .map(|m| m.rule_id.to_string())
            .collect::<Vec<_>>(),
        ["79422", "79425", "79427", "79428"]
    );
}

#[test]
fn unbound_resource_negation_requires_a_present_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESOURCE:plum \"!@streq fruit\" \"id:79431,phase:1,pass,log,msg:'absent-negated'\"\n",
            "SecAction \"id:79432,phase:1,setvar:RESOURCE.empty=%{TX.missing},pass,nolog\"\n",
            "SecRule RESOURCE:empty \"!@streq fruit\" \"id:79433,phase:1,pass,log,msg:'present-empty-negated'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [79433]
    );
}

#[test]
fn resource_count_observes_overwrite_distinct_bucket_and_later_phase_state() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:79501,phase:1,initcol:resource=fruit-a,pass,log\"\n",
        "SecAction \"id:79502,phase:1,setvar:resource.label=plum,pass,log\"\n",
        "SecRule &RESOURCE:label \"@eq 1\" \"id:79503,phase:1,pass,log,msg:'bucket-a-present'\"\n",
        "SecAction \"id:79504,phase:1,setvar:resource.label=pear,pass,log\"\n",
        "SecRule &RESOURCE:label \"@eq 1\" \"id:79505,phase:1,pass,log,msg:'bucket-a-overwritten'\"\n",
        "SecAction \"id:79506,phase:2,initcol:resource=fruit-b,pass,log\"\n",
        "SecRule &RESOURCE:label \"@eq 0\" \"id:79507,phase:2,pass,log,msg:'bucket-b-empty'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let phase1 = tx
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect::<Vec<_>>();
    assert_eq!(phase1, ["79503", "79505"]);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let ids = tx
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["79503", "79505", "79507"]);

    // A new transaction bound to bucket A sees the committed clear, not bucket B state.
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(
        fresh
            .bind_resource("fruit-a")
            .unwrap()
            .get("label")
            .unwrap(),
        Some(b"pear".to_vec())
    );
    assert_eq!(
        fresh
            .bind_resource("fruit-b")
            .unwrap()
            .get("label")
            .unwrap(),
        None
    );
}

#[test]
fn literal_resource_setvar_clear_removes_only_the_bound_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:79601,phase:1,initcol:resource=fruit-a,pass,log\"\n",
            "SecAction \"id:79607,phase:1,setvar:RESOURCE.Label=plum,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79602,phase:1,pass,log\"\n",
            "SecAction \"id:79603,phase:1,setvar:!resource.LABEL,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 0\" \"id:79604,phase:1,pass,log\"\n",
            "SecAction \"id:79605,phase:1,setvar:resource.label=pear,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79606,phase:1,pass,log\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| m.rule_id.to_string())
            .collect::<Vec<_>>(),
        ["79602", "79604", "79606"]
    );
    assert_eq!(
        tx.bind_resource("fruit-a").unwrap().get("label").unwrap(),
        Some(b"pear".to_vec())
    );
    assert_eq!(
        tx.bind_resource("fruit-b").unwrap().get("label").unwrap(),
        None
    );
}

#[test]
fn unbound_resource_clear_is_noop_but_malformed_clear_is_an_error() {
    let unbound = Engine
        .load("SecRuleEngine On\nSecAction \"id:79611,phase:1,pass,log,setvar:!RESOURCE.label\"\n")
        .unwrap();
    let mut unbound_tx = unbound.transaction(Request::new("GET"));
    assert_eq!(
        unbound_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(unbound_tx.resource_collection_key(), None);
    let malformed = Engine.load("SecRuleEngine On\nSecAction \"id:79612,phase:1,initcol:resource=fruit,pass,log,setvar:!RESOURCE.bad-name\"\n").unwrap();
    assert!(
        malformed
            .transaction(Request::new("GET"))
            .process_request_headers()
            .is_err()
    );
}

#[test]
fn resource_clear_is_a_bound_only_noop_and_updates_retained_readbacks() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            // A pending binding is not visible until this action list finishes.
            "SecAction \"id:79623,phase:1,initcol:resource=fruit,setvar:!RESOURCE.label,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 1\" \"id:79624,phase:1,pass,log\"\n",
            "SecAction \"id:79625,phase:1,setvar:!RESOURCE.LABEL,pass,log\"\n",
            "SecAction \"id:79626,phase:1,setvar:!resource.label,pass,log\"\n",
            "SecAction \"id:79627,phase:1,pass,log,msg:after-clear,logdata:'label=%{RESOURCE:label}'\"\n",
            "SecRule &RESOURCE:label \"@eq 0\" \"id:79628,phase:1,pass,log\"\n",
            "SecAction \"id:79629,phase:1,setvar:resource.label=pear,pass,log\"\n",
            "SecAction \"id:79630,phase:1,pass,log,msg:after-recreate,logdata:'label=%{RESOURCE:label}'\"\n",
        ))
        .unwrap();

    // Seed through the public host interface to show that same-action binding
    // and clear leave the old bucket untouched until a later bound action.
    let mut tx = rules.transaction(Request::new("GET"));
    tx.bind_resource("fruit")
        .unwrap()
        .set("label", b"fig")
        .unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|m| m.rule_id.to_string())
        .collect();
    assert!(ids.contains(&"79624".to_owned()));
    assert!(ids.contains(&"79628".to_owned()));
    let after_clear = tx
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "79627")
        .unwrap();
    assert_eq!(after_clear.logdata.as_deref(), Some("label="));
    let after_recreate = tx
        .messages()
        .iter()
        .find(|m| m.rule_id.to_string() == "79630")
        .unwrap();
    assert_eq!(after_recreate.logdata.as_deref(), Some("label=pear"));
    assert_eq!(
        tx.bind_resource("fruit").unwrap().get("label").unwrap(),
        Some(b"pear".to_vec())
    );
}

#[test]
fn resource_rule_clear_removes_old_expiry_before_recreation() {
    use std::time::{Duration, UNIX_EPOCH};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:79631,phase:1,initcol:resource=fruit,pass,log\"\n",
            "SecAction \"id:79632,phase:1,setvar:!RESOURCE.label,pass,log\"\n",
        ))
        .unwrap();
    let deadline = UNIX_EPOCH + Duration::from_secs(30);
    let mut tx = rules.transaction(Request::new("GET"));
    tx.bind_resource("fruit")
        .unwrap()
        .set("label", b"old")
        .unwrap();
    tx.bind_resource("fruit")
        .unwrap()
        .set_expiry_at("label", deadline)
        .unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let binding = tx.bind_resource("fruit").unwrap();
    assert_eq!(binding.get("label").unwrap(), None);
    binding.set("label", b"recreated").unwrap();
    assert_eq!(
        binding
            .get_at("label", deadline + Duration::from_secs(1))
            .unwrap(),
        Some(b"recreated".to_vec())
    );
}

#[test]
fn repeated_and_absent_resource_clears_leave_direct_and_count_reads_empty() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:79641,phase:1,initcol:resource=fruit,pass,log\"\n",
            "SecAction \"id:79642,phase:1,setvar:resource.label=plum,pass,log\"\n",
            "SecAction \"id:79643,phase:1,setvar:!RESOURCE.Label,pass,log\"\n",
            // Repeating the clear against an already absent member is valid.
            "SecAction \"id:79644,phase:1,setvar:!resource.label,pass,log\"\n",
            "SecRule &RESOURCE:label \"@eq 0\" \"id:79645,phase:1,pass,log\"\n",
            "SecRule RESOURCE:label \"@streq plum\" \"id:79646,phase:1,pass,log\"\n",
            "SecAction \"id:79647,phase:1,pass,log,msg:after-repeat,logdata:'label=%{RESOURCE:label}'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id.to_string())
        .collect();
    assert!(
        ids.contains(&"79645".to_owned()),
        "count did not observe deletion: {ids:?}"
    );
    assert!(
        !ids.contains(&"79646".to_owned()),
        "direct member read observed cleared value: {ids:?}"
    );
    let observation = tx
        .messages()
        .iter()
        .find(|message| message.rule_id.to_string() == "79647")
        .unwrap();
    assert_eq!(observation.logdata.as_deref(), Some("label="));
    assert_eq!(
        tx.bind_resource("fruit").unwrap().get("label").unwrap(),
        None
    );
}

#[test]
fn resource_keys_expand_request_members_for_both_binding_actions() {
    for action in ["initcol:resource=", "setrsc:"] {
        for reference in [
            "ARGS.basket",
            "ARGS_GET:basket",
            "REQUEST_COOKIES.basket",
            "REQUEST_COOKIES:basket",
            "REQUEST_HEADERS.X-Basket",
        ] {
            let rules = Engine.load(&format!(
                "SecRuleEngine On\nSecAction \"id:288410,phase:1,pass,nolog,{action}%{{{reference}}}\"\nSecAction \"id:288416,phase:1,pass,nolog,setvar:resource.fruit=plum\"\n"
            )).unwrap();
            let headers = [
                Header {
                    name: b"Cookie",
                    value: b"basket=fig; basket=pear",
                },
                Header {
                    name: b"X-Basket",
                    value: b"fig",
                },
                Header {
                    name: b"X-Basket",
                    value: b"pear",
                },
            ];
            let mut tx = rules.transaction(
                Request::with_uri(b"GET", b"/?basket=fig&basket=pear").with_headers(&headers),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.resource_collection_key(),
                Some("pear"),
                "{action}{reference}"
            );
            assert_eq!(
                tx.bind_resource("pear")
                    .unwrap()
                    .get("fruit")
                    .unwrap()
                    .as_deref(),
                Some(b"plum".as_slice())
            );
            let other = rules.transaction(Request::new("GET"));
            assert_eq!(other.resource_collection_key(), None);
            assert_eq!(
                other
                    .bind_resource("pear")
                    .unwrap()
                    .get("fruit")
                    .unwrap()
                    .as_deref(),
                Some(b"plum".as_slice())
            );
            assert_eq!(
                other.bind_resource("fig").unwrap().get("fruit").unwrap(),
                None
            );
        }
    }
}

#[test]
fn resource_keys_use_current_form_snapshot_and_missing_members_are_empty() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecAction \"id:288411,phase:1,pass,nolog,initcol:resource=%{ARGS_POST:basket}\"\n",
        "SecAction \"id:288412,phase:2,pass,nolog,setrsc:%{ARGS_POST.basket}\"\nSecAction \"id:288417,phase:2,pass,nolog,setvar:resource.fruit=plum\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"basket=fig&basket=pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some(""));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("pear"));
    assert_eq!(
        tx.bind_resource("pear")
            .unwrap()
            .get("fruit")
            .unwrap()
            .as_deref(),
        Some(b"plum".as_slice())
    );
}

#[test]
fn resource_key_value_bytes_are_not_reparsed_as_macros() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:288413,phase:1,pass,nolog,setvar:tx.inner=wrong,initcol:resource=box-%{ARGS:basket}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?basket=%25%7BTX.inner%7D"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("box-%{TX.inner}"));
}

#[test]
fn resource_member_key_errors_remain_structured() {
    for reference in ["%{ARGS:}", "%{REQUEST_COOKIES:}", "%{ARGS:basket"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:288414,phase:1,pass,nolog,setrsc:{reference}\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert!(matches!(
            tx.process_request_headers(),
            Err(modsec::TransactionError::State(
                modsec::state::StateError::InvalidMacro(_)
            ))
        ));
        assert_eq!(tx.resource_collection_key(), None);
    }
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:288415,phase:1,pass,nolog,setrsc:%{ARGS:basket}\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?basket=%FF"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::InvalidCollectionKey
        ))
    ));
    assert_eq!(tx.resource_collection_key(), None);
}
