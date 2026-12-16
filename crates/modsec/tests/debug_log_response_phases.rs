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
        (Some(b"fruit/apple".as_slice()), Some(b"apple".as_slice())),
        (Some(b"fruit/pear"), Some(b"pear")),
        (None, None),
    ] {
        let headers = content_type.map(|value| {
            [modsec::Header {
                name: b"Content-Type",
                value,
            }]
        });
        let request = Request::new("GET");
        let request = if let Some(headers) = headers.as_ref() {
            request.with_response_headers(headers)
        } else {
            request
        };
        let request = if let Some(body) = body {
            request.with_response_body(body)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        // Ordinary retained messages are independent of the diagnostic sink.
        assert_eq!(
            tx.messages().len(),
            if body == Some(b"apple".as_slice()) {
                2
            } else {
                0
            }
        );
    }
    let output = fs::read_to_string(&log).unwrap();
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:true"));
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:false"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:true"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:false"));
    for (transaction, matched) in [(1, "true"), (2, "false"), (3, "false")] {
        assert!(output.contains(&format!(
            "transaction:{transaction} rule_evaluated:phase:3:rule:51911:matched:{matched}"
        )));
        assert!(output.contains(&format!(
            "transaction:{transaction} rule_evaluated:phase:4:rule:51912:matched:{matched}"
        )));
    }
    assert_eq!(
        output.matches("rule_evaluated:phase:3:rule:51911:").count(),
        3
    );
    assert_eq!(
        output.matches("rule_evaluated:phase:4:rule:51912:").count(),
        3
    );
    fs::remove_dir_all(directory).unwrap();
}
