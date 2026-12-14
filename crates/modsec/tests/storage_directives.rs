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

#[test]
fn storage_and_status_directives_reject_malformed_quoted_operands() {
    // The v3.0.17 public parser rejects unterminated quotes and trailing
    // non-whitespace after a quoted operand for each of these directives.
    for config in [
        "SecTmpDir \"unterminated\n",
        "SecTmpDir \"/tmp/inert\"junk\n",
        "SecDataDir \"unterminated\n",
        "SecDataDir \"/tmp/inert\"junk\n",
        "SecStatusEngine \"unterminated\n",
        "SecStatusEngine \"Detailed\"junk\n",
    ] {
        assert!(Engine.load(config).is_err(), "accepted {config:?}");
    }
}
