use modsec::{Engine, Header, Outcome, Request};

fn body(label: &str) -> Vec<u8> {
    format!(
        "--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"apricot.txt\"\r\nContent-Type: text/plain\r\n\r\n{label}\r\n--fruit--\r\n"
    ).into_bytes()
}

#[test]
fn ordinary_file_metadata_survives_body_and_later_readback_without_reading_files() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule &FILES:fruit \"@eq 0\" \"id:250900,phase:1,pass,log,msg:'before metadata'\"\n",
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250901,phase:2,pass,log,msg:'fruit metadata'\"\n",
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250902,phase:3,pass,log,msg:'later metadata'\"\n",
        "SecAction \"id:250903,phase:3,pass,log,msg:'readback',logdata:'file=%{FILES.fruit};missing=%{FILES.missing};name=%{FILES_NAMES};size=%{FILES_SIZES.fruit}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    for label in ["plum", ""] {
        let bytes = body(label);
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit")
                .with_headers(&headers)
                .with_request_body(&bytes),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        println!("label={label:?} body_messages={}", tx.messages().len());
        assert_eq!(tx.messages().len(), 2, "body metadata match");
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 4, "later metadata match and readback");
        assert_eq!(tx.message_text_bytes(1), Some(b"fruit metadata".as_slice()));
        assert_eq!(tx.message_text_bytes(2), Some(b"later metadata".as_slice()));
        assert_eq!(
            tx.message_logdata_bytes(3),
            Some(format!("file=apricot.txt;missing=;name=fruit;size={}", label.len()).as_bytes()),
        );
    }
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    fresh.process_response_headers().unwrap();
    assert_eq!(fresh.messages().len(), 2);
    assert_eq!(
        fresh.message_logdata_bytes(1),
        Some(b"file=;missing=;name=;size=".as_slice())
    );
}

#[test]
fn ordinary_text_field_does_not_become_file_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule &FILES \"@eq 0\" \"id:250910,phase:2,pass,log,msg:'no file metadata'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers).with_request_body(
        b"--fruit\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\nplum\r\n--fruit--\r\n",
    ));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
}
