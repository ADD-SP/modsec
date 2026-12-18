//! Memory-only loading controls; no transactions or diagnostic destinations.
use modsec::{ConfigSource, Engine, EngineConfig, LoadErrorKind, RuleEngineModeSetting};

const RULE: &str =
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:261101,phase:1,pass,log,msg:'apple'\"\n";

#[test]
fn ordinary_levels_are_retained_without_a_destination() {
    for level in 0..=9 {
        for ending in ["", "\n", "\r\n"] {
            let prelude = format!("SecDebugLogLevel {level}{ending}");
            let rules = Engine.load(&prelude).unwrap();
            assert_eq!(rules.debug_log_level(), level);
            assert!(rules.debug_log_path().is_none());
            assert_eq!(
                rules.rule_engine_mode_setting(),
                RuleEngineModeSetting::PropertyNotSet
            );
            let combined = format!("SecDebugLogLevel {level}\n{RULE}");
            let rules = Engine
                .load_with_config(&combined, &EngineConfig::default())
                .unwrap();
            assert_eq!(rules.debug_log_level(), level);
            assert_eq!(rules.enrolled_rules().count(), 1);
            assert!(rules.debug_log_path().is_none());
            let units = [
                ConfigSource::new("garden-prelude.conf", &prelude),
                ConfigSource::new("garden-rules.conf", RULE),
            ];
            let rules = Engine.load_sources(&units).unwrap();
            assert_eq!(rules.debug_log_level(), level);
            assert_eq!(rules.enrolled_rules().count(), 1);
        }
    }
}

#[test]
fn fresh_loads_are_independent_and_errors_remain_errors() {
    for (spelling, expected) in [("03", 3), ("12", 12)] {
        let source = format!("SecDebugLogLevel {spelling}\n{RULE}");
        let rules = Engine.load(&source).unwrap();
        assert_eq!(rules.debug_log_level(), expected);
        assert_eq!(rules.enrolled_rules().count(), 1);
        assert!(rules.debug_log_path().is_none());
    }
    assert_eq!(
        Engine.load("SecDebugLogLevel 9").unwrap().debug_log_level(),
        9
    );
    assert_eq!(Engine.load(RULE).unwrap().debug_log_level(), 0);
    assert_eq!(
        Engine
            .load("SecDebugLogLevel 9\nSecDebugLogLevel 0\n")
            .unwrap()
            .debug_log_level(),
        0
    );
    for source in [
        "SecDebugLogLevel apple\n",
        "SecDebugLogLevel -1\n",
        "SecDebugLogLevel\n",
        "SecDebugLogLevel 9\nSecGarden apple\n",
    ] {
        assert_eq!(
            Engine.load(source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
    }
    assert!(Engine.load("SecDebugLogLevel 9SecRuleEngine On\n").is_err());
}

#[test]
fn decimal_grammar_has_no_conventional_verbosity_cutoff() {
    // Ordinary representatives span both the former 12 cap and the former u8
    // storage domain. They are not a new whitelist or a measured upper bound.
    for (spelling, expected) in [
        ("13", 13),
        ("17", 17),
        ("42", 42),
        ("99", 99),
        ("256", 256),
        ("300", 300),
        ("00013", 13),
        ("00256", 256),
    ] {
        for ending in ["", "\n", "\r\n"] {
            let source = format!("SecDebugLogLevel {spelling}{ending}");
            let rules = Engine.load(&source).unwrap();
            let effective: i32 = rules.debug_log_level();
            assert_eq!(effective, expected);
            assert!(rules.debug_log_path().is_none());
            let sources = [
                ConfigSource::new("numeric-prelude.conf", &source),
                ConfigSource::new("garden-rule.conf", RULE),
            ];
            let rules = Engine.load_sources(&sources).unwrap();
            assert_eq!(rules.debug_log_level(), expected);
            assert_eq!(rules.enrolled_rules().count(), 1);
            assert!(rules.debug_log_path().is_none());
        }
    }
    // These harmless grammar errors must remain typed load failures.
    for spelling in ["+3", "3.0", "\"3\"", "apple", "-1", ""] {
        let error = Engine
            .load(&format!("SecDebugLogLevel {spelling}\n"))
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Syntax, "{spelling}");
    }
}
