use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Outcome, Request};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
const FIRST: &str = "setvar:TX.first=%{TX.first}%{MATCHED_VAR}";
const SECOND: &str = "setvar:TX.second=%{TX.second}%{TX.first}";

#[test]
fn equal_pear_order_and_fresh_transactions() {
    for selector in ["ARGS", "ARGS_GET"] {
        for swapped in [false, true] {
            let actions = if swapped {
                format!("{SECOND},{FIRST}")
            } else {
                format!("{FIRST},{SECOND}")
            };
            let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {selector} \"@streq pear\" \"id:1101,phase:1,pass,log,msg:'fruit',logdata:'%{{TX.first}}/%{{TX.second}}',{actions}\"\nSecRule TX:first \"@rx .+\" \"id:1105,phase:1,pass,nolog,setvar:TX.later=%{{TX.first}}/%{{TX.second}}\"\n")).unwrap();
            for (uri, first, second, count) in [
                (
                    "/fruit?a=pear&b=pear",
                    Some("pearpear"),
                    Some(if swapped { "pear" } else { "pearpearpear" }),
                    1,
                ),
                (
                    "/fruit?a=pear&b=apple",
                    Some("pear"),
                    Some(if swapped { "" } else { "pear" }),
                    1,
                ),
                ("/fruit?a=apple&b=apple", None, None, 0),
                (
                    "/fruit?a=pear&b=pear",
                    Some("pearpear"),
                    Some(if swapped { "pear" } else { "pearpearpear" }),
                    1,
                ),
            ] {
                let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let actual_first = tx.tx_get("first").unwrap();
                let actual_second = tx.tx_get("second").unwrap();
                println!(
                    "{selector} swapped={swapped} {uri}: first={actual_first:?} second={actual_second:?}"
                );
                assert_eq!(actual_first, first.map(str::as_bytes));
                assert_eq!(actual_second, second.map(str::as_bytes));
                assert_eq!(tx.messages().len(), count);
                if count == 1 {
                    let expected = format!("{}/{}", first.unwrap(), second.unwrap());
                    assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected.as_str()));
                    assert_eq!(tx.tx_get("later").unwrap(), Some(expected.as_bytes()));
                }
            }
        }
    }
}

#[derive(Debug)]
struct Mark(Arc<AtomicUsize>);
impl Action for Mark {
    fn execute(&self, ctx: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        ctx.add_label("fruit");
        Ok(())
    }
}

#[test]
fn mixed_actions_execute_once_around_adjacent_runs() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut actions = ActionRegistry::new();
    actions.register("mark", Mark(calls.clone())).unwrap();
    let rules = Engine.load_with_actions(&format!("SecRuleEngine On\nSecRule ARGS_GET \"@streq pear\" \"id:1102,phase:1,pass,log,msg:'mixed',mark,{FIRST},{SECOND},mark,setvar:TX.count=+1,mark\"\n"), &actions).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?a=pear&b=pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("first").unwrap(), Some(b"pearpear".as_slice()));
    assert_eq!(
        tx.tx_get("second").unwrap(),
        Some(b"pearpearpear".as_slice())
    );
    assert_eq!(tx.tx_get("count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert_eq!(tx.labels(), ["fruit", "fruit", "fruit"]);
    assert_eq!(tx.messages().len(), 1);
}

#[test]
fn query_chain_and_single_assignment_are_unchanged() {
    let chained = Engine.load(&format!("SecRuleEngine On\nSecRule ARGS_GET \"@streq pear\" \"id:1103,phase:1,pass,log,chain,{FIRST},{SECOND}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"t:none\"\n")).unwrap();
    let mut tx = chained.transaction(Request::with_uri(b"GET", b"/fruit?a=pear&b=pear"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("first").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(tx.tx_get("second").unwrap(), Some(b"pear".as_slice()));
    let single = Engine.load(&format!("SecRuleEngine On\nSecRule ARGS_GET \"@streq pear\" \"id:1104,phase:1,pass,log,{FIRST}\"\n")).unwrap();
    let mut tx = single.transaction(Request::with_uri(b"GET", b"/fruit?a=pear&b=pear"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("first").unwrap(), Some(b"pearpear".as_slice()));
}

#[test]
fn ordinary_named_query_replays_capture_dependent_assignments_per_occurrence() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecRule ARGS_GET:crate \"@rx ^(Nectarine|Apricot)$\" \"id:216321,phase:1,pass,log,capture,t:none,msg:fruit,setvar:TX.path=%{TX.path}/%{TX.1},logdata:'%{TX.path}'\"\nSecAction \"id:216322,phase:2,pass,log,msg:witness,logdata:'path=%{TX.path};c=%{TX.1}'\"\n"
    ).unwrap();
    for (uri, expected, events) in [
        ("/crate?crate=Nectarine", "/Nectarine", 1),
        (
            "/crate?crate=Nectarine&crate=Apricot",
            "/Apricot/Nectarine",
            1,
        ),
        (
            "/crate?crate=Nectarine&crate=Apricot&crate=Plum",
            "/Apricot/Nectarine",
            1,
        ),
        ("/crate?different=Apricot", "", 0),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("path").unwrap(),
            (events > 0).then_some(expected.as_bytes())
        );
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 216321).count(),
            events
        );
        if events > 0 {
            assert_eq!(tx.tx_get("1").unwrap(), Some(b"Nectarine".as_slice()));
        }
    }
}
