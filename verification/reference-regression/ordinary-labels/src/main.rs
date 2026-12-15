use modsec::{Engine, Header, Outcome, Request};
use std::fs;

const RULES_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures.rules");

fn read_rules(path: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(path)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules_text = read_rules(RULES_PATH)
        .map_err(|error| format!("FIXTURE_READ_ERROR path={RULES_PATH}: {error}"))?;
    let engine = Engine;
    let rules = engine.load(&rules_text)?;
    for (method, fruit) in [
        (b"GET".as_slice(), b"pear".as_slice()),
        (b"POST", b"pear"),
        (b"GET", b"pear"),
        (b"GET", b"apple"),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx =
            rules.transaction(Request::with_uri(method, b"/fruit/item").with_headers(&headers));
        let outcome = tx.process_request_headers()?;
        let messages = tx.messages();
        println!(
            "method={}: uri=/fruit/item fruit={:?} outcome={outcome:?} messages={}",
            String::from_utf8_lossy(method),
            String::from_utf8_lossy(fruit),
            messages.len()
        );
        for m in messages {
            println!(
                "  id={} msg={:?} data={:?} tags={:?}",
                m.rule_id, m.message, m.logdata, m.tags
            );
        }
        let matched = fruit == b"pear";
        assert_eq!(
            messages.len(),
            usize::from(matched),
            "message presence must distinguish pear from apple"
        );
        if matched {
            let m = &messages[0];
            assert_eq!(m.rule_id, 6501);
            assert_eq!(m.message.as_deref(), Some("fruit label"));
            assert_eq!(m.logdata.as_deref(), Some("fruit-data"));
            assert_eq!(m.tags, ["fruit:synthetic", "fruit:ordered"]);
            assert_eq!(outcome, Outcome::Continue, "pass action must not disrupt");
        } else {
            assert_eq!(outcome, Outcome::Continue);
        }
    }
    assert!(engine.load("SecRuleEngine InvalidMode").is_err());
    println!("reject-control=load-error; transaction=not-created");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_header_control_really_discriminates() {
        let rules_text = read_rules(RULES_PATH).unwrap();
        let rules = Engine.load(&rules_text).unwrap();
        for (fruit, expected_count) in [(b"pear".as_slice(), 1), (b"apple", 0)] {
            let headers = [Header {
                name: b"X-Fruit",
                value: fruit,
            }];
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", b"/fruit/item").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), expected_count);
            if expected_count == 1 {
                let m = &tx.messages()[0];
                assert_eq!(
                    (m.rule_id, m.message.as_deref(), m.logdata.as_deref()),
                    (6501, Some("fruit label"), Some("fruit-data"))
                );
                assert_eq!(m.tags, ["fruit:synthetic", "fruit:ordered"]);
            }
        }
    }

    #[test]
    fn missing_fixture_is_io_error_not_load_or_no_match() {
        let error = read_rules(concat!(env!("CARGO_MANIFEST_DIR"), "/missing.rules")).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    }
}
