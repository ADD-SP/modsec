use modsec::{Engine, Header, Request};
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args()
        .nth(1)
        .ok_or("usage: t1801_rust_client FIXTURE_ROOT")?;
    let inputs = fs::read_to_string(format!("{root}/inputs.tsv"))?;
    let mut current = String::new();
    let mut rules = None;
    for line in inputs.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 6 {
            return Err("invalid inputs.tsv row".into());
        }
        let [fixture, index, mode, bucket, write, delete] = fields.as_slice() else {
            unreachable!()
        };
        if *fixture != current {
            let source = fs::read_to_string(format!("{root}/fixtures/{fixture}.conf"))?;
            rules = Some(Engine.load(&source)?);
            current = (*fixture).to_owned();
            println!("LOAD\t{fixture}\tOK");
        }
        let mut headers = vec![Header {
            name: b"Host",
            value: b"fruit.invalid",
        }];
        let mode_header = Header {
            name: b"X-Mode",
            value: mode.as_bytes(),
        };
        headers.push(mode_header);
        let bucket_value = if *bucket == "empty" { "" } else { bucket };
        if *bucket != "-" {
            headers.push(Header {
                name: b"X-Bucket",
                value: bucket_value.as_bytes(),
            });
        }
        if *write != "-" {
            headers.push(Header {
                name: b"X-Write",
                value: write.as_bytes(),
            });
            if *mode == "control" {
                headers.push(Header {
                    name: b"X-Mark",
                    value: bucket_value.as_bytes(),
                });
            }
        }
        if *delete != "-" {
            headers.push(Header {
                name: b"X-Delete",
                value: delete.as_bytes(),
            });
        }
        let uri = format!("/fruit/{fixture}/{index}");
        let request = Request::with_uri(b"GET", uri.as_bytes())
            .with_protocol(b"HTTP/1.1")
            .with_headers(&headers);
        let mut tx = rules
            .as_ref()
            .ok_or("rules not loaded")?
            .transaction(request);
        let outcome = tx.process_request_headers()?;
        println!("TX\t{fixture}\t{index}\t{outcome:?}");
        for message in tx.messages() {
            println!(
                "MSG\t{fixture}\t{index}\t{}\t{}\t{}",
                message.rule_id,
                message.message.as_deref().unwrap_or(""),
                message.logdata.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
