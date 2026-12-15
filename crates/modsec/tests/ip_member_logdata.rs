use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = r#"SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_HEADERS:X-Fruit-Key "@rx ^(melon|plum)$" "id:929001,phase:1,pass,nolog,setvar:ip.%{MATCHED_VAR}=ripe"
SecRule REQUEST_URI "@streq /read" "id:929003,phase:1,pass,logdata:%{IP:melon}|%{IP.melon}|%{IP:plum}"
"#;

#[test]
fn ip_member_macro_in_logdata_reads_store_across_fresh_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let headers = [Header {
        name: b"X-Fruit-Key",
        value: b"melon",
    }];
    let mut writer = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);

    let mut read = rules.transaction(Request::with_uri(b"GET", b"/read"));
    assert_eq!(read.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(read.messages()[0].logdata.as_deref(), Some("ripe|ripe|"));
}
