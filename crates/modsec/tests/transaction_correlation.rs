use modsec::{Engine, Request};

#[test]
fn generated_correlation_is_owned_and_isolated() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule UNIQUE_ID \"@rx .+\" \"id:8101,phase:1,pass,msg:'uid=%{UNIQUE_ID}'\"\n"
        ))
        .unwrap();
    let method = String::from("GET");
    let mut apple = rules
        .transaction_with_correlation(Request::new(method.as_str()))
        .unwrap();
    let mut pear = rules
        .transaction_with_correlation(Request::new("POST"))
        .unwrap();
    assert_eq!(apple.unique_id(), None);
    assert_eq!(pear.unique_id(), None);
    let apple_id = apple.correlation_id().unwrap().to_vec();
    let pear_id = pear.correlation_id().unwrap().to_vec();
    assert_ne!(apple_id, pear_id);
    assert_eq!(
        apple.readback(b"UNIQUE_ID").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        apple_id
    );
    assert_eq!(
        pear.readback(b"unique_id").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        pear_id
    );
    apple.process_request_headers().unwrap();
    pear.process_request_headers().unwrap();
    assert_eq!(apple.correlation_id(), Some(apple_id.as_slice()));
    assert_eq!(
        apple.messages()[0].message.as_deref(),
        Some(format!("uid={}", String::from_utf8_lossy(&apple_id)).as_str())
    );
    assert_eq!(
        pear.messages()[0].message.as_deref(),
        Some(format!("uid={}", String::from_utf8_lossy(&pear_id)).as_str())
    );
}

#[test]
fn explicit_and_effective_labels_win_including_empty() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let explicit = rules
        .transaction_with_correlation(Request::new("GET").with_unique_id(b""))
        .unwrap();
    assert_eq!(explicit.correlation_id(), Some(b"".as_slice()));
    let effective = rules
        .transaction_with_correlation(
            Request::new("GET")
                .with_unique_id(b"raw")
                .with_effective_unique_id(b"override"),
        )
        .unwrap();
    assert_eq!(effective.unique_id(), Some(b"override".as_slice()));
    assert_eq!(effective.correlation_id(), Some(b"override".as_slice()));
}

#[test]
fn legacy_creation_does_not_generate() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let transaction = rules.transaction(Request::new("GET"));
    assert_eq!(transaction.unique_id(), None);
    assert_eq!(transaction.correlation_id(), None);
}
