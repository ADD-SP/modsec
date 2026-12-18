use modsec::{Engine, Outcome, Request};

fn main() {
    for op in ["@rx", "@rxGlobal"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"{op} ^(pear|plum)$\" \"id:24,phase:1,deny,status:409,nolog,capture\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["pear", "fig", "", "plum", "pear"] {
            let mut tx = rules.transaction(Request::new(method));
            let outcome = tx.process_request_headers().unwrap();
            let (intervention, status) = match outcome {
                Outcome::Deny { status, .. } => (1, status),
                Outcome::Continue => (0, 200),
                other => panic!("unexpected outcome: {other:?}"),
            };
            let full = tx.tx_get("0").unwrap().map(String::from_utf8_lossy);
            let group = tx.tx_get("1").unwrap().map(String::from_utf8_lossy);
            println!(
                "operator={op} method=[{method}] load=1 uri_ok=1 headers_ok=1 intervention={intervention} status={status} capture0={} capture1={}",
                full.as_deref().unwrap_or("<absent>"),
                group.as_deref().unwrap_or("<absent>")
            );
        }
    }
}
