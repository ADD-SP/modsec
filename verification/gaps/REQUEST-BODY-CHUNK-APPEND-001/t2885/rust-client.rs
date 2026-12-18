use modsec::{Engine, Header, Outcome, Request, RequestBodyBuffer};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string(std::env::args().nth(1).ok_or("missing config")?)?;
    let rules = Engine.load(&source)?;
    let fixtures: &[(&str, &[&[u8]])] = &[
        ("whole", &[b"banana"]),
        ("split", &[b"ba", b"na", b"na"]),
        ("split-empty", &[b"ba", b"", b"nana"]),
        ("empty-only", &[b""]),
        ("absent", &[]),
        ("boundary-whole", &[b"bananaaa"]),
        ("boundary-split", &[b"bana", b"naaa"]),
        ("beyond-whole", &[b"bananaaaa"]),
        ("beyond-split", &[b"bana", b"naaaa"]),
        ("beyond-after-boundary", &[b"bananaaa", b"a"]),
        ("fresh-whole", &[b"banana"]),
    ];
    for &(name, chunks) in fixtures {
        let headers = [
            Header {
                name: b"Host",
                value: b"fruit.invalid",
            },
            Header {
                name: b"Content-Type",
                value: b"text/plain",
            },
        ];
        let mut storage = RequestBodyBuffer::new();
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&headers));
        let phase1 = tx.process_request_headers()?;
        println!(
            "PHASE\t{name}\tphase1\t{}",
            i32::from(phase1 == Outcome::Continue)
        );
        let mut input = tx.begin_request_body_append(&mut storage)?;
        for chunk in chunks {
            let result = input.append(chunk)?;
            println!(
                "APPEND\t{name}\t{}\t{}\t{}\t{}",
                i32::from(result.append_succeeded),
                result.retained_len,
                i32::from(result.intervention_status.is_some()),
                result.intervention_status.unwrap_or(200)
            );
        }
        input.finish();
        let phase2 = tx.process_request_body()?;
        println!(
            "PHASE\t{name}\tphase2\t{}",
            i32::from(phase2 == Outcome::Continue)
        );
        for message in tx
            .messages()
            .iter()
            .filter(|message| [41702, 41703].contains(&message.rule_id))
        {
            println!(
                "LOG\t{name}\t{}\t{}",
                message.rule_id,
                message.message.as_deref().unwrap_or("")
            );
        }
        let logging = tx.process_logging()?;
        println!(
            "PHASE\t{name}\tlogging\t{}",
            i32::from(logging == Outcome::Continue)
        );
        println!(
            "BODY\t{name}\t{}",
            String::from_utf8_lossy(tx.request_body().unwrap_or_default())
        );
    }
    Ok(())
}
