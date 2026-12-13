#![forbid(unsafe_code)]
//! Offline inventory utility for the checked-out OWASP CRS regression fixtures.
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Return all YAML fixture paths in deterministic lexical order.
fn fixtures(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(&path, out)?;
            } else if matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("yaml" | "yml")
            ) {
                out.push(path);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, &mut out)?;
    out.sort();
    Ok(out)
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    const H: &[u8] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}

fn run() -> io::Result<()> {
    let root = env::args()
        .nth(1)
        .unwrap_or_else(|| "/opt/owasp-crs-4.31.0/tests/regression/tests".into());
    let paths = fixtures(Path::new(&root))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    // Source is preserved byte-for-byte (hex) as metadata; fixture semantics are not
    // guessed from YAML text. Case rows are intentionally not fabricated here.
    for (index, path) in paths.iter().enumerate() {
        let source = fs::read(path)?;
        let rel = path.strip_prefix(&root).unwrap_or(path);
        writeln!(
            out,
            "{{\"index\":{index},\"path_hex\":\"{}\",\"source_hex\":\"{}\",\"assessment\":\"unassessable: YAML semantic decoder not implemented\"}}",
            hex(rel.to_string_lossy().as_bytes()),
            hex(&source)
        )?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fixture inventory failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_is_lowercase_and_preserves_empty() {
        assert_eq!(hex(b"A\0z"), "41007a");
        assert_eq!(hex(b""), "-");
    }
    #[test]
    fn enumerates_yaml_only_and_sorted() {
        let root = env::temp_dir().join(format!("crs-fixtures-{}", std::process::id()));
        fs::create_dir_all(root.join("b")).unwrap();
        fs::write(root.join("b/z.yml"), b"z").unwrap();
        fs::write(root.join("a.yaml"), b"a").unwrap();
        fs::write(root.join("ignore.txt"), b"x").unwrap();
        let found = fixtures(&root).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found[0] < found[1]);
        fs::remove_dir_all(root).unwrap();
    }
}
