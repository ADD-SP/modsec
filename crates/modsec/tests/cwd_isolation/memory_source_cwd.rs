//! Process-CWD precedence coverage is kept in its own integration-test binary:
//! changing this process's directory cannot affect other test binaries.
use modsec::{Engine, Outcome, Request};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct RestoreCwd(PathBuf);
impl Drop for RestoreCwd {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.0).expect("restore this test process's cwd");
    }
}

#[test]
fn cwd_phrase_file_takes_precedence_over_memory_source_origin() {
    let _cwd_guard = super::cwd_lock();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("modsec-memory-cwd-{nonce}"));
    let cwd = root.join("cwd");
    let origin = root.join("origin");
    fs::create_dir_all(&cwd).unwrap();
    fs::create_dir_all(&origin).unwrap();
    fs::write(cwd.join("phrases.txt"), "banana\n").unwrap();
    fs::write(origin.join("phrases.txt"), "apple\n").unwrap();

    let previous = std::env::current_dir().unwrap();
    let _restore = RestoreCwd(previous);
    std::env::set_current_dir(&cwd).unwrap();
    let rules = Engine.load_with_source(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pmFromFile phrases.txt\" \"id:866101,phase:1,deny,status:418\"\n",
        origin.join("memory.conf"),
    ).unwrap();

    for (method, expected) in [
        (
            "GET banana",
            Outcome::Deny {
                status: 418,
                rule_id: 866101,
            },
        ),
        ("GET apple", Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
    drop(_restore);
    fs::remove_dir_all(root).unwrap();
}
