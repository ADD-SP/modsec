use modsec::{Engine, Request};

#[test]
fn retained_text_macro_projects_first_name_at_each_request_phase() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:138101,phase:1,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\nSecAction \"id:138102,phase:2,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\nSecAction \"id:138105,phase:5,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit?z=last&a=first&z=again"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("names=z"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("names=z"));
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages()[1].message.as_deref(), Some("names=z"));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("names=z"));
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.messages()[2].message.as_deref(), Some("names=z"));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("names=z"));
}

#[test]
fn retained_text_macro_is_empty_without_arguments() {
    let rules = Engine.load("SecAction \"id:138111,phase:1,pass,log,msg:'[%{ARGS_NAMES}]',logdata:'[%{ARGS_NAMES}]'\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("[]"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("[]"));
}
