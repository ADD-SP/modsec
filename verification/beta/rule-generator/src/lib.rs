//! Deterministic batch generation of ModSecurity rule fixtures.
//!
//! This crate is deliberately independent of the engine under test and uses only
//! the Rust standard library. Its grammar is a documented, useful subset of the
//! ModSecurity v3.0.17 reference grammar, not a claim of complete grammar coverage.

use std::fmt;

/// One generated rule and the synthetic transaction that can exercise it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
    /// Stable zero-based index within a batch.
    pub index: usize,
    /// Rule text, including its terminating newline.
    pub rule: String,
    /// A paired request line, request headers, and body for execution tests.
    pub transaction: SyntheticTransaction,
    /// Whether generation selected a syntactically invalid mutation.
    pub mutated_invalid: bool,
}

/// Small local-only synthetic HTTP request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntheticTransaction {
    /// Request target.
    pub uri: String,
    /// Header fields, in deterministic order.
    pub headers: Vec<(String, String)>,
    /// Request body bytes.
    pub body: Vec<u8>,
}

impl fmt::Display for SyntheticTransaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GET {} HTTP/1.1", self.uri)?;
        for (name, value) in &self.headers {
            write!(f, "\r\n{name}: {value}")?;
        }
        write!(f, "\r\n\r\n{}", String::from_utf8_lossy(&self.body))
    }
}

/// A reproducible batch generator.
#[derive(Clone, Debug)]
pub struct Generator {
    state: u64,
}

impl Generator {
    /// Create a generator using a fixed 64-bit seed.
    pub fn new(seed: u64) -> Self {
        // xorshift has an absorbing all-zero state; map that one seed to a
        // documented nonzero stream rather than silently repeating choices.
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    fn next(&mut self) -> u64 {
        // xorshift64*: deterministic PRNG; not suitable for cryptography.
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.next() as usize) % items.len()]
    }

    /// Generate `count` rules. `invalid_every`, when nonzero, mutates every Nth
    /// rule into an intentionally malformed directive for rejection testing.
    pub fn batch(&mut self, count: usize, invalid_every: usize) -> Vec<Case> {
        (0..count)
            .map(|index| {
                self.case(
                    index,
                    invalid_every != 0 && (index + 1) % invalid_every == 0,
                )
            })
            .collect()
    }

    fn case(&mut self, index: usize, invalid: bool) -> Case {
        const VARS: &[&str] = &[
            "ARGS",
            "ARGS_NAMES",
            "REQUEST_HEADERS",
            "REQUEST_URI",
            "REQUEST_METHOD",
        ];
        const OPS: &[&str] = &["@contains", "@streq", "@rx", "@beginsWith", "@endsWith"];
        const TX: &[&str] = &["lowercase", "trim", "normalizePath", "urlDecode"];
        const ACTIONS: &[&str] = &["pass", "deny", "log", "auditlog", "nolog"];
        let variable = self.pick(VARS);
        let operation = self.pick(OPS);
        let transform = self.pick(TX);
        let action = self.pick(ACTIONS);
        let value = self.pick(&["probe", "alpha", "../item", "x+y", "sample"]);
        let rule = if invalid {
            format!(
                "SecRule {variable} {operation} \"{value}\" \"id:{},phase:2,t:{transform},{action},unknownAction,msg:'generated case {index}'\"\n",
                9_000_000 + index
            )
        } else {
            format!(
                "SecRule {variable} {operation} \"{value}\" \"id:{},phase:2,t:{transform},{action},msg:'generated case {index}'\"\n",
                9_000_000 + index
            )
        };
        let tx = SyntheticTransaction {
            uri: format!("/generator/{index}?q={value}"),
            headers: vec![
                ("Host".into(), "localhost".into()),
                ("X-Seed-Case".into(), value.into()),
            ],
            body: format!("case={index}&value={value}").into_bytes(),
        };
        Case {
            index,
            rule,
            transaction: tx,
            mutated_invalid: invalid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_seeds_reproduce_full_cases() {
        assert_eq!(
            Generator::new(42).batch(100, 7),
            Generator::new(42).batch(100, 7)
        );
    }

    #[test]
    fn zero_seed_has_a_non_degenerate_reproducible_stream() {
        let a = Generator::new(0).batch(32, 0);
        assert_eq!(a, Generator::new(0).batch(32, 0));
        assert!(a.windows(2).any(|pair| pair[0].rule != pair[1].rule));
    }

    #[test]
    fn invalid_mutation_is_inside_actions_list() {
        let case = Generator::new(3).batch(1, 1).remove(0);
        assert!(case.mutated_invalid);
        assert!(case.rule.contains(",unknownAction,"));
        assert_eq!(case.rule.matches('"').count(), 4);
    }

    #[test]
    fn case_count_and_mutation_cadence_are_exact() {
        let cases = Generator::new(9).batch(23, 5);
        assert_eq!(cases.len(), 23);
        assert_eq!(
            cases
                .iter()
                .filter(|c| c.mutated_invalid)
                .map(|c| c.index)
                .collect::<Vec<_>>(),
            vec![4, 9, 14, 19]
        );
        assert!(cases.iter().all(|c| c.rule.ends_with('\n')));
    }

    #[test]
    fn paired_request_has_all_sections_and_is_local() {
        let case = Generator::new(1).batch(1, 0).remove(0);
        let wire = case.transaction.to_string();
        assert!(wire.starts_with("GET /generator/0?"));
        assert!(wire.contains("Host: localhost\r\n"));
        assert!(wire.contains("\r\n\r\ncase=0&value="));
        assert!(!wire.contains("http://"));
    }

    #[test]
    fn generated_rules_exercise_grammar_dimensions() {
        let cases = Generator::new(123456).batch(500, 0);
        for c in &cases {
            assert!(c.rule.starts_with("SecRule "));
            assert!(c.rule.contains("id:"));
            assert!(c.rule.contains(",phase:2,t:"));
        }
        for token in [
            "@contains",
            "@streq",
            "@rx",
            "lowercase",
            "urlDecode",
            "deny",
            "nolog",
        ] {
            assert!(
                cases.iter().any(|c| c.rule.contains(token)),
                "missing {token}"
            );
        }
    }
}
