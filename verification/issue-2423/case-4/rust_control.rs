use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"phase:2,setvar:'tx.header_name_%{TX.0}=/%{TX.0}/',deny,t:lowercase,capture,id:500065,msg:'Illegal header [%{MATCHED_VAR}]',logdata:'Restricted header detected: %{MATCHED_VAR}',chain\"\n",
        "SecRule TX:/^header_name_/ \"@within /name1/restricted/name3/\" \"status:437\"\n",
    )).expect("fixture rules load");
    let headers = [
        Header { name: b"Host", value: b"localhost" },
        Header { name: b"Restricted", value: b"attack" },
        Header { name: b"Other", value: b"Value" },
        Header { name: b"Content-Length", value: b"0" },
    ];
    let request = Request::with_uri(b"GET", b"/").with_headers(&headers);
    let mut tx = rules.transaction(request);
    println!("headers={:?}", tx.process_request_headers());
    println!("body={:?}", tx.process_request_body());
    println!("expected=437/rule-500065");
}
