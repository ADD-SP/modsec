use modsec::{Engine, Header, Outcome, Request, RequestBodyAttachError, TransactionError};

include!("../../../../verification/gaps/TEXT-FORM-PROJECTION-001/fixtures.rs");
const NATIVE: &str =
    include_str!("../../../../verification/gaps/TEXT-FORM-PROJECTION-001/native.raw");

#[test]
fn text_fields_match_native_counts_names_values_and_later_phase_logs() {
    let rules = Engine.load(RULES).unwrap();
    for (name, body) in CASES {
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: b"multipart/form-data; boundary=garden",
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/garden")
                .with_headers(&headers)
                .with_request_body(body.as_bytes()),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let before = tx
            .readback(b"ARGS_POST")
            .unwrap()
            .unwrap()
            .into_iter()
            .map(|v| (v.key.unwrap().to_vec(), v.bytes.into_owned()))
            .collect::<Vec<_>>();
        let expected: Vec<(&[u8], &[u8])> = match *name {
            "single" => vec![(b"mint", b"green")],
            "several" => vec![(b"mint", b"green"), (b"rose", b"pink")],
            "empty" => vec![(b"mint", b"")],
            "repeated" => vec![(b"mint", b"green"), (b"mint", b"fresh"), (b"rose", b"pink")],
            _ => unreachable!(),
        };
        assert_eq!(
            before,
            expected
                .iter()
                .map(|(k, v)| (k.to_vec(), v.to_vec()))
                .collect::<Vec<_>>(),
            "{name}"
        );
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        for family in [b"ARGS_POST_NAMES".as_slice(), b"ARGS_NAMES"] {
            let names = tx
                .readback(family)
                .unwrap()
                .unwrap()
                .into_iter()
                .map(|v| v.bytes.into_owned())
                .collect::<Vec<_>>();
            assert_eq!(
                names,
                expected.iter().map(|(k, _)| k.to_vec()).collect::<Vec<_>>(),
                "{name}: {family:?}"
            );
        }
        let section = NATIVE
            .split(&format!("CASE {name} "))
            .nth(1)
            .unwrap()
            .split("\nCASE ")
            .next()
            .unwrap();
        assert!(section.contains("HEADERS 1\nAPPEND 1\nBODY 1\nRESPONSE_HEADERS 1\nINTERVENTION 0 status=200 disruptive=0"));
        let expected_logs = section
            .lines()
            .filter_map(|line| line.strip_prefix("MESSAGE "))
            .collect::<Vec<_>>();
        let actual_logs = tx
            .messages()
            .iter()
            .map(|m| m.message.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(actual_logs, expected_logs, "{name}");
    }
}

#[test]
fn deferred_text_input_errors_preserve_phase_availability_and_isolation() {
    let rules = Engine.load(RULES).unwrap();
    let body = CASES[0].1.as_bytes();
    let length = body.len().to_string();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=garden",
        },
        Header {
            name: b"Content-Length",
            value: length.as_bytes(),
        },
    ];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
    assert!(matches!(
        tx.set_request_body(body),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(tx.request_body(), None);
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .all(|m| m.message.as_deref().unwrap().ends_with("count=0 first="))
    );
    tx.set_request_body(body).unwrap();
    assert!(matches!(
        tx.set_request_body(body),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("p3 ARGS_POST:mint count=1 first=green"))
    );
    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    fresh.process_response_headers().unwrap();
    assert_eq!(fresh.messages().len(), 24);
    assert!(
        fresh
            .messages()
            .iter()
            .all(|m| m.message.as_deref().unwrap().ends_with("count=0 first="))
    );
}
