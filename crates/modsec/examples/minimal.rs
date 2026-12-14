use modsec::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::new();
    let rules = engine.load_rules(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"",
    )?;
    for method in [b"GET".as_slice(), b"POST", b"GET"] {
        let mut transaction = engine.transaction(&rules, method, b"/example");
        match transaction.process_request_headers() {
            Some(intervention) => println!("deny: {}", intervention.status),
            None => println!("no intervention"),
        }
    }
    Ok(())
}
