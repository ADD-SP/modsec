use modsec::{Engine, Outcome, Request};

#[test]
fn status_aliases_are_phase_visible_numeric_values() {
    for variable in ["STATUS", "STATUS_LINE"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {variable} \"@eq 204\" \"id:49401,phase:3,deny,status:451\"\n"
            ))
            .unwrap();

        // A staged response is not visible during request-header processing.
        let mut early = rules.transaction(Request::new("GET").with_response_status(204));
        assert_eq!(early.process_request_headers().unwrap(), Outcome::Continue);

        // Equal numeric status matches; a different status does not. The
        // status-line alias is the numeric code, not a fabricated reason phrase.
        let mut matching = rules.transaction(Request::new("GET").with_response_status(204));
        assert_eq!(
            matching.process_response_headers().unwrap(),
            Outcome::Deny {
                status: 451,
                rule_id: 49401,
            }
        );
        let mut miss = rules.transaction(Request::new("GET").with_response_status(200));
        assert_eq!(miss.process_response_headers().unwrap(), Outcome::Continue);

        // Omitted response status provides no value and does not match.
        let mut omitted = rules.transaction(Request::new("GET"));
        assert_eq!(
            omitted.process_response_headers().unwrap(),
            Outcome::Continue
        );
    }
}

#[test]
fn response_status_original_name_remains_supported() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_STATUS \"@eq 200\" \"id:49402,phase:3,deny,status:452\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_status(200));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 49402,
        }
    );
}
