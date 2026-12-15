use modsec::{Engine, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for spelling in ["RULE.rev", "RULE:rev", "RULE.REV", "rule.rev"] {
        for revision in [None, Some("7"), Some("007"), Some("Pear")] {
            let mut rules_text = String::from("SecRuleEngine On\n");
            rules_text.push_str("SecRule REQUEST_METHOD \"@streq GET\" \"id:41001,phase:1,pass,nolog,rev:'91',setvar:'tx.previous=%{RULE.rev}'\"\n");
            rules_text
                .push_str("SecRule REQUEST_METHOD \"@streq GET\" \"id:41002,phase:1,pass,nolog,");
            if let Some(rev) = revision {
                rules_text.push_str(&format!("rev:'{rev}',"));
            }
            rules_text.push_str(&format!(
                "setvar:'tx.value=%{{{spelling}}}',setvar:'tx.wrapped=L%{{{spelling}}}R'\"\n"
            ));
            rules_text.push_str("SecRule TX:wrapped \"@rx ^\" \"id:41003,phase:1,pass,log,msg:'apple',logdata:'wrapped=[%{TX.wrapped}] value=[%{TX.value}] previous=[%{TX.previous}]'\"\n");
            for (value, label, id) in [
                ("LR", "cherry", 41010),
                ("L7R", "date", 41011),
                ("L007R", "fig", 41012),
                ("LPearR", "grape", 41013),
                ("L91R", "kiwi", 41014),
            ] {
                rules_text.push_str(&format!("SecRule TX:wrapped \"@streq {value}\" \"id:{id},phase:1,pass,log,msg:'{label}'\"\n"));
            }
            rules_text.push_str("SecRule &TX:value \"@eq 1\" \"id:41020,phase:1,pass,log,msg:'lemon'\"\nSecRule &TX:value \"@eq 0\" \"id:41021,phase:1,pass,log,msg:'mango'\"\n");
            println!(
                "CASE spelling={spelling} rev={}",
                revision.unwrap_or("ABSENT")
            );
            println!("RULES\n{rules_text}LOAD=ok");
            let rules = Engine.load(&rules_text)?;
            for method in ["GET", "POST", "GET"] {
                let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
                let result = tx.process_request_headers()?;
                println!(
                    "TX={method} result={result:?} messages={}",
                    tx.messages().len()
                );
                for msg in tx.messages() {
                    println!(
                        "message={} data={}",
                        msg.message.as_deref().unwrap_or(""),
                        msg.logdata.as_deref().unwrap_or("")
                    );
                }
            }
        }
    }
    let macro_revision = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:41991,phase:1,pass,rev:'%{TX.fruit}',setvar:TX.fruit=apple,setvar:TX.revision=%{RULE:rev}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:41992,phase:1,pass,msg:'revision-bytes',logdata:'[%{TX.revision}]'\"\n",
    );
    println!("CASE macro-looking-revision\nRULES\n{macro_revision}LOAD=ok");
    let rules = Engine.load(macro_revision)?;
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers()?;
    for msg in tx.messages() {
        println!(
            "message={} data={}",
            msg.message.as_deref().unwrap_or(""),
            msg.logdata.as_deref().unwrap_or("")
        );
    }
    Ok(())
}
