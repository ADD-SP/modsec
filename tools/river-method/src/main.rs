#![forbid(unsafe_code)]

use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Read, Write},
    process::{Command, Stdio},
};

/// A single M1 rule and its ordered independent method transactions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub rule: Vec<u8>,
    pub methods: Vec<Vec<u8>>,
}

/// Parse lowercase hex only.
pub fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("hex field has odd length".into());
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len() / 2);
    for pair in b.as_chunks::<2>().0 {
        let n = |x: u8| match x {
            b'0'..=b'9' => Some(x - b'0'),
            b'a'..=b'f' => Some(x - b'a' + 10),
            _ => None,
        };
        let hi = n(pair[0]).ok_or("hex must be lowercase ASCII")?;
        let lo = n(pair[1]).ok_or("hex must be lowercase ASCII")?;
        out.push(hi * 16 + lo);
    }
    Ok(out)
}
fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Parse M1 lines. Exact raw lines are deduplicated, preserving first occurrence.
pub fn parse_batch(input: &[u8]) -> Result<Vec<Case>, String> {
    if input.is_empty() {
        return Ok(vec![]);
    }
    if *input.last().unwrap_or(&0) != b'\n' {
        return Err("batch must end in LF".into());
    }
    if input.starts_with(b"\n") || input.windows(2).any(|w| w == b"\n\n") {
        return Err("blank records are not allowed".into());
    }
    let mut seen = BTreeSet::new();
    let mut cases = Vec::new();
    for line in input.split(|&b| b == b'\n').take_while(|l| !l.is_empty()) {
        if !line.is_ascii() {
            return Err("record must be ASCII".into());
        }
        let line_s = std::str::from_utf8(line).map_err(|_| "record must be ASCII")?;
        let mut fields = line_s.split('\t');
        let rule = fields.next().ok_or("missing rule field")?;
        let methods = fields.next().ok_or("missing method field")?;
        if fields.next().is_some() {
            return Err("record has extra TAB field".into());
        }
        let rule = decode_hex(rule)?;
        if rule.is_empty() {
            return Err("rule bytes must be nonempty".into());
        }
        let parsed = if methods.is_empty() {
            Vec::new()
        } else {
            methods
                .split(',')
                .map(decode_hex)
                .collect::<Result<Vec<_>, _>>()?
        };
        if parsed.iter().any(Vec::is_empty) {
            return Err("method bytes must be nonempty".into());
        }
        if seen.insert(line.to_vec()) {
            cases.push(Case {
                rule,
                methods: parsed,
            });
        }
    }
    Ok(cases)
}

/// The normalized batch response consumed from an adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation(pub String);
/// Invoke a batch adapter. Adapter contract: stdin M1 batch, stdout one opaque canonical observation line per input record.
pub fn run_adapter(program: &str, batch: &[u8]) -> Result<String, String> {
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("adapter spawn: {e}"))?;
    child
        .stdin
        .take()
        .ok_or("adapter stdin unavailable")?
        .write_all(batch)
        .map_err(|e| format!("adapter input: {e}"))?;
    let output = child
        .wait_with_output()
        .map_err(|e| format!("adapter wait: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "adapter exit {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let text = String::from_utf8(output.stdout).map_err(|_| "adapter output is not UTF-8")?;
    let expected = parse_batch(batch)?.len();
    if (expected == 0 && !text.is_empty())
        || (expected > 0 && (!text.ends_with('\n') || text.lines().count() != expected))
        || text
            .lines()
            .any(|line| line.is_empty() || line.contains('\r'))
    {
        return Err("adapter output record count mismatch".into());
    }
    Ok(text)
}

/// Return the stable mismatch class for a single record, or `None` when equal.
/// Adapter failures are errors, never interpreted as behavioral discrepancies.
pub fn mismatch_class(left: &str, right: &str) -> Option<String> {
    semantic_mismatches(left, right).into_iter().next()
}

/// Compare only fields both public hosts expose with the same meaning. Raw
/// adapter lines remain untouched in evidence; omitted and unavailable values
/// are never interpreted as equal.
pub fn semantic_mismatches(left: &str, right: &str) -> Vec<String> {
    let parse = |s: &str| {
        s.trim_end_matches('\n')
            .split(';')
            .filter_map(|f| {
                let (k, v) = f.split_once('=')?;
                Some((k.to_owned(), v.to_owned()))
            })
            .collect::<Vec<_>>()
    };
    let a = parse(left);
    let b = parse(right);
    let mut mismatches = Vec::new();
    for key in ["accepted"] {
        if let (Some(x), Some(y)) = (
            a.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()),
            b.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()),
        ) {
            if x != y {
                mismatches.push(format!("{key}:{x}!= {y}"));
            }
        }
    }
    // Compare common per-transaction intervention and status, never IDs: the
    // reference API exposes no rule ID through intervention().
    let count = a
        .iter()
        .filter(|(k, _)| k == "tx")
        .count()
        .max(b.iter().filter(|(k, _)| k == "tx").count());
    for i in 0..count {
        for key in ["intervention", "status"] {
            let k = format!("{key}@{i}");
            let av = a
                .windows(2)
                .find(|w| w[0] == ("tx".into(), i.to_string()))
                .and_then(|w| (w[1].0 == key).then_some(w[1].1.as_str()));
            let bv = b
                .windows(2)
                .find(|w| w[0] == ("tx".into(), i.to_string()))
                .and_then(|w| (w[1].0 == key).then_some(w[1].1.as_str()));
            match (av, bv) {
                (Some(x), Some(y)) if x != "unavailable" && y != "unavailable" && x != y => {
                    mismatches.push(format!("{k}:{x}!= {y}"))
                }
                _ => (),
            }
        }
    }
    mismatches
}

/// A paired result distinguishes observed disagreements from unavailable evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// Differences among directly comparable outcomes.
    pub mismatches: Vec<String>,
    /// Fields omitted or unavailable on either side; these are never agreement.
    pub inconclusive: Vec<String>,
}

/// Compare M1's supported direct outcomes and explicitly report evidence gaps.
pub fn compare_observations(left: &str, right: &str) -> Comparison {
    let parse = |s: &str| {
        s.trim_end_matches('\n')
            .split(';')
            .filter_map(|f| {
                let (k, v) = f.split_once('=')?;
                Some((k.to_owned(), v.to_owned()))
            })
            .collect::<Vec<_>>()
    };
    let a = parse(left);
    let b = parse(right);
    let mut result = Comparison {
        mismatches: semantic_mismatches(left, right),
        inconclusive: Vec::new(),
    };
    let value = |fields: &[(String, String)], key: &str| {
        fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    };
    if value(&a, "accepted").is_none() || value(&b, "accepted").is_none() {
        result
            .inconclusive
            .push("acceptance omitted by an adapter".into());
    }
    let tx_count = a
        .iter()
        .filter(|(k, _)| k == "tx")
        .count()
        .max(b.iter().filter(|(k, _)| k == "tx").count());
    for i in 0..tx_count {
        let ix = i.to_string();
        for key in ["intervention", "status"] {
            let get = |fs: &[(String, String)]| {
                let start = fs.iter().position(|(k, v)| k == "tx" && v == &ix)?;
                fs.iter()
                    .skip(start + 1)
                    .take_while(|(k, _)| k != "tx")
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            };
            match (get(&a), get(&b)) {
                (None, _) | (_, None) => result
                    .inconclusive
                    .push(format!("{key}@{i} omitted by an adapter")),
                (Some(ref x), _) if x == "unavailable" => {
                    result.inconclusive.push(format!("{key}@{i} unavailable"))
                }
                (_, Some(ref y)) if y == "unavailable" => {
                    result.inconclusive.push(format!("{key}@{i} unavailable"))
                }
                _ => {}
            }
        }
    }
    // Rejection reasons differ across public APIs; retain raw bytes, but do not
    // claim equivalence when either side lacks an attributable reason.
    if value(&a, "accepted").as_deref() == Some("0")
        && value(&b, "accepted").as_deref() == Some("0")
    {
        for fs in [&a, &b] {
            if !fs.iter().any(|(k, _)| k == "reason") {
                result
                    .inconclusive
                    .push("rejection reason omitted by an adapter".into());
                break;
            }
        }
    }
    result
}

fn discrepancy(reference: &str, candidate: &str, case: &Case, class: &str) -> Result<bool, String> {
    let batch = encode_case(case);
    let a = run_adapter(reference, batch.as_bytes())?;
    let b = run_adapter(candidate, batch.as_bytes())?;
    Ok(mismatch_class(&a, &b).as_deref() == Some(class))
}

/// Stable, class-preserving delta reduction of rule bytes and method list.
/// Every trial runs both adapters as process batches and adapter faults abort reduction.
pub fn reduce_case(
    reference: &str,
    candidate: &str,
    mut case: Case,
    class: &str,
) -> Result<Case, String> {
    let mut granularity = 2usize;
    loop {
        let len = case.rule.len();
        if len < 2 {
            break;
        }
        let chunk = len.div_ceil(granularity);
        let mut reduced = false;
        for start in (0..len).step_by(chunk) {
            let end = (start + chunk).min(len);
            let mut trial = case.clone();
            trial.rule.drain(start..end);
            if !trial.rule.is_empty() && discrepancy(reference, candidate, &trial, class)? {
                case = trial;
                granularity = granularity.saturating_sub(1).max(2);
                reduced = true;
                break;
            }
        }
        if reduced {
            continue;
        }
        if granularity >= len {
            break;
        }
        granularity = (granularity * 2).min(len);
    }
    let mut index = 0;
    while index < case.methods.len() {
        let mut trial = case.clone();
        trial.methods.remove(index);
        if discrepancy(reference, candidate, &trial, class)? {
            case = trial;
        } else {
            index += 1;
        }
    }
    Ok(case)
}
/// Canonical wire encoding for a case (used by reducers and retained evidence).
pub fn encode_case(c: &Case) -> String {
    format!(
        "{}\t{}\n",
        encode_hex(&c.rule),
        c.methods
            .iter()
            .map(|m| encode_hex(m))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: river-method REFERENCE_ADAPTER CANDIDATE_ADAPTER EVIDENCE_DIR".into());
    }
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let cases = parse_batch(&input).map_err(io::Error::other)?;
    fs::create_dir_all(&args[3])?;
    fs::write(format!("{}/input.m1", args[3]), &input)?;
    let canonical = cases.iter().map(encode_case).collect::<String>();
    let left = match run_adapter(&args[1], canonical.as_bytes()) {
        Ok(v) => v,
        Err(e) => { fs::write(format!("{}/fault.txt", args[3]), format!("reference adapter fault: {e}\n"))?; return Err(io::Error::other(e).into()); }
    };
    let right = match run_adapter(&args[2], canonical.as_bytes()) {
        Ok(v) => v,
        Err(e) => { fs::write(format!("{}/fault.txt", args[3]), format!("candidate adapter fault: {e}\n"))?; return Err(io::Error::other(e).into()); }
    };
    fs::write(format!("{}/reference.out", args[3]), &left)?;
    fs::write(format!("{}/candidate.out", args[3]), &right)?;
    let mut differences = Vec::new();
    let mut inconclusive = Vec::new();
    let left_lines = left.lines().collect::<Vec<_>>();
    let right_lines = right.lines().collect::<Vec<_>>();
    for index in 0..cases.len() {
        match (left_lines.get(index), right_lines.get(index)) {
            (Some(a), Some(b)) => {
                let comparison = compare_observations(a, b);
                for item in comparison.mismatches { differences.push(format!("case {index}: {item}")); }
                for item in comparison.inconclusive { inconclusive.push(format!("case {index}: {item}")); }
            }
            _ => inconclusive.push(format!("case {index}: observation missing")),
        }
    }
    fs::write(format!("{}/differences.txt", args[3]), differences.join("\n") + if differences.is_empty() { "" } else { "\n" })?;
    fs::write(format!("{}/inconclusive.txt", args[3]), inconclusive.join("\n") + if inconclusive.is_empty() { "" } else { "\n" })?;
    if !differences.is_empty() {
        for (index, case) in cases.iter().enumerate() {
            let (Some(a), Some(b)) = (left_lines.get(index), right_lines.get(index)) else {
                continue;
            };
            let Some(class) = mismatch_class(a, b) else {
                continue;
            };
            let minimized =
                reduce_case(&args[1], &args[2], case.clone(), &class).map_err(io::Error::other)?;
            fs::write(
                format!("{}/{index}.reduced.m1", args[3]),
                encode_case(&minimized),
            )?;
            fs::write(format!("{}/{index}.class", args[3]), class)?;
        }
        eprintln!(
            "behavior discrepancy; raw and normalized outputs retained in {}",
            args[3]
        );
        std::process::exit(1)
    }
    println!("{} semantic discrepancies; {} inconclusive fields across {} deduplicated cases", differences.len(), inconclusive.len(), cases.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::PermissionsExt,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Scripts(PathBuf);
    impl Scripts {
        fn new() -> Self {
            let path = env::temp_dir().join(format!(
                "river-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn script(&self, name: &str, body: &str) -> String {
            let p = self.0.join(name);
            fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
            let mut mode = fs::metadata(&p).unwrap().permissions();
            mode.set_mode(0o700);
            fs::set_permissions(&p, mode).unwrap();
            p.to_string_lossy().into_owned()
        }
    }
    impl Drop for Scripts {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn lowercase_hex() {
        assert_eq!(decode_hex("0041").unwrap(), b"\0A");
        assert!(decode_hex("0A").is_err());
        assert!(decode_hex("0").is_err());
    }
    #[test]
    fn parse_deduplicates_and_keeps_order() {
        let batch = b"abcd\t474554,504f5354\nabcd\t474554,504f5354\n";
        let cases = parse_batch(batch).unwrap();
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].methods, vec![b"GET".to_vec(), b"POST".to_vec()]);
    }
    #[test]
    fn rejection_only_and_malformed_inputs() {
        assert!(parse_batch(b"abcd\t\n").unwrap()[0].methods.is_empty());
        assert!(parse_batch(b"abcd\t\n").is_ok());
        assert!(parse_batch(b"abcd\t\n\n").is_err());
        assert!(parse_batch(b"\n").is_err());
        assert!(parse_batch(b"abcd\t\nzz\n").is_err());
        assert!(parse_batch(b"abcd\t474554\textra\n").is_err());
        assert!(parse_batch(b"ABCD\t474554\n").is_err());
    }
    #[test]
    fn class_tracks_first_different_observable_field() {
        assert_eq!(
            mismatch_class(
                "accepted=1;tx=0;intervention=0;status=unavailable",
                "accepted=1;tx=0;intervention=1;status=403"
            )
            .as_deref(),
            Some("intervention@0:0!= 1")
        );
        assert_eq!(
            mismatch_class("accepted=0;reason=61", "accepted=1;reason=").as_deref(),
            Some("accepted:0!= 1")
        );
        assert_eq!(mismatch_class("x", "x"), None);
    }

    #[test]
    fn omissions_and_unavailable_values_are_inconclusive_not_matches() {
        let c = compare_observations("accepted=0", "accepted=0;reason=abc");
        assert!(c.mismatches.is_empty());
        assert!(c.inconclusive.iter().any(|s| s.contains("reason omitted")));
        let c = compare_observations(
            "accepted=1;tx=0;intervention=0;status=unavailable",
            "accepted=1;tx=0;intervention=0;status=403",
        );
        assert!(c.mismatches.is_empty());
        assert!(c.inconclusive.iter().any(|s| s == "status@0 unavailable"));
        let c = compare_observations(
            "accepted=1;tx=0",
            "accepted=1;tx=0;intervention=0;status=403",
        );
        assert!(
            c.inconclusive
                .iter()
                .any(|s| s.contains("intervention@0 omitted"))
        );
        assert!(
            c.inconclusive
                .iter()
                .any(|s| s.contains("status@0 omitted"))
        );
    }

    #[test]
    fn subprocess_framing_rejects_wrong_count_and_noncanonical_lines() {
        let scripts = Scripts::new();
        let batch = b"abcd\t474554\n";
        for output in ["", "one\ntwo\n", "\n", "one\r\n", "one"] {
            let p = scripts.script(
                "bad",
                &format!("printf '%s' '{}'", output.replace('\n', "\\n")),
            );
            assert!(run_adapter(&p, batch).is_err(), "accepted {output:?}");
        }
        let p = scripts.script("exit", "cat >/dev/null; echo broken >&2; exit 7");
        assert!(run_adapter(&p, batch).unwrap_err().contains("exit"));
        let p = scripts.script(
            "ok",
            "cat >/dev/null; printf 'accepted=1;tx=0;intervention=0;status=unavailable\\n'",
        );
        assert_eq!(
            run_adapter(&p, batch).unwrap(),
            "accepted=1;tx=0;intervention=0;status=unavailable\n"
        );
    }

    #[test]
    fn reducer_preserves_class_and_propagates_adapter_faults() {
        let scripts = Scripts::new();
        let mismatch = scripts.script(
            "different",
            "cat >/dev/null; printf 'accepted=1;tx=0;intervention=1;status=403\\n'",
        );
        let same = scripts.script(
            "same",
            "cat >/dev/null; printf 'accepted=1;tx=0;intervention=0;status=unavailable\\n'",
        );
        let c = Case {
            rule: b"abcdef".to_vec(),
            methods: vec![b"GET".to_vec(), b"POST".to_vec()],
        };
        let reduced = reduce_case(&same, &mismatch, c, "intervention@0:0!= 1").unwrap();
        assert!(!reduced.rule.is_empty());
        assert!(
            mismatch_class(
                &run_adapter(&same, encode_case(&reduced).as_bytes()).unwrap(),
                &run_adapter(&mismatch, encode_case(&reduced).as_bytes()).unwrap()
            )
            .is_some()
        );

        let faulty = scripts.script("fault", "cat >/dev/null; exit 9");
        assert!(
            reduce_case(
                &same,
                &faulty,
                Case {
                    rule: b"abcd".to_vec(),
                    methods: vec![]
                },
                "accepted:1!= 0"
            )
            .is_err()
        );
    }
}
