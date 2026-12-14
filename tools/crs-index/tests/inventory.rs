use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn synthetic_metadata_inventory_is_deterministic_and_payload_free() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let root = std::env::temp_dir().join(format!("crs-index-{nonce}"));
    let cases = root.join("cases");
    fs::create_dir_all(&cases).unwrap();
    let content = "rule_id: 42\ntests:\n  - test_id: case-A\n    desc: private description\n    stages:\n      - input:\n          method: POST\n          data: PRIVATE_PAYLOAD\n        output:\n          status: 403\n";
    fs::write(cases.join("b.yaml"), content).unwrap();
    fs::write(cases.join("a.yaml"), "# comment-only file\n").unwrap();
    fs::write(cases.join("c.yaml"), "metadata: true\n").unwrap();
    fs::write(cases.join("d.yaml"), "rule_id: 70\ntests:\n  - test_id: first\n    stages: []\n---\nrule_id: 71\ntests:\n  - test_id: second\n    stages: []\n").unwrap();
    let result = Command::new(std::env::var("CARGO_BIN_EXE_crs-index").unwrap())
        .arg(&cases)
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.find("a.yaml").unwrap() < output.find("b.yaml").unwrap());
    assert!(output.contains("case_file") && output.contains("non_case"));
    assert!(output.contains("input_fields") && output.contains("output_fields"));
    assert!(output.contains("rule_id") && output.contains("case-A"));
    assert!(output.contains("document_ordinal\":0") && output.contains("document_ordinal\":1"));
    assert!(output.contains("first") && output.contains("second"));
    assert!(output.contains(
        "\"id\":\"first\",\"description_present\":false,\"stages\":[],\"rule_id\":\"70\""
    ));
    assert!(output.contains(
        "\"id\":\"second\",\"description_present\":false,\"stages\":[],\"rule_id\":\"71\""
    ));
    assert!(!output.contains("PRIVATE_PAYLOAD") && !output.contains("private description"));
    fs::remove_dir_all(root).unwrap();
}
