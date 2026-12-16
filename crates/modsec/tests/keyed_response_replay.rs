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
fn keyed_response_value_pairs_keep_name_value_association_and_later_reads() {
    let headers = [
        Header { name: b"X-Basket", value: b"plum" }, Header { name: b"x-bASKET", value: b"plum" },
        Header { name: b"X-Peach", value: b"pear" }, Header { name: b"x-pEACH", value: b"pear" },
    ];
    let reversed = headers.iter().rev().cloned().collect::<Vec<_>>();
    for (headers, expected, last_name, last_value) in [
        (&headers[..], "seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach", "RESPONSE_HEADERS:X-Peach", "pear"),
        (&reversed[..], "seed/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket", "RESPONSE_HEADERS:X-Basket", "plum"),
    ] {
        let tx = run(headers, false);
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
        assert_eq!(tx.tx_get("trace").unwrap(), Some(expected.as_bytes()));
        assert_eq!(tx.tx_get("label").unwrap(), Some(last_name.as_bytes()));
        assert_eq!(tx.tx_get("val").unwrap(), Some(last_value.as_bytes()));
        assert!(tx.messages().iter().filter(|m| m.rule_id == 976501).any(|m| {
            let expected = if m.message.as_deref().unwrap_or_default().contains("X-Basket") { "value=plum" } else { "value=pear" };
            m.message.as_deref().unwrap_or_default().contains(expected)
                && m.logdata.as_deref().unwrap_or_default().contains(expected)
        }), "candidate name/value association mismatch");
        assert!(tx.messages().iter().any(|m| m.message.as_deref() == Some("phase5-reader-4")));
    }
    let tx = run(&headers, true);
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"4".as_slice()));
}
