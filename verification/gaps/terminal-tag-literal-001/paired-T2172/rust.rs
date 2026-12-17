use modsec::{Engine, Header, Request, RuleLabelLookup};
fn hex(s: &str) -> String { s.bytes().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    for path in std::fs::read_to_string(&args[1])?.lines() {
        println!("FILE\t{path}");
        let bytes = std::fs::read_to_string(path)?;
        let result = if args[2] == "file" { Engine.load_file(path).map_err(|e| e.to_string()) } else { Engine.load(&bytes).map_err(|e| e.to_string()) };
        let rules = match result {
            Ok(r) => { println!("LOAD\tOK"); r }
            Err(e) => { println!("LOAD\tERR\nERROR\t{}", hex(&e.to_string())); continue; }
        };
        println!("LABEL_LOOKUP\t{:?}", rules.enrolled_declarations().map(|d| {
            let id = d.enrollment.declared_id.unwrap();
            (id, format!("{:?}", rules.rule_label(id)))
        }).collect::<Vec<_>>());
        for (i, (method, uri)) in [("OPTIONS","/pear"),("GET","/pear"),("OPTIONS","/pear"),("POST","/pear"),("HEAD","/quince"),("GET","/quince"),("HEAD","/plum"),("HEAD","/quince")].iter().enumerate() {
            println!("TX\t{i}\t{method}\t{uri}");
            let request_headers = [Header { name:b"Host", value:b"quince.invalid" }];
            let response_headers = [Header { name:b"Content-Type", value:b"text/plain" }];
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes())
                .with_protocol(b"HTTP/1.1").with_headers(&request_headers)
                .with_remote_addr(b"127.0.0.1").with_remote_port(b"2083")
                .with_server_addr(b"127.0.0.1").with_server_port(b"80")
                .with_response_status(200).with_response_protocol(b"HTTP/1.1")
                .with_response_headers(&response_headers));
            for phase in 0..6 {
                let result = match phase {0=>tx.process_connection(),1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
                println!("RETURN\t{phase}\t{result:?}\nCOUNT\t{phase}\t{}",tx.messages().len());
                for (j,m) in tx.messages().iter().enumerate() {
                    match rules.rule_label(m.rule_id) {
                        RuleLabelLookup::Rule(label) => {
                            assert_eq!(label.phase, 1);
                            assert_eq!(label.message, m.message.as_deref());
                            assert_eq!(label.logdata, m.logdata.as_deref());
                            assert_eq!(label.tags, m.tags);
                        }
                        other => panic!("ordinary rule label missing: {other:?}"),
                    }
                    println!("MSG\t{phase}\t{j}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));
                    if let Some(o)=rules.rule_origin(m.rule_id) { println!("ORIGIN\t{phase}\t{j}\t{}\t{}",hex(&o.path().display().to_string()),o.line()); }
                    for (k,tag) in m.tags.iter().enumerate() { println!("TAG\t{phase}\t{j}\t{k}\t{}",hex(tag)); }
                }
            }
        }
    }
    Ok(())
}
