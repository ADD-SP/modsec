use modsec::{Engine, Header, Request};
use std::{error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args().nth(1).ok_or("root")?;
    let filter = std::env::args().nth(2).ok_or("case")?;
    let inputs = fs::read_to_string(format!("{root}/inputs.tsv"))?;
    let mut current = String::new();
    let mut rules = None;
    for line in inputs.lines().skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f.len() != 5 {
            return Err("row".into());
        }
        let (case, index, method, uri, bucket) = (f[0], f[1], f[2], f[3], f[4]);
        if case != filter {
            continue;
        }
        if current != case {
            current = case.to_owned();
            rules = match Engine.load(&fs::read_to_string(format!("{root}/cases/{case}.conf"))?) {
                Ok(r) => {
                    println!("LOAD\t{case}\tOK");
                    Some(r)
                }
                Err(e) => {
                    println!("LOAD\t{case}\tERR\t{e:?}");
                    None
                }
            };
        }
        let Some(rules) = &rules else { continue };
        let mut headers = vec![Header {
            name: b"Host",
            value: b"fruit.invalid",
        }];
        if bucket != "-" {
            headers.push(Header {
                name: b"X-Bucket",
                value: bucket.as_bytes(),
            });
        }
        let request = Request::with_uri(method.as_bytes(), uri.as_bytes())
            .with_protocol(b"HTTP/1.1")
            .with_headers(&headers)
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"12345")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut tx = rules.transaction(request);
        let c = tx.process_connection();
        println!("RETURN\t{case}\t{index}\tconnection\t{c:?}");
        for phase in 1..=5 {
            let r = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                4 => tx.process_response_body(),
                _ => tx.process_logging(),
            };
            println!("RETURN\t{case}\t{index}\t{phase}\t{r:?}");
            for m in tx.messages() {
                println!(
                    "MSG\t{case}\t{index}\t{phase}\t{}\t{}\t{}",
                    m.rule_id,
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                );
            }
        }
    }
    Ok(())
}
