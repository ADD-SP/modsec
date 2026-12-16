use modsec::{Engine, Request};

fn observed(uri: &'static [u8], expected: &'static str) {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:138101,phase:1,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\nSecAction \"id:138102,phase:2,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\nSecAction \"id:138105,phase:5,pass,log,msg:'names=%{ARGS_NAMES}',logdata:'names=%{ARGS_NAMES}'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", uri));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages()[1].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some(expected));
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.messages()[2].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some(expected));
}

#[test]
fn retained_macro_tracks_first_name_for_empty_ordered_and_duplicate_queries() {
    observed(b"/fruit", "names=");
    observed(b"/fruit?plum=1", "names=plum");
    observed(b"/fruit?plum=1&pear=2", "names=plum");
    observed(b"/fruit?pear=2&plum=1", "names=pear");
    observed(b"/fruit?plum=1&plum=2", "names=plum");
}
