use modsec::Engine;

#[test]
fn storage_and_status_directives_load_without_side_effects() {
    for config in [
        "SecTmpDir /tmp/inert/\nSecDataDir /tmp/inert/\nSecStatusEngine On\nSecAuditEngine Off\nSecRuleEngine On\n",
        "SecTmpDir \"/tmp/path with spaces\"\nSecDataDir \"./data dir\"\nSecStatusEngine Off\nSecAuditEngine Off\nSecRuleEngine On\n",
    ] {
        assert!(Engine.load(config).is_ok(), "{config}");
    }
}

#[test]
fn storage_and_status_directives_reject_invalid_operands() {
    for config in [
        "SecTmpDir\n", "SecTmpDir /tmp/a /tmp/b\n", "SecTmpDir \"\"\n",
        "SecDataDir\n", "SecDataDir ./data ./other\n", "SecDataDir \"\"\n",
        "SecStatusEngine Maybe\n", "SecStatusEngine On extra\n",
    ] {
        assert!(Engine.load(config).is_err(), "accepted {config:?}");
    }
}
