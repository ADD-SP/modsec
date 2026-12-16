use modsec::{Engine, Header, Request};
fn decode(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap()).collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1])?;
    let inputs = std::fs::read_to_string(&args[2])?;
    let rules = Engine.load(&source)?;
    println!("LOAD\taccepted");
    for line in inputs.lines() {
        let (case, values) = line.split_once('\t').ok_or("invalid TSV")?;
        let values: Vec<_> = if values == "-" { vec![] } else { values.split(',').map(decode).collect() };
        let mut headers = vec![Header { name: b"Host", value: b"synthetic.local" }];
        headers.extend(values.iter().map(|v| Header { name: b"X-Textile", value: v }));
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile-check").with_headers(&headers));
        println!("CASE\t{case}");
        let mut seen = 0;
        for phase in 1..=2 {
            let outcome = if phase == 1 { tx.process_request_headers()? } else { tx.process_request_body()? };
            println!("PHASE\t{phase}\t{outcome:?}");
            for m in &tx.messages()[seen..] {
                println!("MSG\t{phase}\t{}\t{}", m.rule_id, m.message.as_deref().unwrap_or(""));
            }
            seen = tx.messages().len();
        }
        println!("TX_RUST_ONLY\t{:?}", tx.tx_get("label")?);
    }
    Ok(())
}
