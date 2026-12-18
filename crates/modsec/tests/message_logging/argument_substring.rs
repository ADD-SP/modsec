use modsec::{Engine, MatchReason, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

type Delivery = (u64, usize, Option<String>);

#[derive(Debug, Default, Clone)]
struct Trace(Arc<Mutex<Vec<Delivery>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        event: modsec::LogDeliveryObservation<'a>,
        _: modsec::MessageByteMetadata<'a>,
        reason: Option<&'a MatchReason>,
    ) {
        let reference = match reason {
            Some(MatchReason::ArgumentSubstring(facts)) => Some(facts.reference()),
            Some(MatchReason::ArgumentSubstringMultiple { candidates }) => {
                Some(candidates.iter().map(|facts| facts.reference()).collect())
            }
            _ => None,
        };
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.occurrence, reference));
    }
}

#[test]
fn query_substring_provenance_reaches_retention_and_host_delivery() {
    let trace = Trace::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@contains pear\" \"id:246701,phase:1,pass,log,t:none,msg:'fruit label'\"\n")
        .unwrap().with_phase_observer(trace.clone());
    for (uri, expected, subject) in [
        ("/basket?fruit=pear", "o0,4v18,4", "pear"),
        ("/basket?fruit=ripepearpear", "o4,4v18,12", "ripepearpear"),
        (
            "/basket?fruit=plum&fruit=ripepearpear",
            "o4,4v29,12",
            "ripepearpear",
        ),
        (
            "/basket?fruit=ripepearpear&fruit=plum",
            "o4,4v18,12",
            "ripepearpear",
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) else {
            panic!("missing provenance for {uri}");
        };
        println!(
            "URI={uri} REF={} SUBJECT={subject} MESSAGES={}",
            facts.reference(),
            tx.messages().len()
        );
        assert_eq!(facts.reference(), expected);
        assert_eq!(facts.subject, subject.as_bytes());
        assert_eq!(facts.matched_name, b"ARGS_GET:fruit");
        let callbacks = trace.0.lock().unwrap();
        let last = callbacks.last().unwrap();
        assert_eq!(
            last.0,
            tx.message_contexts().first().unwrap().transaction_id
        );
        assert_eq!(last.1, 0);
        assert_eq!(last.2.as_deref(), Some(expected));
        drop(callbacks);
        // Idempotent phase processing does not duplicate provenance/delivery.
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.message_match_reason(1), None);
    }
    assert_eq!(trace.0.lock().unwrap().len(), 4);
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/basket?fruit=plum"));
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(fresh.message_match_reason(0), None);
}

#[test]
fn unsupported_provenance_never_fabricates_offsets_or_changes_matches() {
    for (uri, target, actions) in [
        ("/basket?fruit=pe%61r", "ARGS_GET:fruit", ""),
        ("/basket?fruit=pear", "ARGS_GET:fruit", ",t:trim"),
        ("/basket?fruit=pear", "ARGS_GET:fruit", ",multiMatch"),
        ("/basket?pear=fruit", "ARGS_GET_NAMES", ""),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains pear\" \"id:246702,phase:1,pass,log{actions}\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        tx.process_request_headers().unwrap();
        assert!(!tx.messages().is_empty(), "{uri} {actions}");
        for index in 0..tx.messages().len() {
            assert_eq!(tx.message_match_reason(index), None);
        }
    }
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@contains pear\" \"id:246703,phase:1,pass,log\"\n").unwrap();
    let arguments = [modsec::Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/basket?fruit=pear")
            .with_argument_sources(Some(&arguments), None),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.message_match_reason(0), None);
}

#[test]
fn query_provenance_boundaries_and_parser_failure() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS \"@contains pear\" \"id:246701,phase:1,pass,log,t:none,msg:'fruit label'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"PATCH", b"/?a=&fruit=pearpear&b="));
    tx.process_request_headers().unwrap();
    let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) else {
        panic!("missing bare ARGS facts");
    };
    assert_eq!(facts.reference(), "o0,4v17,8");
    for uri in [b"/".as_slice(), b"/?", b"/?fruit="] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
    }
    let huge = format!("/?fruit={}", "a".repeat(1_048_577));
    let mut tx = rules.transaction(Request::with_uri(b"GET", huge.as_bytes()));
    assert!(tx.process_request_headers().is_err());
    assert!(tx.messages().is_empty());
    assert_eq!(tx.message_match_reason(0), None);
}

#[test]
fn substring_origin_delivery_composes_with_mixed_query_method_effects() {
    // The singleton origin path and mixed selector replay are distinct gates,
    // but share request candidates, retained metadata, TX and host delivery.
    let trace = Trace::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit \"@contains pear\" \"id:228311,phase:1,pass,log,t:none,msg:origin\"\n",
        "SecRule ARGS_GET:fruit|REQUEST_METHOD|ARGS_GET:extra|ARGS_GET:missing \"@rx ^(pear|ripepearpear|plum)$\" \"id:228312,phase:1,pass,log,capture,t:none,msg:mixed,logdata:'n=%{TX.n};path=%{TX.path};name=%{MATCHED_VAR_NAME};cap=%{TX.1}',setvar:TX.n=+1,setvar:'TX.path=%{TX.path}/%{TX.1}'\"\n",
        "SecAction \"id:228313,phase:2,pass,log,msg:later,logdata:'n=%{TX.n};path=%{TX.path};cap=%{TX.1}'\"\n",
    )).unwrap().with_phase_observer(trace.clone());
    for (uri, reference, count, path, capture, name) in [
        (
            "/basket?fruit=ripepearpear&fruit=plum&extra=plum",
            Some("o4,4v19,12"),
            "4",
            "/plum/ripepearpear/pear/plum",
            "plum",
            "ARGS_GET:extra",
        ),
        (
            "/basket?fruit=plum&fruit=ripepearpear",
            Some("o4,4v30,12"),
            "3",
            "/ripepearpear/plum/pear",
            "pear",
            "REQUEST_METHOD",
        ),
        (
            "/basket?fruit=&extra=Stone",
            None,
            "1",
            "/pear",
            "pear",
            "REQUEST_METHOD",
        ),
    ] {
        trace.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::with_uri(b"pear", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let origin_count = usize::from(reference.is_some());
        assert_eq!(tx.messages().len(), origin_count + 1);
        if let Some(reference) = reference {
            let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) else {
                panic!("missing singleton origin");
            };
            assert_eq!(facts.reference(), reference);
            assert_eq!(facts.subject, b"ripepearpear");
            assert_eq!(facts.matched_name, b"ARGS_GET:fruit");
        }
        assert_eq!(tx.message_match_reason(origin_count), None);
        let mixed = &tx.messages()[origin_count];
        assert_eq!(mixed.rule_id, 228312);
        assert_eq!(
            mixed.logdata.as_deref(),
            Some(format!("n={count};path={path};name={name};cap={capture}").as_str())
        );
        assert_eq!(tx.tx_get("TX.n").unwrap(), Some(count.as_bytes()));
        assert_eq!(tx.tx_get("TX.path").unwrap(), Some(path.as_bytes()));
        assert_eq!(tx.tx_get("TX.1").unwrap(), Some(capture.as_bytes()));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(format!("n={count};path={path};cap={capture}").as_str())
        );
        assert_eq!(tx.message_match_reason(origin_count + 1), None);
        let deliveries = trace.0.lock().unwrap();
        assert_eq!(deliveries.len(), origin_count + 2);
        for (occurrence, (transaction, observed_occurrence, reason)) in
            deliveries.iter().enumerate()
        {
            assert_eq!(
                *transaction,
                tx.message_contexts()[occurrence].transaction_id
            );
            assert_eq!(*observed_occurrence, occurrence);
            assert_eq!(
                reason.as_deref(),
                if occurrence == 0 { reference } else { None }
            );
        }
    }
}

#[test]
fn ordinary_garden_multiple_and_lowercase_references() {
    let fixtures = include_str!(
        "../../../../verification/gaps/argument-substring-reference/multiple-lowercase/cases.tsv"
    );
    let mut differences = Vec::new();
    for line in fixtures.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        let [
            label,
            target,
            transforms,
            uri,
            expected,
            native_selected,
            _historical_selected,
        ] = columns.as_slice()
        else {
            panic!("invalid garden fixture");
        };
        let trace = GardenTrace::default();
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains guava\" \"id:260401,phase:1,pass,log,t:{transforms},msg:'garden label',logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\"\n"))
            .unwrap().with_phase_observer(trace.clone());
        for ordinal in 0..2 {
            trace.0.lock().unwrap().clear();
            let headers = [modsec::Header {
                name: b"Host",
                value: b"garden.example",
            }];
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let actual = match tx.message_match_reason(0) {
                Some(MatchReason::ArgumentSubstring(facts)) => Some(facts.reference()),
                Some(MatchReason::ArgumentSubstringMultiple { candidates }) => {
                    Some(candidates.iter().map(|facts| facts.reference()).collect())
                }
                _ => None,
            };
            println!(
                "CASE={label} TX={ordinal} REF={actual:?} MESSAGES={} SELECTED={:?}",
                tx.messages().len(),
                tx.messages()
                    .first()
                    .and_then(|message| message.logdata.as_deref())
            );
            if *expected == "-" {
                assert!(tx.messages().is_empty());
                assert_eq!(actual, None);
                assert!(trace.0.lock().unwrap().is_empty());
            } else {
                assert_eq!(tx.messages().len(), 1);
                if actual.as_deref() != Some(*expected) {
                    differences.push(label.to_string());
                }
                // Main aligns singular source-group selection without changing
                // physical substring provenance. Historical observations remain
                // in the retained baseline evidence.
                assert_eq!(native_selected, selected, "{label}");
                assert_eq!(
                    tx.messages()[0].logdata.as_deref(),
                    Some(*native_selected),
                    "{label}"
                );
                let candidates = match tx.message_match_reason(0).unwrap() {
                    MatchReason::ArgumentSubstring(facts) => std::slice::from_ref(facts),
                    MatchReason::ArgumentSubstringMultiple { candidates } => candidates.as_slice(),
                    _ => panic!("unexpected garden reason"),
                };
                for facts in candidates {
                    let offset = facts.variable_offset - b"GET ".len();
                    let original = &uri.as_bytes()[offset..offset + facts.variable_length];
                    let subject = if transforms.contains("lowercase") {
                        assert_eq!(facts.transformations, ["t:lowercase"]);
                        original.to_ascii_lowercase()
                    } else {
                        assert!(facts.transformations.is_empty());
                        original.to_vec()
                    };
                    assert_eq!(facts.subject, subject);
                    assert_eq!(
                        &facts.subject[facts.match_offset..facts.match_offset + facts.match_length],
                        b"guava"
                    );
                    assert_eq!(
                        facts.match_offset,
                        subject
                            .windows(5)
                            .position(|window| window == b"guava")
                            .unwrap()
                    );
                    let name_end = offset - 1; // ordinary '=' separator
                    let name_start = uri.as_bytes()[..name_end]
                        .iter()
                        .rposition(|b| matches!(b, b'?' | b'&'))
                        .unwrap()
                        + 1;
                    let identity = if *target == "ARGS" {
                        format!("ARGS:{}", &uri[name_start..name_end])
                    } else {
                        target.to_string()
                    };
                    assert_eq!(facts.matched_name, identity.as_bytes());
                }
                let callbacks = trace.0.lock().unwrap();
                assert_eq!(callbacks.len(), 1);
                let (transaction, occurrence, message, reason) = &callbacks[0];
                assert_eq!(*transaction, tx.message_contexts()[0].transaction_id);
                assert_eq!(tx.message_contexts()[0].phase, 1);
                assert_eq!(*occurrence, 0);
                assert_eq!(message, &tx.messages()[0]);
                assert_eq!(reason.as_ref(), tx.message_match_reason(0));
                drop(callbacks);
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(trace.0.lock().unwrap().len(), 1);
                assert_eq!(tx.messages().len(), 1);
            }
        }
    }
    assert!(
        differences.is_empty(),
        "missing references: {differences:?}"
    );
}

#[test]
fn ordinary_equal_pear_neighbors_keep_distinct_origins() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@contains pear\" \"id:246702,phase:1,pass,log,t:none\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?fruit=pear&fruit=pear"));
    tx.process_request_headers().unwrap();
    let Some(MatchReason::ArgumentSubstringMultiple { candidates }) = tx.message_match_reason(0)
    else {
        panic!("missing equal physical occurrences");
    };
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].reference(), "o0,4v29,4");
    assert_eq!(candidates[1].reference(), "o0,4v18,4");
}

// Keep owned host observations to compare the complete reason, not just its rendering.
type GardenDelivery = (u64, usize, modsec::RuleMessage, Option<MatchReason>);
#[derive(Debug, Default, Clone)]
struct GardenTrace(Arc<Mutex<Vec<GardenDelivery>>>);
impl Observer for GardenTrace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        event: modsec::LogDeliveryObservation<'a>,
        _: modsec::MessageByteMetadata<'a>,
        reason: Option<&'a MatchReason>,
    ) {
        assert_eq!(event.phase, 1);
        assert_eq!(event.rule_id, 260401);
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
            reason.cloned(),
        ));
    }
}
