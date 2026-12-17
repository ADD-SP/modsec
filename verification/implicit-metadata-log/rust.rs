use modsec::{Engine, Outcome, Request};
fn main() {
    for actions in ["id:251401,accuracy:4,maturity:6,nolog", "id:251401,maturity:6,accuracy:4", "id:251401,accuracy:4", "id:251401,maturity:6", "id:251401,accuracy:'4',maturity:'6',nolog", "id:251401,accuracy:'4',maturity:'6'", "id:251401,nolog,accuracy:4,maturity:6", "id:251401,log,accuracy:4,maturity:6", "id:251401,accuracy:4,log", "id:251401,accuracy:'4',nolog", "id:251401", "id:251401,maturity:6,nolog", "id:251401,accuracy:4,maturity:'6'", "id:251401,accuracy:apple", "id:251401,accuracy:2147483648", "id:251401,accuracy:'4'"] {
        for defaults in ["", "SecDefaultAction \"phase:1,pass,log\"\n", "SecDefaultAction \"phase:1,pass,nolog\"\n", "SecDefaultAction \"phase:2,pass,log\"\n"] {
            for later in [false, true] {
            let (before, after) = if later { ("", defaults) } else { (defaults, "") };
            let source = format!("SecRuleEngine On\nSecAuditEngine Off\n{before}SecRule REQUEST_METHOD \"@streq GET\" \"{actions}\"\n{after}");
            println!("actions={actions} later={later} default={}", defaults.escape_debug());
            match Engine.load(&source) {
                Err(error) => println!("load=rejected {error}"),
                Ok(rules) => {
                    println!("load=accepted label={:?}", rules.rule_label(251401));
                    for method in ["GET", "POST", "GET"] {
                        let mut tx = rules.transaction(Request::new(method));
                        let outcome = tx.process_request_headers().unwrap();
                        assert_eq!(outcome, Outcome::Continue);
                        println!("method={method} outcome={outcome:?} messages={:?}", tx.messages());
                    }
                }
            }
            }
        }
    }
}
