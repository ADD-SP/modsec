use modsec::{Engine, Outcome, Request};
fn main() {
    for actions in ["id:248701", "id:248701,msg:'apple'", "id:248701,tag:'pear'", "id:248701,rev:'plum'", "id:248701,severity:NOTICE", "id:248701,ver:'mango'", "id:248701,logdata:'peach'", "id:248701,maturity:1,accuracy:2", "id:248701,msg:'apple',tag:'pear',rev:'plum',ver:'mango',logdata:'peach',severity:NOTICE,maturity:'1',accuracy:'2'", "id:248701,fruit:apple", "msg:'apple'", "id:0,msg:'apple'"] {
        for defaults in ["", "SecDefaultAction \"phase:1,pass,log\"\n", "SecDefaultAction \"phase:1,pass,nolog\"\n", "SecDefaultAction \"phase:2,pass,log\"\n"] {
            for later in [false, true] {
            let (before, after) = if later { ("", defaults) } else { (defaults, "") };
            let source = format!("SecRuleEngine On\nSecAuditEngine Off\n{before}SecRule REQUEST_METHOD \"@streq GET\" \"{actions}\"\n{after}");
            println!("actions={actions} later={later} default={}", defaults.escape_debug());
            match Engine.load(&source) {
                Err(error) => println!("load=rejected {error}"),
                Ok(rules) => {
                    println!("load=accepted label={:?}", rules.rule_label(248701));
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
