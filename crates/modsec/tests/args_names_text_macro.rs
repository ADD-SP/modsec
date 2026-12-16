use modsec::{Engine, Header, Request};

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
    observed(b"/fruit?pear=1&plum=2&pear=3", "names=pear");
}

fn observed_form(uri: &'static [u8], body: &'static [u8], expected: &'static str) {
    let rules = Engine
        .load(include_str!("../../../verification/gaps/t1318/args-names-common.conf"))
        .unwrap();
    let headers = [Header {
        name: b"content-type",
        value: b"application/x-www-form-urlencoded",
    }];
    let request = Request::with_uri(b"POST", uri)
        .with_headers(&headers)
        .with_request_body(body);
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    // Form arguments are not available until phase 2; query arguments are.
    let header_expected = if uri.contains(&b'?') { "names=pear" } else { "names=" };
    assert_eq!(tx.messages()[0].message.as_deref(), Some(header_expected));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some(header_expected));
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages()[1].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some(expected));
    tx.process_logging().unwrap();
    assert_eq!(tx.messages()[2].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some(expected));
}

#[test]
fn retained_macro_with_form_names_and_query_precedence() {
    observed_form(b"/fruit", b"apple=1&melon=2", "names=apple");
    observed_form(b"/fruit?pear=1", b"apple=1&melon=2", "names=pear");
}

#[test]
fn empty_form_body_does_not_create_names() {
    observed_form(b"/fruit", b"", "names=");
}
