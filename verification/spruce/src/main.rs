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

const CORE_VARIABLES: &[&str] = &["ARGS", "ARGS_GET", "ARGS_POST"];
const BROAD_VARIABLES: &[&str] = &[
    "REQUEST_METHOD",
    "REQUEST_URI",
    "REQUEST_HEADERS",
    "REQUEST_BODY",
    "ARGS",
    "ARGS_GET",
    "ARGS_POST",
    "REMOTE_ADDR",
    "RESPONSE_STATUS",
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
    generate_family(rng, index, false)
}

fn generate_family(rng: &mut Rng, index: u64, broad: bool) -> Sample {
    let vars = if broad {
        BROAD_VARIABLES
    } else {
        CORE_VARIABLES
    };
    let variable = vars[rng.pick(vars.len())];
    let ops = if broad {
        &["@streq", "@contains", "@beginsWith", "@endsWith"][..]
    } else {
        &["@streq", "@contains"][..]
    };
    let op = ops[rng.pick(ops.len())];
    let transforms = if broad {
        &["none", "lowercase", "trim", "urlDecodeUni"][..]
    } else {
        &["none", "lowercase"][..]
    };
    let transform = transforms[rng.pick(transforms.len())];
    let actions = if broad {
        &["pass", "deny", "log", "nolog"][..]
    } else {
        &["pass", "deny"][..]
    };
    let action = actions[rng.pick(actions.len())];
    let token = format!("spruce{index}");
    let mut rule = format!(
        "SecRuleEngine On\nSecRule {variable} \"{op} {token}\" \"id:{},phase:2,t:none,t:{transform},{action},status:403,msg:'spruce synthetic'\"",
        100000 + index
    );
    let accepted = !rng.next_u64().is_multiple_of(8);
    if !accepted {
        rule.push_str("\n\"unterminated");
    }
    Sample {
        rule,
        accepted,
        method: "GET".into(),
        uri: format!("/spruce/?q={token}"),
        body: format!("q={token}"),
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
    let mut family = "core".to_owned();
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
            "--family" => {
                i += 1;
                family = args.get(i).ok_or("missing family")?.clone();
                if !["core", "broad", "mutation", "stateful"].contains(&family.as_str()) {
                    return Err(format!("unknown family: {family}").into());
                }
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
        let broad = family == "broad" || family == "stateful";
        let mut sample = generate_family(&mut rng, index, broad);
        if family == "mutation" {
            match index % 3 {
                0 => sample.rule.push_str("\n\"unterminated"),
                1 => sample.rule = sample.rule.replace("\"", ""),
                _ => sample.rule.push_str("\nSecRule"),
            }
            sample.accepted = false;
        }
        if sample.accepted {
            accepted += 1;
        }
        let rules = hex(&sample.rule);
        let uri = hex(&sample.uri);
        let body = hex(&sample.body);
        let tx_count = if sample.accepted {
            if family == "stateful" { 3 } else { 1 }
        } else {
            0
        };
        write!(out, "v1\t{rules}\t{tx_count}")?;
        for tx in 0..tx_count {
            write!(
                out,
                "\t{}\t{}\t7f000001\t80\t{}\t{uri}\t312e31\t1\t486f7374\t6578616d706c652e74657374\t{body}\t200\t485454502f312e31\t0\t-",
                hex("127.0.0.1"),
                54321 + tx,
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
        assert!(
            samples
                .iter()
                .all(|x| x.rule.starts_with("SecRuleEngine On\nSecRule "))
        );
        assert!(
            samples
                .iter()
                .filter(|x| !x.accepted)
                .all(|x| x.rule.ends_with("\"unterminated"))
        );
    }
}
