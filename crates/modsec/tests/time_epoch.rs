use modsec::{Engine, Outcome, Request, RequestVariables};
use std::time::{Duration, UNIX_EPOCH};

#[cfg(unix)]
#[test]
fn named_timezone_is_used_by_public_engine_consumer_in_isolated_child() {
    const CHILD: &str = "MODSEC_PUBLIC_TIME_TZ_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let date = modsec::clock::local_date().unwrap();
        let expected = format!("{:02}", date.2);
        let other = if date.2 == 31 { "01" } else { "31" };
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule TIME_DAY \"@streq {expected}\" \"id:9490,phase:1,deny,status:403\"\nSecRule TIME_DAY \"@streq {other}\" \"id:9491,phase:1,deny\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("test"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { rule_id: 9490, .. }
        ));
        return;
    }
    for zone in [":UTC", "America/Los_Angeles"] {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "named_timezone_is_used_by_public_engine_consumer_in_isolated_child",
            ])
            .env(CHILD, "1")
            .env("TZ", zone)
            .status()
            .unwrap();
        assert!(
            status.success(),
            "public TIME_DAY consumer failed for {zone}"
        );
    }
}

#[test]
fn time_epoch_clock_conversion_is_deterministic_and_typed() {
    let at = UNIX_EPOCH + Duration::from_secs(1_234_567_890);
    let values = RequestVariables::time_epoch_at(at).unwrap();
    assert_eq!(values[0].bytes.as_ref(), b"1234567890");
    assert_eq!(
        RequestVariables::time_epoch_at(UNIX_EPOCH - Duration::from_secs(1)),
        Err(modsec::VariableResolutionError::ClockBeforeUnixEpoch)
    );
}

#[test]
fn time_epoch_is_decimal_at_evaluation_and_fresh_transactions_are_live() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule TIME_EPOCH \"@rx ^[0-9]+$\" \"id:9401,phase:1,deny,status:403\"\n")
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("pear"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { rule_id: 9401, .. }
        ));
    }
    let request = Request::new("pear");
    let values = RequestVariables::resolve(&request, b"TIME_EPOCH").unwrap();
    let value = std::str::from_utf8(&values[0].bytes)
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(value > 1_500_000_000);
}

#[test]
fn time_epoch_negative_control_and_illegal_selector() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule TIME_EPOCH \"!@rx ^[0-9]+$\" \"id:9402,phase:1,deny\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let invalid = Engine.load(
        "SecRuleEngine On\nSecRule TIME_EPOCH:pear \"@rx ^[0-9]+$\" \"id:9403,phase:1,deny\"\n",
    );
    assert!(invalid.is_err());
}

#[test]
fn fallible_resolution_preserves_absence_and_reports_clock_errors() {
    let request = Request::new("pear");
    assert_eq!(
        RequestVariables::try_resolve(&request, b"NO_SUCH_VARIABLE").unwrap(),
        None
    );
    assert_eq!(
        RequestVariables::time_epoch_at(UNIX_EPOCH - Duration::from_nanos(1)),
        Err(modsec::VariableResolutionError::ClockBeforeUnixEpoch)
    );
}

#[test]
fn time_hour_is_two_digit_local_hour_in_ordinary_rules() {
    let rules = Engine.load("SecRuleEngine On\nSecRule TIME_HOUR \"@rx ^(?:00|0[1-9]|1[0-9]|2[0-3])$\" \"id:9410,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { rule_id: 9410, .. }
    ));
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule TIME_HOUR \"@rx ^(?:24|[0-9])$\" \"id:9411,phase:1,deny\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule TIME_HOUR:pear \"@rx .\" \"id:9412,phase:1,deny\"\n")
            .is_err()
    );
}

#[test]
fn time_epoch_expands_in_tx_assignment_and_is_visible_to_later_rules() {
    let rules = Engine.load("SecRuleEngine On\nSecRule TIME_EPOCH \"@rx ^[0-9]+$\" \"id:9420,phase:1,setvar:TX.fruit=%{TIME_EPOCH}\"\nSecRule TX:fruit \"@rx ^[0-9]+$\" \"id:9421,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    let outcome = tx.process_request_headers().unwrap();
    assert!(
        matches!(outcome, Outcome::Deny { rule_id: 9421, .. }),
        "{outcome:?}"
    );
}

#[test]
fn civil_time_macros_expand_in_assignments_without_changing_epoch() {
    let rules = Engine.load("SecRuleEngine On\nSecRule TIME_MON \"@rx ^(?:[1-9]|1[0-2])$\" \"id:9440,phase:1,setvar:TX.fruit=%{TIME_MON}\"\nSecRule TX:fruit \"@rx ^(?:[1-9]|1[0-2])$\" \"id:9441,phase:1,deny,status:403\"\nSecRule TIME_EPOCH \"@rx ^[0-9]+$\" \"id:9442,phase:1,setvar:TX.epoch=%{TIME_EPOCH}\"\nSecRule TX:epoch \"@rx ^[0-9]+$\" \"id:9443,phase:1,pass\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { rule_id: 9441, .. }
    ));
}

#[test]
fn hour_numeric_thresholds_use_direct_scalar_target() {
    // Both thresholds lie outside the legal hour range, so results stay stable
    // across midnight and do not assume successive clock reads match.
    for (id, op, threshold) in [(9450, "@gt", "-1"), (9451, "@lt", "24")] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule TIME_HOUR \"{op} {threshold}\" \"id:{id},phase:1,deny\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("plum"));
        assert!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { rule_id, .. } if rule_id == id)
        );
    }

    // Negative controls ensure numeric operators still reject values outside
    // the civil-hour range, rather than merely matching any scalar target.
    for (id, op, threshold) in [(9452, "@lt", "0"), (9453, "@gt", "23")] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule TIME_HOUR \"{op} {threshold}\" \"id:{id},phase:1,deny\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("plum"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
}

#[test]
fn local_minute_and_second_are_two_digit_ordinary_targets() {
    for (target, id, range) in [
        ("TIME_MIN", 9420, "(?:[0-5][0-9])"),
        ("TIME_SEC", 9421, "(?:[0-5][0-9])"),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@rx ^{range}$\" \"id:{id},phase:1,deny,status:403\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("pear"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { rule_id, .. } if rule_id == id
        ));
        let invalid = Engine.load(&format!(
            "SecRuleEngine On\nSecRule {target}:pear \"@rx .\" \"id:{},phase:1,deny\"\n",
            id + 10
        ));
        assert!(invalid.is_err());
    }
}

#[test]
fn calendar_components_are_ordinary_scalar_targets_and_reject_keys() {
    for (target, id, pattern) in [
        ("TIME_YEAR", 9430, "-?[0-9]+"),
        ("TIME_MON", 9431, "(?:[1-9]|1[0-2])"),
        ("TIME_DAY", 9432, "(?:0[1-9]|[12][0-9]|3[01])"),
        ("TIME_WDAY", 9433, "[1-7]"),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@rx ^{pattern}$\" \"id:{id},phase:1,deny\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("pear"));
        assert!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { rule_id, .. } if rule_id == id)
        );
        assert!(
            Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRule {target}:pear \"@rx .\" \"id:{},phase:1,deny\"\n",
                    id + 10
                ))
                .is_err()
        );
    }
}

#[test]
fn time_is_native_two_digit_civil_clock_scalar() {
    let value = modsec::clock::local_time().unwrap();
    let bytes = value.as_bytes();
    assert_eq!(bytes.len(), 8);
    assert_eq!((bytes[2], bytes[5]), (b':', b':'));
    assert!(
        bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 2 || index == 5 || byte.is_ascii_digit())
    );
    let rules = Engine.load("SecRuleEngine On\nSecRule TIME \"@rx ^(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]$\" \"id:9430,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { rule_id: 9430, .. }
    ));
    let invalid = Engine
        .load("SecRule TIME \"@rx ^[0-9]{6}$\" \"id:9431,phase:1,deny\"\n")
        .unwrap();
    let mut tx = invalid.transaction(Request::new("pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load("SecRule TIME:pear \"@rx .\" \"id:9432,phase:1,deny\"\n")
            .is_err()
    );
}
