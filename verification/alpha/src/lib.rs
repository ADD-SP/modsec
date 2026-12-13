//! Deterministic generation of a bounded, documented ModSecurity rule subset.
//!
//! This is a verification-input generator, not a parser or compatibility oracle.

use std::fmt;

/// One generated rule with two synthetic transaction inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// Stable zero-based index within this generated batch.
    pub index: usize,
    /// Whether this input is expected to be syntactically plausible in the supported subset.
    pub intended_valid: bool,
    /// Rule source text.
    pub rule: String,
    /// Request line and headers for the first synthetic transaction.
    pub transaction_a: String,
    /// Request line and headers for the paired synthetic transaction.
    pub transaction_b: String,
}

/// Errors returned for invalid batch parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateError(pub &'static str);

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for GenerateError {}

/// Generate `count` deterministic cases from a fixed grammar-oriented corpus.
///
/// The corpus covers selected `SecRule` forms, variable/operator/transformation/action
/// combinations, and three deliberately malformed mutations. It does not claim full
/// coverage of ModSecurity's grammar; see `README.md` for exclusions.
pub fn generate(seed: u64, count: usize) -> Result<Vec<Case>, GenerateError> {
    if count > 1_000_000 {
        return Err(GenerateError(
            "count exceeds the one-million case safety limit",
        ));
    }
    let variables = [
        "ARGS",
        "ARGS_NAMES",
        "REQUEST_HEADERS:User-Agent",
        "REQUEST_URI",
        "REQUEST_METHOD",
        "REQUEST_BODY",
    ];
    let operators = [
        ("@streq", "alpha"),
        ("@contains", "select"),
        ("@rx", "^/item/[0-9]+$"),
        ("@eq", "7"),
    ];
    let transforms = [
        "t:none",
        "t:lowercase",
        "t:urlDecodeUni",
        "t:compressWhitespace",
    ];
    let actions = [
        "phase:1,pass,log",
        "phase:2,deny,status:403",
        "phase:1,pass,nolog",
    ];
    let mut rng = Rng(seed);
    let mut cases = Vec::with_capacity(count);
    for index in 0..count {
        let v = pick(&mut rng, variables.len());
        let o = pick(&mut rng, operators.len());
        let t = pick(&mut rng, transforms.len());
        let a = pick(&mut rng, actions.len());
        let valid = index % 7 != 6;
        let mut rule = format!(
            "SecRule {0} \"{1} {2}\" \"{3},{4},id:{5},msg:'generated {5}'\"",
            variables[v],
            operators[o].0,
            operators[o].1,
            transforms[t],
            actions[a],
            100_000 + index
        );
        if !valid {
            rule = match index % 3 {
                0 => rule.replacen('"', "", 1),
                1 => rule.replace(operators[o].0, "@notAnOperator"),
                _ => format!(
                    "SecRule {0} \"{1} {2}\"",
                    variables[v], operators[o].0, operators[o].1
                ),
            };
        }
        let sample = operators[o].1;
        let transaction_a = format!(
            "GET /item/7?q={} HTTP/1.1\r\nHost: alpha.test\r\nUser-Agent: {}\r\n",
            sample, sample
        );
        let transaction_b = format!(
            "POST /other HTTP/1.1\r\nHost: beta.test\r\nUser-Agent: paired-{}\r\nContent-Length: {}\r\n",
            sample,
            sample.len()
        );
        cases.push(Case {
            index,
            intended_valid: valid,
            rule,
            transaction_a,
            transaction_b,
        });
    }
    Ok(cases)
}

fn pick(rng: &mut Rng, upper: usize) -> usize {
    (rng.next() as usize) % upper
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // SplitMix64: fixed, compact PRNG intended for reproducible test inputs, not cryptography.
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproducible_and_seed_sensitive() {
        assert_eq!(generate(42, 100).ok(), generate(42, 100).ok());
        assert_ne!(generate(42, 100).ok(), generate(43, 100).ok());
    }

    #[test]
    fn emits_varied_combinations_and_paired_inputs() {
        let cases = generate(7, 500).unwrap_or_default();
        assert_eq!(cases.len(), 500);
        assert!(cases.iter().any(|c| c.rule.contains("REQUEST_HEADERS")));
        assert!(cases.iter().any(|c| c.rule.contains("t:urlDecodeUni")));
        assert!(cases.iter().any(|c| c.rule.contains("@rx")));
        assert!(cases.iter().any(|c| c.rule.contains("deny")));
        assert!(
            cases.iter().all(
                |c| c.transaction_a.starts_with("GET ") && c.transaction_b.starts_with("POST ")
            )
        );
        assert_eq!(cases.iter().filter(|c| c.intended_valid).count(), 429);
    }

    #[test]
    fn enforces_batch_limit() {
        assert!(generate(0, 1_000_001).is_err());
        assert_eq!(generate(0, 0).map(|v| v.len()), Ok(0));
    }
}
