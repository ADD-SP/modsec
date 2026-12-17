use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Outcome, Request};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Debug)]
struct Mark(Arc<AtomicUsize>);

impl Action for Mark {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        context.add_label("fruit");
        Ok(())
    }
}

#[test]
fn ordinary_named_query_replays_capture_rhs_per_occurrence_once_per_rule() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut actions = ActionRegistry::new();
    actions.register("mark", Mark(Arc::clone(&calls))).unwrap();
    let rules = Engine
        .load_with_actions(
            "SecRuleEngine On\n\
             SecAction \"id:216501,phase:1,pass,nolog,setvar:TX.path=seed,setvar:TX.pairs=start,setvar:TX.n=0\"\n\
             SecRule ARGS_GET:crate \"@rx ^(Nectarine|Apricot)$\" \"id:216510,phase:1,pass,log,capture,t:none,msg:fruit,setvar:TX.n=+1,setvar:TX.path=%{TX.path}/%{TX.1},setvar:TX.pairs=%{TX.pairs}[%{TX.n}:%{TX.1}],mark,logdata:'n=%{TX.n};path=%{TX.path};pairs=%{TX.pairs};c=%{TX.1}'\"\n\
             SecAction \"id:216511,phase:1,pass,log,msg:witness,logdata:'n=%{TX.n};path=%{TX.path};pairs=%{TX.pairs};c=%{TX.1}'\"\n",
            &actions,
        )
        .unwrap();

    for (uri, expected_n, expected_path, expected_pairs, expected_capture) in [
        (
            b"/crate?crate=Nectarine".as_slice(),
            Some(b"1".as_slice()),
            Some(b"seed/Nectarine".as_slice()),
            Some(b"start[1:Nectarine]".as_slice()),
            Some(b"Nectarine".as_slice()),
        ),
        (
            b"/crate?crate=Nectarine&crate=Apricot".as_slice(),
            Some(b"2".as_slice()),
            Some(b"seed/Apricot/Nectarine".as_slice()),
            Some(b"start[1:Apricot][2:Nectarine]".as_slice()),
            Some(b"Nectarine".as_slice()),
        ),
        (
            b"/crate?crate=Nectarine&crate=Apricot&crate=Plum".as_slice(),
            Some(b"2".as_slice()),
            Some(b"seed/Apricot/Nectarine".as_slice()),
            Some(b"start[1:Apricot][2:Nectarine]".as_slice()),
            Some(b"Nectarine".as_slice()),
        ),
        (
            b"/crate?crate=Apricot&crate=Apricot".as_slice(),
            Some(b"2".as_slice()),
            Some(b"seed/Apricot/Apricot".as_slice()),
            Some(b"start[1:Apricot][2:Apricot]".as_slice()),
            Some(b"Apricot".as_slice()),
        ),
        (
            b"/crate?crate=Nectarine&other=Pear&crate=Apricot".as_slice(),
            Some(b"2".as_slice()),
            Some(b"seed/Apricot/Nectarine".as_slice()),
            Some(b"start[1:Apricot][2:Nectarine]".as_slice()),
            Some(b"Nectarine".as_slice()),
        ),
        (
            b"/crate?different=Apricot".as_slice(),
            Some(b"0".as_slice()),
            Some(b"seed".as_slice()),
            Some(b"start".as_slice()),
            None,
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("n").unwrap(), expected_n, "{uri:?}");
        assert_eq!(tx.tx_get("path").unwrap(), expected_path, "{uri:?}");
        assert_eq!(tx.tx_get("pairs").unwrap(), expected_pairs, "{uri:?}");
        assert_eq!(tx.tx_get("1").unwrap(), expected_capture, "{uri:?}");
        let fruit_messages = tx
            .messages()
            .iter()
            .filter(|message| message.rule_id == 216510)
            .collect::<Vec<_>>();
        assert_eq!(
            fruit_messages.len(),
            usize::from(expected_n != Some(b"0".as_slice())),
            "{uri:?}"
        );
        if expected_n == Some(b"0".as_slice()) {
            assert!(tx.labels().is_empty());
        } else {
            assert_eq!(tx.labels(), ["fruit"]);
        }
        if expected_n != Some(b"0".as_slice()) {
            let expected_logdata = format!(
                "n={};path={};pairs={};c={}",
                std::str::from_utf8(expected_n.unwrap()).unwrap(),
                std::str::from_utf8(expected_path.unwrap()).unwrap(),
                std::str::from_utf8(expected_pairs.unwrap()).unwrap(),
                std::str::from_utf8(expected_capture.unwrap()).unwrap(),
            );
            assert_eq!(
                fruit_messages[0].logdata.as_deref(),
                Some(expected_logdata.as_str())
            );
        }
    }
    assert_eq!(calls.load(Ordering::SeqCst), 5);
}

#[test]
fn repeated_query_capture_replay_coexists_with_message_target_additions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:216521,phase:1,pass,nolog,setvar:TX.path=start\"\n",
            "SecRule ARGS_GET:crate \"@rx ^(Nectarine|Apricot)$\" \"id:216520,phase:1,pass,log,capture,msg:'fruit',setvar:TX.path=%{TX.path}/%{TX.1}\"\n",
            "SecRule ARGS_GET:original \"@streq desired\" \"id:216522,phase:1,pass,nolog,msg:'added-target',setvar:TX.updated=yes\"\n",
            "SecRuleUpdateTargetByMsg 'added-target' \"ARGS_GET:added\"\n",
        ))
        .unwrap();

    let mut transaction = rules.transaction(Request::with_uri(
        b"GET",
        b"/crate?crate=Nectarine&crate=Apricot&original=plain&added=desired",
    ));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        transaction.tx_get("path").unwrap(),
        Some(b"start/Apricot/Nectarine".as_slice())
    );
    assert_eq!(
        transaction.tx_get("1").unwrap(),
        Some(b"Nectarine".as_slice())
    );
    assert_eq!(
        transaction.tx_get("updated").unwrap(),
        Some(b"yes".as_slice())
    );
}
