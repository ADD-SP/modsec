use modsec::{Engine, Outcome, Request};

const RULES: &str = include_str!("../fixtures.rules");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine;
    let rules = engine.load(RULES)?;
    for (method, uri) in [
        (b"GET".as_slice(), b"/fruit/apple".as_slice()),
        (b"GET", b"/fruit/pear"),
        (b"GET", b"/fruit/apple"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        let outcome = tx.process_request_headers()?;
        println!(
            "uri={}: outcome={outcome:?}; messages={}",
            String::from_utf8_lossy(uri),
            tx.messages().len()
        );
    }
    assert_eq!(
        rules
            .transaction(Request::with_uri(b"GET", b"/fruit/pear"))
            .process_request_headers()?,
        Outcome::Deny {
            status: 403,
            rule_id: 6501
        }
    );
    assert!(engine.load("SecRuleEngine InvalidMode").is_err());
    println!("reject-control=load-error; transaction=not-created");
    Ok(())
}
