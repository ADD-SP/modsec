use modsec::{Engine, Header, Outcome, Request};

fn run<'a>(
    headers: &'a [Header<'a>],
    lowercase: bool,
    peach_first: bool,
) -> modsec::Transaction<'static, 'a> {
    let transform = if lowercase { "t:lowercase," } else { "" };
    let selectors = if peach_first {
        "RESPONSE_HEADERS:X-Peach|RESPONSE_HEADERS:X-Basket"
    } else {
        "RESPONSE_HEADERS:X-Basket|RESPONSE_HEADERS:X-Peach"
    };
    let rules = Box::leak(Box::new(Engine.load(&format!(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:976500,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.trace=seed,setvar:TX.label=none,setvar:TX.val=none\"\n",
        "SecRule {selectors} \"@rx ^(plum|pear)$\" \"id:976501,phase:3,{transform}pass,log,msg:'candidate name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',logdata:'direct name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',setvar:TX.hits=+1,setvar:TX.trace=%{{TX.trace}}/%{{MATCHED_VAR_NAME}},setvar:TX.label=%{{MATCHED_VAR_NAME}},setvar:TX.val=%{{MATCHED_VAR}}\"\n",
        "SecAction \"id:976503,phase:5,pass,log,msg:'phase5 hits=%{{TX.hits}} trace=%{{TX.trace}} label=%{{TX.label}} val=%{{TX.val}}'\"\n",
        "SecRule TX:hits \"@eq 4\" \"id:976514,phase:5,pass,log,msg:'phase5-reader-4'\"\n"
    ), selectors = selectors, transform = transform)).unwrap()));
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    tx
}

#[test]
fn keyed_response_value_pairs_follow_selector_and_physical_candidate_order() {
    let basket_first = [
        Header {
            name: b"X-Basket",
            value: b"plum",
        },
        Header {
            name: b"x-bASKET",
            value: b"plum",
        },
        Header {
            name: b"X-Peach",
            value: b"pear",
        },
        Header {
            name: b"x-pEACH",
            value: b"pear",
        },
    ];
    let reverse_input = basket_first.iter().rev().cloned().collect::<Vec<_>>();
    // Expectations below follow the checked-in v3.0.17 fixture outcomes:
    // candidate replay order changes with physical orientation, independently
    // of selector order. Do not infer reversed-input results from reversed selectors.
    // Expected native traces are indexed only by physical header orientation.
    // Selector order is represented by the separate `basket|peach` and
    // `peach|basket` executions below; never derive one from the other.
    // Each row is an observed physical-fixture outcome, not inferred by
    // reversing either the input or the selectors. The same two header arrays
    // are tested under both selector lists.
    for (headers, reverse_physical) in [(&basket_first[..], false), (&reverse_input[..], true)] {
        for (peach_first, expected_trace, expected_last, direct_name, direct_value) in [
            (
                false,
                if reverse_physical {
                    "seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-pEACH"
                } else {
                    "seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach"
                },
                if reverse_physical {
                    "RESPONSE_HEADERS:x-pEACH"
                } else {
                    "RESPONSE_HEADERS:X-Peach"
                },
                if reverse_physical {
                    "RESPONSE_HEADERS:x-pEACH"
                } else {
                    "RESPONSE_HEADERS:X-Peach"
                },
                "pear",
            ),
            (
                true,
                if reverse_physical {
                    "seed/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET"
                } else {
                    "seed/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket"
                },
                if reverse_physical {
                    "RESPONSE_HEADERS:x-bASKET"
                } else {
                    "RESPONSE_HEADERS:X-Basket"
                },
                if reverse_physical {
                    "RESPONSE_HEADERS:x-bASKET"
                } else {
                    "RESPONSE_HEADERS:X-Basket"
                },
                "plum",
            ),
        ] {
            let tx = run(headers, false, peach_first);
            assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
            assert_eq!(tx.tx_get("trace").unwrap(), Some(expected_trace.as_bytes()));
            assert_eq!(tx.tx_get("label").unwrap(), Some(expected_last.as_bytes()));
            assert_eq!(tx.tx_get("val").unwrap(), Some(direct_value.as_bytes()));
            assert_candidate_message(&tx, direct_name, direct_value);
            assert_phase5_readback(&tx, expected_last, direct_value);
        }
    }
    let tx = run(&basket_first, true, false);
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
}

fn assert_phase5_readback(tx: &modsec::Transaction<'static, '_>, name: &str, value: &str) {
    assert!(
        tx.messages().iter().any(|message| {
            message.rule_id == 976503
                && message
                    .message
                    .as_deref()
                    .is_some_and(|message| message.contains(&format!("label={name} val={value}")))
        }),
        "phase-5 TX label/value readback mismatch"
    );
    assert!(
        tx.messages()
            .iter()
            .any(|message| { message.message.as_deref() == Some("phase5-reader-4") })
    );
}

fn assert_candidate_message(tx: &modsec::Transaction<'static, '_>, name: &str, value: &str) {
    let mut candidates = tx.messages().iter().filter(|m| m.rule_id == 976501);
    let candidate = candidates
        .next()
        .expect("candidate rule must emit a message");
    assert!(
        candidates.next().is_none(),
        "candidate rule emits once per rule"
    );
    assert_eq!(
        candidate.message.as_deref(),
        Some(format!("candidate name={name} value={value}").as_str()),
        "direct retained MATCHED_VAR_NAME/VALUE mismatch"
    );
    assert_eq!(
        candidate.logdata.as_deref(),
        Some(format!("direct name={name} value={value}").as_str()),
        "direct retained name/value data mismatch"
    );
}
