use modsec::{Engine, Header, Request};

fn observed(uri: &'static [u8], expected: &'static str) {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/t1318/args-names-common.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", uri));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages()[1].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some(expected));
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
        .load(include_str!(
            "../../../../verification/gaps/t1318/args-names-common.conf"
        ))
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
    let header_expected = if uri.contains(&b'?') {
        "names=pear"
    } else {
        "names="
    };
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

#[test]
fn whole_collection_macro_assignment_is_visible_to_later_rule_and_reused_ruleset_isolated() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:138111,phase:1,pass,nolog,setvar:TX.first=%{ArGs_NaMeS}\"\nSecRule TX.first \"@streq plum\" \"id:138112,phase:1,pass,log,msg:'read=%{TX.first}'\"\n")
        .unwrap();
    for uri in [b"/fruit?plum=1".as_slice(), b"/fruit?plum=1&pear=2"] {
        let mut tx = rules.transaction(Request::with_uri(b"POST", uri));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.first").unwrap(), Some(b"plum".as_slice()));
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("read=plum"));
    }
    let mut absent = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
    absent.process_request_headers().unwrap();
    assert_eq!(absent.tx_get("TX.first").unwrap(), Some(b"".as_slice()));
    assert!(absent.messages().is_empty());
}
