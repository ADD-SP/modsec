use modsec::{Engine, Header, Outcome, Request};

const ROOT: &str = "../../verification/gaps/ARGS-LITERAL-REPLAY-001/";
const RULES: &str =
    include_str!("../../../../verification/gaps/ARGS-LITERAL-REPLAY-001/rules.template");
const CASES: &str = include_str!("../../../../verification/gaps/ARGS-LITERAL-REPLAY-001/cases.tsv");
const NATIVE: &str =
    include_str!("../../../../verification/gaps/ARGS-LITERAL-REPLAY-001/native.out");

#[test]
fn literal_query_replay_matches_native_with_adjacent_actions_and_readback() {
    for target in ["ARGS:fruit", "ARGS_GET:fruit"] {
        let rules = Engine.load(&RULES.replace("TARGET", target)).unwrap();
        for line in CASES.lines() {
            let (label, uri) = line.split_once('\t').unwrap();
            let headers = [Header {
                name: b"Host",
                value: b"garden.test",
            }];
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let mut observation = format!("{target}\t{label}\tapi=1,1");
            for message in tx.messages() {
                observation.push_str(&format!(
                    "\t{}:{}",
                    message.message.as_deref().unwrap_or(""),
                    message.logdata.as_deref().unwrap_or("")
                ));
            }
            let expected = NATIVE
                .lines()
                .find(|line| line.starts_with(&format!("{target}\t{label}\t")))
                .unwrap();
            assert_eq!(observation, expected, "fixture root: {ROOT}");
            if matches!(label, "miss" | "empty" | "absent" | "none") {
                assert_eq!(tx.tx_get("trace").unwrap(), None);
                assert!(tx.messages().is_empty());
            }
        }
    }
}

#[test]
fn literal_replay_is_key_and_value_independent() {
    let rules = Engine.load(&RULES.replace("TARGET", "ARGS:tree")).unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/garden?tree=peanut&berry=pear&tree=peaflower&tree=plum",
    ));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("trace").unwrap(),
        Some(b"|peaflower|peanut".as_slice())
    );
    assert_eq!(
        tx.tx_get("adjacent").unwrap(),
        Some(b"|peaflower|peaflower|peanut".as_slice())
    );
    assert!(
        tx.messages()[0]
            .logdata
            .as_deref()
            .unwrap()
            .starts_with("direct=ARGS:tree=peanut;")
    );
}

#[test]
fn query_pattern_replay_trace_remains_forward() {
    let rules = Engine
        .load(&RULES.replace("TARGET", "ARGS_GET:/^fruit$/"))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden?fruit=pear&fruit=peach"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("trace").unwrap(), Some(b"|pear|peach".as_slice()));
    assert_eq!(
        tx.tx_get("adjacent").unwrap(),
        Some(b"|pear|pear|peach".as_slice())
    );
    // Pattern singular identity has a separately retained gap; no assertion
    // here codifies that known discrepancy as the intended native contract.
}

#[test]
fn malformed_literal_rule_still_reports_load_error() {
    assert!(
        Engine
            .load("SecRule ARGS:fruit \"@contains pea\" \"id:962903,phase:garden,pass,log\"\n")
            .is_err()
    );
}
