use saphyr::{LoadableYamlNode, Yaml};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
static MISSING: Yaml<'static> = Yaml::BadValue;
fn field<'a>(node: &'a Yaml<'a>, key: &str) -> &'a Yaml<'a> {
    match node {
        Yaml::Mapping(map) => map
            .iter()
            .find_map(|(k, v)| (k.as_str() == Some(key)).then_some(v))
            .unwrap_or(&MISSING),
        _ => &MISSING,
    }
}
fn text(node: &Yaml<'_>) -> Option<String> {
    node.as_str()
        .map(str::to_owned)
        .or_else(|| node.as_integer().map(|n| n.to_string()))
}
fn flag(node: &Yaml<'_>, key: &str) -> bool {
    !matches!(field(node, key), Yaml::BadValue)
}
fn yaml_files(root: &Path, at: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(at)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_symlink() {
            continue;
        }
        if ty.is_dir() {
            yaml_files(root, &entry.path(), out)?;
        } else if ty.is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|x| x == "yaml" || x == "yml")
        {
            out.push(
                entry
                    .path()
                    .strip_prefix(root)
                    .unwrap_or(&entry.path())
                    .to_path_buf(),
            );
        }
    }
    Ok(())
}
fn main() {
    let root = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/opt/owasp-crs-4.31.0/tests/regression/tests"));
    let mut paths = Vec::new();
    if let Err(e) = yaml_files(&root, &root, &mut paths) {
        eprintln!("cannot scan root: {e}");
        std::process::exit(2);
    }
    paths.sort();
    println!("{{\"files\":[");
    for (fi, rel) in paths.iter().enumerate() {
        let name = rel.to_string_lossy().replace('\\', "/");
        let full = root.join(rel);
        let bytes = match fs::read(&full) {
            Ok(b) => b,
            Err(e) => {
                println!(
                    "{{\"path\":{},\"error\":{}}}{}",
                    quote(&name),
                    quote(&e.to_string()),
                    if fi + 1 == paths.len() { "" } else { "," }
                );
                continue;
            }
        };
        let digest = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let source = match std::str::from_utf8(&bytes) {
            Ok(s) => s,
            Err(e) => {
                println!(
                    "{{\"path\":{},\"bytes\":{},\"sha256\":{},\"classification\":\"encoding_error\",\"tests\":[],\"error\":{}}}{}",
                    quote(&name),
                    bytes.len(),
                    quote(&digest),
                    quote(&e.to_string()),
                    if fi + 1 == paths.len() { "" } else { "," }
                );
                continue;
            }
        };
        let docs = Yaml::load_from_str(source);
        let (class, test_json, error, rule_id) = match docs {
            Err(e) => (
                "yaml_error",
                Vec::<String>::new(),
                Some(e.to_string()),
                None,
            ),
            Ok(ds) if ds.is_empty() || ds.iter().all(|d| matches!(d, Yaml::BadValue)) => {
                ("empty", Vec::<String>::new(), None, None)
            }
            Ok(ds) => {
                let mut rendered = Vec::new();
                let mut first_rule_id = None;
                for (di, doc) in ds.iter().enumerate() {
                    let rule_id = text(field(doc, "rule_id"));
                    if first_rule_id.is_none() {
                        first_rule_id = rule_id;
                    }
                    let ts = match field(doc, "tests") {
                        Yaml::Sequence(seq) => seq.iter().collect::<Vec<_>>(),
                        _ => Vec::new(),
                    };
                    for (ti, t) in ts.iter().enumerate() {
                        let stages = match field(t,"stages") { Yaml::Sequence(s) => s.iter().enumerate().map(|(si,st)| {
                            let input = field(st,"input"); let output = field(st,"output");
                            format!("{{\"ordinal\":{si},\"input_present\":{},\"output_present\":{},\"input_fields\":{{\"headers\":{},\"method\":{},\"uri\":{},\"data\":{},\"version\":{},\"status\":{}}},\"output_fields\":{{\"status\":{},\"log\":{}}}}}", flag(st,"input"), flag(st,"output"), flag(input,"headers"),flag(input,"method"),flag(input,"uri"),flag(input,"data"),flag(input,"version"),flag(input,"status"),flag(output,"status"),flag(output,"log"))
                        }).collect::<Vec<_>>(), _ => Vec::new() };
                        let id = text(field(t, "test_id")).unwrap_or_else(|| ti.to_string());
                        rendered.push(format!("{{\"document_ordinal\":{di},\"ordinal\":{ti},\"id\":{},\"description_present\":{},\"stages\":[{}]}}",quote(&id),flag(t,"desc"),stages.join(",")));
                    }
                }
                if rendered.is_empty() {
                    ("non_case", Vec::<String>::new(), None, first_rule_id)
                } else {
                    ("case_file", rendered, None, first_rule_id)
                }
            }
        };
        let id = rule_id
            .map(|v| format!(",\"rule_id\":{}", quote(&v)))
            .unwrap_or_default();
        let err = error
            .map(|e| format!(",\"error\":{}", quote(&e)))
            .unwrap_or_default();
        println!(
            "{{\"path\":{},\"bytes\":{},\"sha256\":{},\"classification\":{},\"tests\":[{}]{} }}{}",
            quote(&name),
            bytes.len(),
            quote(&digest),
            quote(class),
            test_json.join(","),
            id + &err,
            if fi + 1 == paths.len() { "" } else { "," }
        );
    }
    println!("]}}");
}
