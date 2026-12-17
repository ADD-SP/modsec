use modsec::{Engine, Outcome, Request, SourceError};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "modsec-phrase-public-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, name: &str, contents: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rule_file(phrase_file: &str) -> String {
    format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pmFromFile {phrase_file}\" \"id:511,phase:1,deny,status:418\"\n"
    )
}

fn outcome(engine: &modsec::RuleSet, method: &str) -> Outcome {
    engine
        .transaction(Request::new(method))
        .process_request_headers()
        .unwrap()
}

#[test]
fn public_file_loading_matches_final_unterminated_phrase_and_reports_misses() {
    let fixture = Fixture::new();
    let source_path = fixture.write("rules.conf", b"");
    fixture.write("labels.txt", b"# labels\n\n  apple\r\npear");
    fs::write(&source_path, rule_file("labels.txt")).unwrap();
    let engine = Engine.load_file(&source_path).unwrap();
    assert_eq!(
        outcome(&engine, "PEAR"),
        Outcome::Deny {
            status: 418,
            rule_id: 511
        }
    );
    assert_eq!(outcome(&engine, "banana"), Outcome::Continue);
}

#[test]
fn public_file_loading_accepts_empty_and_comment_only_sources_but_reports_missing_file() {
    let fixture = Fixture::new();
    let source_path = fixture.write("rules.conf", b"");
    for contents in [&b""[..], &b"# only a comment\n  # another\n"[..]] {
        fixture.write("labels.txt", contents);
        fs::write(&source_path, rule_file("labels.txt")).unwrap();
        let engine = Engine.load_file(&source_path).unwrap();
        assert_eq!(outcome(&engine, "apple"), Outcome::Continue);
    }
    fs::write(&source_path, rule_file("missing.txt")).unwrap();
    let error = Engine.load_file(&source_path).unwrap_err();
    match error {
        SourceError::RuleAt { path, source } => {
            assert_eq!(path, fixture.0.join("rules.conf"));
            assert_eq!(source.line(), 2);
        }
        other => panic!("expected missing phrase-file I/O error, got {other:?}"),
    }
}

#[test]
fn public_file_loading_resolves_pattern_path_from_rule_file_origin() {
    let fixture = Fixture::new();
    let child = fixture.0.join("nested");
    fs::create_dir_all(&child).unwrap();
    fs::write(child.join("labels.txt"), b"mango").unwrap();
    let source_path = child.join("rules.conf");
    fs::write(&source_path, rule_file("labels.txt")).unwrap();
    let engine = Engine.load_file(source_path).unwrap();
    assert_eq!(
        outcome(&engine, "mango"),
        Outcome::Deny {
            status: 418,
            rule_id: 511
        }
    );
}
