use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_interior_rounds_survive_later_gate_and_keep_parent_completion() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/INTERIOR-MULTIMATCH-001/rules.conf"
        ))
        .unwrap();
    for (uri, path, n, child) in [
        ("/fruit?fruit=Pear&gate=open", "/Pear/pear", "2", "1"),
        ("/fruit?fruit=Pear&gate=closed", "/Pear/pear", "2", "0"),
        ("/fruit?fruit=pear&gate=open", "/pear", "1", "1"),
        ("/fruit?fruit=pear&gate=closed", "/pear", "1", "0"),
        (
            "/fruit?fruit=Pear&fruit=pear&gate=open",
            "/pear/Pear/pear",
            "3",
            "1",
        ),
        (
            "/fruit?fruit=Pear&fruit=pear&gate=closed",
            "/pear/Pear/pear",
            "3",
            "0",
        ),
        ("/fruit?fruit=Plum&gate=open", "", "0", "0"),
        ("/fruit?fruit=Pear&gate=open", "/Pear/pear", "2", "1"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("n").unwrap(), Some(n.as_bytes()), "{uri}");
        assert_eq!(
            tx.tx_get("path").unwrap().unwrap_or_default(),
            path.as_bytes(),
            "{uri}"
        );
        assert_eq!(tx.tx_get("child").unwrap(), Some(child.as_bytes()), "{uri}");
        let readback = format!("n={n};path={path};child={child}");
        let mut expected = vec![(250501, None, None); n.parse().unwrap()];
        if child == "1" {
            expected.push((250501, Some("parent"), Some(readback.as_str())));
        }
        expected.push((250502, Some("readback"), Some(readback.as_str())));
        assert_eq!(
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect::<Vec<_>>(),
            expected,
            "{uri}"
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    }
}

// Fixed native public-API records, not a runtime oracle. Every retained row is
// compared, including the empty interior records before a failed later gate.
fn compare_native_records(source: &str, records: &str) {
    let rules = Engine.load(source).unwrap();
    for block in records.split("/fruit?").skip(1) {
        let mut lines = block.lines();
        let uri = format!(
            "/fruit?{}",
            lines.next().unwrap().strip_suffix(" result=1").unwrap()
        );
        assert_eq!(lines.next(), Some("later=1,1,1,1 intervention=0"));
        let expected = lines
            .map(|row| {
                let mut fields = row.split('|');
                let id = fields.next().unwrap().parse::<u64>().unwrap();
                let message = fields.next().unwrap();
                let data = fields.next().unwrap();
                assert!(fields.next().is_none());
                (
                    id,
                    (!message.is_empty()).then_some(message),
                    (!data.is_empty()).then_some(data),
                )
            })
            .collect::<Vec<_>>();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect::<Vec<_>>(),
            expected,
            "{uri}"
        );
        // The later ordinary readback is also independently checked against the
        // host's safe TX view, including captures left by closed later gates.
        for field in expected.last().unwrap().2.unwrap().split(';') {
            let (key, value) = field.split_once('=').unwrap();
            let key = if key == "capture" { "1" } else { key };
            assert_eq!(
                tx.tx_get(key).unwrap().unwrap_or_default(),
                value.as_bytes(),
                "{uri}: {key}"
            );
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    }
}

#[test]
fn interior_captures_are_published_before_later_gate() {
    compare_native_records(
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/capture.conf"),
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/capture.out"),
    );
}

#[test]
fn interior_changed_round_can_return_to_an_earlier_value() {
    compare_native_records(
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/return.conf"),
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/return.out"),
    );
}

#[test]
fn multiple_interior_members_commit_only_their_own_rounds() {
    compare_native_records(
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/two.conf"),
        include_str!("../../../../verification/gaps/INTERIOR-MULTIMATCH-001/two.out"),
    );
}

#[test]
fn interior_round_writes_keep_chain_observer_position() {
    let observer = super::ChainObserver::default();
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/INTERIOR-MULTIMATCH-001/rules.conf"
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=Pear&gate=closed"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .map(|e| (e.1, e.2, e.3, e.4.as_str(), e.5.as_slice()))
            .collect::<Vec<_>>(),
        vec![
            (1, 1, Some(250501), "n", b"1".as_slice()),
            (1, 1, Some(250501), "path", b"/Pear".as_slice()),
            (1, 1, Some(250501), "n", b"2".as_slice()),
            (1, 1, Some(250501), "path", b"/Pear/pear".as_slice()),
        ]
    );
}
