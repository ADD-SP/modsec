use modsec::{Engine, Outcome, Request};

#[test]
fn published_standalone_uri_capture_rounds() {
    check_rounds(
        include_str!("../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/rules.conf"),
        &[
            ("/orchard?fruit=PAPAYA", &["PAPAYA", "papaya"]),
            ("/orchard?fruit=papaya", &["papaya"]),
            ("/ORCHARD?fruit=Papaya", &["papaya"]),
            ("/orchard?fruit=PEAR", &[]),
            ("/orchard", &[]),
            ("/orchard?fruit=PAPAYA", &["PAPAYA", "papaya"]),
            ("/ORCHARD?fruit=papaya", &["papaya", "papaya"]),
            ("/market?fruit=APRICOT", &[]),
            ("/market?fruit=apricot", &[]),
            ("/MARKET?fruit=Apricot", &[]),
        ],
    );
}

fn check_rounds(source: &str, cases: &[(&str, &[&str])]) {
    let rules = Engine.load(source).unwrap();
    for (uri, rounds) in cases {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let mut expected: Vec<_> = rounds.iter().map(|fruit| format!("solo={fruit}")).collect();
        let count = if rounds.is_empty() {
            String::new()
        } else {
            rounds.len().to_string()
        };
        expected.push(format!(
            "count={count};capture={}",
            rounds.last().unwrap_or(&"")
        ));
        let actual: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| m.message.clone().unwrap_or_default())
            .collect();
        println!("{uri}: {actual:?}");
        assert_eq!(actual, expected, "{uri}");
        assert_eq!(
            tx.tx_get("solocount").unwrap(),
            (!rounds.is_empty()).then_some(count.as_bytes())
        );
        assert_eq!(
            tx.tx_get("1").unwrap(),
            rounds.last().map(|fruit| fruit.as_bytes())
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected.len());
    }
}

#[test]
fn standalone_uri_rounds_return_to_prior_spelling_and_skip_identity() {
    check_rounds(
        include_str!("../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/apricot.conf"),
        &[
            ("/orchard?fruit=PAPAYA", &[]),
            ("/orchard?fruit=papaya", &[]),
            ("/ORCHARD?fruit=Papaya", &[]),
            ("/orchard?fruit=PEAR", &[]),
            ("/orchard", &[]),
            ("/orchard?fruit=PAPAYA", &[]),
            ("/ORCHARD?fruit=papaya", &[]),
            (
                "/market?fruit=APRICOT",
                &["APRICOT", "apricot", "APRICOT", "apricot"],
            ),
            ("/market?fruit=apricot", &["apricot", "APRICOT", "apricot"]),
            ("/MARKET?fruit=Apricot", &["apricot", "APRICOT", "apricot"]),
        ],
    );
}

#[test]
fn ordinary_single_final_uri_round_is_unchanged() {
    check_rounds(
        include_str!("../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/single.conf"),
        &[
            ("/orchard?fruit=PAPAYA", &["papaya"]),
            ("/orchard?fruit=papaya", &["papaya"]),
            ("/ORCHARD?fruit=Papaya", &["papaya"]),
            ("/orchard?fruit=PEAR", &[]),
            ("/orchard", &[]),
            ("/orchard?fruit=PAPAYA", &["papaya"]),
            ("/ORCHARD?fruit=papaya", &["papaya"]),
            ("/market?fruit=APRICOT", &[]),
            ("/market?fruit=apricot", &[]),
            ("/MARKET?fruit=Apricot", &[]),
        ],
    );
}

#[test]
fn standalone_uri_string_rounds_without_capture() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/string.conf"
        ))
        .unwrap();
    for (uri, count) in
        include_str!("../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/uris.txt")
            .lines()
            .zip([3, 2, 3, 3, 0, 3, 3, 3, 2, 3])
    {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let mut expected: Vec<_> = (1..=count).map(|n| format!("n={n}")).collect();
        let count = if count == 0 {
            String::new()
        } else {
            count.to_string()
        };
        expected.push(format!("count={count}"));
        let actual: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| m.message.clone().unwrap_or_default())
            .collect();
        println!("{uri}: {actual:?}");
        assert_eq!(actual, expected, "{uri}");
        assert_eq!(tx.tx_get("1").unwrap(), None);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected.len());
    }
}

#[test]
fn standalone_uri_rounds_reject_unknown_transformation() {
    let source =
        include_str!("../../../../verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001/rules.conf");
    assert!(
        Engine
            .load(&source.replace("t:lowercase", "t:unknownFruitTransformation"))
            .is_err()
    );
}
