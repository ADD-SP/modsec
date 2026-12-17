use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Deliveries(Arc<Mutex<Vec<String>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "delivery|{}|{}|{}",
            event.rule_id,
            event.message.message.as_deref().unwrap_or_default(),
            event.message.logdata.as_deref().unwrap_or_default()
        ));
    }
}

fn compare(variant: &str) {
    let directory = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/SCALAR-MEMBER-MULTIMATCH-001/"
    );
    let source = std::fs::read_to_string(format!("{directory}{variant}.conf")).unwrap();
    let reference = std::fs::read_to_string(format!("{directory}native-{variant}.txt")).unwrap();
    let deliveries = Deliveries::default();
    let rules = Engine
        .load(&source)
        .unwrap()
        .with_phase_observer(deliveries.clone());
    let mut actual = String::new();
    let uris = std::fs::read_to_string(format!("{directory}uris.txt")).unwrap();
    for uri in uris.lines() {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        actual.push_str(&format!("{uri} result=1\nlater=1,1,1,1 intervention=0\n"));
        for m in tx.messages() {
            actual.push_str(&format!(
                "{}|{}|{}\n",
                m.rule_id,
                m.message.as_deref().unwrap_or_default(),
                m.logdata.as_deref().unwrap_or_default()
            ));
        }
        if let Some(data) = tx.messages().last().and_then(|m| m.logdata.as_deref()) {
            for field in data.split(';') {
                let (key, value) = field.split_once('=').unwrap();
                let key = if key == "capture" { "1" } else { key };
                assert_eq!(
                    tx.tx_get(key).unwrap().unwrap_or_default(),
                    value.as_bytes(),
                    "{variant}: {uri}: {key}"
                );
            }
        }
    }
    let callback_reference =
        std::fs::read_to_string(format!("{directory}native-{variant}.stderr")).unwrap();
    let expected_deliveries: Vec<_> = callback_reference
        .lines()
        .filter(|line| line.starts_with("delivery|"))
        .collect();
    assert_eq!(
        *deliveries.0.lock().unwrap(),
        expected_deliveries,
        "{variant}: host deliveries"
    );
    println!("{variant}\n{actual}");
    assert_eq!(actual, reference, "{variant}");
}

#[test]
fn published_scalar_member_observation() {
    compare("published");
}
#[test]
fn terminal_scalar_member_rounds() {
    compare("terminal");
}
#[test]
fn interior_scalar_member_rounds_before_open_or_closed_gate() {
    compare("interior");
}
#[test]
fn scalar_member_rounds_return_to_prior_spelling() {
    compare("return");
}
#[test]
fn scalar_member_adjacent_identity_rounds_are_not_repeated() {
    compare("identity");
}
#[test]
fn scalar_member_without_multimatch_keeps_final_only() {
    compare("single");
}
#[test]
fn scalar_member_string_rounds_without_capture() {
    compare("string");
}
#[test]
fn two_scalar_members_commit_only_their_own_rounds() {
    compare("two");
}

#[test]
fn scalar_member_unknown_transformation_is_a_load_error() {
    assert!(
        Engine
            .load(
                r#"SecRule REQUEST_METHOD "@streq GET" "id:952310,phase:1,pass,log,chain"
SecRule REQUEST_URI "@contains damson" "multiMatch,t:none,t:unknownFruitTransform""#
            )
            .is_err()
    );
}
