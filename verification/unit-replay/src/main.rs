use modsec::operators::{IpMatch, NumericOperator, StringOperator};
use modsec::validation::{ByteRange, invalid_url_encoding, invalid_utf8_encoding};
use modsec::{Transformation, apply_transformations};
use std::io::{self, BufRead};

fn decode(hex: &str) -> Result<Vec<u8>, &'static str> {
    if !hex.len().is_multiple_of(2) {
        return Err("invalid_hex_length");
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |b: u8| (b as char).to_digit(16).ok_or("invalid_hex");
            let high = digit(pair[0])?;
            let low = digit(pair[1])?;
            Ok(((high << 4) | low) as u8)
        })
        .collect()
}

fn process_line(line: &str) -> String {
    let fields: Vec<_> = line.split('\t').collect();
    if fields.len() == 2 && fields[0].starts_with("transform-") {
        let transform = match &fields[0][10..] {
            "none" => Some(Transformation::None),
            "lowercase" => Some(Transformation::Lowercase),
            "utf8toUnicode" => Some(Transformation::Utf8ToUnicode),
            "trim" => Some(Transformation::Trim),
            "compressWhitespace" => Some(Transformation::CompressWhitespace),
            "cmdLine" => Some(Transformation::CmdLine),
            "removeWhitespace" => Some(Transformation::RemoveWhitespace),
            "removeNulls" => Some(Transformation::RemoveNulls),
            "urlDecode" => Some(Transformation::UrlDecode),
            "urlDecodeUni" => Some(Transformation::UrlDecodeUni),
            "hexEncode" => Some(Transformation::HexEncode),
            "sha1" => Some(Transformation::Sha1),
            "htmlEntityDecode" => Some(Transformation::HtmlEntityDecode),
            "jsDecode" => Some(Transformation::JsDecode),
            "escapeSeqDecode" => Some(Transformation::EscapeSeqDecode),
            "cssDecode" => Some(Transformation::CssDecode),
            "normalizePath" => Some(Transformation::NormalizePath),
            "normalizePathWin" => Some(Transformation::NormalizePathWin),
            "base64Decode" => Some(Transformation::Base64Decode),
            "length" => Some(Transformation::Length),
            "replaceComments" => Some(Transformation::ReplaceComments),
            "removeCommentsChar" => Some(Transformation::RemoveCommentsChar),
            _ => None,
        };
        return match (transform, decode(fields[1])) {
            (Some(transform), Ok(input)) => apply_transformations(&input, &[transform])
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
            (_, Err(error)) => error.to_owned(),
            (None, _) => "unsupported_transformation".to_owned(),
        };
    }
    if fields.len() == 2 && fields[0] == "transform-chain" {
        let Ok(input) = decode(fields[1]) else {
            return "invalid_hex".to_owned();
        };
        return apply_transformations(&input, &[])
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
    }
    let result = (|| -> Result<bool, &'static str> {
        if fields.len() != 3 {
            return Err("adapter_field_count");
        }
        let input = decode(fields[1])?;
        let param = decode(fields[2])?;
        Ok(match fields[0] {
            "ipMatch" => {
                let parameter =
                    std::str::from_utf8(&param).map_err(|_| "invalid_ipmatch_parameter")?;
                IpMatch::parse(parameter)
                    .map_err(|_| "invalid_ipmatch_parameter")?
                    .evaluate(&input)
            }
            "validateByteRange" => ByteRange::parse(&param)
                .map_err(|_| "invalid_byte_range_parameter")?
                .matches(&input),
            "validateUrlEncoding" => invalid_url_encoding(&input),
            "validateUtf8Encoding" => invalid_utf8_encoding(&input),
            "beginsWith" => StringOperator::BeginsWith.evaluate(&input, &param),
            "contains" => StringOperator::Contains.evaluate(&input, &param),
            "endsWith" => StringOperator::EndsWith.evaluate(&input, &param),
            "within" => StringOperator::Within.evaluate(&input, &param),
            "streq" => StringOperator::Streq.evaluate(&input, &param),
            "eq" => NumericOperator::Eq.evaluate(&input, &param),
            "gt" => NumericOperator::Gt.evaluate(&input, &param),
            "ge" => NumericOperator::Ge.evaluate(&input, &param),
            "lt" => NumericOperator::Lt.evaluate(&input, &param),
            "le" => NumericOperator::Le.evaluate(&input, &param),
            _ => return Err("not_supported_operator"),
        })
    })();
    match result {
        Ok(v) => format!("observed\t{}", u8::from(v)),
        Err(e) => e.to_owned(),
    }
}

fn main() {
    if std::env::args().any(|arg| arg == "--stage") {
        run_stage_stream();
        return;
    }
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => println!("{}", process_line(&line)),
            Err(_) => break,
        }
    }
}

// Stage stream is byte preserving: RULES <hex>, then STAGE <id> <method-hex>\n.
// Responses are deliberately explicit: this first bridge supports request-header
// lifecycle observations only and refuses rather than fabricating other stages.
fn run_stage_stream() {
    use modsec::{Engine, Request};
    let stdin = io::stdin();
    let mut rules = None;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() == 2 && fields[0] == "RULES" {
            rules = match decode(fields[1]) {
                Ok(bytes) => match std::str::from_utf8(&bytes) {
                    Ok(source) => match Engine.load(source) {
                        Ok(set) => {
                            println!("LOAD\tok\t1");
                            Some(set)
                        }
                        Err(error) => {
                            println!("LOAD\terror\t{}", error);
                            None
                        }
                    },
                    Err(_) => {
                        println!("LOAD\terror\tinvalid_rules_utf8");
                        None
                    }
                },
                Err(error) => {
                    println!("LOAD\terror\t{error}");
                    None
                }
            };
        } else if fields.len() == 3 && fields[0] == "STAGE" {
            let Some(set) = rules.as_ref() else {
                println!("STAGE\t{}\terror\trules_unavailable", fields[1]);
                continue;
            };
            match decode(fields[2]) {
                Ok(method) => match std::str::from_utf8(&method) {
                    Ok(method) => {
                        let mut tx = set.transaction(Request::new(method));
                        match tx.process_request_headers() {
                            Ok(outcome) => println!(
                                "STAGE\t{}\t{:?}\t{}",
                                fields[1],
                                outcome,
                                tx.messages()
                                    .iter()
                                    .map(|m| m.rule_id.to_string())
                                    .collect::<Vec<_>>()
                                    .join(",")
                            ),
                            Err(error) => println!("STAGE\t{}\terror\t{}", fields[1], error),
                        }
                    }
                    Err(_) => println!("STAGE\t{}\terror\tinvalid_method_utf8", fields[1]),
                },
                Err(error) => println!("STAGE\t{}\terror\t{error}", fields[1]),
            }
        } else {
            println!("FRAME\terror\tmalformed_or_unsupported");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::process_line;
    use modsec::{Engine, Outcome, Request};

    // Public-API lifecycle smoke test used by the offline CRS adapter.  The
    // ruleset is loaded exactly once and transactions are deliberately ordered.
    #[test]
    fn public_engine_reuses_rules_across_ordered_transactions() {
        let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:73001,phase:1,deny,status:403\"\n";
        let rules = Engine.load(source).unwrap();
        for (method, expected) in [
            ("GET", Outcome::Continue),
            (
                "POST",
                Outcome::Deny {
                    status: 403,
                    rule_id: 73001,
                },
            ),
            ("GET", Outcome::Continue),
        ] {
            let mut transaction = rules.transaction(Request::new(method));
            assert_eq!(transaction.process_request_headers().unwrap(), expected);
            assert_eq!(
                transaction
                    .messages()
                    .iter()
                    .map(|m| m.rule_id)
                    .collect::<Vec<_>>(),
                if method == "POST" {
                    vec![73001]
                } else {
                    vec![]
                }
            );
        }
    }

    #[test]
    fn public_engine_load_diagnostics_are_not_adapter_errors() {
        let error = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@unknown x\" \"id:73002,phase:1\"\n")
            .unwrap_err();
        assert_eq!(error.line(), 2);
    }
    #[test]
    fn ip_match_known_answers_and_invalid_parameters() {
        assert_eq!(
            process_line("ipMatch\t31302e302e302e31\t31302e302e302e302f3234"),
            "observed\t1"
        );
        assert_eq!(
            process_line("ipMatch\t31302e302e312e31\t31302e302e302e302f3234"),
            "observed\t0"
        );
        assert_eq!(process_line("ipMatch\t3a3a31\t3a3a31"), "observed\t1");
        assert_eq!(
            process_line("ipMatch\t31302e302e302e31\t6e6f74"),
            "invalid_ipmatch_parameter"
        );
    }
    #[test]
    fn lowercase_returns_exact_output_bytes() {
        assert_eq!(process_line("transform-lowercase\t4142c3"), "6162c3");
        assert_eq!(process_line("transform-lowercase\t"), "");
    }
    #[test]
    fn mismatch_is_an_observation() {
        assert_eq!(process_line("beginsWith\t474554\t504f5354"), "observed\t0");
    }
    #[test]
    fn malformed_hex_is_an_error() {
        assert_eq!(process_line("contains\t4z\t47"), "invalid_hex");
    }
    #[test]
    fn unsupported_is_distinct() {
        assert_eq!(process_line("rx\t00\t00"), "not_supported_operator");
        assert_eq!(process_line("validateUrlEncoding\t2547\t"), "observed\t1");
        assert_eq!(process_line("validateUtf8Encoding\t80\t"), "observed\t1");
        assert_eq!(process_line("validateByteRange\t41\t3635"), "observed\t0");
        assert_eq!(
            process_line("validateByteRange\t41\t393939"),
            "invalid_byte_range_parameter"
        );
    }
    #[test]
    fn missing_fields_is_an_error() {
        assert_eq!(process_line("eq\t30"), "adapter_field_count");
    }
    #[test]
    fn binary_input_is_not_text_decoded() {
        assert_eq!(process_line("contains\t00ff\tff"), "observed\t1");
    }
}
