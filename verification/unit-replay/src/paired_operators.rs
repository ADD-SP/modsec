//! Verification-only calls. Expectations and fixture identities never enter here.
use modsec::{Engine, Request};

pub(crate) fn process(fields: &[&str]) -> String {
    match execute(fields) {
        Ok(value) => value,
        Err(error) => format!("error\t{error}"),
    }
}

fn execute(fields: &[&str]) -> Result<String, &'static str> {
    if fields.len() != 5 || !matches!(fields[4], "0" | "1") {
        return Err("field_count_or_capture");
    }
    let name = fields[1];
    if !matches!(
        name,
        "geoLookup"
            | "rx"
            | "rxGlobal"
            | "detectSQLi"
            | "detectXSS"
            | "verifyCC"
            | "verifyssn"
            | "verifycpf"
            | "verifysvnr"
    ) {
        return Err("unsupported_engine_bridge");
    }
    let input = crate::decode(fields[2])?;
    let parameter = crate::decode(fields[3])?;
    let parameter = std::str::from_utf8(&parameter).map_err(|_| "parameter_utf8")?;
    // No expansion, embedded quotes, line breaks, or empty operands: those
    // cannot be carried unchanged through this deliberately bounded loader.
    if (parameter.is_empty() && !matches!(name, "geoLookup" | "detectSQLi" | "detectXSS"))
        || parameter.contains(['"', '\n', '\r', '\0'])
        || parameter.contains("%{")
    {
        return Err("operand_not_representable");
    }
    let capture = if fields[4] == "1" { ",capture" } else { "" };
    let text = format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@{name} {parameter}\" \"id:278801,phase:1,pass,log{capture}\"\n"
    );
    let rules = Engine.load(&text).map_err(|_| "engine_load_rejected")?;
    let mut tx = rules.transaction(Request::with_uri(&input, b"/"));
    tx.process_request_headers()
        .map_err(|_| "evaluation_error")?;
    let matched = tx
        .messages()
        .iter()
        .any(|message| message.rule_id == 278801);
    let captured = if fields[4] == "1" {
        tx.tx_get("0")
            .map_err(|_| "capture_error")?
            .unwrap_or_default()
    } else {
        &[]
    };
    let hex: String = captured.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("result\t1\t{}\t{hex}", u8::from(matched)))
}

#[cfg(test)]
mod tests {
    use super::process;

    fn run(name: &str, input: &str, parameter: &str, capture: &str) -> String {
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        process(&[
            "paired-operator",
            name,
            &hex(input),
            &hex(parameter),
            capture,
        ])
    }

    #[test]
    fn known_answers_and_capture() {
        assert_eq!(run("verifyCC", "18", "[0-9]{2}", "0"), "result\t1\t1\t");
        assert_eq!(run("verifyCC", "19", "[0-9]{2}", "0"), "result\t1\t0\t");
        assert_eq!(run("verifyCC", "", ".*", "0"), "result\t1\t0\t");
        assert_eq!(run("verifyCC", "18", "(1)(8)", "1"), "result\t1\t1\t3138");
        assert_eq!(run("rx", "pear", "(pear)", "1"), "result\t1\t1\t70656172");
    }

    #[test]
    fn unconfigured_geo_is_local_and_nonmatching() {
        assert_eq!(run("geoLookup", "", "", "0"), "result\t1\t0\t");
        assert_eq!(run("geoLookup", "127.0.0.1", "", "0"), "result\t1\t0\t");
        assert_eq!(run("geoLookup", "", "TestCase", "0"), "result\t1\t0\t");
    }

    #[test]
    fn standalone_detectors_allow_empty_official_operand() {
        assert_eq!(run("detectSQLi", "", "", "0"), "result\t1\t0\t");
        assert_eq!(run("detectXSS", "", "", "0"), "result\t1\t0\t");
    }

    #[test]
    fn errors_are_not_nonmatches() {
        assert_eq!(
            run("verifyCC", "18", "(", "0"),
            "error\tengine_load_rejected"
        );
        assert_eq!(
            run("verifyCC", "18", "", "0"),
            "error\toperand_not_representable"
        );
        assert_eq!(
            run("rx", "pear", "a\"b", "0"),
            "error\toperand_not_representable"
        );
        assert_eq!(
            process(&["paired-operator"]),
            "error\tfield_count_or_capture"
        );
    }
}
