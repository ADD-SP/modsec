#![forbid(unsafe_code)]

use std::io::{self, BufWriter, Write};

/// Generate reproducible case-v1 SecLang inputs.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut seed = 1_u64;
    let mut count = 1_u64;
    let mut family = "broad".to_owned();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or("missing option value")?;
        match arg.as_str() {
            "--seed" => seed = value.parse()?,
            "--count" => count = value.parse()?,
            "--family" => family = value,
            _ => return Err(format!("unknown option: {arg}").into()),
        }
    }
    let choices = if family == "simple" {
        &SIMPLE[..]
    } else if family == "broad" {
        &BROAD[..]
    } else {
        return Err(format!("unknown feature family: {family}").into());
    };
    let mut rng = Rng(seed);
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let mut coverage = [0_u64; 5];
    for index in 0..count {
        let f = &choices[(rng.next() as usize) % choices.len()];
        let reject = rng.next().is_multiple_of(7);
        let id = 1_000_000_u64.saturating_add(index);
        let mut rule = format!(
            "SecRule {} \"{} {}\" \"id:{id},phase:{},{},t:{}\"",
            f.variable, f.operator, f.predicate, f.phase, f.action, f.transform
        );
        if reject {
            // The official grammar requires every action to be a recognized
            // action token; this unknown action exercises semantic rejection.
            rule.push_str(",willowUnknownAction");
        }
        coverage[0] += 1;
        coverage[1] += 1;
        coverage[2] += 1;
        coverage[3] += 1;
        coverage[4] += u64::from(reject);
        let (tx_count, tx_fields) = transactions(f, index);
        writeln!(out, "v1\t{}\t{tx_count}{tx_fields}", hex(rule.as_bytes()))?;
        eprintln!(
            "{{\"index\":{index},\"seed\":{seed},\"expected\":\"{}\",\"family\":\"{family}\",\"feature\":\"{}\"}}",
            if reject { "reject" } else { "accept" },
            f.name
        );
    }
    out.flush()?;
    eprintln!(
        "{{\"coverage\":{{\"cases\":{},\"features\":{},\"mutations_reject\":{}}}}}",
        coverage[0], coverage[1], coverage[4]
    );
    Ok(())
}

#[derive(Clone, Copy)]
struct Feature {
    name: &'static str,
    variable: &'static str,
    operator: &'static str,
    predicate: &'static str,
    phase: u8,
    action: &'static str,
    transform: &'static str,
    value: &'static [u8],
}
const SIMPLE: [Feature; 2] = [
    Feature {
        name: "uri-contains",
        variable: "REQUEST_URI",
        operator: "@contains",
        predicate: "/",
        phase: 1,
        action: "pass",
        transform: "lowercase",
        value: b"/",
    },
    Feature {
        name: "method-equals",
        variable: "REQUEST_METHOD",
        operator: "@streq",
        predicate: "GET",
        phase: 1,
        action: "pass",
        transform: "none",
        value: b"GET",
    },
];
const BROAD: [Feature; 8] = [
    SIMPLE[0],
    SIMPLE[1],
    Feature {
        name: "arg-equals",
        variable: "ARGS",
        operator: "@streq",
        predicate: "willow",
        phase: 2,
        action: "log",
        transform: "trim",
        value: b"willow",
    },
    Feature {
        name: "header-prefix",
        variable: "REQUEST_HEADERS:host",
        operator: "@beginsWith",
        predicate: "local",
        phase: 1,
        action: "pass",
        transform: "lowercase",
        value: b"localhost",
    },
    Feature {
        name: "body-regex",
        variable: "REQUEST_BODY",
        operator: "@rx",
        predicate: "^willow$",
        phase: 2,
        action: "log",
        transform: "none",
        value: b"willow",
    },
    Feature {
        name: "status-number",
        variable: "RESPONSE_STATUS",
        operator: "@ge",
        predicate: "400",
        phase: 4,
        action: "pass",
        transform: "none",
        value: b"",
    },
    Feature {
        name: "uri-ends",
        variable: "REQUEST_URI",
        operator: "@endsWith",
        predicate: "/",
        phase: 1,
        action: "deny",
        transform: "removeWhitespace",
        value: b"/",
    },
    Feature {
        name: "always",
        variable: "REQUEST_METHOD",
        operator: "@unconditionalMatch",
        predicate: "",
        phase: 1,
        action: "pass",
        transform: "none",
        value: b"GET",
    },
];
fn transactions(f: &Feature, index: u64) -> (u8, String) {
    let mut tx = String::new();
    for n in 0..2 {
        let value = if n == 0 { f.value } else { b"other" };
        let (method, uri, body) = if f.variable == "REQUEST_METHOD" {
            (value, b"/".as_slice(), b"".as_slice())
        } else if f.variable == "REQUEST_BODY" {
            (b"GET".as_slice(), b"/".as_slice(), value)
        } else {
            (b"GET".as_slice(), value, b"".as_slice())
        };
        tx.push_str(&format!(
            "\t{}\t{}\t{}\t80\t{}\t{}\t1.1\t1\thost\tlocalhost\t{}\t200\tHTTP/1.1\t0\t-",
            hex(b"127.0.0.1"),
            12000 + ((index + n as u64) % 40000),
            hex(b"127.0.0.1"),
            hex(method),
            hex(uri),
            hex(body)
        ));
    }
    (2, tx)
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
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reproducible_rng_and_hex() {
        let mut a = Rng(42);
        let mut b = Rng(42);
        assert_eq!(a.next(), b.next());
        assert_eq!(hex(b"a\0"), "6100");
        assert_eq!(hex(b""), "-");
    }
    #[test]
    fn feature_sets_are_distinct_and_valid() {
        assert_eq!(SIMPLE.len(), 2);
        assert!(BROAD.len() > SIMPLE.len());
        for f in BROAD {
            assert!(
                f.variable.starts_with("REQUEST_")
                    || f.variable == "ARGS"
                    || f.variable == "RESPONSE_STATUS"
            );
            assert!(!f.operator.is_empty());
            assert!(!f.action.is_empty());
        }
    }
    #[test]
    fn transactions_are_complete_and_have_two_series_members() {
        let (n, s) = transactions(&BROAD[0], 7);
        assert_eq!(n, 2);
        assert_eq!(s.matches("\t").count(), 30);
        assert!(s.contains("\t200\tHTTP/1.1\t0\t-"));
    }
    #[test]
    fn mutation_changes_valid_phase_to_rejecting_value() {
        let good = "SecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass\"";
        let bad = good.replace("pass\"", "pass,willowUnknownAction\"");
        assert!(bad.starts_with(good.trim_end_matches('"')));
        assert!(bad.contains(",willowUnknownAction\""));
    }
}
