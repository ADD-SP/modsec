use std::{env, fs, process::ExitCode};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    category: String,
    bytes: Vec<u8>,
    start: u64,
    end: u64,
    line: u64,
    column: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Diagnostic {
    code: String,
    bytes: Vec<u8>,
    start: u64,
    end: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Complete,
    Incomplete,
    Fault(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Case {
    state: State,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

fn number(s: &str, line: usize) -> Result<u64, String> {
    s.parse()
        .map_err(|_| format!("line {line}: invalid integer {s:?}"))
}
fn bytes(s: &str, line: usize) -> Result<Vec<u8>, String> {
    if !s.is_ascii() || s.len() % 2 != 0 {
        return Err(format!("line {line}: hex byte field must have even length"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&s[i..i + 2], 16)
                .map_err(|_| format!("line {line}: invalid hex byte field"))
        })
        .collect()
}

// Input is strict UTF-8 TSV metadata; token and diagnostic payloads are represented as hex.
fn parse(input: &str) -> Result<std::collections::BTreeMap<String, Case>, String> {
    let mut cases = std::collections::BTreeMap::<String, Case>::new();
    for (i, raw) in input.lines().enumerate() {
        let n = i + 1;
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        let f: Vec<_> = raw.split('\t').collect();
        match f.as_slice() {
            ["case", id, "complete"] if !id.is_empty() => {
                if cases
                    .insert(
                        (*id).into(),
                        Case {
                            state: State::Complete,
                            tokens: vec![],
                            diagnostics: vec![],
                        },
                    )
                    .is_some()
                {
                    return Err(format!("line {n}: duplicate case {id}"));
                }
            }
            ["case", id, "incomplete"] if !id.is_empty() => {
                if cases
                    .insert(
                        (*id).into(),
                        Case {
                            state: State::Incomplete,
                            tokens: vec![],
                            diagnostics: vec![],
                        },
                    )
                    .is_some()
                {
                    return Err(format!("line {n}: duplicate case {id}"));
                }
            }
            ["case", id, "fault", reason] if !id.is_empty() && !reason.is_empty() => {
                if cases
                    .insert(
                        (*id).into(),
                        Case {
                            state: State::Fault((*reason).into()),
                            tokens: vec![],
                            diagnostics: vec![],
                        },
                    )
                    .is_some()
                {
                    return Err(format!("line {n}: duplicate case {id}"));
                }
            }
            ["token", id, category, hex, start, end, line, column] => {
                let t = Token {
                    category: (*category).into(),
                    bytes: bytes(hex, n)?,
                    start: number(start, n)?,
                    end: number(end, n)?,
                    line: number(line, n)?,
                    column: number(column, n)?,
                };
                if t.start > t.end {
                    return Err(format!("line {n}: token start exceeds end"));
                }
                if t.line == 0 || t.column == 0 {
                    return Err(format!("line {n}: token line and column must be positive"));
                }
                cases
                    .get_mut(*id)
                    .ok_or_else(|| format!("line {n}: token before/without case {id}"))?
                    .tokens
                    .push(t);
            }
            ["diagnostic", id, code, hex, start, end] => {
                let d = Diagnostic {
                    code: (*code).into(),
                    bytes: bytes(hex, n)?,
                    start: number(start, n)?,
                    end: number(end, n)?,
                };
                if d.start > d.end {
                    return Err(format!("line {n}: diagnostic start exceeds end"));
                }
                cases
                    .get_mut(*id)
                    .ok_or_else(|| format!("line {n}: diagnostic before/without case {id}"))?
                    .diagnostics
                    .push(d);
            }
            _ => return Err(format!("line {n}: invalid record or field count")),
        }
    }
    if cases.is_empty() {
        return Err("input contains no cases".into());
    }
    Ok(cases)
}

fn run() -> Result<(bool, bool), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err(format!(
            "usage: {} <reference.tsv> <candidate.tsv> <evidence.txt>",
            args.first().map_or("compare-a", String::as_str)
        ));
    }
    let left_raw = fs::read_to_string(&args[1]).map_err(|e| format!("read {}: {e}", args[1]))?;
    let right_raw = fs::read_to_string(&args[2]).map_err(|e| format!("read {}: {e}", args[2]))?;
    let left = parse(&left_raw)?;
    let right = parse(&right_raw)?;
    let mut report = String::from(
        "compare-a evidence v1\nNOTE: raw TSV observations are embedded below; do not treat tool faults as semantic equality.\n",
    );
    report.push_str("[reference raw]\n");
    report.push_str(&left_raw);
    report.push_str("\n[candidate raw]\n");
    report.push_str(&right_raw);
    report.push('\n');
    let ids: std::collections::BTreeSet<_> = left.keys().chain(right.keys()).cloned().collect();
    let mut differences = false;
    let mut unavailable = false;
    for id in ids {
        match (left.get(&id), right.get(&id)) {
            (None, _) => {
                differences = true;
                report.push_str(&format!("CASE {id}: missing reference observation\n"));
            }
            (_, None) => {
                differences = true;
                report.push_str(&format!("CASE {id}: missing candidate observation\n"));
            }
            (Some(a), Some(b)) => match (&a.state, &b.state) {
                (State::Fault(x), State::Fault(y)) => {
                    unavailable = true;
                    report.push_str(&format!("CASE {id}: FAULT on both sides (reference={x:?}, candidate={y:?}); not compared\n"))
                }
                (State::Fault(x), _) => {
                    unavailable = true;
                    report.push_str(&format!(
                        "CASE {id}: FAULT reference ({x:?}); semantic result unavailable\n"
                    ))
                }
                (_, State::Fault(y)) => {
                    unavailable = true;
                    report.push_str(&format!(
                        "CASE {id}: FAULT candidate ({y:?}); semantic result unavailable\n"
                    ))
                }
                (State::Incomplete, State::Incomplete) => {
                    unavailable = true;
                    report.push_str(&format!(
                        "CASE {id}: INCOMPLETE on both sides; not a semantic pass\n"
                    ))
                }
                (State::Incomplete, _) => {
                    unavailable = true;
                    report.push_str(&format!(
                        "CASE {id}: INCOMPLETE reference; semantic comparison unavailable\n"
                    ))
                }
                (_, State::Incomplete) => {
                    unavailable = true;
                    report.push_str(&format!(
                        "CASE {id}: INCOMPLETE candidate; semantic comparison unavailable\n"
                    ))
                }
                _ if a == b => report.push_str(&format!("CASE {id}: EQUAL\n")),
                _ => {
                    differences = true;
                    report.push_str(&format!(
                        "CASE {id}: DIFFERENT\n  reference={a:?}\n  candidate={b:?}\n"
                    ));
                }
            },
        }
    }
    fs::write(&args[3], report).map_err(|e| format!("write {}: {e}", args[3]))?;
    Ok((differences, unavailable))
}
fn main() -> ExitCode {
    match run() {
        Ok((_, true)) => ExitCode::from(3),
        Ok((true, false)) => ExitCode::from(1),
        Ok((false, false)) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("compare-a: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_order_and_detects_semantic_changes() {
        let a = parse("case\tx\tcomplete\ntoken\tx\tword\t6162\t0\t2\t1\t1\ntoken\tx\tspace\t20\t2\t3\t1\t3\n").unwrap();
        let b = parse("case\tx\tcomplete\ntoken\tx\tspace\t20\t2\t3\t1\t3\ntoken\tx\tword\t6162\t0\t2\t1\t1\n").unwrap();
        assert_ne!(a, b);
    }
    #[test]
    fn detects_bytes_positions_and_diagnostics() {
        let a = parse(
            "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\ndiagnostic\tx\tbad\t78\t1\t2\n",
        )
        .unwrap();
        let b = parse(
            "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t2\ndiagnostic\tx\tbad\t78\t1\t2\n",
        )
        .unwrap();
        assert_ne!(a, b);
        let c = parse(
            "case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\ndiagnostic\tx\tbad\t79\t1\t2\n",
        )
        .unwrap();
        assert_ne!(a, c);
    }
    #[test]
    fn faults_and_incompleteness_are_not_equality() {
        let a = parse("case\tx\tfault\tcrash\n").unwrap();
        let b = parse("case\tx\tincomplete\n").unwrap();
        assert_ne!(a, b);
        assert_eq!(parse("case\tx\tincomplete\n").unwrap(), b);
    }
    #[test]
    fn rejects_malformed_observation() {
        assert!(parse("token\tx\tword\t0\t0\t1\t1\t1\n").is_err());
        assert!(parse("case\tx\tcomplete\ntoken\tx\tword\taéa\t0\t1\t1\t1\n").is_err());
    }

    #[test]
    fn rejects_zero_token_source_coordinates() {
        for (line, column) in [(0, 1), (1, 0), (0, 0)] {
            let input = format!("case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t{line}\t{column}\n");
            assert!(
                parse(&input).is_err(),
                "accepted coordinates {line}:{column}"
            );
        }
        assert!(parse("case\tx\tcomplete\ntoken\tx\tword\t61\t0\t1\t1\t1\n").is_ok());
    }
}
