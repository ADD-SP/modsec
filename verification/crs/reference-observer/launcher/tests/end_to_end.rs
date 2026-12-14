use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

fn run(config_text: &str, input: &str) -> String {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("observer-{}-{nonce}.conf", std::process::id()));
    fs::write(&path, config_text).expect("write inert test config");
    let mut child = Command::new(env!("OBSERVER_BIN"))
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start source-built observer");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write cases");
    let output = child.wait_with_output().expect("wait for observer");
    let _ = fs::remove_file(path);
    assert!(
        output.status.success(),
        "observer status {:?}, stdout: {}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("observer JSON output")
}

const RULES: &str = "SecRule REQUEST_HEADERS:X-Flag \"@streq yes\" \"id:12345,phase:1,pass,log,msg:'request match'\"\nSecRule RESPONSE_HEADERS:X-Reply \"@streq yes\" \"id:12346,phase:3,pass,log,msg:'response match'\"\n";
fn tx(id: &str, headers: &str, response_headers: &str) -> String {
    format!(
        r#"{{"stage_id":"{id}","client_ip":[49,50,55,46,48,46,48,46,49],"client_port":12345,"server_ip":[49,50,55,46,48,46,48,46,49],"server_port":80,"method":[71,69,84],"uri":[47],"version":[49,46,49],"protocol":[104,116,116,112],"status":200,"request_headers":{headers},"request_body":[],"response_headers":{response_headers},"response_body":[]}}"#
    )
}

#[test]
fn ordered_group_preserves_stage_identity_and_distinct_log_outcomes() {
    let input = format!(
        "{{\"id\":\"case-A\",\"transactions\":[{},{}]}}\n",
        tx(
            "case-A#stage-7",
            "[[[88,45,70,108,97,103],[110,111]],[ [88,45,70,108,97,103],[121,101,115] ] ]",
            "[[[88,45,82,101,112,108,121],[110,111]]]"
        ),
        tx(
            "case-A#stage-8",
            "[[[88,45,70,108,97,103],[110,111]]]",
            "[[[88,45,82,101,112,108,121],[121,101,115]]]"
        )
    );
    let out = run(RULES, &input);
    assert!(out.contains("\"stage_id\":\"case-A#stage-7\""), "{out}");
    assert!(out.contains("\"stage_id\":\"case-A#stage-8\""), "{out}");
    let first = out.find("\"index\":0").unwrap();
    let second = out.find("\"index\":1").unwrap();
    assert!(first < second, "stage order changed: {out}");
    let request_match = out
        .find("request match")
        .expect("request rule matched duplicate header");
    let response_match = out
        .find("response match")
        .expect("response rule matched response header");
    assert!(
        request_match < second && response_match > second,
        "request/response outcomes associated with wrong stages: {out}"
    );
}

#[test]
fn malformed_fields_and_untrusted_config_are_not_silent_successes() {
    let malformed = run(RULES, "{\"transactions\":[{}]}\n");
    assert!(
        malformed.contains("missing transaction field"),
        "{malformed}"
    );
    let late_error = format!(
        "{{\"transactions\":[{},{{}}]}}\n",
        tx("valid-first", "[]", "[]")
    );
    let error_line = run(RULES, &late_error);
    assert!(
        error_line.starts_with("{\"v\":1,\"error\":"),
        "{error_line}"
    );
    assert!(
        !error_line.contains("\"transactions\":"),
        "partial output leaked: {error_line}"
    );
    let mismatch = run(
        RULES,
        "{\"id\":\"bad\",\"rules\":\"SecAction id:9\",\"transactions\":[]}\n",
    );
    assert!(mismatch.contains("unsupported_config"), "{mismatch}");
    let bad_header = format!(
        "{{\"transactions\":[{}]}}\n",
        tx("s", "[[[88],[300]] ]", "[]")
    );
    assert!(run(RULES, &bad_header).contains("non-u8"));
}

#[test]
fn missing_rules_resource_is_reported_as_load_error_and_valid_rules_load() {
    let missing_resource = concat!(
        "SecRuleEngine On\n",
        "Include /tmp/modsec-observer-test-absent-rules-9f043da7.conf\n"
    );
    let input = "{\"id\":\"rules-load\",\"transactions\":[]}\n";
    let missing = run(missing_resource, input);
    assert!(
        missing.starts_with("{\"v\":1,\"error\":"),
        "missing rules must not be reported as success: {missing}"
    );
    assert!(
        missing.contains("reference rejected rules input"),
        "expected a rule-loading diagnostic: {missing}"
    );

    let valid = run(RULES, input);
    assert!(
        valid.contains("\"transactions\":[]"),
        "valid inline rules should load and yield successful empty result: {valid}"
    );
    assert!(
        !valid.contains("\"error\""),
        "valid resource was unexpectedly rejected: {valid}"
    );
}

#[test]
fn disruptive_request_intervention_stops_response_phase_but_control_continues() {
    let rules = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Stop \"@streq yes\" \"id:12350,phase:1,deny,status:403,log,msg:'request denied'\"\nSecRule RESPONSE_HEADERS:X-Reply \"@streq yes\" \"id:12351,phase:3,pass,log,msg:'response-only marker'\"\n";
    let input = format!(
        "{{\"id\":\"intervention\",\"transactions\":[{},{}]}}\n",
        tx(
            "disrupted",
            "[[[88,45,83,116,111,112],[121,101,115]]]",
            "[[[88,45,82,101,112,108,121],[121,101,115]]]"
        ),
        tx(
            "control",
            "[[[88,45,83,116,111,112],[110,111]]]",
            "[[[88,45,82,101,112,108,121],[121,101,115]]]"
        )
    );
    let out = run(rules, &input);
    let denied = out.split("\"index\":1").next().expect("first stage");
    assert!(denied.contains("\"stage_id\":\"disrupted\""), "{out}");
    assert!(denied.contains("\"phase\":\"request_headers\""), "{out}");
    assert!(denied.contains("\"disruptive\":true"), "{out}");
    assert!(!denied.contains("response-only marker"), "{out}");
    assert!(!denied.contains("\"response_headers\""), "{out}");
    let control = out.split("\"index\":1").nth(1).expect("control stage");
    assert!(control.contains("\"stage_id\":\"control\""), "{out}");
    assert!(control.contains("response-only marker"), "{out}");
    assert!(control.contains("\"present\":false"), "{out}");
}
