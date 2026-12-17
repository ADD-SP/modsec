use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Host(Arc<Mutex<Vec<(u64, String)>>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((e.rule_id, e.message.message.clone().unwrap()));
    }
}

fn check(source: &str, expected: &[(u64, &str)]) {
    check_methods(source, expected, ["GET", "POST", "GET"]);
}

fn check_methods(source: &str, expected: &[(u64, &str)], methods: [&str; 3]) {
    let host = Host::default();
    let rules = Engine
        .load(source)
        .unwrap()
        .with_phase_observer(host.clone());
    for method in methods {
        host.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let expected: Vec<_> = expected
            .iter()
            .filter(|_| method == methods[0])
            .map(|(id, msg)| (*id, (*msg).to_owned()))
            .collect();
        assert_eq!(*host.0.lock().unwrap(), expected, "delivery: {method}");
        assert_eq!(
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.clone().unwrap()))
                .collect::<Vec<_>>(),
            expected,
            "retained: {method}"
        );
    }
}

#[test]
fn lists_and_separate_directives_have_identical_garden_delivery() {
    for source in [
        include_str!("../../../../verification/static-id-list/list.conf"),
        include_str!("../../../../verification/static-id-list/separate.conf"),
        include_str!("../../../../verification/static-id-list/repeated.conf"),
    ] {
        check(source, &[(256702, "fern")]);
    }
    check(
        include_str!("../../../../verification/static-id-list/minimal.conf"),
        &[],
    );
}

#[test]
fn single_range_mixed_and_numeric_boundary_controls() {
    check(
        include_str!("../../../../verification/static-id-list/control.conf"),
        &[(256701, "iris"), (256702, "fern"), (256703, "lily")],
    );
    check(
        include_str!("../../../../verification/static-id-list/single.conf"),
        &[(256702, "fern"), (256703, "lily")],
    );
    check(
        include_str!("../../../../verification/static-id-list/range.conf"),
        &[(256703, "lily")],
    );
    check(
        include_str!("../../../../verification/static-id-list/mixed.conf"),
        &[],
    );
    check(
        include_str!("../../../../verification/static-id-list/boundary.conf"),
        &[(256701, "iris"), (256702, "fern"), (256703, "lily")],
    );
}

#[test]
fn existing_comma_form_and_directive_order_are_preserved() {
    let source = include_str!("../../../../verification/static-id-list/control.conf");
    for operand in ["256701,256703", "256701 , 256703"] {
        check(
            &format!("{source}SecRuleRemoveById {operand}\n"),
            &[(256702, "fern")],
        );
    }
    check(
        &format!("SecRuleRemoveById 256701 256703\n{source}"),
        &[(256702, "fern")],
    );
}

#[test]
fn invalid_list_members_keep_normal_line_diagnostics() {
    for operand in [
        "",
        "256701 garden",
        "256701 256703-nope",
        "256701 256703-256702",
        "256701,",
        ",256701",
        "256701,,256703",
        "256701 2147483648",
    ] {
        let error = Engine
            .load(&format!("SecRuleEngine On\nSecRuleRemoveById {operand}\n"))
            .unwrap_err();
        assert_eq!(error.line(), 2, "{operand:?}");
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
        let expected = if operand.is_empty() {
            "invalid or unsupported directive syntax"
        } else {
            "invalid SecRuleRemoveById"
        };
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn tab_decimal_groups_preserve_release_plant_delivery() {
    type Labels<'a> = &'a [(u64, &'a str)];
    let cases: &[(&str, Labels<'_>)] = &[
        (
            include_str!("../../../../verification/static-id-tabs/minimal.conf"),
            &[(73114, "mint")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/single.conf"),
            &[(73114, "mint"), (73117, "fern")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/tabs.conf"),
            &[(73114, "mint"), (73117, "fern")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/spaces.conf"),
            &[],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/tab-space.conf"),
            &[(73114, "mint")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/space-tab.conf"),
            &[(73117, "fern")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/range.conf"),
            &[(73117, "fern")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/range-tab.conf"),
            &[(73117, "fern")],
        ),
        (
            include_str!("../../../../verification/static-id-tabs/repeated.conf"),
            &[(73114, "mint"), (73117, "fern")],
        ),
    ];
    for (source, expected) in cases {
        check_methods(source, expected, ["HEAD", "PUT", "HEAD"]);
    }
}

#[test]
fn tab_decimal_errors_keep_typed_line_diagnostics() {
    for operand in [
        "73111\tgarden",
        "73111\t73114-nope",
        "2147483648\t73114",
        "73114-73111\t73117",
    ] {
        let error = Engine
            .load(&format!(
                "# synthetic plants\nSecRuleRemoveById {operand}\n"
            ))
            .unwrap_err();
        assert_eq!(error.line(), 2);
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
        assert!(error.to_string().contains("invalid SecRuleRemoveById"));
    }
}
