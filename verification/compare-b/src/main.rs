use std::{
    collections::{HashMap, HashSet},
    env, fs,
    io::Write,
    process::ExitCode,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    category: String,
    bytes: Vec<u8>,
    start: usize,
    end: usize,
    line: usize,
    column: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Diagnostic {
    category: String,
    bytes: Vec<u8>,
    start: usize,
    end: usize,
    line: usize,
    column: usize,
}
#[derive(Debug, Clone)]
struct Case {
    state: String,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}
fn number(s: &str) -> Result<usize, String> {
    s.parse().map_err(|_| format!("invalid integer {s:?}"))
}
fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.is_ascii() {
        return Err("hex field must contain ASCII characters only".into());
    }
    if s.len() % 2 != 0 {
        return Err("hex field has odd length".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| format!("invalid hex at byte {i}"))
        })
        .collect()
}
fn parse(path: &str) -> Result<Vec<(String, Case)>, String> {
    let input = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut cases: Vec<(String, Case)> = Vec::new();
    let mut case_ids = HashSet::new();
    for (ln, raw) in input.lines().enumerate() {
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        let f: Vec<_> = raw.split('\t').collect();
        match f.as_slice() {
            ["case", id, state] if ["complete", "incomplete", "fault"].contains(state) => {
                if !case_ids.insert(*id) {
                    return Err(format!("{path}:{} duplicate case {id:?}", ln + 1));
                }
                cases.push((
                    (*id).into(),
                    Case {
                        state: (*state).into(),
                        tokens: vec![],
                        diagnostics: vec![],
                    },
                ));
            }
            [
                kind @ ("token" | "diag"),
                category,
                hex,
                start,
                end,
                line,
                col,
            ] => {
                let (_, case) = cases
                    .last_mut()
                    .ok_or_else(|| format!("{path}:{} record before case", ln + 1))?;
                let item = (
                    category.to_string(),
                    unhex(hex)?,
                    number(start)?,
                    number(end)?,
                    number(line)?,
                    number(col)?,
                );
                if item.4 == 0 || item.5 == 0 {
                    return Err(format!(
                        "{path}:{} line and column must be one-based",
                        ln + 1
                    ));
                }
                if item.3 < item.2 {
                    return Err(format!("{path}:{} end precedes start", ln + 1));
                }
                if *kind == "token" {
                    case.tokens.push(Token {
                        category: item.0,
                        bytes: item.1,
                        start: item.2,
                        end: item.3,
                        line: item.4,
                        column: item.5,
                    });
                } else {
                    case.diagnostics.push(Diagnostic {
                        category: item.0,
                        bytes: item.1,
                        start: item.2,
                        end: item.3,
                        line: item.4,
                        column: item.5,
                    });
                }
            }
            _ => return Err(format!("{path}:{} malformed record", ln + 1)),
        }
    }
    if cases.is_empty() {
        return Err(format!("{path}: batch contains no cases"));
    }
    Ok(cases)
}
fn run_with_output(
    a: &str,
    b: &str,
    evidence: Option<&str>,
    output: &mut impl Write,
) -> Result<u8, String> {
    let left = parse(a)?;
    let right = parse(b)?;
    // Index once: batches may contain millions of cases, so repeated linear
    // searches would turn an otherwise linear comparison into quadratic work.
    let right_by_id: HashMap<&str, &Case> =
        right.iter().map(|(id, case)| (id.as_str(), case)).collect();
    let left_ids: std::collections::HashSet<&str> =
        left.iter().map(|(id, _)| id.as_str()).collect();
    if let Some(dir) = evidence {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        fs::copy(a, format!("{dir}/left.observation")).map_err(|e| e.to_string())?;
        fs::copy(b, format!("{dir}/right.observation")).map_err(|e| e.to_string())?;
    }
    let mut diff = false;
    let mut indeterminate = false;
    for (id, l) in &left {
        let Some(r) = right_by_id.get(id.as_str()) else {
            writeln!(output, "{id}: DIFFERENCE (missing on right)").map_err(|e| e.to_string())?;
            diff = true;
            continue;
        };
        if l.state != "complete" || r.state != "complete" {
            writeln!(
                output,
                "{id}: INDETERMINATE left={} right={}",
                l.state, r.state
            )
            .map_err(|e| e.to_string())?;
            indeterminate = true;
            continue;
        }
        if l.tokens != r.tokens {
            writeln!(
                output,
                "{id}: TOKEN_DIFFERENCE left={} right={}",
                l.tokens.len(),
                r.tokens.len()
            )
            .map_err(|e| e.to_string())?;
            diff = true;
        }
        if l.diagnostics != r.diagnostics {
            writeln!(
                output,
                "{id}: DIAGNOSTIC_DIFFERENCE left={} right={}",
                l.diagnostics.len(),
                r.diagnostics.len()
            )
            .map_err(|e| e.to_string())?;
            diff = true;
        }
        if l.tokens == r.tokens && l.diagnostics == r.diagnostics {
            writeln!(output, "{id}: EQUAL").map_err(|e| e.to_string())?;
        }
    }
    for (id, _) in &right {
        if !left_ids.contains(id.as_str()) {
            writeln!(output, "{id}: DIFFERENCE (missing on left)").map_err(|e| e.to_string())?;
            diff = true;
        }
    }
    Ok(if diff {
        1
    } else if indeterminate {
        2
    } else {
        0
    })
}
fn run(a: &str, b: &str, evidence: Option<&str>) -> Result<u8, String> {
    run_with_output(a, b, evidence, &mut std::io::stdout().lock())
}
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args.len() > 4 {
        eprintln!("usage: compare-b LEFT RIGHT [EVIDENCE_DIR]");
        return ExitCode::from(64);
    }
    match run(&args[1], &args[2], args.get(3).map(String::as_str)) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("compare-b: {e}");
            ExitCode::from(65)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_binary_token_and_position() {
        let path = std::env::temp_dir().join(format!("compare-b-{}.obs", std::process::id()));
        fs::write(
            &path,
            "case\tx\tcomplete\ntoken\tword\t6100ff\t0\t3\t1\t1\n",
        )
        .unwrap();
        let parsed = parse(path.to_str().unwrap()).unwrap();
        assert_eq!(parsed[0].1.tokens[0].bytes, [0x61, 0, 0xff]);
        assert_eq!(parsed[0].1.tokens[0].end, 3);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn malformed_and_duplicate_cases_are_rejected() {
        let path = std::env::temp_dir().join(format!("compare-b-bad-{}.obs", std::process::id()));
        fs::write(&path, "case\tx\tcomplete\ncase\tx\tcomplete\n").unwrap();
        assert!(
            parse(path.to_str().unwrap())
                .unwrap_err()
                .contains("duplicate")
        );
        fs::write(&path, "case\tx\tcomplete\ntoken\tword\tgg\t0\t1\t1\t1\n").unwrap();
        assert!(
            parse(path.to_str().unwrap())
                .unwrap_err()
                .contains("invalid hex")
        );
        fs::write(&path, "case\tx\tcomplete\ntoken\tword\téé\t0\t1\t1\t1\n").unwrap();
        assert!(parse(path.to_str().unwrap()).unwrap_err().contains("ASCII"));
        fs::write(&path, "case\tx\tcomplete\ntoken\tword\t61\t0\t1\t0\t1\n").unwrap();
        assert!(
            parse(path.to_str().unwrap())
                .unwrap_err()
                .contains("one-based")
        );
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn rejects_empty_and_comments_only_batches() {
        let path = std::env::temp_dir().join(format!("compare-b-empty-{}.obs", std::process::id()));
        for content in ["", "# generated batch\n# no cases\n"] {
            fs::write(&path, content).unwrap();
            assert!(
                parse(path.to_str().unwrap())
                    .unwrap_err()
                    .contains("no cases")
            );
        }
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn distinguishes_incomplete_from_semantic_difference() {
        let dir = std::env::temp_dir().join(format!("compare-b-run-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a");
        let b = dir.join("b");
        fs::write(&a, "case\tx\tincomplete\n").unwrap();
        fs::write(&b, "case\tx\tcomplete\n").unwrap();
        assert_eq!(
            run(a.to_str().unwrap(), b.to_str().unwrap(), None).unwrap(),
            2
        );
        fs::write(&a, "case\tx\tcomplete\ntoken\tword\t61\t0\t1\t1\t1\n").unwrap();
        fs::write(&b, "case\tx\tcomplete\ntoken\tword\t62\t0\t1\t1\t1\n").unwrap();
        assert_eq!(
            run(a.to_str().unwrap(), b.to_str().unwrap(), None).unwrap(),
            1
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn compares_ten_thousand_cases_by_id() {
        let dir = std::env::temp_dir().join(format!("compare-b-many-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a");
        let b = dir.join("b");
        let batch: String = (0..10_000)
            .map(|i| format!("case\tc{i}\tcomplete\n"))
            .collect();
        fs::write(&a, &batch).unwrap();
        fs::write(&b, batch).unwrap();
        let mut output = Vec::new();
        assert_eq!(
            run_with_output(a.to_str().unwrap(), b.to_str().unwrap(), None, &mut output).unwrap(),
            0
        );
        assert_eq!(String::from_utf8(output).unwrap().lines().count(), 10_000);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reports_right_only_cases_without_repeated_left_scan() {
        let dir = std::env::temp_dir().join(format!("compare-b-right-only-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a");
        let b = dir.join("b");
        fs::write(&a, "case\tshared\tcomplete\n").unwrap();
        let mut right = String::new();
        right.push_str("case\tshared\tcomplete\n");
        for n in 0..10_000 {
            right.push_str(&format!("case\tright-{n}\tcomplete\n"));
        }
        fs::write(&b, right).unwrap();
        let mut output = Vec::new();
        assert_eq!(
            run_with_output(a.to_str().unwrap(), b.to_str().unwrap(), None, &mut output).unwrap(),
            1
        );
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("shared: EQUAL"));
        assert!(output.contains("right-0: DIFFERENCE (missing on left)"));
        assert!(output.contains("right-9999: DIFFERENCE (missing on left)"));
        assert_eq!(output.lines().count(), 10_001);
        fs::remove_dir_all(dir).unwrap();
    }
}
