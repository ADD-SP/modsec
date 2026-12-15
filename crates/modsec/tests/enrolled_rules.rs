use modsec::{Engine, EnrolledRuleKind};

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
