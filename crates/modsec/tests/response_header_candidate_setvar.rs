use modsec::{Engine, Header, Outcome, Request};

fn run(headers: &[Header<'_>]) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule RESPONSE_HEADERS "@streq ripe" "id:92331,phase:3,pass,nolog,setvar:TX.hits=+1,setvar:TX.label=%{MATCHED_VAR_NAME}"# , "\n",
        r#"SecRule TX:hits "@streq 2" "id:92332,phase:3,pass,nolog,setvar:TX.two=seen"# , "\n",
        r#"SecRule TX:hits "@streq 3" "id:92333,phase:3,pass,nolog,setvar:TX.three=seen"# , "\n",
    )).unwrap();
    let request = Request::new("GET").with_response_headers(headers);
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    (
        tx.tx_get("hits").unwrap().map(<[u8]>::to_vec),
        tx.tx_get("label").unwrap().map(<[u8]>::to_vec),
    )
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
    assert_eq!(run(&two).0.as_deref(), Some(b"2".as_slice()));
    assert_eq!(
        run(&two).1.as_deref(),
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
    assert_eq!(run(&three).0.as_deref(), Some(b"3".as_slice()));
    assert_eq!(
        run(&three).1.as_deref(),
        Some(b"RESPONSE_HEADERS:X-Other".as_slice())
    );
    let reversed = [two[1], two[0]];
    assert_eq!(run(&reversed).0.as_deref(), Some(b"2".as_slice()));
    assert_eq!(
        run(&reversed).1.as_deref(),
        Some(b"RESPONSE_HEADERS:X-Fruit".as_slice())
    );
    let miss = [Header {
        name: b"X-Fruit",
        value: b"green",
    }];
    assert_eq!(run(&miss).0, None);
    let one = [Header {
        name: b"X-Fruit",
        value: b"ripe",
    }];
    assert_eq!(run(&one).0.as_deref(), Some(b"1".as_slice()));
}
