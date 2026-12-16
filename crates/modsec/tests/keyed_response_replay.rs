use modsec::{Engine, Header, Outcome, Request};

fn run<'a>(headers: &'a [Header<'a>], lowercase: bool) -> modsec::Transaction<'static, 'a> {
    let transform = if lowercase { "t:lowercase," } else { "" };
    let rules = Box::leak(Box::new(Engine.load(&format!(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:976500,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.trace=seed,setvar:TX.label=none,setvar:TX.val=none\"\n",
        "SecRule RESPONSE_HEADERS:X-Basket|RESPONSE_HEADERS:X-Peach \"@rx ^(plum|pear)$\" \"id:976501,phase:3,{transform}pass,log,msg:'candidate name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',logdata:'direct name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',setvar:TX.hits=+1,setvar:TX.trace=%{{TX.trace}}/%{{MATCHED_VAR_NAME}},setvar:TX.label=%{{MATCHED_VAR_NAME}},setvar:TX.val=%{{MATCHED_VAR}}\"\n",
        "SecAction \"id:976503,phase:5,pass,log,msg:'phase5 hits=%{{TX.hits}} trace=%{{TX.trace}} label=%{{TX.label}} val=%{{TX.val}}'\"\n",
        "SecRule TX:hits \"@eq 4\" \"id:976514,phase:5,pass,log,msg:'phase5-reader-4'\"\n"
    ), transform = transform)).unwrap()));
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
    let basket_selectors = [
        "seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach",
        "seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-pEACH",
    ];
    let peach_selectors = [
        "seed/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket",
        "seed/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET",
    ];

    // The selector order is independent of the order in which the physical
    // headers were supplied. Native v3.0.17 groups candidates by selector.
    for (headers, reverse_physical) in [(&basket_first[..], false), (&reverse_input[..], true)] {
        let tx = run(headers, false);
        let expected = if reverse_physical {
            basket_selectors[1]
        } else {
            basket_selectors[0]
        };
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
        assert_eq!(tx.tx_get("trace").unwrap(), Some(expected.as_bytes()));
        let final_name = if reverse_physical {
            "RESPONSE_HEADERS:x-pEACH"
        } else {
            "RESPONSE_HEADERS:X-Peach"
        };
        assert_eq!(tx.tx_get("label").unwrap(), Some(final_name.as_bytes()));
        assert_eq!(tx.tx_get("val").unwrap(), Some(b"pear".as_slice()));
        let direct_name = if reverse_physical {
            "RESPONSE_HEADERS:x-pEACH"
        } else {
            "RESPONSE_HEADERS:X-Peach"
        };
        assert_candidate_message(&tx, direct_name, "pear");
        assert_phase5_readback(&tx, final_name, "pear");

        let tx = run_with_selector_order(headers, false, true);
        let expected = if reverse_physical {
            peach_selectors[1]
        } else {
            peach_selectors[0]
        };
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
        assert_eq!(tx.tx_get("trace").unwrap(), Some(expected.as_bytes()));
        let final_name = if reverse_physical {
            "RESPONSE_HEADERS:x-bASKET"
        } else {
            "RESPONSE_HEADERS:X-Basket"
        };
        assert_eq!(tx.tx_get("label").unwrap(), Some(final_name.as_bytes()));
        assert_eq!(tx.tx_get("val").unwrap(), Some(b"plum".as_slice()));
        let direct_name = if reverse_physical {
            "RESPONSE_HEADERS:x-bASKET"
        } else {
            "RESPONSE_HEADERS:X-Basket"
        };
        assert_candidate_message(&tx, direct_name, "plum");
        assert_phase5_readback(&tx, final_name, "plum");
    }
    let tx = run(&basket_first, true);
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
    assert!(
        tx.messages()
            .iter()
            .filter(|m| m.rule_id == 976501)
            .any(|m| {
                m.message
                    .as_deref()
                    .unwrap_or_default()
                    .contains(&format!("name={name} value={value}"))
                    && m.logdata
                        .as_deref()
                        .unwrap_or_default()
                        .contains(&format!("direct name={name} value={value}"))
            }),
        "candidate name/value association mismatch"
    );
}

fn run_with_selector_order<'a>(
    headers: &'a [Header<'a>],
    lowercase: bool,
    reverse: bool,
) -> modsec::Transaction<'static, 'a> {
    if !reverse {
        return run(headers, lowercase);
    }
    let transform = if lowercase { "t:lowercase," } else { "" };
    let rules = Box::leak(Box::new(Engine.load(&format!(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:976500,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.trace=seed,setvar:TX.label=none,setvar:TX.val=none\"\n",
        "SecRule RESPONSE_HEADERS:X-Peach|RESPONSE_HEADERS:X-Basket \"@rx ^(plum|pear)$\" \"id:976501,phase:3,{transform}pass,log,msg:'candidate name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',logdata:'direct name=%{{MATCHED_VAR_NAME}} value=%{{MATCHED_VAR}}',setvar:TX.hits=+1,setvar:TX.trace=%{{TX.trace}}/%{{MATCHED_VAR_NAME}},setvar:TX.label=%{{MATCHED_VAR_NAME}},setvar:TX.val=%{{MATCHED_VAR}}\"\n",
        "SecAction \"id:976503,phase:5,pass,log,msg:'phase5 hits=%{{TX.hits}} trace=%{{TX.trace}} label=%{{TX.label}} val=%{{TX.val}}'\"\n",
        "SecRule TX:hits \"@eq 4\" \"id:976514,phase:5,pass,log,msg:'phase5-reader-4'\"\n"
    ), transform = transform)).unwrap()));
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    tx
}
