use modsec::{Engine, Header, Outcome, Request};
use std::fs;

const RULES_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures.rules");

fn read_rules(path: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(path)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let named_pair = args.get(1).map(String::as_str) == Some("--named-pair-kat");
    let path = if named_pair {
        args.get(2)
            .map(String::as_str)
            .ok_or("missing fixture path")?
    } else {
        RULES_PATH
    };
    let rules_text = read_rules(path)
        .map_err(|error| format!("FIXTURE_READ_ERROR path={RULES_PATH}: {error}"))?;
    if named_pair {
        println!(
            "READ binding=ordinary-labels/explicit-named-kat bytes={} bytes_hex={}",
            rules_text.len(),
            hex(rules_text.as_bytes())
        );
        let rules = Engine.load(&rules_text)?;
        let headers = [Header {
            name: b"X-Fruit",
            value: b"pear",
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit/item").with_headers(&headers));
        let result = tx.process_request_headers();
        println!("CALL transaction=post stage=request_headers state=called result={result:?}");
        let outcome = match &result {
            Ok(outcome) => outcome.clone(),
            Err(error) => {
                println!(
                    "KAT method=POST rust_result={result:?} host_effect=unavailable messages=0 id=0 msg= data= tags=,"
                );
                return Err(format!("{error:?}").into());
            }
        };
        let messages = tx.messages();
        let m = messages.iter().find(|message| message.rule_id == 6501);
        let (observed_outcome, host_effect, status) = match outcome {
            Outcome::Deny { status, .. } => ("Deny", "intervention", Some(status)),
            Outcome::Continue => ("Continue", "continue", None),
            _ => ("Other", "other", None),
        };
        println!(
            "KAT method=POST outcome={} rust_result={result:?} host_effect={}{} messages={} id={} msg={} data={} tags={}",
            observed_outcome,
            host_effect,
            status.map_or_else(String::new, |value| format!(" status={value}")),
            messages.len(),
            m.map_or(0, |m| m.rule_id),
            m.and_then(|m| m.message.as_deref()).unwrap_or(""),
            m.and_then(|m| m.logdata.as_deref()).unwrap_or(""),
            m.map_or_else(String::new, |m| m.tags.join(","))
        );
        let mut miss = rules.transaction(Request::with_uri(b"GET", b"/fruit/item"));
        let miss_result = miss.process_request_headers();
        println!(
            "CALL transaction=fresh_get stage=request_headers state=called result={miss_result:?}"
        );
        let miss_outcome = match &miss_result {
            Ok(outcome) => outcome.clone(),
            Err(error) => {
                println!(
                    "NONMATCH method=GET rust_result={miss_result:?} host_effect=unavailable messages=0"
                );
                return Err(format!("{error:?}").into());
            }
        };
        let miss_messages = miss.messages();
        let (host_effect, status) = match miss_outcome {
            Outcome::Deny { status, .. } => ("intervention", Some(status)),
            Outcome::Continue => ("continue", None),
            _ => ("other", None),
        };
        println!(
            "NONMATCH method=GET outcome={miss_outcome:?} rust_result={miss_result:?} host_effect={}{} messages={}",
            host_effect,
            status.map_or_else(String::new, |value| format!(" status={value}")),
            miss_messages.len()
        );
        return Ok(());
    }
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
        let matched = method == b"POST";
        assert_eq!(
            messages.len(),
            usize::from(matched),
            "message presence must distinguish POST from GET"
        );
        if matched {
            let m = &messages[0];
            assert_eq!(m.rule_id, 6501);
            assert_eq!(m.message.as_deref(), Some("fruit method"));
            assert_eq!(m.logdata.as_deref(), Some("method-data"));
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
    fn method_control_really_discriminates() {
        let rules_text = read_rules(RULES_PATH).unwrap();
        let rules = Engine.load(&rules_text).unwrap();
        for (method, expected_count) in [(b"POST".as_slice(), 1), (b"GET", 0)] {
            let headers = [Header {
                name: b"X-Fruit",
                value: b"pear",
            }];
            let mut tx =
                rules.transaction(Request::with_uri(method, b"/fruit/item").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), expected_count);
            if expected_count == 1 {
                let m = &tx.messages()[0];
                assert_eq!(
                    (m.rule_id, m.message.as_deref(), m.logdata.as_deref()),
                    (6501, Some("fruit method"), Some("method-data"))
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

    #[test]
    fn ordered_fresh_transactions_distinguish_match_miss_and_reuse() {
        let rules = Engine.load(&read_rules(RULES_PATH).unwrap()).unwrap();
        for (method, fruit, expected_id) in [
            (b"GET".as_slice(), b"pear".as_slice(), None),
            (b"POST", b"pear", Some(6501)),
            (b"GET", b"pear", None),
            (b"GET", b"apple", None),
        ] {
            let headers = [Header {
                name: b"X-Fruit",
                value: fruit,
            }];
            let mut tx =
                rules.transaction(Request::with_uri(method, b"/fruit/item").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let messages = tx.messages();
            assert_eq!(messages.len(), usize::from(expected_id.is_some()));
            if let Some(id) = expected_id {
                assert_eq!(messages[0].rule_id, id);
                assert_eq!(messages[0].tags, ["fruit:synthetic", "fruit:ordered"]);
            }
        }
    }

    #[test]
    fn byte_fields_and_repeated_headers_are_observed_without_utf8_coercion() {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_URI \"@streq /fruit/item\" \"id:6510,phase:1,pass,log,msg:'uri-observed'\"\n",
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:6511,phase:1,pass,log,msg:'header-observed'\"\n",
            ))
            .unwrap();
        let headers = [
            Header {
                name: b"X-Fruit",
                value: b"pear",
            },
            Header {
                name: b"X-Fruit",
                value: b"apple",
            },
        ];
        let mut tx = rules
            .transaction(Request::with_uri(b"POST", b"/fruit/item\xff").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert_eq!(messages.len(), 1, "only repeated-header value should match");
        assert_eq!(messages[0].rule_id, 6511);
        assert_eq!(messages[0].message.as_deref(), Some("header-observed"));

        // Positive control: changing only the URI makes its exact-match record observable.
        let mut uri_control =
            rules.transaction(Request::with_uri(b"POST", b"/fruit/item").with_headers(&headers));
        assert_eq!(
            uri_control.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(uri_control.messages().len(), 2);
        assert_eq!(uri_control.messages()[0].rule_id, 6510);

        // Altered repeated-header control: neither value is apple, so no header record.
        let pears = [
            Header {
                name: b"X-Fruit",
                value: b"pear",
            },
            Header {
                name: b"X-Fruit",
                value: b"pear",
            },
        ];
        let mut header_control =
            rules.transaction(Request::with_uri(b"POST", b"/fruit/item\xff").with_headers(&pears));
        assert_eq!(
            header_control.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert!(header_control.messages().is_empty());
    }

    #[test]
    fn malformed_rule_and_unsupported_option_are_load_errors_not_empty_results() {
        for invalid in [
            "SecRuleEngine On\nnot a rule\n",
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6511,phase:1,unknown_option\"\n",
        ] {
            assert!(
                Engine.load(invalid).is_err(),
                "accepted invalid input: {invalid}"
            );
        }
        let rules = Engine.load("SecRuleEngine On\n").unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit/item"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages().is_empty(),
            "valid miss is a successful empty result"
        );
    }
}
