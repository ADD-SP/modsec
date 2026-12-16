use modsec::{Engine, Header, Outcome, Request};

struct Values {
    hits: Option<Vec<u8>>,
    label: Option<Vec<u8>>,
    two: Option<Vec<u8>>,
    three: Option<Vec<u8>>,
}

fn run(headers: &[Header<'_>]) -> Values {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/RESPONSE-CANDIDATE-TX-001/rules.conf"
        ))
        .unwrap();
    let request = Request::new("GET").with_response_headers(headers);
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    Values {
        hits: tx.tx_get("hits").unwrap().map(<[u8]>::to_vec),
        label: tx.tx_get("label").unwrap().map(<[u8]>::to_vec),
        two: tx.tx_get("two").unwrap().map(<[u8]>::to_vec),
        three: tx.tx_get("three").unwrap().map(<[u8]>::to_vec),
    }
}

#[test]
fn ordinary_unkeyed_response_candidates_apply_tx_effect_per_match() {
    let two = [
        Header {
            name: b"X-Fruit",
            value: b"ripe",
        },
        Header {
            name: b"x-fruit",
            value: b"ripe",
        },
    ];
    assert_eq!(run(&two).hits.as_deref(), Some(b"2".as_slice()));
    assert_eq!(run(&two).two.as_deref(), Some(b"seen".as_slice()));
    assert_eq!(run(&two).three, None);
    assert_eq!(
        run(&two).label.as_deref(),
        Some(b"RESPONSE_HEADERS:x-fruit".as_slice())
    );
    let three = [
        two[0],
        two[1],
        Header {
            name: b"X-Other",
            value: b"ripe",
        },
    ];
    assert_eq!(run(&three).hits.as_deref(), Some(b"3".as_slice()));
    assert_eq!(run(&three).two, None);
    assert_eq!(run(&three).three.as_deref(), Some(b"seen".as_slice()));
    assert_eq!(
        run(&three).label.as_deref(),
        Some(b"RESPONSE_HEADERS:X-Other".as_slice())
    );
    let reversed = [two[1], two[0]];
    assert_eq!(run(&reversed).hits.as_deref(), Some(b"2".as_slice()));
    assert_eq!(
        run(&reversed).label.as_deref(),
        Some(b"RESPONSE_HEADERS:X-Fruit".as_slice())
    );
    let miss = [Header {
        name: b"X-Fruit",
        value: b"green",
    }];
    assert_eq!(run(&miss).hits, None);
    let one = [Header {
        name: b"X-Fruit",
        value: b"ripe",
    }];
    assert_eq!(run(&one).hits.as_deref(), Some(b"1".as_slice()));
    let interleaved = [
        two[0],
        Header {
            name: b"X-Other",
            value: b"ripe",
        },
        two[1],
    ];
    assert_eq!(run(&interleaved).hits.as_deref(), Some(b"3".as_slice()));
    assert_eq!(run(&two).hits.as_deref(), Some(b"2".as_slice()));
}
