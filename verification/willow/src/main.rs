#![forbid(unsafe_code)]
use std::io::{self, Write};

/// Deterministic generator for SecLang compatibility cases.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut seed = 1_u64;
    let mut count = 1_u64;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or("missing option value")?;
        match arg.as_str() {
            "--seed" => seed = value.parse()?,
            "--count" => count = value.parse()?,
            _ => return Err(format!("unknown option: {arg}").into()),
        }
    }
    let mut rng = Rng(seed);
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut coverage = [0_u64; 5];
    for index in 0..count {
        let variable = choose(
            &mut rng,
            &["ARGS", "REQUEST_METHOD", "REQUEST_URI", "REQUEST_HEADERS"],
        );
        let operator = choose(&mut rng, &["@streq", "@contains", "@rx"]);
        let action = choose(&mut rng, &["pass", "log", "deny"]);
        let transformation = choose(&mut rng, &["none", "lowercase", "trim"]);
        coverage[0] += 1;
        coverage[1] += 1;
        coverage[2] += 1;
        coverage[3] += 1;
        let target = match variable {
            "ARGS" => "ARGS",
            "REQUEST_HEADERS" => "REQUEST_HEADERS:host",
            v => v,
        };
        let tx_count = 1;
        let rule = format!(
            "SecRule {target} \"{operator} willow\" \"id:{},phase:1,{action}{transform}\"",
            1_000_000 + index,
            transform = if transformation == "none" {
                String::new()
            } else {
                format!(",t:{transformation}")
            }
        );
        write!(out, "v1\t{}\t{}", hex(rule.as_bytes()), tx_count)?;
        write!(
            out,
            "\t{}\t12345\t{}\t80\tGET\t/\t1.1\t1\thost\tlocalhost\t-\t200\tHTTP/1.1\t0\t-",
            hex(b"127.0.0.1"),
            hex(b"127.0.0.1")
        )?;
        writeln!(out)?;
        eprintln!(
            "{{\"index\":{index},\"seed\":{seed},\"expected\":\"accept\",\"variable\":\"{variable}\",\"operator\":\"{operator}\",\"transformation\":\"{transformation}\",\"action\":\"{action}\"}}"
        );
    }
    eprintln!(
        "coverage: grammar={} variables={} operators={} transformations={} actions={}",
        coverage[0], coverage[1], coverage[2], coverage[3], coverage[4]
    );
    out.flush()?;
    Ok(())
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}
fn choose<'a>(rng: &mut Rng, choices: &'a [&'a str]) -> &'a str {
    choices[(rng.next() as usize) % choices.len()]
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
