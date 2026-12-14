use modsec::Engine;

#[test]
fn storage_and_status_directives_load_without_side_effects() {
    for config in [
        "SecTmpDir /tmp/inert/\nSecDataDir /tmp/inert/\nSecStatusEngine On\nSecAuditEngine Off\nSecRuleEngine On\n",
        "SecTmpDir \"/tmp/path with spaces\"\nSecDataDir \"./data dir\"\nSecStatusEngine Detailed\nSecAuditEngine Off\nSecRuleEngine On\n",
    ] {
        assert!(Engine.load(config).is_ok(), "{config}");
    }
}

#[test]
fn storage_and_status_directives_reject_missing_operands() {
    for config in ["SecTmpDir\n", "SecDataDir\n", "SecStatusEngine\n"] {
        assert!(Engine.load(config).is_err(), "accepted {config:?}");
    }
}
