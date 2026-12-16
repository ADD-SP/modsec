use modsec::{Engine, Request};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn level_four_records_actual_phase_three_and_four_evaluator_results() {
    let directory = std::env::temp_dir().join(format!(
        "modsec-debug-response-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let log = directory.join("debug.log");
    let rules = Engine.load(&format!("SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_HEADERS:Content-Type \"@streq fruit/apple\" \"id:51911,phase:3,pass,log\"\nSecRule RESPONSE_BODY \"@streq apple\" \"id:51912,phase:4,pass,log\"\n", log.display())).unwrap();
    for (content_type, body) in [
        (b"fruit/apple".as_slice(), b"apple".as_slice()),
        (b"fruit/pear", b"pear"),
    ] {
        let headers = [modsec::Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&headers)
                .with_response_body(body),
        );
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
    }
    let output = fs::read_to_string(&log).unwrap();
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:true"));
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:false"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:true"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:false"));
    assert_eq!(
        output.matches("rule_evaluated:phase:3:rule:51911:").count(),
        2
    );
    assert_eq!(
        output.matches("rule_evaluated:phase:4:rule:51912:").count(),
        2
    );
    fs::remove_dir_all(directory).unwrap();
}
