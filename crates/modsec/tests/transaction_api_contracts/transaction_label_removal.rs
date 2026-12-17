use modsec::{Engine, Request, state::StateError};

#[test]
fn host_removal_updates_later_rules_and_readback_without_leaking() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecRule TX.fruit \"@streq apple\" \"id:78201,phase:2,deny,status:451\"\n\
             SecRule TX.fruit \"@streq apple\" \"id:78202,phase:2,deny,status:452\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("Fruit", b"apple").unwrap();
    tx.tx_set("Citrus", b"lime").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.tx_remove("TX.Fruit").unwrap().as_deref(),
        Some(b"apple".as_slice())
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
    assert_eq!(tx.tx_get("citrus").unwrap(), Some(b"lime".as_slice()));
    assert_eq!(tx.readback(b"TX:fruit").unwrap(), None);
    assert_eq!(
        tx.readback(b"TX").unwrap().unwrap(),
        vec![modsec::VariableValue {
            key: Some(b"citrus".as_slice()),
            bytes: std::borrow::Cow::Borrowed(b"lime".as_slice()),
        }]
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );

    let mut other = rules.transaction(Request::new("GET"));
    other.tx_set("fruit", b"apple").unwrap();
    assert_eq!(other.tx_get("fruit").unwrap(), Some(b"apple".as_slice()));
}

#[test]
fn removal_distinguishes_empty_missing_and_rejects_invalid_names_atomically() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.tx_remove("missing").unwrap(), None);
    tx.tx_set("Fruit", b"").unwrap();
    assert_eq!(tx.tx_remove("TX.fruit").unwrap(), Some(Vec::new()));
    tx.tx_set("fruit", &[0xff, 0, b'x']).unwrap();
    assert!(matches!(
        tx.tx_remove("bad name"),
        Err(StateError::InvalidName(_))
    ));
    assert_eq!(tx.tx_get("FRUIT").unwrap(), Some(&[0xff, 0, b'x'][..]));
}
