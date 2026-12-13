#![forbid(unsafe_code)]
//! Offline adapter for OWASP CRS regression YAML fixtures.
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};
fn fixtures(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn walk(d: &Path, o: &mut Vec<PathBuf>) -> io::Result<()> {
        for e in fs::read_dir(d)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, o)?
            } else if matches!(p.extension().and_then(|s| s.to_str()), Some("yaml" | "yml")) {
                o.push(p)
            }
        }
        Ok(())
    }
    let mut o = vec![];
    walk(root, &mut o)?;
    o.sort();
    Ok(o)
}
fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".into();
    }
    b.iter().map(|v| format!("{v:02x}")).collect()
}
fn run() -> io::Result<()> {
    let root = env::args()
        .nth(1)
        .unwrap_or_else(|| "/opt/owasp-crs-4.31.0/tests/regression/tests".into());
    let paths = fixtures(Path::new(&root))?;
    let helper = r#"import yaml,json,sys
p=sys.argv[1]
with open(p,encoding='utf-8') as f: x=yaml.safe_load(f)
print(json.dumps(x,ensure_ascii=False,separators=(',',':')))
"#;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (index, path) in paths.iter().enumerate() {
        let rel = path.strip_prefix(&root).unwrap_or(path).to_string_lossy();
        let parsed = Command::new("python3")
            .args(["-c", helper, path.to_str().unwrap_or("")])
            .output()?;
        if !parsed.status.success() {
            writeln!(
                out,
                "{{\"index\":{index},\"path\":{:?},\"assessment\":\"unassessable: YAML parse failed\",\"error\":{:?}}}",
                rel,
                String::from_utf8_lossy(&parsed.stderr)
            )?;
            continue;
        }
        let semantic = String::from_utf8_lossy(&parsed.stdout);
        let raw = fs::read(path)?;
        writeln!(
            out,
            "{{\"index\":{index},\"path\":{:?},\"source_hex\":\"{}\",\"semantic_json\":{},\"assessment\":\"unassessable: adapter does not yet map HTTP fields to case-v1\"}}",
            rel,
            hex(&raw),
            semantic.trim()
        )?;
    }
    out.flush()
}
fn main() {
    if let Err(e) = run() {
        eprintln!("fixture adapter failed: {e}");
        std::process::exit(1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_empty_and_bytes() {
        assert_eq!(hex(b""), "-");
        assert_eq!(hex(b"A\0z"), "41007a");
    }
    #[test]
    fn fixture_inventory_sorted() {
        let d = env::temp_dir().join(format!("fixtures-{}", std::process::id()));
        fs::create_dir_all(d.join("b")).unwrap();
        fs::write(d.join("b/x.yml"), b"").unwrap();
        fs::write(d.join("a.yaml"), b"").unwrap();
        fs::write(d.join("n.txt"), b"").unwrap();
        let f = fixtures(&d).unwrap();
        assert_eq!(f.len(), 2);
        assert!(f[0] < f[1]);
        fs::remove_dir_all(d).unwrap();
    }
}
