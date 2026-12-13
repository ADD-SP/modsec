use modsec_syntax::{Lexer, parse};
use std::{
    env,
    io::{self, Read},
    process::ExitCode,
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn run(mode: &str, input: &[u8]) -> String {
    match mode {
        "lex" => {
            let mut out = String::from("{\"mode\":\"lex\",\"tokens\":[");
            let mut first = true;
            for item in Lexer::new(input) {
                if !first {
                    out.push(',')
                }
                first = false;
                match item {
                    Ok(t) => out.push_str(&format!(
                        "{{\"kind\":\"{:?}\",\"start\":{},\"end\":{},\"bytes_hex\":\"{}\"}}",
                        t.kind,
                        t.span.start,
                        t.span.end,
                        hex(t.bytes)
                    )),
                    Err(e) => out.push_str(&format!(
                        "{{\"error\":\"{:?}\",\"start\":{},\"end\":{}}}",
                        e.kind, e.span.start, e.span.end
                    )),
                }
            }
            out.push_str("]}");
            out
        }
        "parser" | "ast" => match parse(input) {
            Ok(ds) => {
                let mut out = String::from("{\"mode\":\"ast\",\"directives\":[");
                for (i, d) in ds.iter().enumerate() {
                    if i > 0 {
                        out.push(',')
                    }
                    out.push_str(&format!(
                        "{{\"name_hex\":\"{}\",\"start\":{},\"end\":{},\"arguments\":[",
                        hex(d.name),
                        d.span.start,
                        d.span.end
                    ));
                    for (j, a) in d.arguments.iter().enumerate() {
                        if j > 0 {
                            out.push(',')
                        }
                        out.push_str(&format!(
                            "{{\"bytes_hex\":\"{}\",\"start\":{},\"end\":{},\"quoted\":{}}}",
                            hex(a.bytes),
                            a.span.start,
                            a.span.end,
                            a.quoted
                        ));
                    }
                    out.push_str("]}");
                }
                out.push_str("]}");
                out
            }
            Err(e) => format!("{{\"mode\":\"{}\",\"diagnostic\":\"{}\"}}", mode, e),
        },
        _ => String::from("{\"error\":\"mode must be lex, parser, or ast\"}"),
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 || !["lex", "parser", "ast"].contains(&args[1].as_str()) {
        eprintln!("usage: parser-observer lex|parser|ast < batch.bin");
        return ExitCode::from(2);
    }
    let mut data = Vec::new();
    if let Err(e) = io::stdin().read_to_end(&mut data) {
        eprintln!("stdin: {e}");
        return ExitCode::FAILURE;
    }
    // Batch protocol: each physical input line is one independent case; empty input is an empty batch.
    let cases: Vec<&[u8]> = if data.is_empty() {
        vec![]
    } else {
        data.split(|b| *b == b'\n').collect()
    };
    for (n, case) in cases.iter().enumerate() {
        let case = case.strip_suffix(b"\r").unwrap_or(case);
        println!("{{\"case\":{},\"observation\":{}}}", n, run(&args[1], case));
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_input_retains_byte_offsets() {
        let result = run("parser", b"SecRule x \"open");
        assert!(result.contains("UnterminatedQuote"));
        assert!(result.contains("10..15"));
    }
    #[test]
    fn empty_parser_batch_is_empty() {
        assert_eq!(parse(b"").unwrap().len(), 0);
        assert_eq!(parse(b"\n# comment\n").unwrap().len(), 0);
    }
}
