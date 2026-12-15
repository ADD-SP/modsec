use modsec::{Engine, Header, Outcome, Request};

fn request(body: &'static [u8]) -> Request<'static> {
    Request::new("POST")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=fruit",
        }])
        .with_request_body(body)
}

const BODY: &[u8] = b"--fruit\r\nContent-Disposition: form-data; name=\"apple\"\r\n\r\npeach\r\n--fruit\r\nContent-Disposition: form-data; name=\"banana\"\r\n\r\n\r\n--fruit\r\nContent-Disposition: form-data; name=\"apple\"\r\n\r\npear\r\n--fruit\r\nContent-Disposition: form-data; name=\"cherry\"\r\n\r\nplum\r\n--fruit--\r\n";

#[test]
fn multipart_names_match_field_names_not_values_and_survive_later_phases() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &MULTIPART_NAME \"@eq 4\" \"id:218001,phase:2,setvar:tx.name_count=%{MATCHED_VAR}\"\n",
        "SecRule TX:name_count \"@streq 4\" \"id:218007,phase:3,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(BODY));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 218007
        }
    );

    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.request_id().is_empty(), false);
}
