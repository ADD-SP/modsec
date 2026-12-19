use modsec::{Engine, Header, Outcome, Request};

const BODY: &[u8] = b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename=\"report.txt\"\r\nContent-Type: text/plain\r\n\r\ndata\r\n--f--\r\n";

fn request(body: &'static [u8]) -> Request<'static> {
    Request::new("POST")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=f",
        }])
        .with_request_body(body)
}

#[test]
fn multipart_filename_loads_and_resolves_bare_keyed_empty_and_missing() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &MULTIPART_FILENAME \"@eq 1\" \"id:304200,phase:2,pass\"\n",
            "SecRule &MULTIPART_FILENAME:upload \"@eq 1\" \"id:304204,phase:2,pass\"\n",
            "SecRule MULTIPART_FILENAME:upload \"@streq report.txt\" \"id:304205,phase:2,pass\"\n",
            "SecRule MULTIPART_FILENAME:upload \"@streq report.txt\" \"id:304206,phase:2,pass,msg:'%{MULTIPART_FILENAME:upload}'\"\n",
            "SecRule MULTIPART_FILENAME \"@streq report.txt\" \"id:304201,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(request(BODY));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 304201
        }
    );

    let empty = Engine
        .load(
            "SecRuleEngine On\nSecRule MULTIPART_FILENAME \"@rx .*\" \"id:304202,phase:2,pass\"\n",
        )
        .unwrap();
    let mut tx = empty.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);

    assert!(Engine.load("SecRuleEngine On\nSecRule UNKNOWN_MULTIPART_FILENAME \"@rx .*\" \"id:304203,phase:2,pass\"\n").is_err());
}

#[test]
fn multipart_filename_extended_charset_and_language_are_resolved_by_field() {
    let body = b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename*=utf-8'en'hello.txt\r\n\r\ndata\r\n--f--\r\n";
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_FILENAME_CHARSET:upload \"@streq utf-8\" \"id:304210,phase:2,pass\"\n",
        "SecRule MULTIPART_FILENAME_LANGUAGE:upload \"@streq en\" \"id:304211,phase:2,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 304211
        }
    );
}

#[test]
fn filename_charset_variable_projects_real_fields_and_omits_missing_parameters() {
    // Charset is reported from each parsed filename*, without validating that
    // the charset is known. Ordinary filename and filename* with an empty
    // language contribute no language value.
    let body = b"--f\r\nContent-Disposition: form-data; name=\"one\"; filename*=UTF-8'en'one.txt\r\n\r\nx\r\n--f\r\nContent-Disposition: form-data; name=\"two\"; filename*=f-8''two.txt\r\n\r\ny\r\n--f\r\nContent-Disposition: form-data; name=\"plain\"; filename=plain.txt\r\n\r\nz\r\n--f--\r\n";
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &MULTIPART_FILENAME_CHARSET \"@eq 2\" \"id:304219,phase:2,pass\"\n",
            "SecRule MULTIPART_FILENAME_CHARSET:one \"@streq UTF-8\" \"id:304220,phase:2,pass\"\n",
            "SecRule MULTIPART_FILENAME_CHARSET:two \"@streq f-8\" \"id:304221,phase:2,pass\"\n",
            "SecRule &MULTIPART_FILENAME_LANGUAGE \"@eq 1\" \"id:304222,phase:2,pass\"\n",
            "SecRule MULTIPART_FILENAME_LANGUAGE:one \"@streq en\" \"id:304223,phase:2,deny,status:403\"\n",
         ))
        .unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 304223
        }
    );

    // The positive selector above denies, so exercise each negative selector
    // in its own transaction to prove both are reached and remain absent.
    for (rule, id) in [
        (
            "SecRule MULTIPART_FILENAME_LANGUAGE:two \"@rx .+\" \"id:304224,phase:2,deny,status:404\"\n",
            304224,
        ),
        (
            "SecRule MULTIPART_FILENAME_CHARSET:plain \"@rx .+\" \"id:304225,phase:2,deny,status:405\"\n",
            304225,
        ),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\n{rule}")).unwrap();
        let mut tx = rules.transaction(request(body));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "rule {id}"
        );
    }
}

#[test]
fn official_charset_case_one_accepts_plain_filename_without_charset() {
    // Exact request body and target behavior from the official v3.0.17
    // variable-MULTIPART_FILENAME_CHARSET.json#1 fixture. A plain filename
    // does not produce MULTIPART_FILENAME_CHARSET; the first chain member
    // therefore prevents the deny rule from firing.
    let body = b"----------------------------756b6d74fa1a8ee2\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\ntest\r\n----------------------------756b6d74fa1a8ee2\r\nContent-Disposition: form-data; name=\"filedata\"; filename=\"03CB1664.txt\"\r\nContent-Type: text/plain\r\n\r\nThis is a very small test file..\r\n----------------------------756b6d74fa1a8ee2--\r\n";
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &MULTIPART_FILENAME_CHARSET \"@gt 0\"\"id:1,phase:2,deny,t:none,chain\"\n",
            "SecRule MULTIPART_FILENAME_CHARSET \"!@within utf-8,iso-8859-1,us-ascii\" \"t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"multipart/form-data; boundary=--------------------------756b6d74fa1a8ee2",
            }])
            .with_request_body(body),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn filename_parameters_only_come_from_parsed_part_headers() {
    let body = b"--f\r\nContent-Disposition: form-data; name=\"upload\"\r\n\r\nContent-Disposition: form-data; name=\"fake\"; filename*=fake'xx'bad\r\n--f\r\nContent-Disposition: form-data; name=\"upload\"; filename*=utf-8'en'file.txt\r\n\r\nx\r\n--f\r\nContent-Disposition: form-data; name=\"absent\"; filename*=broken\r\n\r\ny\r\n--f--\r\n";
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_FILENAME_CHARSET:fake \"@rx .+\" \"id:304212,phase:2,deny,status:403\"\n",
        "SecRule MULTIPART_FILENAME_CHARSET:absent \"@rx .+\" \"id:304213,phase:2,deny,status:403\"\n",
        "SecRule MULTIPART_FILENAME_CHARSET:upload \"@streq utf-8\" \"id:304214,phase:2,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 304214
        }
    );
}

#[test]
fn quoted_extended_filename_does_not_project_charset_or_language() {
    let body = b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename*=\"utf-8'en'quoted.txt\"\r\n\r\ndata\r\n--f--\r\n";
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_FILENAME_CHARSET:upload \"@rx .+\" \"id:304215,phase:2,deny,status:403\"\n",
        "SecRule MULTIPART_FILENAME_LANGUAGE:upload \"@rx .+\" \"id:304216,phase:2,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn malformed_extended_charset_token_does_not_project_charset_or_language() {
    // Native's charset scanner only admits MIME charset token characters;
    // the colon below terminates it before the required apostrophe.
    let body = b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename*=utf:8'en'quoted.txt\r\n\r\ndata\r\n--f--\r\n";
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_FILENAME_CHARSET:upload \"@rx .+\" \"id:304217,phase:2,deny,status:403\"\n",
        "SecRule MULTIPART_FILENAME_LANGUAGE:upload \"@rx .+\" \"id:304218,phase:2,deny,status:404\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn extended_filename_percent_decodes_and_omits_absent_language() {
    let body = b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename*=utf-8''hello%20x.txt\r\n\r\ndata\r\n--f--\r\n";
    let rules = Engine.load(concat!("SecRuleEngine On\n", "SecRule MULTIPART_FILENAME:upload \"@streq hello x.txt\" \"id:304220,phase:2,deny,status:403\"\n", "SecRule MULTIPART_FILENAME_LANGUAGE:upload \"@rx .*\" \"id:304221,phase:2,deny,status:404\"\n")).unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 304220
        }
    );
}

#[test]
fn spaced_ordinary_filename_is_visible_through_public_transaction_api() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule FILES:upload \"@streq leaf.txt\" \"id:304230,phase:2,deny,status:403\"\n")
        .unwrap();
    for (parameter, is_file) in [
        (b"filename=\"leaf.txt\"".as_slice(), true),
        (b"filename= \"leaf.txt\"", true),
        (b"filename=\t\"leaf.txt\"", true),
        (b"filename = \"leaf.txt\"", true),
        (b"filename=leaf.txt", false),
        (b"filename=\"", false),
        (b"filename", false),
    ] {
        let mut body = b"--b\r\nContent-Disposition: form-data; name=\"upload\"; ".to_vec();
        body.extend_from_slice(parameter);
        body.extend_from_slice(b"\r\n\r\npayload\r\n--b--\r\n");
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&[Header {
                    name: b"Content-Type",
                    value: b"multipart/form-data; boundary=b",
                }])
                .with_request_body(&body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            if is_file {
                Outcome::Deny {
                    status: 403,
                    rule_id: 304230,
                }
            } else {
                Outcome::Continue
            },
            "parameter {parameter:?}"
        );
    }
}

#[test]
fn ordinary_and_extended_filename_coexistence_preserves_existing_extended_behavior() {
    let body = b"--b\r\nContent-Disposition: form-data; name=\"upload\"; filename*=utf-8''extended.txt; filename=\"leaf.txt\"\r\n\r\npayload\r\n--b--\r\n";
    let rules = Engine
        .load("SecRuleEngine On\nSecRule FILES:upload \"@streq leaf.txt\" \"id:304231,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut tx = rules.transaction(request(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn malformed_extended_filename_does_not_fall_back_to_ordinary_filename_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &FILES:upload \"@eq 1\" \"id:304232,phase:2,deny,status:403\"\n",
            "SecRule FILES:upload \"@streq bad.txt\" \"id:304233,phase:2,deny,status:404\"\n",
        ))
        .unwrap();
    for extended in [
        b"UTF-8:caf%C3%A9.txt".as_slice(), // missing the charset/language delimiter
        b"UTF-8''caf%C3%A9%Q1.txt",        // malformed percent escape
    ] {
        let mut body =
            b"--f\r\nContent-Disposition: form-data; name=\"upload\"; filename=bad.txt; filename*="
                .to_vec();
        body.extend_from_slice(extended);
        body.extend_from_slice(b"\r\n\r\npayload\r\n--f--\r\n");
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&[Header {
                    name: b"Content-Type",
                    value: b"multipart/form-data; boundary=f",
                }])
                .with_request_body(&body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "{extended:?}"
        );
    }
}

