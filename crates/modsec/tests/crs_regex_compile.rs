//! Opt-in audit of static CRS regex declarations using the generated SecRule parser.
use modsec::{regex::Regex, statement};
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
fn compile_static_crs_regex_declarations_when_requested() {
    let Ok(root) = std::env::var("MODSEC_CRS_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    assert!(
        root.join("crs-setup.conf.example").is_file(),
        "expected CRS checkout root"
    );
    let mut paths = Vec::new();
    files(&root.join("rules"), &mut paths).expect("read CRS rules");
    let (mut successes, mut errors, mut dynamic) = (0usize, 0usize, 0usize);
    for path in paths {
        let source = fs::read_to_string(&path).expect("CRS configuration must be UTF-8");
        let mut logical = String::new();
        for physical in source.lines() {
            let part = physical.trim_end();
            let continued = part.ends_with('\\');
            logical.push_str(if continued {
                part.strip_suffix('\\').unwrap_or(part)
            } else {
                part
            });
            if continued {
                logical.push(' ');
                continue;
            }
            let line = logical.trim();
            let Ok(rule) = statement::parse(line) else {
                logical.clear();
                continue;
            };
            let Some(inner) = rule
                .operator
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
            else {
                logical.clear();
                continue;
            };
            let Some(pattern) = inner
                .strip_prefix("@rx ")
                .or_else(|| inner.strip_prefix("@rx\t"))
            else {
                logical.clear();
                continue;
            };
            if pattern.contains("%{") || pattern.contains("${") {
                dynamic += 1;
                logical.clear();
                continue;
            }
            match Regex::new(pattern) {
                Ok(_) => successes += 1,
                Err(err) => {
                    errors += 1;
                    eprintln!(
                        "static PCRE2 compile error {}: {}: {err}",
                        path.display(),
                        line
                    );
                }
            }
            logical.clear();
        }
    }
    eprintln!(
        "CRS regex declaration audit: static_successes={successes}, static_errors={errors}, dynamic_skipped={dynamic}"
    );
    assert!(
        successes > 0,
        "no static regex declarations found; check parser/input scope"
    );
}
