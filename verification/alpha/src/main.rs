use std::env;
use std::io::{self, BufWriter, Write};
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
    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    write_cases(&mut output, &cases).map_err(|error| format!("failed writing JSONL: {error}"))?;
    output
        .flush()
        .map_err(|error| format!("failed flushing JSONL: {error}"))
}

fn write_cases(output: &mut impl Write, cases: &[modsec_alpha_generator::Case]) -> io::Result<()> {
    for case in cases {
        writeln!(
            output,
            "{{\"index\":{},\"intended_valid\":{},\"rule\":\"{}\",\"transaction_a\":\"{}\",\"transaction_b\":\"{}\"}}",
            case.index,
            case.intended_valid,
            escape(&case.rule),
            escape(&case.transaction_a),
            escape(&case.transaction_b)
        )?;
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
    use super::{escape, write_cases};
    use modsec_alpha_generator::generate;
    use std::io::{self, Write};

    #[test]
    fn escapes_json_string_contents() {
        assert_eq!(escape("a\"\\\n\r\t"), "a\\\"\\\\\\n\\r\\t");
        assert_eq!(escape("plain"), "plain");
    }

    struct BrokenWriter;
    impl Write for BrokenWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn reports_broken_pipe_instead_of_panicking_or_succeeding() {
        let cases = generate(1, 1).unwrap_or_default();
        assert_eq!(
            write_cases(&mut BrokenWriter, &cases).unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
    }

    #[test]
    fn emits_valid_jsonl_record_shape_and_escaped_controls() {
        let cases = generate(0, 1).unwrap_or_default();
        let mut bytes = Vec::new();
        write_cases(&mut bytes, &cases).expect("vector writes cannot fail");
        let line = std::str::from_utf8(&bytes)
            .expect("JSONL is UTF-8")
            .trim_end();
        assert!(line.starts_with("{\"index\":0,\"intended_valid\":true,\"rule\":\""));
        assert!(line.contains("\"transaction_b\":\"POST "));
        assert!(line.ends_with("\"}"));
        assert!(!line.contains('\n'));
    }
}
