use modsec::{Engine, MatchReason, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<Option<MatchReason>>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        _: modsec::LogDeliveryObservation<'a>,
        _: modsec::MessageByteMetadata<'a>,
        reason: Option<&'a MatchReason>,
    ) {
        self.0.lock().unwrap().push(reason.cloned());
    }
}

#[test]
fn literal_query_identity_keeps_each_source_key_and_origin() {
    for line in include_str!("../../../../verification/ordinary-key-spelling/cases.tsv").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let uri = fields[2];
        let text = include_str!("../../../../verification/ordinary-key-spelling/rules.txt")
            .replace("TARGET", fields[0])
            .replace("TRANSFORM", fields[1]);
        let trace = Trace::default();
        let rules = Engine
            .load(&text)
            .unwrap()
            .with_phase_observer(trace.clone());
        let mut expected = Vec::new();
        if let Some((_, query)) = uri.split_once('?') {
            let mut offset = uri.find('?').unwrap() + 1;
            for field in query.split('&') {
                let (key, raw) = field.split_once('=').unwrap();
                let subject = if fields[1] == "lowercase" {
                    raw.to_ascii_lowercase()
                } else {
                    raw.to_owned()
                };
                if key.eq_ignore_ascii_case("pot") && subject.contains("thyme") {
                    expected.push((
                        format!("ARGS:{key}"),
                        subject,
                        offset + key.len() + 1,
                        raw.len(),
                    ));
                }
                offset += field.len() + 1;
            }
        }
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().len(),
            1 + usize::from(!expected.is_empty()),
            "{line}"
        );
        if let Some((name, value, _, _)) = expected.first() {
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(format!("{name}:{value}").as_str()),
                "{line}"
            );
            let facts = match tx.message_match_reason(0).unwrap() {
                MatchReason::ArgumentSubstring(f) => vec![f],
                MatchReason::ArgumentSubstringMultiple { candidates } => {
                    candidates.iter().collect()
                }
                other => panic!("unexpected {other:?}"),
            };
            assert_eq!(facts.len(), expected.len());
            // Reference metadata retains existing reverse physical hit order;
            // selection and TX replay are deliberately not reordered here.
            for (fact, (name, subject, offset, length)) in facts.iter().zip(expected.iter().rev()) {
                assert_eq!(fact.matched_name, name.as_bytes(), "{line}");
                assert_eq!(fact.subject, subject.as_bytes());
                // Native request-target provenance includes the "GET " prefix.
                assert_eq!(fact.variable_offset, *offset + 4);
                assert_eq!(fact.variable_length, *length);
                assert_eq!(fact.match_offset, 0);
                assert_eq!(fact.match_length, 5);
                assert_eq!(
                    &uri.as_bytes()[*offset..offset + length].to_ascii_lowercase(),
                    subject.as_bytes()
                );
                assert_eq!(
                    fact.transformations,
                    if fields[1] == "lowercase" {
                        vec!["t:lowercase"]
                    } else {
                        vec![]
                    }
                );
            }
        }
        let n = if expected.is_empty() {
            String::new()
        } else {
            expected.len().to_string()
        };
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(format!("n={n}").as_str())
        );
        let delivered = trace.0.lock().unwrap();
        for (i, reason) in delivered.iter().enumerate() {
            assert_eq!(reason.as_ref(), tx.message_match_reason(i));
        }
        drop(delivered);
        let count = tx.messages().len();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(trace.0.lock().unwrap().len(), count);
        let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/plot"));
        assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(fresh.messages().len(), 1);
        assert_eq!(fresh.messages()[0].logdata.as_deref(), Some("n="));
        assert_eq!(fresh.message_match_reason(0), None);
    }
}

#[test]
fn invalid_literal_rule_is_rejected_without_affecting_valid_load() {
    assert!(
        Engine
            .load("SecRule ARGS:pot \"@contains thyme\" \"id:261603,phase:garden,pass,log\"")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRule ARGS:pot \"@contains thyme\" \"id:261603,phase:1,pass,log\"")
            .is_ok()
    );
}

#[test]
fn physical_key_is_stored_and_read_back_with_or_without_producer_logging() {
    for mode in ["log", "nolog"] {
        let text =
            include_str!("../../../../verification/ordinary-key-spelling/producer/rules.txt")
                .replace("MODE", mode);
        let rules = Engine.load(&text).unwrap();
        for (uri, stored, branch) in [
            ("/garden?PoT=seedling", Some("ARGS:PoT"), Some("physical")),
            ("/garden?pot=seedling", Some("ARGS:pot"), Some("selector")),
            ("/garden?PoT=leaf", None, None),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("label").unwrap(), stored.map(str::as_bytes));
            let messages: Vec<_> = tx
                .messages()
                .iter()
                .map(|m| m.message.as_deref().unwrap())
                .collect();
            let mut expected = Vec::new();
            if stored.is_some() && mode == "log" {
                expected.push("producer");
            }
            if let Some(branch) = branch {
                expected.push(branch);
            }
            expected.push("readback");
            assert_eq!(messages, expected, "{mode} {uri}");
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some(stored.unwrap_or(""))
            );
        }
    }
}
