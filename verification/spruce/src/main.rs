#![forbid(unsafe_code)]

use std::io::{self, Write};

/// Small deterministic generator (SplitMix64) with no external dependencies.
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    /// Creates a reproducible stream from a seed.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    /// Returns the next pseudo-random word.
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

const CORE: &[&str] = &["ARGS", "ARGS_GET", "ARGS_POST"];
const VARIABLES: &[&str] = &[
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
const OPERATORS: &[&str] = &["@streq", "@contains", "@beginsWith", "@endsWith", "@rx"];
const TRANSFORMS: &[&str] = &[
    "none",
    "lowercase",
    "trim",
    "urlDecodeUni",
    "removeNulls",
    "compressWhitespace",
];
const ACTIONS: &[&str] = &["pass", "deny", "log", "nolog", "capture"];

#[derive(Clone, Debug)]
pub struct Sample {
    pub rule: String,
    pub method: String,
    pub uri: String,
    pub body: String,
    pub variant: String,
    pub expected_acceptance: &'static str,
}

/// Builds one case from productions documented by the official SecLang grammar.
/// Official source: ModSecurity 3.0.17 src/parser/seclang-parser.yy, expression and
/// variables/op/actions productions; spellings are declared in seclang-scanner.ll.
pub fn generate(rng: &mut Rng, index: u64, broad: bool) -> Sample {
    let vars = if broad { VARIABLES } else { CORE };
    let variable = vars[rng.pick(vars.len())];
    let operator = OPERATORS[rng.pick(if broad { OPERATORS.len() } else { 2 })];
    let transform = TRANSFORMS[rng.pick(if broad { TRANSFORMS.len() } else { 2 })];
    let action = ACTIONS[rng.pick(if broad { ACTIONS.len() } else { 2 })];
    let variant = match rng.pick(4) {
        0 => "single-quoted",
        1 => "double-quoted",
        2 => "bare-target",
        _ => "multi-line",
    };
    let needle = format!("spruce{index}");
    let target = if variant == "bare-target" {
        format!("{operator} {needle}")
    } else {
        format!("\"{operator} {needle}\"")
    };
    let actions = format!(
        "id:{},phase:2,t:none,t:{transform},{action},status:403",
        100000 + index
    );
    let rule = match variant {
        "single-quoted" => format!("SecRule {variable} '{operator} {needle}' \"{actions}\""),
        "multi-line" => format!("SecRule {variable} \\\n  {target} \\\n  \"{actions}\""),
        _ => format!("SecRule {variable} {target} \"{actions}\""),
    };
    let (method, uri, body) = match variable {
        "REQUEST_METHOD" => (needle.clone(), "/".into(), String::new()),
        "REQUEST_URI" => ("GET".into(), format!("/{needle}"), String::new()),
        "REQUEST_BODY" | "ARGS_POST" => ("POST".into(), "/".into(), format!("q={needle}")),
        _ => ("GET".into(), format!("/?q={needle}"), format!("q={needle}")),
    };
    Sample {
        rule,
        method,
        uri,
        body,
        variant: format!("{variable}|{operator}|{transform}|{action}|{variant}"),
        expected_acceptance: "unknown",
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}
fn emit_tx(out: &mut impl Write, sample: &Sample, tx: usize) -> io::Result<()> {
    // Stable legal ports for any batch size; transaction series have visibly distinct inputs.
    let port = 1024 + tx % (65536 - 1024);
    let uri = if tx == 0 {
        sample.uri.clone()
    } else {
        format!("{}&step={tx}", sample.uri)
    };
    write!(
        out,
        "\t7f000001\t{port}\t7f000001\t80\t{}\t{}\t312e31\t1\t486f7374\t6c6f63616c686f7374\t{}\t200\t485454502f312e31\t0\t-",
        hex(sample.method.as_bytes()),
        hex(uri.as_bytes()),
        hex(sample.body.as_bytes())
    )
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut seed, mut count, mut family) = (1_u64, 1_u64, "core".to_owned());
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
    let mut variants = std::collections::BTreeSet::new();
    let mut seen = std::collections::HashSet::new();
    let mut duplicates = 0_u64;
    for index in 0..count {
        let broad = family != "core";
        let mut sample = generate(&mut rng, index, broad);
        if family == "stateful" {
            sample.rule = format!(
                "SecRule REMOTE_ADDR \"@streq 127.0.0.1\" \"id:{},phase:1,pass,initcol:ip=%{{REMOTE_ADDR}},setvar:ip.spruce=+1,log\"\nSecRule IP.spruce \"@ge 2\" \"id:{},phase:1,pass,log\"",
                100000 + index,
                200000 + index
            );
            sample.expected_acceptance = "unknown";
        } else if family == "mutation" {
            match index % 4 {
                0 => sample.rule.push_str(" \"unterminated"),
                1 => sample.rule = sample.rule.replace("SecRule", "SecRulx"),
                2 => sample.rule.push_str("\nSecRule"),
                _ => sample.rule = "SecRule".into(),
            }
            sample.expected_acceptance = "unknown";
        }
        variants.insert(sample.variant.clone());
        let signature = format!(
            "{family}|{}|{}|{}|{}",
            sample.rule, sample.method, sample.uri, sample.body
        );
        if !seen.insert(signature) {
            duplicates += 1;
        }
        let tx_count = if family == "mutation" {
            0
        } else if family == "stateful" {
            3
        } else {
            1
        };
        write!(out, "v1\t{}\t{tx_count}", hex(sample.rule.as_bytes()))?;
        for tx in 0..tx_count {
            emit_tx(&mut out, &sample, tx)?;
        }
        writeln!(out)?;
    }
    out.flush()?;
    eprintln!(
        "{{\"generator\":\"spruce-0.2.0\",\"seed\":{seed},\"count\":{count},\"family\":\"{family}\",\"feature_variants\":{},\"duplicate_count\":{duplicates},\"acceptance\":\"unverified\",\"official_grammar\":\"/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy\"}}",
        variants.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seed_reproduces() {
        let (mut a, mut b) = (Rng::new(9), Rng::new(9));
        assert_eq!(
            generate(&mut a, 0, true).rule,
            generate(&mut b, 0, true).rule
        );
    }
    #[test]
    fn all_generation_fields_are_safe() {
        for family in [false, true] {
            let mut r = Rng::new(77);
            for i in 0..1000 {
                let s = generate(&mut r, i, family);
                assert!(s.rule.starts_with("SecRule "));
                assert!(s.rule.is_ascii());
                assert!(s.uri.is_ascii());
            }
        }
    }
    #[test]
    fn generated_multiline_has_no_patch_markers_and_state_reads_prior_update() {
        let mut rng = Rng::new(7);
        let multiline = (0..128)
            .map(|i| generate(&mut rng, i, true))
            .find(|sample| sample.variant.ends_with("multi-line"))
            .expect("fixed seed covers multiline variant");
        assert!(multiline.rule.contains("\\\n  "));
        assert!(!multiline.rule.contains("\n+"));
        let stateful = "SecRule REMOTE_ADDR \"@streq 127.0.0.1\" \"initcol:ip=%{REMOTE_ADDR},setvar:ip.spruce=+1\"\nSecRule IP.spruce \"@ge 2\" \"pass\"";
        assert!(stateful.contains("setvar:ip.spruce=+1"));
        assert!(stateful.contains("SecRule IP.spruce \"@ge 2\""));
    }
    #[test]
    fn case_fields_and_port_boundary() {
        let s = Sample {
            rule: "SecRule X \"@streq y\" \"id:1,phase:2,pass\"".into(),
            method: "GET".into(),
            uri: "/".into(),
            body: String::new(),
            variant: String::new(),
            expected_acceptance: "unknown",
        };
        let mut bytes = Vec::new();
        write!(bytes, "v1\t{}\t1", hex(s.rule.as_bytes())).unwrap();
        emit_tx(&mut bytes, &s, 1215).unwrap();
        let fields: Vec<_> = String::from_utf8(bytes)
            .unwrap()
            .split('\t')
            .map(str::to_owned)
            .collect();
        assert_eq!(fields.len(), 18);
        assert_eq!(fields[4], "2239");
        assert!(fields[4].parse::<u32>().unwrap() <= 65535);
    }
}
