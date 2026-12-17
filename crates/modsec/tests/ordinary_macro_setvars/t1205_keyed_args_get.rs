use modsec::{Engine, Request};

mod repeated_capture_effects;

const RULES: &str = include_str!("../../../../verification/evidence/T1179/keyed.conf");

fn run(uri: &[u8]) -> modsec::Transaction<'static, 'static> {
    // The compiled rules own their data, and this helper deliberately returns only
    // the transaction; all request data here is also owned by the transaction.
    let rules = Box::leak(Box::new(Engine.load(RULES).unwrap()));
    let uri = Box::leak(uri.to_vec().into_boxed_slice());
    let request = Box::leak(Box::new(Request::with_uri(b"GET", uri)));
    let mut tx = rules.transaction(*request);
    tx.process_request_headers().unwrap();
    tx
}

#[test]
fn keyed_repeated_query_traversal_trace_metadata_and_controls() {
    let tx = run(b"/fruit?fruit=pear&fruit=plum");
    assert_eq!(
        tx.tx_get("TX.trace").unwrap(),
        Some(b"|plum|pear".as_slice())
    );
    let keyed = tx.messages().iter().find(|m| m.rule_id == 117901).unwrap();
    assert_eq!(keyed.message.as_deref(), Some("direct ARGS_GET:fruit=pear"));
    assert_eq!(keyed.logdata.as_deref(), Some("direct ARGS_GET:fruit=pear"));
    assert_eq!(
        tx.readback(b"ARGS_GET:fruit")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| v.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"plum".as_slice(), b"pear"]
    );
    assert_eq!(
        tx.readback(b"ARGS_GET")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| v.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"pear".as_slice(), b"plum"]
    );

    let swapped = run(b"/fruit?fruit=plum&berry=lime&fruit=pear");
    assert_eq!(
        swapped.tx_get("TX.trace").unwrap(),
        Some(b"|pear|plum".as_slice())
    );
    let keyed = swapped
        .messages()
        .iter()
        .find(|m| m.rule_id == 117901)
        .unwrap();
    assert_eq!(keyed.message.as_deref(), Some("direct ARGS_GET:fruit=plum"));
    assert_eq!(
        swapped.readback(b"ARGS_GET:berry").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"lime"
    );

    let singleton = run(b"/fruit?fruit=pear");
    assert_eq!(
        singleton.tx_get("TX.trace").unwrap(),
        Some(b"|pear".as_slice())
    );
    let missing = run(b"/fruit?berry=lime");
    assert_eq!(missing.tx_get("TX.trace").unwrap(), None);
    assert_eq!(missing.readback(b"ARGS_GET:fruit").unwrap(), Some(vec![]));
    let fresh = run(b"/fruit?fruit=lime");
    assert_eq!(fresh.tx_get("TX.trace").unwrap(), Some(b"|lime".as_slice()));
}

#[test]
fn keyed_candidate_tx_order_is_shared_by_compiled_and_fallback_targets() {
    for target in ["ARGS_GET:fruit", "ARGS_GET:fruit|!ARGS_GET:skip"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@rx ^(pear|plum)$\" \"id:117903,phase:1,pass,log,msg:'keyed %{{MATCHED_VAR}}',setvar:TX.trace=%{{TX.trace}}|%{{MATCHED_VAR}}\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/?fruit=pear&fruit=plum&skip=apple",
        ));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("trace").unwrap(),
            Some(b"|plum|pear".as_slice()),
            "{target}"
        );
        assert_eq!(
            tx.messages()
                .iter()
                .find(|message| message.rule_id == 117903)
                .unwrap()
                .message
                .as_deref(),
            Some("keyed pear"),
            "{target}"
        );
    }
}
