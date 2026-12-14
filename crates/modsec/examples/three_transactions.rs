use modsec::{Engine, Outcome, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n")?;
    for method in ["GET", "POST", "GET"] {
        let mut transaction = rules.transaction(Request::with_uri(method.as_bytes(), b"/example"));
        let outcome = transaction.process_request_headers().unwrap();
        println!("{method}: {outcome:?}");
        if method == "POST" {
            assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 403,
                    rule_id: 1001
                }
            );
        }
    }
    Ok(())
}
