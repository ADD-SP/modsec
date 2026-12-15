use modsec::{Engine, Observer, PhaseEvent, Request, TxAssignment};
use std::sync::{Arc, Mutex};

type Recorded = (u64, u8, Option<u32>, String, Vec<u8>);

#[derive(Clone, Default, Debug)]
struct Recorder(Arc<Mutex<Vec<Recorded>>>);

impl Observer for Recorder {
    fn on_phase(&self, _: PhaseEvent) {}

    fn on_tx_assignment(&self, event: TxAssignment<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.name.to_owned(),
            event.value.to_vec(),
        ));
    }
}

#[test]
fn reports_only_successful_ordinary_literal_tx_assignments_in_order() {
    let observer = Recorder::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:501,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.fruit=plum\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:502,phase:1,deny,status:403,setvar:TX.no=leak\"\n",
    )).unwrap().with_phase_observer(observer.clone());

    let mut post = rules.transaction(Request::new("POST"));
    assert!(post.process_request_headers().is_ok());
    let mut get = rules.transaction(Request::new("GET"));
    assert!(get.process_request_headers().is_ok());
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 5);
    assert_ne!(events[0].0, events[3].0);
    assert_eq!(
        (events[0].2, events[0].3.as_str(), events[0].4.as_slice()),
        (Some(501), "fruit", b"pear".as_slice())
    );
    assert_eq!(
        (events[1].2, events[1].3.as_str(), events[1].4.as_slice()),
        (Some(501), "fruit", b"plum".as_slice())
    );
    assert_eq!(
        (events[2].3.as_str(), events[2].4.as_slice()),
        ("no", b"leak".as_slice())
    );
    assert_eq!(
        (events[3].3.as_str(), events[3].4.as_slice()),
        ("fruit", b"pear".as_slice())
    );
    assert_eq!(
        (events[4].3.as_str(), events[4].4.as_slice()),
        ("fruit", b"plum".as_slice())
    );
}
