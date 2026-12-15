use modsec::{ConfigSource, Engine};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("modsec-phrase-receipt-{id}"));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn engine_returns_exact_successful_phrase_reads_only_when_opted_in() {
    let temp = Temp::new();
    let phrase_path = temp.0.join("labels.txt");
    fs::write(&phrase_path, "amber\n").unwrap();
    let source_path = temp.0.join("rules.conf");
    let source = ConfigSource::new(
        &source_path,
        "SecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99001,phase:1,deny\"\n",
    );
    let (rules, receipts) = Engine
        .load_sources_with_phrase_receipts(std::slice::from_ref(&source))
        .unwrap();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].path(), phrase_path);
    assert_eq!(receipts[0].contents(), b"amber\n");
    fs::write(&phrase_path, "violet\n").unwrap();
    assert_eq!(receipts[0].contents(), b"amber\n");
    assert!(
        Engine
            .load_sources_with_phrase_receipts(std::slice::from_ref(&source))
            .unwrap()
            .1[0]
            .contents()
            == b"violet\n"
    );

    // A repeated reference is represented twice; ordinary loading has no receipt storage.
    let repeated = ConfigSource::new(
        &source_path,
        concat!(
            "SecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99002,phase:1,deny\"\n",
            "SecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99003,phase:1,deny\"\n"
        ),
    );
    assert_eq!(
        Engine
            .load_sources_with_phrase_receipts(&[repeated])
            .unwrap()
            .1
            .len(),
        2
    );
    assert!(Engine.load_sources(&[source]).is_ok());
    drop(rules);
}

#[test]
fn missing_phrase_resource_keeps_normal_load_error() {
    let temp = Temp::new();
    let source = ConfigSource::new(
        temp.0.join("rules.conf"),
        "SecRule REQUEST_METHOD \"@pmFromFile absent.txt\" \"id:99004,phase:1,deny\"\n",
    );
    assert!(Engine.load_sources_with_phrase_receipts(&[source]).is_err());
}
