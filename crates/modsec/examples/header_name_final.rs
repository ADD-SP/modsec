use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
#[derive(Clone, Debug)]
struct Delivery;
impl Observer for Delivery {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        println!(
            "D|{}|{}",
            event.message.message.as_deref().unwrap_or(""),
            event.message.logdata.as_deref().unwrap_or("")
        );
    }
}
fn main() {
    let config = std::env::var("GARDEN_CONFIG").expect("GARDEN_CONFIG config path");
    let input = std::fs::read_to_string(std::env::var("GARDEN_INPUT").unwrap()).unwrap();
    let rules = Engine
        .load(&std::fs::read_to_string(config).unwrap())
        .unwrap()
        .with_phase_observer(Delivery);
    println!("LOAD");
    for (index, row) in input.lines().enumerate() {
        println!("T|{index}");
        let headers: Vec<_> = row
            .split('\t')
            .filter_map(|f| f.split_once(':'))
            .map(|(name, value)| Header {
                name: name.as_bytes(),
                value: value.as_bytes(),
            })
            .collect();
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/greenhouse")
                .with_request_body(b"")
                .with_headers(&headers)
                .with_response_headers(&headers),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        for m in tx.messages() {
            println!(
                "R|{}|{}",
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
