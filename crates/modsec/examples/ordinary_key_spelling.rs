//! Offline ordinary literal-key identity observations using inert garden labels.
use modsec::{Engine, MatchReason, Request};
fn main() {
    for line in include_str!("../../../verification/ordinary-key-spelling/cases.tsv").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let text = include_str!("../../../verification/ordinary-key-spelling/rules.txt")
            .replace("TARGET", fields[0])
            .replace("TRANSFORM", fields[1]);
        let rules = Engine.load(&text).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", fields[2].as_bytes()));
        println!("CASE {line}");
        println!("outcome={:?}", tx.process_request_headers().unwrap());
        for (i, m) in tx.messages().iter().enumerate() {
            let reference = match tx.message_match_reason(i) {
                Some(MatchReason::ArgumentSubstring(f)) => {
                    println!(
                        "identity={} subject={}",
                        String::from_utf8_lossy(&f.matched_name),
                        String::from_utf8_lossy(&f.subject)
                    );
                    f.reference()
                }
                Some(MatchReason::ArgumentSubstringMultiple { candidates }) => {
                    for f in candidates {
                        println!(
                            "identity={} subject={}",
                            String::from_utf8_lossy(&f.matched_name),
                            String::from_utf8_lossy(&f.subject)
                        );
                    }
                    candidates.iter().map(|f| f.reference()).collect()
                }
                _ => String::new(),
            };
            println!(
                "{} data={} reference={reference}",
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
