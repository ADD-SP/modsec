use modsec::{Engine, Header, MessageObservation, Observer, PhaseEvent, Request};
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
    let args: Vec<_> = std::env::args().collect();
    let rules = Engine
        .load(&std::fs::read_to_string(&args[1]).unwrap())
        .unwrap()
        .with_phase_observer(Delivery);
    let input = std::fs::read_to_string(&args[2]).unwrap();
    println!("LOAD");
    for (index, row) in input.lines().enumerate() {
        println!("T|{index}");
        let mut headers = vec![Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        headers.extend(
            row.split('\t')
                .filter_map(|field| field.split_once(':'))
                .map(|(name, value)| Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }),
        );
        let request = [Header {
            name: b"X-Garden",
            value: b"request-pear",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden")
                .with_headers(&request)
                .with_response_headers(&headers)
                .with_response_status(200)
                .with_response_protocol(b"HTTP/1.1")
                .with_response_body(b"garden pear"),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        for m in tx.messages() {
            println!(
                "R|{}|{}",
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
