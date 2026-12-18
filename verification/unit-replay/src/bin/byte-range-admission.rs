//! Offline strict-constructor and operational byte-range observation client.
use modsec::{Engine, Request, validation::ByteRange};

fn observe(parameter: &str, input: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    // Keep this probe deliberately bounded to ordinary byte-range syntax/errors.
    if !parameter
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" ,-+".contains(&b))
    {
        return Err("unsupported probe parameter".into());
    }
    let component = ByteRange::parse(parameter.as_bytes());
    if let Err(error) = &component {
        eprintln!("component: {error}");
    }
    let initialized = component.is_ok();
    let component_match = component.ok().map(|range| range.matches(input));
    let text = format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange {parameter}\" \"id:298201,phase:1,deny,status:409\"\n"
    );
    let loaded = Engine.load(&text);
    if let Err(error) = &loaded {
        eprintln!("load: {error}");
    }
    let accepted = loaded.is_ok();
    let mut matched = None;
    if let Ok(rules) = loaded {
        let mut tx = rules.transaction(Request::with_uri(input, b"/"));
        matched = Some(matches!(
            tx.process_request_headers()?,
            modsec::Outcome::Deny { .. }
        ));
    }
    let optional = |value: Option<bool>| value.map_or("null", |v| if v { "true" } else { "false" });
    Ok(format!(
        "{{\"initialized\":{initialized},\"component_match\":{},\"accepted\":{accepted},\"intervened\":{}}}",
        optional(component_match),
        optional(matched)
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("usage: byte-range-admission PARAMETER INPUT".into());
    }
    println!("{}", observe(&args[1], args[2].as_bytes())?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::observe;

    #[test]
    fn strict_rejection_and_known_answers() {
        for parameter in ["", "xxx", "65,xxx,66", "256", "90-65"] {
            assert_eq!(
                observe(parameter, b"TestCase").unwrap(),
                "{\"initialized\":false,\"component_match\":null,\"accepted\":false,\"intervened\":null}"
            );
        }
        assert_eq!(
            observe("65-90", b"A").unwrap(),
            "{\"initialized\":true,\"component_match\":false,\"accepted\":true,\"intervened\":false}"
        );
        assert_eq!(
            observe("65-90", b"a").unwrap(),
            "{\"initialized\":true,\"component_match\":true,\"accepted\":true,\"intervened\":true}"
        );
        assert!(observe("65\"", b"A").is_err());
    }
}
