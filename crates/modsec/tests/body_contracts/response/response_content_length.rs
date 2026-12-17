use modsec::{Engine, Header, Outcome, Request};

fn engine(access: bool, phase: u8, length: usize) -> modsec::RuleSet {
    Engine.load(&format!("SecRuleEngine On\nSecResponseBodyAccess {}\nSecRule RESPONSE_CONTENT_LENGTH \"@streq {length}\" \"id:53711,phase:{phase},deny,status:451\"\n", if access { "On" } else { "Off" })).unwrap()
}

#[test]
fn length_tracks_inspected_body_not_content_length_header() {
    let rules = engine(true, 4, 5);
    let headers = [Header {
        name: b"Content-Length",
        value: b"999",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(b"fruit"),
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 53711
        }
    );
}

#[test]
fn empty_and_selected_absent_bodies_have_zero_length() {
    let rules = engine(true, 4, 0);
    let mut empty = rules.transaction(Request::new("GET").with_response_body(b""));
    assert_eq!(
        empty.process_response_body().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 53711
        }
    );
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_body().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 53711
        }
    );
}

#[test]
fn body_access_off_hides_length_and_phase_three_never_sees_it() {
    let rules = engine(false, 4, 5);
    let mut disabled = rules.transaction(Request::new("GET").with_response_body(b"fruit"));
    assert_eq!(disabled.process_response_body().unwrap(), Outcome::Continue);
    let headers_rule = engine(true, 3, 0);
    let mut tx = headers_rule.transaction(Request::new("GET").with_response_body(b""));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn unavailable_phase_five_content_length_macro_is_empty() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecResponseBodyAccess Off\nSecAction \"id:53712,phase:5,pass,log,msg:'LEN=<%{RESPONSE_CONTENT_LENGTH}>',logdata:'DATA=[%{RESPONSE_CONTENT_LENGTH}]'\"\n",
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    let msg = tx.messages().iter().find(|m| m.rule_id == 53712).unwrap();
    assert_eq!(msg.message.as_deref(), Some("LEN=<>"));
    assert_eq!(msg.logdata.as_deref(), Some("DATA=[]"));
}

#[test]
fn selected_absent_response_length_is_zero_in_phase_five() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_CONTENT_LENGTH \"@streq 0\" \"id:53713,phase:5,pass,log,msg:'ZERO',logdata:'LEN=[%{RESPONSE_CONTENT_LENGTH}]'\"\nSecAction \"id:53714,phase:5,pass,log,msg:'FINAL=[%{RESPONSE_CONTENT_LENGTH}]',logdata:'LEN=[%{RESPONSE_CONTENT_LENGTH}]'\"",
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_headers(&[modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }])
    .unwrap();
    tx.attach_response_status(200).unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(tx.response_body(), None);
    assert_eq!(tx.retained_response_body(), None);
    tx.process_logging().unwrap();
    let messages = tx.messages();
    let zero = messages.iter().find(|m| m.rule_id == 53713).unwrap();
    assert_eq!(zero.message.as_deref(), Some("ZERO"));
    assert_eq!(zero.logdata.as_deref(), Some("LEN=[0]"));
    let final_msg = messages.iter().find(|m| m.rule_id == 53714).unwrap();
    assert_eq!(final_msg.message.as_deref(), Some("FINAL=[0]"));
    assert_eq!(final_msg.logdata.as_deref(), Some("LEN=[0]"));
}

#[test]
fn selected_absent_phase_five_length_is_zero_for_fresh_204_but_unselected_is_unavailable() {
    let selected = Engine.load(
        "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_CONTENT_LENGTH \"@streq 0\" \"id:53715,phase:5,pass,log,msg:'ZERO',logdata:'LEN=[%{RESPONSE_CONTENT_LENGTH}]'\"\nSecAction \"id:53716,phase:5,pass,log,msg:'FINAL=[%{RESPONSE_CONTENT_LENGTH}]',logdata:'LEN=[%{RESPONSE_CONTENT_LENGTH}]'\"",
    ).unwrap();
    let mut tx = selected.transaction(Request::new("GET"));
    tx.attach_response_headers(&[Header {
        name: b"Content-Type",
        value: b"text/plain",
    }])
    .unwrap();
    tx.attach_response_status(204).unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(
        tx.response_body(),
        None,
        "no host response body was supplied"
    );
    assert_eq!(tx.retained_response_body(), None);
    tx.process_logging().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 53715));
    assert_eq!(
        tx.messages()
            .iter()
            .find(|m| m.rule_id == 53716)
            .unwrap()
            .message
            .as_deref(),
        Some("FINAL=[0]")
    );

    let unselected = Engine.load(
        "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecAction \"id:53717,phase:5,pass,log,msg:'FINAL=[%{RESPONSE_CONTENT_LENGTH}]',logdata:'LEN=[%{RESPONSE_CONTENT_LENGTH}]'\"",
    ).unwrap();
    let mut tx = unselected.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"application/json",
    }]));
    tx.attach_response_status(200).unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    let msg = tx.messages().iter().find(|m| m.rule_id == 53717).unwrap();
    assert_eq!(msg.message.as_deref(), Some("FINAL=[]"));
    assert_eq!(msg.logdata.as_deref(), Some("LEN=[]"));
}
