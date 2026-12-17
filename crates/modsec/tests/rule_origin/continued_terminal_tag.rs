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
                    "SecRuleEngine On{ending}SecRule REQUEST_METHOD \"@streq GET\" \\{ending} \"id:234301,phase:1,pass,log,msg:'apple',tag:'pear\"{pad}{tail}"
                );
                let set = engine
                    .load(&continued)
                    .unwrap_or_else(|e| panic!("{continued:?}: {e:?}"));
                assert!(
                    matches!(set.rule_label(234301), RuleLabelLookup::Rule(label) if label.message == Some("apple") && label.tags == [format!("pear\"{pad}{tail}")])
                );
                let closed = format!(
                    "SecRuleEngine On{ending}SecRule REQUEST_METHOD \"@streq GET\" \\{ending} \"id:234302,phase:1,pass,log,tag:'pear'\"{tail}"
                );
                assert!(engine.load(&closed).is_ok(), "{closed:?}");
            }
        }
    }
    for ending in ["\n", "\r\n"] {
        let incomplete = format!(
            "SecRuleEngine On{ending}SecRule REQUEST_METHOD \\{ending} \"id:234303,phase:1,pass,log,tag:'pear{ending}SecRule"
        );
        assert_eq!(
            engine.load(&incomplete).unwrap_err().kind(),
            LoadErrorKind::Syntax,
            "{incomplete:?}"
        );
    }
}

#[test]
fn public_physical_continuation_loads_and_retains_exact_terminal_tag_bytes() {
    let child = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /medlar\" \\\n",
        " \"id:895902,phase:1,pass,log,tag:'marula\"\n",
        "mamey lucuma\t"
    );
    let dir = std::env::temp_dir().join(format!(
        "modsec-continued-terminal-tag-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let child_path = dir.join("public-1.conf");
    let root_path = dir.join("root.conf");
    std::fs::write(&child_path, child).unwrap();
    std::fs::write(&root_path, format!("Include {}\n", child_path.display())).unwrap();

    let text = Engine.load(child).unwrap();
    let file = Engine.load_file(&child_path).unwrap();
    let include = Engine.load_file(&root_path).unwrap();
    let direct_tag = "marula\"\nmamey lucuma\t";
    for rules in [&text, &file] {
        assert!(matches!(
            rules.rule_label(895902),
            RuleLabelLookup::Rule(label) if label.tags == [direct_tag]
        ));
    }
    assert!(matches!(
        include.rule_label(895902),
        RuleLabelLookup::Rule(label) if label.tags == [format!("{direct_tag}\n")]
    ));

    std::fs::remove_dir_all(dir).unwrap();
}
