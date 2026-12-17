use modsec::{Engine, LoadErrorKind, RuleLabelLookup};

#[test]
fn physical_continuation_before_actions_preserves_terminal_tag_and_controls() {
    let engine = Engine;
    for ending in ["\n", "\r\n"] {
        for padded in [false, true] {
            for final_newline in [false, true] {
                let pad = if padded { " \t" } else { "" };
                let tail = if final_newline { ending } else { "" };
                let continued = format!(
                    "SecRuleEngine On{ending}SecRule REQUEST_METHOD \"@streq GET\" \\\n \"id:234301,phase:1,pass,log,msg:'apple',tag:'pear\"{pad}{tail}"
                );
                let set = engine
                    .load(&continued)
                    .unwrap_or_else(|e| panic!("{continued:?}: {e:?}"));
                assert!(
                    matches!(set.rule_label(234301), RuleLabelLookup::Rule(label) if label.message == Some("apple") && label.tags == [format!("pear\"{pad}{tail}")])
                );
                let closed = format!(
                    "SecRuleEngine On{ending}SecRule REQUEST_METHOD \"@streq GET\" \\\n \"id:234302,phase:1,pass,log,tag:'pear'\"{tail}"
                );
                assert!(engine.load(&closed).is_ok(), "{closed:?}");
            }
        }
    }
    let incomplete = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n \"id:234303,phase:1,pass,log,tag:'pear\"\nSecRule";
    assert_eq!(
        engine.load(incomplete).unwrap_err().kind(),
        LoadErrorKind::Syntax
    );
}
