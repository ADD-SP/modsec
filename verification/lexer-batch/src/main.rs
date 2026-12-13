use modsec_syntax::{Lexer, TokenKind};
use std::{env, error::Error, fs, io::{self, BufRead}, path::PathBuf};

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes { out.push(DIGITS[(byte >> 4) as usize] as char); out.push(DIGITS[(byte & 15) as usize] as char); }
    out
}
fn kind(kind: TokenKind) -> &'static str { match kind { TokenKind::Directive => "directive", TokenKind::Word => "word", TokenKind::Quoted => "quoted", TokenKind::Whitespace => "whitespace", TokenKind::Newline => "newline", TokenKind::Comment => "comment" } }
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().map(PathBuf::from).ok_or("usage: lexer-batch CASES.tsv")?;
    if args.next().is_some() { return Err("usage: lexer-batch CASES.tsv".into()); }
    for (line_no, line) in io::BufReader::new(fs::File::open(path)?).lines().enumerate() {
        let line = line?;
        if line.is_empty() || line.starts_with('#') { continue; }
        let (id, encoded) = line.split_once('\t').ok_or("case row must contain id<TAB>hex-bytes")?;
        if id.is_empty() || encoded.len() % 2 != 0 || !encoded.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(format!("invalid case row {}", line_no + 1).into()); }
        let input = (0..encoded.len()).step_by(2).map(|i| u8::from_str_radix(&encoded[i..i + 2], 16)).collect::<Result<Vec<_>, _>>()?;
        for item in Lexer::new(&input) {
            match item {
                Ok(token) => println!("{}\ttoken\t{}\t{}\t{}\t{}", id, token.span.start, token.span.end, kind(token.kind), hex(token.bytes)),
                Err(err) => println!("{}\tdiagnostic\t{}\t{}\t{:?}", id, err.span.start, err.span.end, err.kind),
            }
        }
    }
    Ok(())
}
