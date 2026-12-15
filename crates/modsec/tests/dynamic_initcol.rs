use modsec::{Engine, Outcome, Request};

#[test]
fn matched_dynamic_initcol_expands_actual_key_and_isolates_transactions() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:912001,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
"#,
        )
        .unwrap();

    let mut miss = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.71"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.ip_collection_key(), None);

    let mut first = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.71"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.ip_collection_key(), Some("192.0.2.71"));

    // A second matching request binds a distinct expanded key. The key is
    // produced by the public transaction macro context, not literal text.
    let mut separate = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.72"));
    assert_eq!(
        separate.process_request_headers().unwrap(),
        Outcome::Continue,
    );
    assert_eq!(separate.ip_collection_key(), Some("192.0.2.72"));

    // A later transaction must resolve its own key; binding in `first` did
    // not leak into it.
    let mut later = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.71"));
    assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(later.ip_collection_key(), Some("192.0.2.71"));
}

#[test]
fn dynamic_initcol_missing_input_does_not_bind_and_malformed_keys_reject() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:912020,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n")
        .unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(missing.ip_collection_key(), None);

    let empty_key = "SecRuleEngine On\nSecAction \"id:912021,phase:1,initcol:ip=,pass,nolog\"\n";
    assert!(Engine.load(empty_key).is_err());
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:912022,phase:1,initcol:ip=,pass,nolog\"\n")
            .is_err()
    );
}

#[test]
fn malformed_ipv4_text_is_accepted_as_a_nonempty_collection_key() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:912023,phase:1,initcol:ip=192.0.2.256,pass,nolog\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.ip_collection_key(), Some("192.0.2.256"));
}

#[test]
fn secaction_dynamic_initcol_executes_macro_expansion() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:912030,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n",
        )
        .unwrap();
    let mut transaction = rules.transaction(Request::new("GET").with_remote_addr(b"203.0.113.30"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(transaction.ip_collection_key(), Some("203.0.113.30"));
}

#[test]
fn dynamic_initcol_rejects_empty_macro_input_at_load_but_accepts_macro() {
    assert!(Engine.load(
        "SecRuleEngine On\nSecAction \"id:912010,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n"
    ).is_ok());
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:912011,phase:1,initcol:ip=,pass,nolog\"\n")
            .is_err()
    );
}

#[test]
fn repeated_dynamic_initcol_uses_ordered_last_binding_and_malformed_nonempty_rejects() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecAction \"id:912012,phase:1,initcol:ip=192.0.2.101,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n",
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.102"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.ip_collection_key(), Some("192.0.2.102"));

    // Malformed nonempty IP initializer missing its assignment delimiter.
    // Native v3.0.17 also rejects its distinct unclosed-macro form at load;
    // see supplemental native evidence #7714883559.
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:912013,phase:1,initcol:ip,pass,nolog\"\n")
            .is_err()
    );
}

#[test]
fn already_bound_ip_key_wins_and_later_read_observes_its_write() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:912015,phase:1,initcol:ip=192.0.2.111,pass,nolog"
SecAction "id:912016,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:912017,phase:1,setvar:IP.bound=kept,pass,nolog"
SecRule IP:bound "@streq kept" "id:912018,phase:1,deny,status:424,nolog"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.112"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 424,
            rule_id: 912018
        }
    );
    assert_eq!(tx.ip_collection_key(), Some("192.0.2.112"));

    // The later dynamic initcol replaces the existing key, and its write is
    // visible only when that expanded key is selected in a later transaction.
    let mut expanded = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.112"));
    assert_eq!(
        expanded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 424,
            rule_id: 912018
        }
    );
    let mut original = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.111"));
    assert_eq!(
        original.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn ip_scalar_streq_expands_tx_rhs_at_evaluation_time() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:912040,phase:1,initcol:ip=198.51.100.40,pass,nolog"
SecAction "id:912041,phase:1,setvar:TX.expected=blue,pass,nolog"
SecAction "id:912042,phase:1,setvar:IP.fruit=blue,pass,nolog"
SecRule IP:fruit "@streq %{TX.expected}" "id:912043,phase:1,deny,status:425,nolog"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 425,
            rule_id: 912043
        }
    );
    assert_eq!(
        rules
            .collections()
            .get(modsec::collections::Collection::Ip, "198.51.100.40:fruit")
            .unwrap(),
        Some(b"blue".to_vec())
    );

    let literal = Engine.load("SecRuleEngine On\nSecAction \"id:912044,phase:1,initcol:ip=literal,pass,nolog\"\nSecAction \"id:912045,phase:1,setvar:IP.fruit=blue,pass,nolog\"\nSecRule IP:fruit \"@streq blue\" \"id:912046,phase:1,deny,status:426,nolog\"\n").unwrap();
    let mut literal_tx = literal.transaction(Request::new("GET"));
    assert_eq!(
        literal_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 426,
            rule_id: 912046
        }
    );
}

#[test]
fn ip_scalar_streq_dynamic_operand_matrix() {
    fn outcome(rhs: &str, stored: &str, expected: &str) -> Outcome {
        let rules = Engine
            .load(&format!(
                r#"SecRuleEngine On
SecAction "id:912060,phase:1,initcol:ip=matrix,pass,nolog"
SecAction "id:912061,phase:1,setvar:TX.expected={expected},pass,nolog"
SecAction "id:912062,phase:1,setvar:IP.fruit={stored},pass,nolog"
SecRule IP:fruit "@streq {rhs}" "id:912063,phase:1,deny,status:427,nolog"
"#
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap()
    }

    assert_eq!(
        outcome("%{TX.expected}", "pear", "pear"),
        Outcome::Deny {
            status: 427,
            rule_id: 912063
        }
    );
    assert_eq!(outcome("%{TX.expected}", "pear", "plum"), Outcome::Continue);
    assert_eq!(
        outcome("%{TX.expected}", "23", "23"),
        Outcome::Deny {
            status: 427,
            rule_id: 912063
        }
    );
    assert_eq!(outcome("%{TX.expected}", "23", "24"), Outcome::Continue);
    assert_eq!(outcome("%{TX.expected}", "007", "7"), Outcome::Continue);
    let missing = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:912060,phase:1,initcol:ip=matrix-missing,pass,nolog"
SecAction "id:912062,phase:1,setvar:IP.fruit=pear,pass,nolog"
SecRule IP:fruit "@streq %{TX.absent}" "id:912063,phase:1,deny,status:427,nolog"
"#,
        )
        .unwrap();
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn prebound_key_change_preserves_write_in_old_key_and_reader_order() {
    let rules = Engine.load(
        r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:920001,phase:1,pass,nolog,initcol:ip=192.0.2.41"
SecRule REQUEST_METHOD "@streq GET" "id:920002,phase:1,pass,nolog,setvar:IP.fruit=apple"
SecRule REQUEST_METHOD "@streq GET" "id:920003,phase:1,pass,nolog,initcol:ip=192.0.2.42"
SecRule REQUEST_METHOD "@streq GET" "id:920004,phase:1,deny,status:431,log,msg:'same-tx-reader',chain"
SecRule IP:fruit "@streq apple" "t:none"
SecRule REQUEST_METHOD "@streq POST" "id:920005,phase:1,pass,nolog,initcol:ip=192.0.2.41"
SecRule REQUEST_METHOD "@streq POST" "id:920006,phase:1,deny,status:441,log,msg:'old-key-reader',chain"
SecRule IP:fruit "@streq apple" "t:none"
SecRule REQUEST_METHOD "@streq PUT" "id:920007,phase:1,pass,nolog,initcol:ip=192.0.2.42"
SecRule REQUEST_METHOD "@streq PUT" "id:920008,phase:1,deny,status:442,log,msg:'new-key-reader',chain"
SecRule IP:fruit "@streq apple" "t:none"
"#,
    )
    .unwrap();

    // Matches the native public-API probe: GET binds .41, writes there, then
    // binds .42; its immediate reader does not deny.
    let mut get = rules.transaction(Request::new("GET").with_remote_addr(b"203.0.113.41"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    // Subsequent transactions independently select the old and new keys.
    let mut old = rules.transaction(Request::new("POST").with_remote_addr(b"203.0.113.41"));
    assert_eq!(
        old.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 920006
        }
    );
    let mut new = rules.transaction(Request::new("PUT").with_remote_addr(b"203.0.113.41"));
    assert_eq!(new.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn dynamic_initcol_rejects_lossy_utf8_key_conversion() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecAction \"id:912040,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n",
    ).unwrap();
    let mut transaction = rules.transaction(Request::new("GET").with_remote_addr(&[0xff]));
    let error = transaction.process_request_headers().unwrap_err();
    assert!(error.to_string().contains("not valid UTF-8"));
    assert_eq!(transaction.ip_collection_key(), None);
}

#[test]
fn dynamic_key_selects_persistent_ip_state_across_transactions() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:912050,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:912053,phase:1,setvar:IP.marker=green,pass,nolog"
SecAction "id:912051,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
SecRule IP:marker "@streq green" "id:912052,phase:1,deny,status:422,nolog"
"#,
        )
        .unwrap();

    for address in [b"192.0.2.81".as_slice(), b"192.0.2.82".as_slice()] {
        let mut writer = rules.transaction(Request::new("POST").with_remote_addr(address));
        assert_eq!(
            writer.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 422,
                rule_id: 912052
            }
        );
        assert_eq!(
            writer.ip_collection_key(),
            std::str::from_utf8(address).ok()
        );
    }

    let mut matching = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.81"));
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 912052
        }
    );
    let mut other = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.83"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn original_same_action_write_matches_native_non_intervention() {
    let rules = Engine.load(
        r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:912050,phase:1,initcol:ip=%{REMOTE_ADDR},setvar:IP.marker=green,pass,nolog"
SecRule IP:marker "@streq green" "id:912052,phase:1,deny,status:422,nolog"
"#,
    ).unwrap();

    let mut transaction =
        rules.transaction(Request::with_uri(b"POST", b"/probe").with_remote_addr(b"192.0.2.81"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(transaction.ip_collection_key(), Some("192.0.2.81"));
}

#[test]
fn dynamic_initcol_on_chain_terminal_binds_only_after_full_match() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:912060,phase:1,initcol:global=fruit,initcol:ip=%{REMOTE_ADDR},pass,chain"
SecRule TX:READY "@streq yes" "nolog"
SecRule REQUEST_METHOD "@streq POST" "id:912061,phase:1,setvar:GLOBAL.marker=green,pass,nolog"
SecRule GLOBAL.marker "@streq green" "id:912062,phase:1,deny,status:423,nolog"
"#,
        )
        .unwrap();

    let mut miss = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.91"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.ip_collection_key(), None);

    let mut matched = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.92"));
    matched.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 912062,
        }
    );
    assert_eq!(matched.ip_collection_key(), Some("192.0.2.92"));
}
