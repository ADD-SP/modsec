use modsec::{Engine, LoadErrorKind, Request};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn temp_path(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "modsec-{label}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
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
fn debug_levels_other_than_measured_disabled_zero_are_rejected() {
    for setting in ["", "-1", "1", "9", "abc"] {
        let config = format!("SecDebugLogLevel {setting}\n");
        assert!(Engine.load(&config).is_err(), "accepted {setting:?}");
    }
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
    assert_eq!(output.lines().count(), 5);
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
        "SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:731101,phase:1,pass,log,msg:'apple marker'\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:731102,phase:1,pass,log,msg:'pear marker'\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        let expected = if method == "GET" {
            "apple marker"
        } else {
            "pear marker"
        };
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|message| message.message.as_deref())
                .collect::<Vec<_>>(),
            [expected]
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
    assert_eq!(output.lines().count(), 6);
    fs::remove_dir_all(directory).unwrap();
}
