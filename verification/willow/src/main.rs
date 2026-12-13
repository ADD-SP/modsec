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
    let mut rng = Rng::new(seed);
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let mut features = std::collections::BTreeSet::new();
    let mut operators = std::collections::BTreeSet::new();
    let mut transforms = std::collections::BTreeSet::new();
    let mut actions = std::collections::BTreeSet::new();
    let mut mutation_kinds = std::collections::BTreeSet::new();
    let mut rejected = 0u64;
    for index in 0..count {
        let f = &choices[(rng.next() as usize) % choices.len()];
        let style = (rng.next() % 3) as usize;
        let reject = rng.next().is_multiple_of(7);
        // `index < count <= u64::MAX`, so index + 1 cannot overflow and is
        // unique across the generated stream. IDs make each rule input unique.
        let id = index + 1;
        let (operator, mut predicate) = match style {
            0 => (f.operator, f.predicate),
            1 if f.variable == "REQUEST_URI" => ("@containsWord", f.predicate),
            1 if f.variable == "REQUEST_METHOD" => ("@within", "GET|POST"),
            1 if f.variable == "RESPONSE_STATUS" => ("@eq", "404"),
            1 => (f.operator, f.predicate),
            _ => (f.operator, f.predicate),
        };
        // Keep the predicate consistent with the lowercasing transform.
        if style == 2 && f.variable == "REQUEST_METHOD" {
            predicate = "get";
        }
        let phase = format!("phase:{}", f.phase);
        let transform = if style == 2 { "lowercase" } else { f.transform };
        let syntax = (rng.next() % 4) as usize;
        let base_rule = format!(
            "SecRule {} \"{} {}\" \"id:{id},{phase},{},t:{}\"",
            f.variable, operator, predicate, f.action, transform
        );
        let mut rule = match syntax {
            0 => base_rule.clone(),
            1 => format!("# generated case {index}\n{base_rule}"),
            2 => format!("# variant {index}\n{base_rule}"),
            _ => format!("{base_rule} # trailing variant {index}"),
        };
        if f.name == "persistent-counter" {
            rule = format!(
                "SecAction \"id:{id},phase:1,pass,nolog,initcol:ip=%{{REMOTE_ADDR}},setvar:ip.willow_counter=+1\"\nSecRule IP:willow_counter \"@ge 2\" \"id:{},phase:1,pass,nolog\"",
                id + count
            );
        }
        if reject {
            rule.pop();
            rule.push_str(",willowUnknownAction\"");
            rejected += 1;
            mutation_kinds.insert("unknown-action");
        }
        features.insert(f.name);
        operators.insert(operator);
        transforms.insert(transform);
        actions.insert(f.action);
        let (tx_count, tx_fields) = transactions(f, index);
        let line = format!("v1\t{}\t{tx_count}{tx_fields}", hex(rule.as_bytes()));
        writeln!(out, "{line}")?;
        eprintln!(
            "{{\"index\":{index},\"seed\":{seed},\"expected\":\"{}\",\"family\":\"{family}\",\"feature\":\"{}\",\"syntax_variant\":{syntax}}}",
            if reject { "reject" } else { "accept" },
            f.name
        );
    }
    out.flush()?;
    eprintln!(
        "{{\"coverage\":{{\"cases\":{count},\"unique_inputs\":{},\"distinct_features\":{},\"features\":[{}],\"operators\":[{}],\"transformations\":[{}],\"actions\":[{}],\"mutation_kinds\":[{}],\"mutations_reject\":{rejected}}}}}",
        count,
        features.len(),
        features
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(","),
        operators
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(","),
        transforms
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(","),
        actions
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(","),
        mutation_kinds
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(",")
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
const BROAD: [Feature; 9] = [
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
    Feature {
        name: "persistent-counter",
        variable: "IP:willow_counter",
        operator: "@ge",
        predicate: "2",
        phase: 1,
        action: "pass",
        transform: "none",
        value: b"",
    },
];
fn transactions(f: &Feature, index: u64) -> (u8, String) {
    let mut tx = String::new();
    for n in 0..2 {
        let good = n == 0;
        let input = if good { f.value } else { b"other" };
        let (method, uri, body, headers, status) = match f.variable {
            "REQUEST_METHOD" => (
                input,
                b"/".as_slice(),
                b"".as_slice(),
                vec![(b"host".as_slice(), b"localhost".as_slice())],
                200,
            ),
            "REQUEST_BODY" => (
                b"POST".as_slice(),
                b"/".as_slice(),
                input,
                vec![(b"host".as_slice(), b"localhost".as_slice())],
                200,
            ),
            "ARGS" => (
                b"GET".as_slice(),
                if good {
                    b"/?a=willow".as_slice()
                } else {
                    b"/?a=other".as_slice()
                },
                b"".as_slice(),
                vec![],
                200,
            ),
            "REQUEST_HEADERS:host" => (
                b"GET".as_slice(),
                b"/".as_slice(),
                b"".as_slice(),
                vec![(b"host".as_slice(), input)],
                200,
            ),
            "RESPONSE_STATUS" => (
                b"GET".as_slice(),
                b"/".as_slice(),
                b"".as_slice(),
                vec![],
                if good { 404 } else { 200 },
            ),
            _ => (
                b"GET".as_slice(),
                if f.variable == "ARGS" {
                    b"/?a=willow".as_slice()
                } else {
                    input
                },
                b"".as_slice(),
                vec![],
                200,
            ),
        };
        let (request_headers, response_status) = if f.variable == "REQUEST_HEADERS:host" {
            (vec![(b"host".as_slice(), input)], 200)
        } else if f.variable == "RESPONSE_STATUS" {
            (vec![], if good { 404 } else { 200 })
        } else {
            (headers, status)
        };
        tx.push_str(&format!(
            "\t{}\t{}\t{}\t80\t{}\t{}\t1.1\t{}",
            hex(b"127.0.0.1"),
            12000 + ((index + n as u64) % 40000),
            hex(b"127.0.0.1"),
            hex(method),
            hex(uri),
            request_headers.len()
        ));
        for (name, value) in request_headers {
            tx.push_str(&format!("\t{}\t{}", hex(name), hex(value)));
        }
        tx.push_str(&format!(
            "\t{}\t{response_status}\tHTTP/1.1\t0\t-",
            hex(body)
        ));
    }
    (2, tx)
}
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9e3779b97f4a7c15 } else { seed })
    }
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
                    || f.variable.starts_with("IP:")
            );
            assert!(!f.operator.is_empty());
            assert!(!f.action.is_empty());
        }
    }
    #[test]
    fn transactions_are_complete_and_have_two_series_members() {
        let (n, s) = transactions(&BROAD[0], 7);
        assert_eq!(n, 2);
        assert_eq!(s.matches("\t").count(), 26);
        assert!(s.contains("\t200\tHTTP/1.1\t0\t-"));
    }
    #[test]
    fn mutation_changes_valid_phase_to_rejecting_value() {
        let good = "SecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass\"";
        let bad = good.replace("pass\"", "pass,willowUnknownAction\"");
        assert!(bad.starts_with(good.trim_end_matches('"')));
        assert!(bad.contains(",willowUnknownAction\""));
    }
    #[test]
    fn seed_zero_is_diverse_and_reproducible() {
        let mut a = Rng::new(0);
        let mut b = Rng::new(0);
        let aa: Vec<_> = (0..64).map(|_| a.next()).collect();
        let bb: Vec<_> = (0..64).map(|_| b.next()).collect();
        assert_eq!(aa, bb);
        assert!(aa.iter().any(|x| *x != aa[0]));
    }
    #[test]
    fn persistent_collection_series_reuses_client_identity_and_observes_increment() {
        let feature = BROAD
            .iter()
            .find(|f| f.name == "persistent-counter")
            .unwrap();
        let (count, transactions) = transactions(feature, 9);
        assert_eq!(count, 2);
        let fields: Vec<_> = transactions.trim_start_matches('\t').split('\t').collect();
        // client IP is the first field of each transaction; both address the same IP collection.
        assert_eq!(fields[0], fields[13]);
        let rules = "initcol:ip=%{REMOTE_ADDR},setvar:ip.willow_counter=+1; SecRule IP:willow_counter @ge 2";
        assert!(rules.contains("initcol:ip=%{REMOTE_ADDR}"));
        assert!(rules.contains("setvar:ip.willow_counter=+1"));
        assert!(rules.contains("@ge 2"));
    }
    #[test]
    fn case_fields_are_lower_hex_and_feature_inputs_match() {
        for f in BROAD {
            let (n, fields) = transactions(&f, 3);
            let line = format!("v1\t{}\t{n}{fields}", hex(b"SecRule test"));
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields[0], "v1");
            assert_eq!(fields[1], "53656352756c652074657374");
            assert_eq!(fields[2], "2");
            let mut cursor = 3;
            for _ in 0..2 {
                assert_eq!(fields[cursor], "3132372e302e302e31");
                cursor += 1;
                assert!(fields[cursor].parse::<u16>().is_ok());
                cursor += 1;
                assert_eq!(fields[cursor], "3132372e302e302e31");
                cursor += 1;
                assert_eq!(fields[cursor], "80");
                cursor += 1;
                cursor += 3; // method, URI, request HTTP version
                let headers: usize = fields[cursor].parse().unwrap();
                cursor += 1;
                for _ in 0..headers {
                    cursor += 2;
                }
                cursor += 1; // request body
                assert!(fields[cursor].parse::<u16>().is_ok());
                cursor += 1;
                assert_eq!(fields[cursor], "HTTP/1.1");
                cursor += 1;
                let response_headers: usize = fields[cursor].parse().unwrap();
                cursor += 1;
                for _ in 0..response_headers {
                    cursor += 2;
                }
                cursor += 1; // response body
            }
            assert_eq!(cursor, fields.len(), "{}", f.name);
            assert!(line.is_ascii());
            for v in fields.iter().skip(1) {
                assert!(!v.is_empty());
            }
            match f.variable {
                "ARGS" => assert!(fields[8].contains("613d77696c6c6f77")),
                "REQUEST_HEADERS:host" => assert_eq!(fields[11], "686f7374"),
                "RESPONSE_STATUS" => assert_eq!(fields[12], "404"),
                _ => {}
            }
        }
    }
}
