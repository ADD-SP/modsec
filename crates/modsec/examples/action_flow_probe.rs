//! Offline ordinary action evidence client. Reads local SecLang files only.
//!
//! Usage: `action_flow_probe [--method METHOD] [--uri URI] FILE...`.
//! Defaults remain GET and /path1?key=value for existing evidence scripts.
//! Every file uses the displayed input; a rule's method operand is not input.
use modsec::{Engine, Outcome, Request};

#[derive(Debug, PartialEq, Eq)]
struct Input {
    method: String,
    uri: String,
    paths: Vec<String>,
}

fn input(args: impl IntoIterator<Item = String>) -> Result<Input, &'static str> {
    let mut input = Input {
        method: "GET".to_owned(),
        uri: "/path1?key=value".to_owned(),
        paths: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--method" => {
                input.method = args
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or("--method requires a nonempty method")?;
            }
            "--uri" => {
                input.uri = args
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or("--uri requires a nonempty URI")?;
            }
            flag if flag.starts_with("--") => return Err("unknown option"),
            _ => input.paths.push(arg),
        }
    }
    if input.paths.is_empty() {
        return Err("at least one local SecLang file is required");
    }
    Ok(input)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = input(std::env::args().skip(1))?;
    for path in input.paths {
        println!("file\t{path}");
        println!("request\t{:?}\t{:?}", input.method, input.uri);
        let source = std::fs::read_to_string(path)?;
        let rules = match Engine.load(&source) {
            Ok(rules) => rules,
            Err(error) => {
                println!("load\treject\t{:?}\t{error}", error.kind());
                continue;
            }
        };
        println!("load\taccept");
        let mut tx = rules.transaction(Request::with_uri(
            input.method.as_bytes(),
            input.uri.as_bytes(),
        ));
        for phase in 1..=5 {
            let outcome = match phase {
                1 => tx.process_request_headers()?,
                2 => tx.process_request_body()?,
                3 => tx.process_response_headers()?,
                4 => tx.process_response_body()?,
                _ => tx.process_logging()?,
            };
            let status = match outcome {
                Outcome::Deny { status, .. } => status,
                _ => 0,
            };
            println!("stage\t{phase}\t{status}\t{outcome:?}");
        }
        for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
            println!(
                "message\t{}:{}:{:?}:{:?}",
                context.phase, message.rule_id, message.message, message.logdata
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::input;

    fn parse(args: &[&str]) -> Result<super::Input, &'static str> {
        input(args.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn defaults_and_explicit_inputs_are_not_inferred_from_rule_source() {
        let defaults = parse(&["hit.conf", "miss.conf"]).unwrap();
        assert_eq!(defaults.method, "GET");
        assert_eq!(defaults.uri, "/path1?key=value");
        assert_eq!(defaults.paths, ["hit.conf", "miss.conf"]);
        let explicit = parse(&["--method", "POST", "--uri", "/ordinary", "hit.conf"]).unwrap();
        assert_eq!(explicit.method, "POST");
        assert_eq!(explicit.uri, "/ordinary");
        let source = include_str!("../../../verification/gaps/evidence/T2821/original/hit.conf");
        let rules = modsec::Engine.load(source).unwrap();
        for (request, expected) in [
            (defaults, modsec::Outcome::Continue),
            (
                explicit,
                modsec::Outcome::Deny {
                    status: 418,
                    rule_id: 28001,
                },
            ),
        ] {
            let mut tx = rules.transaction(modsec::Request::with_uri(
                request.method.as_bytes(),
                request.uri.as_bytes(),
            ));
            assert_eq!(tx.process_request_headers().unwrap(), expected);
        }
    }

    #[test]
    fn invalid_or_missing_inputs_fail_instead_of_silent_defaults() {
        for args in [
            &[][..],
            &["--method"],
            &["--uri"],
            &["--method", "", "a.conf"],
            &["--uri", "", "a.conf"],
            &["--method", "--uri", "a.conf"],
            &["--unknown", "a.conf"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }
}
