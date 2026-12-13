use modsec_syntax::{Lexer, TokenKind};
use std::{
    env,
    error::Error,
    fs,
    io::{self, BufRead, Write},
    path::PathBuf,
};

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 15) as usize] as char);
    }
    out
}
fn kind(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Directive => "directive",
        TokenKind::Word => "word",
        TokenKind::Quoted => "quoted",
        TokenKind::Whitespace => "whitespace",
        TokenKind::Newline => "newline",
        TokenKind::Comment => "comment",
    }
}

fn parse_row(line: &str, line_no: usize) -> Result<(&str, Vec<u8>), String> {
    let (id, encoded) = line
        .split_once('\t')
        .ok_or_else(|| format!("invalid case row {}: expected id<TAB>hex-bytes", line_no))?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(format!(
            "invalid case row {}: ID must be printable ASCII",
            line_no
        ));
    }
    if encoded.len() % 2 != 0 || !encoded.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "invalid case row {} ({id}): expected even-length hex bytes",
            line_no
        ));
    }
    let input = (0..encoded.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("invalid case row {} ({id}): {e}", line_no))?;
    Ok((id, input))
}

#[cfg(test)]
mod tests {
    use super::{hex, kind};
    use modsec_syntax::TokenKind;

    #[test]
    fn hex_preserves_arbitrary_bytes() {
        assert_eq!(hex(&[0x00, 0x7f, 0x80, 0xff]), "007f80ff");
        assert_eq!(hex(&[]), "");
    }

    #[test]
    fn token_categories_have_stable_names() {
        assert_eq!(kind(TokenKind::Directive), "directive");
        assert_eq!(kind(TokenKind::Word), "word");
        assert_eq!(kind(TokenKind::Quoted), "quoted");
        assert_eq!(kind(TokenKind::Whitespace), "whitespace");
        assert_eq!(kind(TokenKind::Newline), "newline");
        assert_eq!(kind(TokenKind::Comment), "comment");
    }

    #[test]
    fn parses_empty_and_binary_records_and_rejects_bad_rows() {
        assert_eq!(super::parse_row("empty\t", 1).unwrap(), ("empty", vec![]));
        assert_eq!(
            super::parse_row("binary\t00ff", 2).unwrap(),
            ("binary", vec![0, 255])
        );
        assert!(super::parse_row("bad\t0", 3).unwrap_err().contains("bad"));
        assert!(super::parse_row("bad\tgg", 4).unwrap_err().contains("bad"));
        assert!(super::parse_row("bad\r\t00", 5).is_err());
    }

    #[test]
    fn lexer_diagnostic_retains_error_kind_and_byte_span() {
        let error = modsec_syntax::Lexer::new(b"\"open")
            .next()
            .expect("unterminated quote produces a diagnostic")
            .expect_err("unterminated quote is an error");
        assert_eq!(error.span.start, 0);
        assert_eq!(error.span.end, 5);
        assert_eq!(format!("{:?}", error.kind), "UnterminatedQuote");
    }

    #[test]
    fn emits_end_case_for_empty_source_and_rejects_malformed_input() {
        let mut output = Vec::new();
        super::observe(&b"empty\t\nnormal\t6162\n"[..], &mut output).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert!(output.starts_with("empty\tend-case\n"));
        assert!(output.contains("normal\ttoken\t0\t2\tdirective\t6162\n"));
        assert!(output.ends_with("normal\tend-case\n"));

        let error = super::observe(&b"bad\tgg\n"[..], Vec::new()).unwrap_err();
        assert!(error.to_string().contains("invalid case row 1 (bad)"));
    }

    #[test]
    fn malformed_later_row_leaves_prior_observations_as_partial_output() {
        let mut output = Vec::new();
        let error = super::observe(&b"ok\t6162\nbad\tgg\n"[..], &mut output).unwrap_err();
        assert!(error.to_string().contains("invalid case row 2 (bad)"));
        assert!(
            String::from_utf8(output)
                .unwrap()
                .ends_with("ok\tend-case\n")
        );
    }
}

fn observe<R: BufRead, W: Write>(reader: R, mut output: W) -> Result<(), Box<dyn Error>> {
    for (line_no, line) in reader.lines().enumerate() {
        let line = line?;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (id, input) = parse_row(&line, line_no + 1)?;
        for item in Lexer::new(&input) {
            match item {
                Ok(token) => writeln!(
                    output,
                    "{}\ttoken\t{}\t{}\t{}\t{}",
                    id,
                    token.span.start,
                    token.span.end,
                    kind(token.kind),
                    hex(token.bytes)
                )?,
                Err(err) => writeln!(
                    output,
                    "{}\tdiagnostic\t{}\t{}\t{:?}",
                    id, err.span.start, err.span.end, err.kind
                )?,
            }
        }
        writeln!(output, "{}\tend-case", id)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .ok_or("usage: lexer-batch CASES.tsv")?;
    if args.next().is_some() {
        return Err("usage: lexer-batch CASES.tsv".into());
    }
    observe(
        io::BufReader::new(fs::File::open(path)?),
        io::stdout().lock(),
    )
}
