use modsec::{Engine, Header, Request, RuleLabelLookup};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let rules = match Engine.load(&text) {
        Ok(r) => r,
        Err(e) => {
            println!("load=-1\n{e:?}\n{e}");
            return;
        }
    };
    let ids = [
        71001, 252101, 252102, 276501, 276502, 276503, 276504, 276505,
    ];
    let kept: Vec<_> = ids
        .into_iter()
        .filter(|id| matches!(rules.rule_label(*id), RuleLabelLookup::Rule(_)))
        .collect();
    println!("load={} ids={kept:?}", kept.len());
    for (i, method) in ["HEAD", "GET", "HEAD"].into_iter().enumerate() {
        println!("tx={} method={method}", i + 1);
        let headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(method.as_bytes(), b"/fruit")
                .with_response_headers(&headers)
                .with_response_body(b"plum"),
        );
        let mut logged = 0;
        for p in 1..=5 {
            println!("stage={p}");
            let result = match p {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                4 => tx.process_response_body(),
                _ => tx.process_logging(),
            };
            println!(
                "result={result:?} fruit={:?}",
                tx.tx_get("fruit").unwrap().map(String::from_utf8_lossy)
            );
            for m in &tx.messages()[logged..] {
                println!("log={m:?}");
            }
            logged = tx.messages().len();
            if !matches!(result, Ok(modsec::Outcome::Continue)) {
                break;
            }
        }
    }
}
