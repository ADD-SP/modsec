use modsec::{Engine, LoadErrorKind, Request};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn temp_path(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "modsec-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn accepted_debug_settings_are_retained_as_immutable_metadata() {
    let omitted = Engine.load("SecRuleEngine On\n").unwrap();
    assert_eq!(omitted.debug_log_level(), 0);
    assert_eq!(omitted.debug_log_path(), None);

    let path = temp_path("fruit.log");
    let path_text = path.to_str().unwrap().to_owned();
    let rules = Engine
        .load(&format!("SecDebugLogLevel 0\nSecDebugLog {path_text}\n"))
        .unwrap();
    assert_eq!(rules.debug_log_level(), 0);
    assert_eq!(
        rules.debug_log_path().unwrap().to_str(),
        Some(path_text.as_str())
    );
    assert!(path.is_file());
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    fs::remove_file(path).unwrap();

    let path = temp_path("fruit-level-four.log");
    let path_text = path.to_str().unwrap().to_owned();
    let rules = Engine
        .load(&format!("SecDebugLogLevel 4\nSecDebugLog {path_text}\n"))
        .unwrap();
    assert_eq!(rules.debug_log_level(), 4);
    assert_eq!(
        rules.debug_log_path().unwrap().to_str(),
        Some(path_text.as_str())
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn zero_level_opens_destination_during_load_and_stays_silent() {
    let path = temp_path("debug-log");
    let source = format!(
        "SecDebugLogLevel 0\nSecDebugLog {}\nSecRuleEngine On\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    assert!(path.is_file());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    fs::remove_file(path).unwrap();
}

#[test]
fn debug_destination_failure_is_typed_even_when_level_is_zero() {
    let path = temp_path("missing-parent").join("debug.log");
    let source = format!("SecDebugLogLevel 0\nSecDebugLog {}\n", path.display());
    let error = Engine.load(&source).unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Filesystem);
}

#[test]
fn disabled_debug_level_loads_without_changing_rule_messages_or_host_delivery() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDebugLogLevel 0\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:51801,phase:1,pass,log,msg:'fruit retained'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| {
        m.message
            .as_deref()
            .is_some_and(|s| s.contains("fruit retained"))
    }));
}

#[test]
fn invalid_or_out_of_scope_debug_levels_are_rejected() {
    for setting in ["", "-1", "abc"] {
        let config = format!("SecDebugLogLevel {setting}\n");
        assert!(Engine.load(&config).is_err(), "accepted {setting:?}");
    }
    // The native SecLang scanner accepts decimal levels beyond single digits.
    // Keep this assertion next to the malformed-value controls so the test
    // documents the grammar boundary rather than an arbitrary verbosity cap.
    assert_eq!(
        Engine
            .load("SecDebugLogLevel 13\n")
            .unwrap()
            .debug_log_level(),
        13
    );
}

#[test]
fn level_five_retains_existing_phase_events_without_inventing_outcomes() {
    let directory = temp_path("debug-level-five");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let source = format!(
        "SecDebugLogLevel 5\nSecDebugLog {}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:51803,phase:1,pass,log,msg:'fruit'\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    assert_eq!(rules.debug_log_level(), 5);
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
    }
    let output = fs::read_to_string(&path).unwrap();
    assert!(!output.contains("phase_outcome:"));
    assert_eq!(output.matches("phase_started:1").count(), 2);
    assert!(!output.contains("fruit"));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn level_five_reports_only_the_effective_disabled_audit_engine_once_per_transaction() {
    let directory = temp_path("level-five-audit");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let rules = Engine
        .load(&format!(
            "SecDebugLogLevel 5\nSecDebugLog {}\nSecRuleEngine On\n",
            path.display()
        ))
        .unwrap();
    let mut transaction = rules.transaction(Request::new("GET"));
    transaction.process_request_headers().unwrap();
    transaction.process_logging().unwrap();
    transaction.process_logging().unwrap();
    let output = fs::read_to_string(&path).unwrap();
    assert_eq!(output.matches("Audit log engine was not set.").count(), 1);

    // Deduplication belongs to a transaction, not the shared sink or ruleset.
    let mut fresh_transaction = rules.transaction(Request::new("POST"));
    fresh_transaction.process_request_headers().unwrap();
    fresh_transaction.process_logging().unwrap();
    fresh_transaction.process_logging().unwrap();
    let output = fs::read_to_string(&path).unwrap();
    assert_eq!(output.matches("Audit log engine was not set.").count(), 2);

    let enabled_path = directory.join("enabled.log");
    let enabled = Engine
        .load(&format!(
            "SecDebugLogLevel 5\nSecDebugLog {}\nSecAuditEngine On\nSecRuleEngine On\n",
            enabled_path.display()
        ))
        .unwrap();
    let mut transaction = enabled.transaction(Request::new("GET"));
    transaction.process_request_headers().unwrap();
    transaction.process_logging().unwrap();
    assert!(
        !fs::read_to_string(&enabled_path)
            .unwrap()
            .contains("Audit log engine was not set.")
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn level_nine_associates_allow_skipped_rules_with_their_transaction() {
    let directory = temp_path("allow-skip");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let rules = Engine
        .load(&format!(
            "SecDebugLogLevel 9\nSecDebugLog {}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:51811,phase:1,allow\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:51812,phase:1,deny\"\n",
            path.display()
        ))
        .unwrap();
    let mut allowed = rules.transaction(Request::new("GET"));
    let allowed_id = allowed.observer_transaction_id();
    allowed.process_request_headers().unwrap();
    let mut ordinary = rules.transaction(Request::new("POST"));
    let ordinary_id = ordinary.observer_transaction_id();
    ordinary.process_request_headers().unwrap();

    let output = fs::read_to_string(&path).unwrap();
    let skip = format!("transaction:{allowed_id} rule_skipped:phase:1:rule:51812:reason:allow");
    assert!(output.contains(&skip), "missing {skip:?} in {output:?}");
    assert!(!output.contains(&format!("transaction:{ordinary_id} rule_skipped:")));
    assert!(output.contains(&format!(
        "transaction:{ordinary_id} message_retained:phase:1:rule:51812:occurrence:0"
    )));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn level_four_writes_measured_phase_events_for_matching_and_nonmatching_transactions() {
    let directory = temp_path("debug-level-four");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let source = format!(
        "SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:51802,phase:1,pass,log,msg:'fruit'\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
    }
    let output = fs::read_to_string(&path).unwrap();
    assert_eq!(output.matches("phase_started:1").count(), 2);
    assert_eq!(output.matches("phase_finished:1").count(), 2);
    assert_eq!(
        output
            .matches("message_retained:phase:1:rule:51802:occurrence:0")
            .count(),
        1
    );
    assert_eq!(output.lines().count(), 15);
    assert_eq!(output.matches("Rule returned 1.").count(), 1);
    assert_eq!(output.matches("Rule returned 0.").count(), 1);
    assert_eq!(output.matches("operator_call:").count(), 2);
    assert_eq!(output.matches("operator_result:").count(), 2);
    assert_eq!(
        output
            .matches("operator_execution_started:phase:1:rule:51802:")
            .count(),
        2
    );
    assert!(!output.contains("fruit"));
    assert!(output.lines().all(|line| line.starts_with("transaction:")));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn level_four_pairs_fruit_message_markers_with_the_matching_transaction() {
    let directory = temp_path("debug-level-four-paired");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let source = format!(
        "SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PUT\" \"id:731101,phase:1,pass,log,msg:'apple marker'\"\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:731102,phase:1,pass,log,msg:'pear marker'\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    for method in ["PUT", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        let expected: Vec<&str> = match method {
            "PUT" => vec!["apple marker"],
            "PATCH" => vec!["pear marker"],
            _ => vec![],
        };
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|message| message.message.as_deref())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let output = fs::read_to_string(&path).unwrap();
    assert_eq!(
        output
            .matches("message_retained:phase:1:rule:731101:occurrence:0")
            .count(),
        1
    );
    assert_eq!(
        output
            .matches("message_retained:phase:1:rule:731102:occurrence:0")
            .count(),
        1
    );
    assert!(!output.contains("apple marker"));
    assert!(!output.contains("pear marker"));
    let evaluation_records = output
        .lines()
        .filter(|line| line.contains("rule_evaluated:"))
        .map(|line| {
            let (_, event) = line.split_once(' ').unwrap();
            (
                line.split_whitespace().next().unwrap().to_owned(),
                event.to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(evaluation_records.len(), 6);
    assert!(
        evaluation_records[0]
            .1
            .ends_with("rule:731101:matched:true")
    );
    assert!(
        evaluation_records[1]
            .1
            .ends_with("rule:731102:matched:false")
    );
    assert!(
        evaluation_records[2]
            .1
            .ends_with("rule:731101:matched:false")
    );
    assert!(
        evaluation_records[3]
            .1
            .ends_with("rule:731102:matched:false")
    );
    assert!(
        evaluation_records[4]
            .1
            .ends_with("rule:731101:matched:false")
    );
    assert!(
        evaluation_records[5]
            .1
            .ends_with("rule:731102:matched:true")
    );
    assert_ne!(evaluation_records[0].0, evaluation_records[2].0);
    assert_ne!(evaluation_records[2].0, evaluation_records[4].0);
    assert_eq!(output.lines().count(), 38);
    assert_eq!(output.matches("Rule returned 1.").count(), 2);
    assert_eq!(output.matches("Rule returned 0.").count(), 4);
    assert_eq!(output.matches("operator_call:").count(), 6);
    assert_eq!(output.matches("operator_result:").count(), 6);
    assert_eq!(
        output
            .matches("operator_execution_started:phase:1:rule:731101:")
            .count(),
        3
    );
    assert_eq!(
        output
            .matches("operator_execution_started:phase:1:rule:731102:")
            .count(),
        3
    );
    assert!(!output.contains("GET"));
    // Configured operands are now visible only in explicit operator call records.
    for operand in ["PUT", "PATCH"] {
        let lines = output
            .lines()
            .filter(|line| line.contains(operand))
            .collect::<Vec<_>>();
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| line.contains("operator_call:")));
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn absent_debug_destination_keeps_default_silence() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:51803,phase:1,pass,log,msg:'private marker'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
}

#[test]
fn level_four_records_phase_two_ordinary_evaluation_only() {
    let directory = temp_path("debug-phase-two");
    fs::create_dir(&directory).unwrap();
    let path = directory.join("debug.log");
    let source = format!(
        "SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecRule ARGS_GET:fruit \"@streq apple\" \"id:731201,phase:2,pass,nolog\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:731202,phase:2,pass,nolog\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    for (method, fruit) in [("POST", "apple"), ("GET", "pear"), ("POST", "apple")] {
        let args = [modsec::Argument {
            name: b"fruit",
            value: fruit.as_bytes(),
        }];
        let request = Request::new(method).with_argument_sources(Some(&args), None);
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
    }
    let output = fs::read_to_string(&path).unwrap();
    let records = output
        .lines()
        .filter(|line| line.contains("rule_evaluated:phase:2:"))
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 6);
    assert!(records[0].ends_with("rule:731201:matched:true"));
    assert!(records[1].ends_with("rule:731202:matched:true"));
    assert!(records[2].ends_with("rule:731201:matched:false"));
    assert!(records[3].ends_with("rule:731202:matched:false"));
    assert!(records[4].ends_with("rule:731201:matched:true"));
    assert!(records[5].ends_with("rule:731202:matched:true"));
    assert_ne!(
        records[0].split_whitespace().next(),
        records[2].split_whitespace().next()
    );
    assert_ne!(
        records[2].split_whitespace().next(),
        records[4].split_whitespace().next()
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn ordinary_rule_result_wording_is_level_four_and_does_not_render_subjects() {
    for level in [0, 3, 4, 9] {
        let path = temp_path("ordinary-rule-result");
        let source = format!(
            "SecDebugLog {}\nSecDebugLogLevel {level}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq BLOOM\" \"id:291031,phase:1,pass,nolog\"\n",
            path.display()
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["BLOOM", "DRIFT"] {
            rules
                .transaction(Request::new(method))
                .process_request_headers()
                .unwrap();
        }
        let output = fs::read_to_string(&path).unwrap();
        let results = output
            .lines()
            .filter(|line| line.contains("rule_result:"))
            .collect::<Vec<_>>();
        if level < 4 {
            assert!(results.is_empty());
        } else {
            assert_eq!(results.len(), 2);
            assert!(results[0].ends_with("rule_result:phase:1:rule:291031: Rule returned 1."));
            assert!(results[1].ends_with("rule_result:phase:1:rule:291031: Rule returned 0."));
            assert!(
                results
                    .iter()
                    .all(|line| !line.contains("BLOOM") && !line.contains("DRIFT"))
            );
        }
        fs::remove_file(path).unwrap();
    }
}
