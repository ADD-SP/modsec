use modsec::{Engine, Header, Request};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os().len() != 1 {
        return Err("no arguments accepted".into());
    }
    let input = include_str!("../fixtures.rules");
    const EXPECTED: &str = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'"
"#;
    if input != EXPECTED {
        return Err("fixture drift".into());
    }
    println!("READ\t{}", hex(input.as_bytes()));
    let rules = Engine.load(input)?;
    println!("LOAD\taccepted");
    for (i, (method, fruit)) in [
        ("GET", "pear"),
        ("POST", "pear"),
        ("GET", "pear"),
        ("GET", "apple"),
    ]
    .iter()
    .enumerate()
    {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit.as_bytes(),
        }];
        let mut tx = rules.transaction(
            Request::with_uri(method.as_bytes(), b"/fruit/item").with_headers(&headers),
        );
        let result = tx.process_request_headers();
        println!(
            "TX\t{i}\t{method}\t{fruit}\t{result:?}\t{}",
            tx.messages().len()
        );
        result?;
        for m in tx.messages() {
            println!(
                "MSG\t{i}\t{}\t{}\t{}\t{}",
                m.rule_id,
                hex(m.message.as_deref().unwrap_or("").as_bytes()),
                hex(m.logdata.as_deref().unwrap_or("").as_bytes()),
                m.tags
                    .iter()
                    .map(|s| hex(s.as_bytes()))
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
    }
    Ok(())
}
