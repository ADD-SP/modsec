use modsec::{Engine, Outcome, Request, ResponseAttachmentError};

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

#[test]
fn scalar_response_readback_is_phase_independent_and_preserves_bytes() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let protocol = [0xff, 0x00, b'2'];
    let tx = rules.transaction(
        Request::new("GET")
            .with_response_status(200)
            .with_response_protocol(&protocol),
    );
    let status = tx.readback(b"response_status").unwrap().unwrap();
    assert_eq!(status[0].key, None);
    assert_eq!(status[0].bytes.as_ref(), b"200");
    let actual = tx.readback(b"RESPONSE_PROTOCOL").unwrap().unwrap();
    assert_eq!(actual[0].bytes.as_ref(), &protocol);
    assert!(matches!(actual[0].bytes, std::borrow::Cow::Borrowed(_)));

    let empty = rules.transaction(Request::new("GET").with_response_protocol(b""));
    assert_eq!(
        empty.readback(b"RESPONSE_PROTOCOL").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    let absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.readback(b"RESPONSE_STATUS").unwrap(), None);
    assert_eq!(absent.readback(b"RESPONSE_PROTOCOL").unwrap(), None);
    assert!(absent.readback(b"STATUS").is_err());
}

#[test]
fn host_status_revision_is_after_phase_three_and_visible_to_phase_four() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecRule RESPONSE_STATUS \"@eq 200\" \"id:49403,phase:3,pass\"\n",
            "SecRule RESPONSE_STATUS \"@eq 202\" \"id:49404,phase:4,deny,status:453\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_status(200));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.response_status(), Some(200));
    assert_eq!(tx.update_response_status(202), Ok(()));
    assert_eq!(tx.response_status(), Some(202));
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 49404
        }
    );
    assert_eq!(
        tx.update_response_status(204),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    );
    assert_eq!(tx.response_status(), Some(202));
}

#[test]
fn host_status_revision_fails_atomically_outside_lifecycle_or_range() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut before_phase_three = rules.transaction(Request::new("GET").with_response_status(200));
    assert_eq!(
        before_phase_three.update_response_status(202),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    );
    assert_eq!(before_phase_three.response_status(), Some(200));
    let mut no_prior_status = rules.transaction(Request::new("GET"));
    no_prior_status.process_response_headers().unwrap();
    assert_eq!(no_prior_status.update_response_status(202), Ok(()));
    assert_eq!(no_prior_status.response_status(), Some(202));

    let mut tx = rules.transaction(Request::new("GET").with_response_status(200));
    tx.process_response_headers().unwrap();
    assert_eq!(
        tx.update_response_status(99),
        Err(ResponseAttachmentError::InvalidStatus)
    );
    assert_eq!(tx.response_status(), Some(200));
    tx.process_logging().unwrap();
    assert_eq!(
        tx.update_response_status(202),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    );
    assert_eq!(tx.response_status(), Some(200));
}
