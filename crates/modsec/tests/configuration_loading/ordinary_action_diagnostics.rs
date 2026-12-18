use modsec::{Engine, LoadErrorKind, SourceError, action_list};
use std::error::Error;

#[test]
fn missing_values_keep_the_action_cause_and_memory_label() {
    for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        for name in ["phase", "status"] {
            let actions = format!("id:71001,{name}:,pass,log,msg:'fruit'");
            let input = format!("# ordinary memory input\n{directive} \"{actions}\"\n");
            let error = Engine.load_with_source(&input, "fruit-label").unwrap_err();
            assert!(error.to_string().starts_with("fruit-label: line 2: "));
            assert!(error.to_string().contains(&format!("for action `{name}`")));
            let SourceError::RuleAt { path, source } = &error else {
                panic!("expected a labeled rule diagnostic: {error:?}");
            };
            assert_eq!(path.to_str(), Some("fruit-label"));
            assert_eq!(source.line(), 2);
            assert_eq!(source.kind(), LoadErrorKind::Syntax);
            let cause = source.action_list_cause().unwrap();
            assert_eq!(cause.offset, actions.find(":,").unwrap() + 1);
            assert_eq!(
                source
                    .source()
                    .unwrap()
                    .downcast_ref::<action_list::ParseError>(),
                Some(cause)
            );
            assert!(cause.to_string().contains(&cause.offset.to_string()));
            let plain = Engine.load(&input).unwrap_err();
            assert_eq!(&plain, source);
        }
    }
}

#[test]
fn complete_lists_still_identify_invalid_ids_and_accept_pass_log() {
    for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        let input = format!("{directive} \"id:pear,phase:1,pass,log,msg:'fruit'\"\n");
        let error = Engine.load_with_source(&input, "fruit-label").unwrap_err();
        assert_eq!(error.to_string(), "fruit-label: line 1: invalid id");
        let SourceError::RuleAt { source, .. } = error else {
            panic!("missing label")
        };
        assert_eq!(source.kind(), LoadErrorKind::Syntax);
        assert!(source.action_list_cause().is_none());
        let cause = source.rule_id_cause().unwrap();
        assert_eq!(cause.kind(), &std::num::IntErrorKind::InvalidDigit);
        assert_eq!(
            source
                .source()
                .unwrap()
                .downcast_ref::<std::num::ParseIntError>(),
            Some(cause)
        );
        assert!(Engine.load(&input.replace("id:pear", "id:71001")).is_ok());
    }
}

#[test]
fn diagnostic_recovery_does_not_admit_malformed_or_change_quoted_commas() {
    assert!(
        Engine
            .load("SecAction \"id:71001,phase:1,pass,log,msg:'pear,apple'\"")
            .is_ok()
    );
    // The pristine native scanner admits this terminal open predicate;
    // retain the original input and assert its actual message, not rejection.
    let rules = Engine
        .load("SecAction \"id:71001,phase:1,pass,log,msg:'fruit\"\n")
        .unwrap();
    let mut tx = rules.transaction(modsec::Request::new("HEAD"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit\"\n"));
    for actions in ["id:71001,phase:1,,pass", "id:71001,phase:1,pass,log,"] {
        assert!(Engine.load(&format!("SecAction \"{actions}\"\n")).is_err());
    }
}
