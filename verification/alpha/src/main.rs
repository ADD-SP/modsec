use std::env;
use std::process::ExitCode;

use modsec_alpha_generator::generate;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("alpha-generator: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let seed = args
        .next()
        .ok_or_else(usage)?
        .parse::<u64>()
        .map_err(|_| usage())?;
    let count = args
        .next()
        .ok_or_else(usage)?
        .parse::<usize>()
        .map_err(|_| usage())?;
    if args.next().is_some() {
        return Err(usage());
    }
    let cases = generate(seed, count).map_err(|error| error.to_string())?;
    for case in cases {
        println!(
            "{{\"index\":{},\"intended_valid\":{},\"rule\":\"{}\",\"transaction_a\":\"{}\",\"transaction_b\":\"{}\"}}",
            case.index,
            case.intended_valid,
            escape(&case.rule),
            escape(&case.transaction_a),
            escape(&case.transaction_b)
        );
    }
    Ok(())
}

fn usage() -> String {
    "usage: alpha-generator <seed:u64> <count:usize>".to_owned()
}

fn escape(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            ch if ch.is_control() => output.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => output.push(ch),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn escapes_json_string_contents() {
        assert_eq!(escape("a\"\\\n\r\t"), "a\\\"\\\\\\n\\r\\t");
        assert_eq!(escape("plain"), "plain");
    }
}
