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
        "SecRule &MULTIPART_NAME \"@eq 0\" \"id:218000,phase:1,setvar:tx.pre_body_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME \"@eq 4\" \"id:218001,phase:2,setvar:tx.name_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:apple \"@eq 2\" \"id:218002,phase:2,setvar:tx.apple_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:plum \"@eq 0\" \"id:218003,phase:2,setvar:tx.absent_count=%{MATCHED_VAR}\"\n",
        "SecRule &MULTIPART_NAME:banana \"@eq 1\" \"id:218004,phase:2,setvar:tx.empty_part_count=%{MATCHED_VAR}\"\n",
        "SecRule TX:apple_count \"@streq 2\" \"id:218005,phase:3,setvar:tx.keyed_readback=ok\"\n",
        "SecRule TX:absent_count \"@streq 0\" \"id:218006,phase:3,setvar:tx.absent_readback=ok\"\n",
        "SecRule TX:pre_body_count \"@streq 0\" \"id:218008,phase:3,setvar:tx.pre_body_readback=ok\"\n",
        "SecRule ARGS_POST:apple \"@streq peach\" \"id:218011,phase:3,deny,status:405\"\n",
        "SecRule ARGS_POST:missing \"@rx .*\" \"id:218012,phase:3,deny,status:408\"\n",
        "SecRule MULTIPART_NAME:apple \"@streq apple\" \"id:218009,phase:3,deny,status:406\"\n",
        "SecRule MULTIPART_NAME:missing \"@rx .*\" \"id:218010,phase:3,deny,status:407\"\n",
        "SecRule TX:name_count \"@streq 4\" \"id:218007,phase:3,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(BODY));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 218011
        }
    );

    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
}
