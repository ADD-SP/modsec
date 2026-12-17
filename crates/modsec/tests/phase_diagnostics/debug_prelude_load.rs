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
