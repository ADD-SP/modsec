use modsec::{Engine, Outcome, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let source = std::fs::read_to_string(path).unwrap();
    let rules = Engine.load(&source).unwrap();
    for run in 0..3 {
        let (method, uri) = if run == 2 {
            (b"GET".as_slice(), b"/grove?pear=fig".as_slice())
        } else {
            (b"Salak".as_slice(), b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava".as_slice())
        };
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        for phase in 1..=2 {
            let result = if phase == 1 { tx.process_request_headers() } else { tx.process_request_body() }.unwrap();
            println!("run={run} phase={phase} continue={}", u8::from(result == Outcome::Continue));
            for m in tx.messages() {
                println!("{}\t{}\t{}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
            }
        }
    }
}
