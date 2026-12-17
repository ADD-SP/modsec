use modsec::{Engine, EngineConfig, Outcome, Request, SourceError};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn scratch() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "modsec-memory-source-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn supplied_origin_resolves_relative_unicode_map_and_retains_custom_config() {
    let dir = scratch();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fruit.map"), "# code page 20127\n0x0041 0x0041\n").unwrap();
    let text = "SecUnicodeMapFile fruit.map 20127\nSecRuleEngine On\n";
    assert!(
        Engine.load(text).is_err(),
        "originless loading remains unchanged"
    );
    let config = EngineConfig::default();
    let rules = Engine
        .load_with_source_and_config(text, dir.join("memory.conf"), &config)
        .unwrap();
    let _ = rules;
    let err = Engine
        .load_with_source("SecUnknownDirective x\n", dir.join("memory.conf"))
        .unwrap_err();
    match err {
        SourceError::RuleAt { path, source } => {
            assert_eq!(path, dir.join("memory.conf"));
            assert_eq!(source.line(), 1);
        }
        other => panic!("unexpected diagnostic: {other}"),
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn memory_source_resolves_relative_phrase_files_and_absolute_control() {
    let dir = scratch();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fruit.txt"), "GET\n").unwrap();
    let text = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pmFromFile fruit.txt\" \"id:771,phase:1,deny,status:451\"\n";
    assert!(Engine.load(text).is_err());
    let relative = Engine
        .load_with_source(text, dir.join("memory.conf"))
        .unwrap();
    let absolute_text = format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pmFromFile {}\" \"id:772,phase:1,deny,status:452\"\n",
        dir.join("fruit.txt").display()
    );
    fs::write(dir.join("absolute.conf"), absolute_text).unwrap();
    let absolute = Engine.load_file(dir.join("absolute.conf")).unwrap();
    for (rules, status, id) in [(relative, 451, 771), (absolute, 452, 772)] {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status,
                rule_id: id
            }
        );
    }
    let missing = Engine
        .load_with_source(
            text.replace("fruit.txt", "absent.txt").as_str(),
            dir.join("memory.conf"),
        )
        .unwrap_err();
    match missing {
        SourceError::RuleAt { source, .. } => assert_eq!(source.line(), 2),
        other => panic!("unexpected diagnostic: {other}"),
    }
    fs::remove_dir_all(dir).unwrap();
}
