use modsec::{Engine, Header, Request};
use std::{env, fs};

type Headers = Vec<(String, String)>;

struct Case {
    name: String,
    request: Headers,
    response: Headers,
}

fn headers(hs: &[(String, String)]) -> Vec<Header<'_>> {
    hs.iter()
        .map(|(n, v)| Header {
            name: n.as_bytes(),
            value: v.as_bytes(),
        })
        .collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    let rules = Engine.load(&fs::read_to_string(&a[1])?)?;
    println!("LOAD accepted");
    let data = fs::read_to_string(&a[2])?;
    let mut cases: Vec<Case> = Vec::new();
    if a[3] == "original" {
        for line in data.lines() {
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 3 {
                return Err("invalid original TSV".into());
            }
            let parse = |s: &str| -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
                s.split(';')
                    .map(|h| {
                        let (n, v) = h.split_once('=').ok_or("invalid header")?;
                        Ok((n.into(), v.into()))
                    })
                    .collect()
            };
            cases.push(Case {
                name: f[0].into(),
                request: parse(f[1])?,
                response: parse(f[2])?,
            });
        }
    } else {
        for line in data.lines() {
            if let Some(n) = line.strip_prefix("CASE\t") {
                cases.push(Case {
                    name: n.into(),
                    request: Vec::new(),
                    response: Vec::new(),
                });
            } else if !line.is_empty() {
                let (n, v) = line.split_once('\t').ok_or("invalid header")?;
                let case = cases.last_mut().ok_or("missing case")?;
                let target = if a[3] == "request" {
                    &mut case.request
                } else {
                    &mut case.response
                };
                target.push((n.into(), v.into()));
            }
        }
    }
    for Case {
        name,
        request: req,
        response: resp,
    } in cases
    {
        // Construct explicitly to retain input lifetimes through all phases.
        let reqh = headers(&req);
        let resph = headers(&resp);
        let uri = if a[3] == "original" {
            b"/orchard-probe".as_slice()
        } else {
            b"/fruit".as_slice()
        };
        let input = Request::with_uri(b"GET", uri)
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_headers(&reqh)
            .with_response_headers(&resph)
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut tx = rules.transaction(input);
        println!("CASE {name}");
        for (n, v) in req.iter().chain(resp.iter()) {
            println!("INPUT {n:?} {v:?}");
        }
        println!("P1 {:?}", tx.process_request_headers());
        println!("P2 {:?}", tx.process_request_body());
        println!("P3 {:?}", tx.process_response_headers());
        println!("P4 {:?}", tx.process_response_body());
        println!("P5 {:?}", tx.process_logging());
        for m in tx.messages() {
            println!(
                "LOG {} MSG {:?} DATA {:?}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        for k in [
            "hits",
            "trace",
            "label",
            "val",
            "saved",
            "savedname",
            "name",
            "value",
        ] {
            println!("TX {k} {:?}", tx.tx_get(k)?.map(String::from_utf8_lossy));
        }
    }
    Ok(())
}
