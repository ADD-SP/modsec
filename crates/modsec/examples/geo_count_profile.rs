//! Offline public API replay; see verification/geo-profile.
use modsec::{Engine, Header, Outcome, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let values: &[&[u8]] = &[b"linen", b"", b"\xff\0cloth"];
    let targets = [
        "&REQUEST_HEADERS:X-Textile",
        "&REQUEST_HEADERS:X-Missing",
        "&TX:missing",
        "REQUEST_HEADERS:X-Textile|&REQUEST_HEADERS:X-Missing",
        "&REQUEST_HEADERS:X-Textile|&REQUEST_HEADERS:X-Missing",
        "&REQUEST_HEADERS:/^X-Textile$/",
    ];
    let operands = [
        "@geoLookup",
        "!@geoLookup",
        "@GeOlOoKuP   ",
        "@streq linen",
        "@streq wool",
        "@eq 0",
        "@eq 1",
    ];
    for (target, name) in targets.iter().enumerate() {
        for (op, operand) in operands.iter().enumerate() {
            let source = format!(
                "SecRuleEngine On\nSecRule {name} \"{operand}\" \"id:277801,phase:1,deny,status:409\"\n"
            );
            let loaded = Engine.load(&source);
            println!("load {target} {op} {}", u8::from(loaded.is_ok()));
            let rules = match loaded {
                Ok(rules) => rules,
                Err(error) => {
                    eprintln!("target {target} operator {op}: {error}");
                    continue;
                }
            };
            for input in 0..=values.len() {
                let headers = values.get(input).map(|value| {
                    [Header {
                        name: b"X-Textile",
                        value,
                    }]
                });
                let request = Request::with_uri(b"GET", b"/textile");
                let request = headers
                    .as_ref()
                    .map_or(request, |headers| request.with_headers(headers));
                let mut tx = rules.transaction(request);
                let outcome = tx.process_request_headers()?;
                let (disruptive, status) = match outcome {
                    Outcome::Continue => (0, 200),
                    Outcome::Deny { status, .. } => (1, status),
                    other => return Err(format!("unexpected outcome: {other:?}").into()),
                };
                println!("eval {target} {op} {input} 1 {disruptive} {status}");
            }
        }
    }
    Ok(())
}
