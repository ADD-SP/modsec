#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::env;
use std::io::{self, Write};

const VERSION: &str = "quartz-bootstrap-1";

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}

fn valid_rule(rng: &mut Rng, id: u32) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let methods: [&[u8]; 6] = [b"GET", b"POST", b"HEAD", b"PUT", b"OPTIONS", b"PATCH"];
    let method = methods[rng.pick(methods.len())];
    let status = [400, 403, 404, 405, 429, 451][rng.pick(6)];
    let config = b"SecRuleEngine On\n".to_vec();
    let rule = format!(
        "SecRule REQUEST_METHOD \"@streq {}\" \"id:{id},phase:1,deny,status:{status}\"",
        String::from_utf8_lossy(method)
    )
    .into_bytes();
    (config, rule, method.to_vec())
}

fn invalid_rule(rng: &mut Rng, id: u32) -> Vec<u8> {
    // v3.0.17 accepts numeric status values outside the normal HTTP range
    // (including 399, 600, and 99); use nonnumeric and signed values that
    // the installed reference checker rejects instead.
    let status = ["abc", "-1"][rng.pick(2)];
    format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,deny,status:{status}\"")
        .into_bytes()
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && args[1] == "--help" {
        println!(
            "Quartz {VERSION}: offline deterministic M1 records\nUsage: quartz-seclang-generator <seed-u64> <valid-count> <invalid-count>\nEach valid record carries a synthetic paired method sequence; invalid records have an empty field."
        );
        return Ok(());
    }
    if args.len() != 4 {
        return Err(
            "usage: quartz-seclang-generator <seed-u64> <valid-count> <invalid-count>".into(),
        );
    }
    let seed: u64 = args[1].parse().map_err(|_| "seed must be u64")?;
    let valid: usize = args[2].parse().map_err(|_| "valid-count must be usize")?;
    let invalid: usize = args[3].parse().map_err(|_| "invalid-count must be usize")?;
    if seed == 0 {
        return Err("seed must be nonzero".into());
    }
    let mut rng = Rng(seed);
    let mut seen = BTreeSet::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..valid {
        let id = 100_000u32
            .checked_add(i as u32)
            .ok_or("valid count exceeds ID range")?;
        let (mut config, rule, method) = valid_rule(&mut rng, id);
        config.extend_from_slice(&rule);
        // A second fixed benign method guarantees both match and non-match transactions.
        let other: &[u8] = if method == b"GET" { b"POST" } else { b"GET" };
        let encoded = format!("{}\t{},{}\n", hex(&config), hex(&method), hex(other));
        if !seen.insert(encoded.clone()) {
            return Err("duplicate generated input".into());
        }
        out.write_all(encoded.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    for i in 0..invalid {
        let id = 2_000_000u32
            .checked_add(i as u32)
            .ok_or("invalid count exceeds ID range")?;
        let mut config = b"SecRuleEngine On\n".to_vec();
        config.extend_from_slice(&invalid_rule(&mut rng, id));
        let encoded = format!("{}\t\n", hex(&config));
        if !seen.insert(encoded.clone()) {
            return Err("duplicate generated input".into());
        }
        out.write_all(encoded.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    eprintln!(
        "profile=bootstrap-m1 version={VERSION} seed={seed} valid={valid} rejection_only={invalid} records={} duplicates=0",
        valid + invalid
    );
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("quartz: {e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rng_reproducible() {
        let mut a = Rng(7);
        let mut b = Rng(7);
        for _ in 0..100 {
            assert_eq!(a.next(), b.next());
        }
    }
    #[test]
    fn hex_lower_and_exact() {
        assert_eq!(hex(b"A\0z"), "41007a");
    }
    #[test]
    fn fixtures_have_positive_and_negative_methods() {
        let (c, r, m) = valid_rule(&mut Rng(1), 1001);
        assert_eq!(c, b"SecRuleEngine On\n");
        assert!(
            String::from_utf8(r)
                .unwrap()
                .contains("id:1001,phase:1,deny,status:")
        );
        assert!(
            [
                b"GET".as_slice(),
                b"POST",
                b"HEAD",
                b"PUT",
                b"OPTIONS",
                b"PATCH"
            ]
            .contains(&m.as_slice())
        );
    }
    #[test]
    fn invalid_mutation_is_status_boundary() {
        let a = String::from_utf8(invalid_rule(&mut Rng(9), 12)).unwrap();
        let b = String::from_utf8(invalid_rule(&mut Rng(10), 12)).unwrap();
        assert!(a.contains("status:abc") || a.contains("status:-1"), "{a}");
        assert!(b.contains("status:abc") || b.contains("status:-1"), "{b}");
        assert_ne!(a, b, "fixture seeds should exercise both invalid spellings");
        assert!(!a.contains("status:399"));
        assert!(!a.contains("status:600"));
        assert!(!a.contains("status:99"));
    }
}
