//! Legal public detector calls composed with ordinary changed-round delivery.
use modsec::{
    Engine, Header, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage,
};
use std::sync::{Arc, Barrier, Mutex};

#[derive(Clone, Debug, Default)]
struct Sink(Arc<Mutex<Vec<(u64, usize, RuleMessage)>>>);
impl Observer for Sink {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
        ));
    }
}

// Inert classifier samples only: never interpreted as SQL, HTML or network data.
const CASES: &[(&str, &[u8], bool, bool)] = &[
    ("sql-positive", b" 1 OR 1=1 ", true, false),
    ("xss-positive", b" <SCRIPT></SCRIPT> ", false, true),
    ("changed-negative", b" APPLE ", false, false),
    ("empty", b"", false, false),
    ("non-utf8", b"\xff\xfe", false, false),
    ("embedded-nul", b"\0", false, false),
];

fn source() -> String {
    String::from(
        r#"
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Sample "@unconditionalMatch" "id:281981,phase:1,pass,log,multiMatch,t:none,t:trim,t:lowercase,msg:'sample %{MATCHED_VAR}',setvar:tx.score=+1"
SecRule REQUEST_HEADERS:X-Sample "@detectSQLi" "id:281982,phase:1,pass,log,multiMatch,t:none,t:trim,t:lowercase,msg:'sql %{MATCHED_VAR}',setvar:tx.sql=+1"
SecRule REQUEST_HEADERS:X-Sample "@detectXSS" "id:281983,phase:1,pass,log,multiMatch,t:none,t:trim,t:lowercase,msg:'xss %{MATCHED_VAR}',setvar:tx.xss=+1"
"#,
    )
}

fn run_case(
    rules: &modsec::RuleSet,
    bytes: &[u8],
    sql: bool,
    xss: bool,
) -> (u64, Vec<RuleMessage>) {
    let owned = [bytes.to_vec(), bytes.to_vec()];
    let headers = owned.each_ref().map(|value| Header {
        name: b"X-Sample",
        value,
    });
    let tx = rules.transaction(Request::new("GET").with_headers(&headers));
    // Transfer a borrowing transaction, not its borrowed storage, across a scoped thread.
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                let mut tx = tx;
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let messages = tx.messages().to_vec();
                assert_eq!(tx.retained_messages(), messages);
                let ordinary = messages.iter().filter(|m| m.rule_id == 281981).count();
                assert!(ordinary >= 2);
                // Three genuinely distinct positive rounds: original, trimmed, lowercase.
                if sql || xss || bytes == b" APPLE " {
                    assert_eq!(ordinary, 6);
                }
                assert_eq!(
                    tx.tx_get("score").unwrap().unwrap(),
                    ordinary.to_string().as_bytes()
                );
                for (key, id, positive) in [("sql", 281982, sql), ("xss", 281983, xss)] {
                    let count = messages.iter().filter(|m| m.rule_id == id).count();
                    if positive {
                        assert!(count >= 2, "positive {key} detector must actually match");
                        assert_eq!(
                            tx.tx_get(key).unwrap().unwrap(),
                            count.to_string().as_bytes()
                        );
                    } else {
                        assert_eq!(count, 0, "negative {key} control");
                        assert_eq!(tx.tx_get(key).unwrap(), None);
                    }
                }
                let id = tx.message_contexts()[0].transaction_id;
                assert!(
                    tx.message_contexts()
                        .iter()
                        .all(|ctx| ctx.transaction_id == id && ctx.phase == 1)
                );
                assert_eq!(tx.message_contexts().len(), messages.len());
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(tx.messages(), messages);
                (id, messages)
            })
            .join()
            .unwrap()
    })
}

fn verify_deliveries(sink: &Sink, retained: &[(u64, Vec<RuleMessage>)]) -> Vec<RuleMessage> {
    let delivered = sink.0.lock().unwrap();
    assert_eq!(
        delivered.len(),
        retained.iter().map(|(_, m)| m.len()).sum::<usize>()
    );
    for (id, messages) in retained {
        let events: Vec<_> = delivered
            .iter()
            .filter(|(event_id, _, _)| event_id == id)
            .collect();
        assert_eq!(events.len(), messages.len());
        for (index, event) in events.into_iter().enumerate() {
            assert_eq!(event.1, index);
            assert_eq!(event.2, messages[index]);
        }
    }
    let mut ids = retained.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), retained.len());
    delivered
        .iter()
        .map(|(_, _, message)| message.clone())
        .collect()
}

fn read_owned_bytes(messages: impl Iterator<Item = RuleMessage>) {
    for message in messages {
        let text = message.message.unwrap();
        let prefix = match message.rule_id {
            281981 => "sample ",
            281982 => "sql ",
            281983 => "xss ",
            other => panic!("unexpected rule {other}"),
        };
        assert!(text.starts_with(prefix));
        // Force reads of the entire retained allocation, including boundary bytes.
        let bytes = text.into_bytes();
        assert_eq!(String::from_utf8(bytes.clone()).unwrap().as_bytes(), bytes);
    }
}

#[test]
fn detector_round_lifetimes_sequential() {
    let sink = Sink::default();
    let text = source();
    let rules = Engine
        .load(&text)
        .unwrap()
        .with_phase_observer(sink.clone());
    let mut retained = Vec::new();
    for repeat in 0..4 {
        for &(case, bytes, sql, xss) in CASES {
            let result = run_case(&rules, bytes, sql, xss);
            println!(
                "case={case} repeat={repeat} input={bytes:02x?} messages={}",
                result.1.len()
            );
            retained.push(result);
        }
    }
    let delivered_copies = verify_deliveries(&sink, &retained);
    drop(rules);
    drop(text);
    drop(sink);
    // Inspect owned message bytes after all source/transaction/rules/observer owners drop.
    read_owned_bytes(retained.into_iter().flat_map(|(_, messages)| messages));
    read_owned_bytes(delivered_copies.into_iter());
    println!("PASS: 24 sequential transactions; retained messages readable after owners drop");
}

#[test]
fn detector_round_lifetimes_concurrent() {
    let sink = Sink::default();
    let text = source();
    let rules = Engine
        .load(&text)
        .unwrap()
        .with_phase_observer(sink.clone());
    let barrier = Barrier::new(CASES.len());
    let retained = std::thread::scope(|scope| {
        let handles: Vec<_> = CASES
            .iter()
            .map(|&(_, bytes, sql, xss)| {
                let rules = &rules;
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    (0..8)
                        .map(|_| {
                            std::thread::yield_now();
                            run_case(rules, bytes, sql, xss)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    let delivered_copies = verify_deliveries(&sink, &retained);
    drop(rules);
    drop(text);
    drop(sink);
    read_owned_bytes(retained.into_iter().flat_map(|(_, messages)| messages));
    read_owned_bytes(delivered_copies.into_iter());
    println!(
        "PASS: 48 concurrent transactions across six workers; retained messages survive owners"
    );
}
