//! Opt-in audit of static CRS regex declarations using the generated SecRule parser.
use modsec::{regex::Regex, source_map::SourceMap, statement};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn files(root: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "conf") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires the pinned §A CRS checkout; set MODSEC_CRS_ROOT and pass --ignored"]
fn compile_static_crs_regex_declarations_when_requested() {
    let root =
        std::env::var("MODSEC_CRS_ROOT").expect("set MODSEC_CRS_ROOT to pinned CRS checkout");
    let root = PathBuf::from(root);
    assert!(
        root.join("crs-setup.conf.example").is_file(),
        "expected CRS checkout root"
    );
    let mut paths = Vec::new();
    files(&root.join("rules"), &mut paths).expect("read CRS rules");
    paths.sort();
    let (mut successes, mut errors, mut dynamic, mut declarations) =
        (0usize, 0usize, 0usize, 0usize);
    let mut parse_failures = Vec::new();
    for path in paths {
        let source = fs::read_to_string(&path).expect("CRS configuration must be UTF-8");
        for logical in SourceMap::new(&source).logical_lines() {
            let line = logical.text().trim();
            if !line.starts_with("SecRule") || !line.contains("@rx") {
                continue;
            }
            let rule = match statement::parse(line) {
                Ok(rule) => rule,
                Err(err) => {
                    parse_failures.push(format!("{}: {line}: {err}", path.display()));
                    continue;
                }
            };
            let Some(inner) = rule
                .operator
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
            else {
                continue;
            };
            let operand = inner.strip_prefix('!').unwrap_or(inner);
            let Some(pattern) = operand
                .strip_prefix("@rx ")
                .or_else(|| operand.strip_prefix("@rx\t"))
            else {
                continue;
            };
            declarations += 1;
            if pattern.contains("%{") || pattern.contains("${") {
                dynamic += 1;
                continue;
            }
            match Regex::new(pattern) {
                Ok(_) => successes += 1,
                Err(err) => {
                    errors += 1;
                    eprintln!(
                        "static PCRE2 compile error {}: {line}: {err}",
                        path.display()
                    );
                }
            }
        }
    }
    for failure in &parse_failures {
        eprintln!("unparsed candidate: {failure}");
    }
    assert!(
        parse_failures.is_empty(),
        "SecRule @rx parse failures: {}",
        parse_failures.len()
    );
    assert_eq!(
        declarations, 335,
        "pinned CRS intended @rx inventory changed"
    );
    eprintln!(
        "CRS regex declaration audit: declarations={declarations}, static_successes={successes}, static_errors={errors}, dynamic_skipped={dynamic}"
    );
    assert!(
        successes + errors + dynamic == declarations,
        "every inventoried declaration must be accounted for"
    );
}
