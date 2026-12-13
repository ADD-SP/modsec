#![forbid(unsafe_code)]

use std::io::{self, Write};

/// Deterministic generator state using SplitMix64.
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    /// Creates a generator from a reproducible seed.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    /// Returns the next deterministic pseudo-random value.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }
}

const VARS: &[&str] = &[
    "REQUEST_METHOD",
    "REQUEST_URI",
    "ARGS",
    "ARGS_NAMES",
    "REQUEST_HEADERS:Host",
    "REQUEST_BODY",
    "REMOTE_ADDR",
    "REQUEST_HEADERS",
    "REQUEST_COOKIES",
    "ARGS_GET",
    "ARGS_POST",
    "RESPONSE_STATUS",
    "RESPONSE_BODY",
    "TX:0",
    "IP: sprucetest",
];
const OPS: &[&str] = &[
    "@streq",
    "@contains",
    "@beginsWith",
    "@rx",
    "@eq",
    "@gt",
    "@within",
    "@endsWith",
    "@containsWord",
    "@lt",
    "@le",
    "@ge",
    "@unconditionalMatch",
    "@validateByteRange",
];
const TX: &[&str] = &[
    "lowercase",
    "urlDecode",
    "trim",
    "none",
    "compressWhitespace",
    "removeNulls",
    "uppercase",
    "urlEncode",
    "hexEncode",
    "base64Decode",
    "replaceNulls",
    "normalisePath",
    "removeWhitespace",
];
const ACT: &[&str] = &[
    "pass",
    "log",
    "deny",
    "capture",
    "block",
    "allow",
    "drop",
    "noauditlog",
    "nolog",
    "multiMatch",
    "chain",
    "status:403",
    "severity:2",
    "tag:'spruce'",
];

/// Generated sample includes the rule bytes, acceptance classification, and transaction tuple.
#[derive(Clone, Debug)]
pub struct Sample {
    pub rule: String,
    pub accepted: bool,
    pub method: String,
    pub uri: String,
    pub body: String,
}

/// Produces an independently seeded sample; reject cases are syntax mutations of valid rules.
pub fn generate(rng: &mut Rng, index: u64) -> Sample {
    let variable = VARS[rng.pick(VARS.len())];
    let op_index = rng.pick(OPS.len());
    let (op, arg) = match OPS[op_index] {
        "@eq" | "@gt" => (OPS[op_index], if op_index == 4 { "200" } else { "3" }),
        "@rx" => ("@rx", "^[a-zA-Z0-9/_-]+$"),
        "@within" => ("@within", "GET POST"),
        other => (other, "test"),
    };
    let action = ACT[rng.pick(ACT.len())];
    let mut rule = format!(
        "SecRule {variable} \"{op} {arg}\" \"id:{},phase:1,{action},t:{},log\"",
        100000 + index,
        TX[rng.pick(TX.len())]
    );
    // The mutation is deliberately outside every valid quoting context, producing a
    // deterministic class of malformed input from an otherwise valid rule.
    let accepted = !rng.next_u64().is_multiple_of(8);
    if !accepted {
        rule.push_str("\n\"unterminated");
    }
    Sample {
        rule,
        accepted,
        method: "GET".into(),
        uri: format!("/spruce/{index}?q=test"),
        body: "synthetic".into(),
    }
}

fn hex(input: &str) -> String {
    if input.is_empty() {
        return "-".into();
    }
    input
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut seed = 1_u64;
    let mut count = 1_u64;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                seed = args.get(i).ok_or("missing seed")?.parse()?;
            }
            "--count" => {
                i += 1;
                count = args.get(i).ok_or("missing count")?.parse()?;
            }
            _ => return Err(format!("unknown argument: {}", args[i]).into()),
        }
        i += 1;
    }
    let mut rng = Rng::new(seed);
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut accepted = 0;
    for index in 0..count {
        let sample = generate(&mut rng, index);
        if sample.accepted {
            accepted += 1;
        }
        let rules = hex(&sample.rule);
        let uri = hex(&sample.uri);
        let body = hex(&sample.body);
        let tx_count = u8::from(sample.accepted);
        write!(out, "v1\t{rules}\t{tx_count}")?;
        if sample.accepted {
            write!(
                out,
                "\t{}\t54321\t7f000001\t80\t{}\t{uri}\t312e31\t1\t486f7374\t6578616d706c652e74657374\t{body}\t200\t485454502f312e31\t0\t-",
                hex("127.0.0.1"),
                hex(&sample.method)
            )?;
        }
        writeln!(out)?;
    }
    eprintln!(
        "{{\"seed\":{seed},\"count\":{count},\"accepted\":{accepted},\"rejected\":{}}}",
        count - accepted
    );
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seed_is_reproducible() {
        let mut a = Rng::new(9);
        let mut b = Rng::new(9);
        assert_eq!(generate(&mut a, 0).rule, generate(&mut b, 0).rule);
    }
    #[test]
    fn generated_inputs_cover_cases() {
        let mut r = Rng::new(5);
        let samples: Vec<_> = (0..100).map(|i| generate(&mut r, i)).collect();
        assert!(samples.iter().any(|x| x.accepted));
        assert!(samples.iter().any(|x| !x.accepted));
        assert!(samples.iter().all(|x| x.rule.starts_with("SecRule ")));
        assert!(
            samples
                .iter()
                .filter(|x| !x.accepted)
                .all(|x| x.rule.ends_with("\"unterminated"))
        );
    }
}
