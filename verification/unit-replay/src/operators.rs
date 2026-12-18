use modsec::operators::{IpMatch, NumericOperator, StringOperator};
use modsec::phrase::PhraseMatcher;
use modsec::regex::Regex;
use modsec::validation::{ByteRange, invalid_url_encoding, invalid_utf8_encoding};

// Verification-only component calls; no fixture expectations enter this module.
pub(crate) fn process(fields: &[&str]) -> String {
    let initialized = fields
        .first()
        .and_then(|name| name.strip_prefix("initialized-"));
    let mut normalized = fields.to_vec();
    if let Some(name) = initialized {
        normalized[0] = name;
    }
    let fields = normalized.as_slice();
    let mut initialization_ok = true;
    let result = (|| -> Result<bool, &'static str> {
        if fields.len() != 3 {
            return Err("adapter_field_count");
        }
        if initialized.is_some()
            && !matches!(
                fields[0],
                "rx" | "rxGlobal" | "pm" | "pmFromFile" | "validateByteRange"
            )
        {
            return Err("no_component_initialization");
        }
        let input = crate::decode(fields[1])?;
        let param = crate::decode(fields[2])?;
        Ok(match fields[0] {
            "pmFromFile" if initialized.is_some() => {
                let path = std::str::from_utf8(&param).map_err(|_| "invalid_local_path")?;
                let path = std::path::Path::new(path);
                if path.as_os_str().is_empty()
                    || !path
                        .components()
                        .all(|c| matches!(c, std::path::Component::Normal(_)))
                    || path.to_string_lossy().contains(':')
                {
                    return Err("invalid_local_path");
                }
                PhraseMatcher::from_file_relative_to(
                    path,
                    "/opt/modsecurity-3.0.17/test/unit-reference.conf",
                )
                .map_err(|_| "local_phrase_initialization_error")?
                .is_match(&input)
            }
            "pm" => {
                // @pm operand bytes are ASCII-whitespace-separated; keep each
                // phrase byte-oriented instead of rejecting valid non-UTF-8.
                PhraseMatcher::from_phrases(
                    param
                        .split(u8::is_ascii_whitespace)
                        .filter(|phrase| !phrase.is_empty()),
                )
                .map_err(|_| "invalid_phrase_parameter")?
                .is_match(&input)
            }
            "rx" => {
                let pattern = std::str::from_utf8(&param).map_err(|_| "invalid_regex_parameter")?;
                Regex::new(pattern)
                    .map_err(|_| "invalid_regex_parameter")?
                    .is_match(&input)
                    .map_err(|_| "regex_match_error")?
            }
            "rxGlobal" => {
                let pattern = std::str::from_utf8(&param).map_err(|_| "invalid_regex_parameter")?;
                !Regex::new(pattern)
                    .map_err(|_| "invalid_regex_parameter")?
                    .captures_iter(&input)
                    .map_err(|_| "regex_match_error")?
                    .is_empty()
            }
            "unconditionalMatch" => true,
            "ipMatch" => {
                let parameter =
                    std::str::from_utf8(&param).map_err(|_| "invalid_ipmatch_parameter")?;
                IpMatch::parse(parameter)
                    .map_err(|_| "invalid_ipmatch_parameter")?
                    .evaluate(&input)
            }
            "validateByteRange" if initialized.is_some() => {
                let (range, status) = ByteRange::initialize_component(&param);
                initialization_ok = status.is_ok();
                range.matches(&input)
            }
            "validateByteRange" => ByteRange::parse(&param)
                .map_err(|_| "invalid_byte_range_parameter")?
                .matches(&input),
            "validateUrlEncoding" => invalid_url_encoding(&input),
            "validateUtf8Encoding" => invalid_utf8_encoding(&input),
            "beginsWith" => StringOperator::BeginsWith.evaluate(&input, &param),
            "contains" => StringOperator::Contains.evaluate(&input, &param),
            "containsWord" => StringOperator::ContainsWord.evaluate(&input, &param),
            "strmatch" => StringOperator::Strmatch.evaluate(&input, &param),
            "endsWith" => StringOperator::EndsWith.evaluate(&input, &param),
            "within" => StringOperator::Within.evaluate(&input, &param),
            "streq" => StringOperator::Streq.evaluate(&input, &param),
            "noMatch" => StringOperator::NoMatch.evaluate(&input, &param),
            "eq" => NumericOperator::Eq.evaluate(&input, &param),
            "gt" => NumericOperator::Gt.evaluate(&input, &param),
            "ge" => NumericOperator::Ge.evaluate(&input, &param),
            "lt" => NumericOperator::Lt.evaluate(&input, &param),
            "le" => NumericOperator::Le.evaluate(&input, &param),
            _ => return Err("not_supported_operator"),
        })
    })();
    match result {
        Ok(v) if initialized.is_some() => format!(
            "initialized\t{}\tobserved\t{}",
            u8::from(initialization_ok),
            u8::from(v)
        ),
        Ok(v) => format!("observed\t{}", u8::from(v)),
        Err(e) => e.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::process;

    fn replay(name: &str, input: &[u8], parameter: &[u8]) -> String {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        process(&[name, &hex(input), &hex(parameter)])
    }

    #[test]
    fn ordinary_global_and_constant_known_answers() {
        for (input, parameter, expected) in [
            (b"pear plum".as_slice(), b"p[a-z]+".as_slice(), true),
            (b"pear", b"apple", false),
            (b"", b"", true),
            (b"pear", b"", true),
            (b"", b"pear", false),
            (b"pear\nplum", b"[a-z]+", true),
        ] {
            assert_eq!(
                replay("rxGlobal", input, parameter),
                format!("observed\t{}", u8::from(expected))
            );
        }
        for input in [b"".as_slice(), b"pear", b"pear\0plum"] {
            assert_eq!(replay("noMatch", input, b""), "observed\t0");
            assert_eq!(replay("unconditionalMatch", input, b""), "observed\t1");
        }
    }

    #[test]
    fn initialization_receipts_and_local_file_errors() {
        for name in ["rx", "rxGlobal", "pm", "validateByteRange"] {
            let parameter = if name == "validateByteRange" {
                b"97".as_slice()
            } else {
                b"a"
            };
            assert!(
                replay(&format!("initialized-{name}"), b"a", parameter)
                    .starts_with("initialized\t1\tobserved\t")
            );
        }
        assert_eq!(
            replay("initialized-rx", b"a", b"["),
            "invalid_regex_parameter"
        );
        assert_eq!(
            replay("initialized-streq", b"a", b"a"),
            "no_component_initialization"
        );
        for path in [
            b"../outside".as_slice(),
            b"/absolute",
            b"https://local",
            b"",
        ] {
            assert_eq!(
                replay("initialized-pmFromFile", b"a", path),
                "invalid_local_path"
            );
        }
        assert_eq!(
            replay(
                "initialized-pmFromFile",
                b"a",
                b"missing-local-unit-resource"
            ),
            "local_phrase_initialization_error"
        );
    }

    #[test]
    fn failed_byte_range_initialization_is_observed_not_fabricated() {
        for parameter in [b"".as_slice(), b"xxx"] {
            assert_eq!(
                replay("initialized-validateByteRange", b"TestCase", parameter),
                "initialized\t0\tobserved\t1"
            );
            assert_eq!(
                replay("initialized-validateByteRange", b"", parameter),
                "initialized\t0\tobserved\t0"
            );
            assert_eq!(
                replay("validateByteRange", b"TestCase", parameter),
                "invalid_byte_range_parameter"
            );
        }
        assert_eq!(
            replay("initialized-validateByteRange", b"A", b"65,xxx,66"),
            "initialized\t0\tobserved\t0"
        );
        assert_eq!(
            replay("initialized-validateByteRange", b"B", b"65,xxx,66"),
            "initialized\t0\tobserved\t1"
        );
        assert_eq!(
            process(&["initialized-validateByteRange", "zz", ""]),
            "invalid_hex"
        );
    }

    #[test]
    fn errors_are_not_boolean_nonmatches() {
        assert_eq!(replay("rxGlobal", b"pear", b"["), "invalid_regex_parameter");
        assert_eq!(
            replay("rxGlobal", b"pear", &[0xff]),
            "invalid_regex_parameter"
        );
        assert_eq!(process(&["rxGlobal", "zz", ""]), "invalid_hex");
        assert_eq!(process(&["rxGlobal", "0", ""]), "invalid_hex_length");
        assert_eq!(process(&["rxGlobal", ""]), "adapter_field_count");
        assert_eq!(replay("unknown", b"pear", b""), "not_supported_operator");
    }
}
