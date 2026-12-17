use modsec::{Engine, Header, Outcome, Request, RequestVariables};

const CASES: &str = include_str!("../../../../verification/evidence/full-request-order/cases.tsv");
const RULES: &str = include_str!("../../../../verification/evidence/full-request-order/rules.conf");
const NATIVE: &str =
    include_str!("../../../../verification/evidence/full-request-order/native.txt");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn ordinary_aggregate_order_matches_released_reference() {
    let rules = Engine.load(RULES).unwrap();
    let mut observed = String::new();
    for line in CASES.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let (label, body) = (fields[0], fields[1].as_bytes());
        let headers: Vec<_> = fields[2]
            .split('|')
            .filter(|header| !header.is_empty())
            .map(|header| {
                let (name, value) = header.split_once(':').unwrap();
                Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }
            })
            .collect();
        let request = Request::with_uri(b"POST", b"/garden")
            .with_protocol(b"1.1")
            .with_headers(&headers)
            .with_request_body(body);
        let collection_before = RequestVariables::resolve(&request, b"REQUEST_HEADERS").unwrap();
        let selection_before = RequestVariables::request_header(&request, b"X-Flower");
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(b"".as_slice()));
        assert_eq!(tx.tx_get("saved1").unwrap(), Some(b"".as_slice()));
        let early = tx.messages().to_vec();
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let aggregate = tx.tx_get("saved0").unwrap().unwrap().to_vec();
        assert_eq!(
            tx.tx_get("saved1").unwrap(),
            Some(aggregate.len().to_string().as_bytes())
        );
        assert!(aggregate.ends_with(body));
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(aggregate.as_slice()));
        assert_eq!(&tx.messages()[..early.len()], early.as_slice());
        assert_eq!(tx.request_headers().as_ptr(), headers.as_ptr());
        assert_eq!(tx.request_body().unwrap().as_ptr(), body.as_ptr());
        assert_eq!(tx.request_body(), Some(body));
        for (actual, supplied) in tx.request_headers().iter().zip(&headers) {
            assert_eq!(actual.name.as_ptr(), supplied.name.as_ptr());
            assert_eq!(actual.value.as_ptr(), supplied.value.as_ptr());
        }
        assert_eq!(
            RequestVariables::resolve(&request, b"REQUEST_HEADERS").unwrap(),
            collection_before
        );
        assert_eq!(
            RequestVariables::request_header(&request, b"X-Flower"),
            selection_before
        );
        assert!(tx.set_request_body(b"iris").is_err());
        assert_eq!(tx.messages().len(), 9);
        for message in tx.messages() {
            observed.push_str(&format!(
                "{label} {} {}\n",
                message.rule_id,
                hex(message.logdata.as_deref().unwrap().as_bytes())
            ));
        }
    }
    // Retain all observations before the differential assertion, including on
    // the original failing revision. Only synthetic garden bytes are printed.
    print!("{observed}");
    assert_eq!(observed, NATIVE);
}
