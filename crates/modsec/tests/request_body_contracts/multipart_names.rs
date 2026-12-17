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

#[test]
fn enabled_text_names_are_already_available_through_host_argument_bytes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n",
            "SecRule &MULTIPART_NAME \"@ge 0\" \"id:255780,phase:3,pass,log,msg:'names=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    for body in [Some(BODY), None, Some(BODY)] {
        let mut tx = rules.transaction(body.map_or_else(|| Request::new("GET"), request));
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        for phase in [2, 3, 5] {
            if phase == 3 {
                assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            }
            if phase == 5 {
                assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            }
            if body.is_some() {
                let args = tx.request_body_arguments().unwrap();
                let pairs: Vec<_> = args
                    .iter()
                    .map(|arg| (arg.name.as_bytes(), arg.value.as_bytes()))
                    .collect();
                assert_eq!(
                    pairs,
                    vec![
                        (b"apple".as_slice(), b"peach".as_slice()),
                        (b"banana", b""),
                        (b"apple", b"pear"),
                        (b"cherry", b"plum"),
                    ]
                );
                assert_eq!(
                    args.iter()
                        .filter(|a| a.name.as_bytes() == b"apple")
                        .count(),
                    2
                );
                assert_eq!(
                    args.iter()
                        .filter(|a| a.name.as_bytes() == b"absent")
                        .count(),
                    0
                );
                assert!(tx.request_body_argument_part_headers(1).is_some());
                assert!(tx.request_body_argument_part_headers(args.len()).is_none());
            } else {
                assert!(tx.request_body_arguments().is_none());
                assert!(tx.request_body_argument_part_headers(0).is_none());
            }
        }
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(if body.is_some() { "names=4" } else { "names=0" })
        );
    }
}
