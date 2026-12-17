use modsec::{Engine, Header, Outcome, Request};

const RULES: &str =
    include_str!("../../../../verification/reference-regression/header-candidate-count.rules");
type RecordedMessage = (u64, Option<String>, Option<String>);

fn run(
    rules: &modsec::RuleSet,
    a: Option<&[u8]>,
    b: Option<&[u8]>,
) -> (Option<Vec<u8>>, Vec<RecordedMessage>) {
    let headers: Vec<_> = [
        a.map(|value| Header {
            name: b"X-Fruit-A",
            value,
        }),
        b.map(|value| Header {
            name: b"X-Fruit-B",
            value,
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let value = tx.tx_get("TX.fruit_count").unwrap().map(<[u8]>::to_vec);
    let messages = tx
        .messages()
        .iter()
        .map(|message| {
            (
                message.rule_id,
                message.message.clone(),
                message.logdata.clone(),
            )
        })
        .collect();
    (value, messages)
}

#[test]
fn standalone_unkeyed_header_applies_counter_once_per_successful_candidate() {
    let rules = Engine.load(RULES).unwrap();
    let pear = Some(&b"pear"[..]);
    let apple = Some(&b"apple"[..]);
    assert_eq!(run(&rules, pear, None).0, Some(b"1".to_vec()));
    assert_eq!(run(&rules, None, pear).0, Some(b"1".to_vec()));
    let (both, messages) = run(&rules, pear, pear);
    assert_eq!(both, Some(b"2".to_vec()));
    assert_eq!(messages.iter().filter(|(id, _, _)| *id == 4611).count(), 1);
    assert!(
        messages
            .iter()
            .any(|(id, _, data)| *id == 4613 && data.as_deref() == Some("reader=2"))
    );
    assert_eq!(run(&rules, apple, apple).0, None);
    // A new transaction starts without the prior transaction's TX state.
    assert_eq!(run(&rules, apple, pear).0, Some(b"1".to_vec()));
}
