#![forbid(unsafe_code)]
use std::{collections::BTreeSet, env, fmt::Write as _, process};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub records: Vec<String>,
    pub seed: u64,
    pub requested: usize,
    pub unique: usize,
    pub valid: usize,
    pub rejection: usize,
}
#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}
type Mutation = (&'static str, fn(&mut Vec<u8>));
const METHODS: &[&str] = &["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS", "PATCH"];
fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(&mut s, "{b:02x}").expect("writing to String cannot fail");
    }
    s
}
fn record(rule: &[u8], methods: &[&str]) -> String {
    format!(
        "{}\t{}",
        hex(rule),
        methods
            .iter()
            .map(|m| hex(m.as_bytes()))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn rule(id: u32, method: &str, status: u16) -> Vec<u8> {
    format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq {method}\" \"id:{id},phase:1,deny,status:{status}\"\n").into_bytes()
}
fn one(_seed: u64, index: usize, rng: &mut Rng) -> (String, bool) {
    let method = METHODS[rng.pick(METHODS.len())];
    let id = 1000 + (rng.next() % 900_000) as u32;
    let status = 400 + (rng.next() % 100) as u16;
    let mut r = rule(id, method, status);
    let mut ms = vec!["GET", "POST", "GET"];
    if index % 5 == 4 {
        // Unknown directive is a conservative syntax rejection. Unknown
        // operators/actions may have registry-specific behavior, so do not
        // label their textual mutations as rejected.
        let variants: [Mutation; 1] = [("unknown directive", |b| {
            if let Some(p) = b.windows(8).position(|w| w == b"\nSecRule") {
                b[p + 1] = b'X';
            }
        })];
        let choice = rng.pick(variants.len());
        (variants[choice].1)(&mut r);
        ms = vec![];
    } else {
        let hit = method;
        let miss = if hit == "GET" { "POST" } else { "GET" };
        if index.is_multiple_of(2) {
            ms = vec![hit, miss, hit]
        } else {
            ms = vec![miss, hit, miss];
        }
    }
    (record(&r, &ms), index % 5 != 4)
}
pub fn generate(seed: u64, count: usize) -> Batch {
    let mut rng = Rng(seed);
    let mut seen = BTreeSet::new();
    let mut valid = 0;
    let mut rejection = 0;
    let mut records = Vec::new();
    for i in 0..count {
        let (s, v) = one(seed, i, &mut rng);
        if seen.insert(s.clone()) {
            if v {
                valid += 1
            } else {
                rejection += 1
            }
            records.push(s);
        }
    }
    Batch {
        unique: records.len(),
        records,
        seed,
        requested: count,
        valid,
        rejection,
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: cedar-generator <seed-u64> <record-count>");
        process::exit(2)
    }
    let seed = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("invalid seed");
            process::exit(2)
        }
    };
    let count = match args[2].parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("invalid count");
            process::exit(2)
        }
    };
    let batch = generate(seed, count);
    for line in &batch.records {
        println!("{line}")
    }
    eprintln!(
        "cedar=0.1 profile=M1/bootstrap-1 seed={} requested={} unique={} valid={} rejection={} duplicate={}",
        batch.seed,
        batch.requested,
        batch.unique,
        batch.valid,
        batch.rejection,
        batch.requested - batch.unique
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_unique() {
        let a = generate(17, 100);
        assert_eq!(a, generate(17, 100));
        assert_eq!(a.unique, a.records.len());
    }
    #[test]
    fn fixtures() {
        assert_eq!(record(b"A", &["GET", "POST"]), "41\t474554,504f5354");
        let b = generate(1, 1);
        assert!(b.records[0].contains("\t"));
    }
    #[test]
    fn rejection_mutates_rule_directive_not_engine_directive() {
        let batch = generate(92831, 5);
        let rejection = batch
            .records
            .iter()
            .find(|record| record.ends_with("\t"))
            .unwrap();
        let encoded = rejection.split_once('\t').unwrap().0;
        let bytes: Vec<u8> = encoded
            .as_bytes()
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        assert!(bytes.starts_with(b"SecRuleEngine On\nXecRule "));
    }
    #[test]
    fn batch_has_both_profiles() {
        let b = generate(99, 50);
        assert!(b.valid > 0);
        assert!(b.rejection > 0);
    }
}
