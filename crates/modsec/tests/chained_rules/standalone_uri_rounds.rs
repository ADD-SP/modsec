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
