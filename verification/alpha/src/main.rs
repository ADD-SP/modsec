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
            "{{\"index\":{},\"mutation\":{},\"rule\":\"{}\",\"transaction_a\":\"{}\",\"transaction_b\":\"{}\"}}",
            case.index,
            case.mutation
                .map_or("null".to_owned(), |mutation| match mutation {
                    modsec_alpha_generator::Mutation::DeleteFirstDoubleQuote =>
                        "\"delete_first_double_quote\"".to_owned(),
                }),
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

    struct FlushFailure(Vec<u8>);
    impl Write for FlushFailure {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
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
    fn reports_deferred_broken_pipe_on_flush() {
        let cases = generate(1, 1).unwrap_or_default();
        let mut writer = FlushFailure(Vec::new());
        write_cases(&mut writer, &cases).expect("buffer accepted writes");
        assert_eq!(
            writer.flush().unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert!(!writer.0.is_empty());
    }

    #[test]
    fn emits_valid_jsonl_record_shape_and_escaped_controls() {
        let cases = generate(0, 1).unwrap_or_default();
        let mut bytes = Vec::new();
        write_cases(&mut bytes, &cases).expect("vector writes cannot fail");
        let line = std::str::from_utf8(&bytes)
            .expect("JSONL is UTF-8")
            .trim_end();
        assert!(line.starts_with("{\"index\":0,\"mutation\":null,\"rule\":\""));
        assert!(line.contains("\"transaction_b\":\"POST "));
        assert!(line.ends_with("\"}"));
        assert!(!line.contains('\n'));
        // Validate the emitted record with Python's independent standards-compliant JSON parser
        // when available; serialization remains std-only and this test skips without Python.
        let mut child = std::process::Command::new("python3")
            .args(["-c", "import json,sys; d=json.load(sys.stdin); assert set(d)=={'index','mutation','rule','transaction_a','transaction_b'}; assert isinstance(d['index'],int) and d['mutation'] is None"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("python3 is required to validate JSON output in tests");
        {
            use std::io::Write as _;
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(line.as_bytes())
                    .expect("write JSON test record");
            }
            assert!(child.wait().expect("wait for JSON parser").success());
        }
    }
}
