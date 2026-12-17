use modsec::{Engine, EnrolledRuleKind};

#[test]
fn relative_include_inventory_distinguishes_marker_read_from_empty_read() {
    let dir = std::env::temp_dir().join(format!(
        "modsec-fruit-enrollment-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("nested")).unwrap();
    let root = dir.join("fruit-root.conf");
    let empty = dir.join("nested/empty-fruit.conf");
    let marker = dir.join("nested/marker-fruit.conf");
    let included = dir.join("nested/rules-fruit.conf");
    std::fs::write(
        &root,
        "Include nested/empty-fruit.conf\nInclude nested/marker-fruit.conf\nInclude nested/rules-fruit.conf\n",
    )
    .unwrap();
    std::fs::write(&empty, "").unwrap();
    std::fs::write(&marker, "SecMarker FRUIT_MARKER\n").unwrap();
    std::fs::write(
        &included,
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99101,phase:1,chain\"\nSecRule REQUEST_URI \"@contains /\" \"\"\nSecAction \"id:99102,phase:2,pass\"\n",
    )
    .unwrap();

    let (rules, reads) = Engine.load_file_with_receipt(&root).unwrap();
    let entries: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(entries.len(), 2, "marker and empty read are not entries");
    assert_eq!(entries[0].kind, EnrolledRuleKind::SecRule);
    assert_eq!(entries[0].declared_id, Some(99101));
    assert!(entries[0].chained && entries[0].chain_starter);
    assert_eq!(entries[1].kind, EnrolledRuleKind::SecAction);
    assert_eq!(entries[1].declared_id, Some(99102));
    assert_eq!(entries[1].phase, 2);
    assert_eq!(reads.len(), 4);
    assert!(reads[1].requested_path.ends_with("nested/empty-fruit.conf"));
    assert!(reads[1].bytes.is_empty());
    assert!(
        reads[2]
            .requested_path
            .ends_with("nested/marker-fruit.conf")
    );
    assert_eq!(reads[2].bytes, b"SecMarker FRUIT_MARKER\n");
    assert_eq!(rules.rule_origin(99101).unwrap().line(), 1);

    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn inventories_retained_groups_not_markers_or_chain_members() {
    let rules = Engine
        .load("SecMarker START\nSecRule REQUEST_METHOD \"@streq GET\" \"id:11,phase:1,chain\"\nSecRule REQUEST_URI \"@contains /\" \"\"\nSecAction \"id:12,phase:2,pass\"")
        .unwrap();
    let inventory: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(inventory.len(), 2);
    assert_eq!(inventory[0].kind, EnrolledRuleKind::SecRule);
    assert_eq!(inventory[0].declared_id, Some(11));
    assert!(inventory[0].chained);
    assert_eq!(inventory[1].kind, EnrolledRuleKind::SecAction);
    assert_eq!(inventory[1].phase, 2);
    let fresh = Engine.load("SecRuleEngine On").unwrap();
    assert_eq!(fresh.enrolled_rules().count(), 0);
    assert_eq!(rules.enrolled_rules().count(), 2);
}

#[test]
fn standalone_action_without_id_is_retained_and_runs_with_native_zero_id_projection() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"phase:1,pass,log,msg:'fruit action',setvar:TX.fruit=pear\"\n").unwrap();
    let entries: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].kind, EnrolledRuleKind::SecAction);
    assert_eq!(
        entries[0].declared_id, None,
        "inventory distinguishes absence from explicit id:0"
    );
    let mut tx = rules.transaction(modsec::Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("fruit")
            .unwrap()
            .map(|v| String::from_utf8_lossy(v).into_owned())
            .as_deref(),
        Some("pear")
    );
    let messages = tx.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].rule_id, 0);
}

#[test]
fn standalone_action_id_validation_stays_distinct_from_sec_rule_requirements() {
    for actions in ["id", "id:", "id:apple"] {
        let source = format!("SecRuleEngine On\nSecAction \"phase:1,pass,{actions}\"\n");
        assert!(
            Engine.load(&source).is_err(),
            "SecAction {actions} must not mean absent ID"
        );
    }
    for source in [
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"phase:1,pass\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:0,phase:1,pass\"\n",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "SecRule still requires a nonzero declared ID"
        );
    }
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:0,phase:1,pass,log,msg:'explicit zero'\"\n")
        .unwrap();
    let entries: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(entries[0].declared_id, Some(0));
    let mut tx = rules.transaction(modsec::Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].rule_id, 0);
}
