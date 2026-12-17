use modsec::{Engine, Request};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct RestoreDirectory(PathBuf);

impl Drop for RestoreDirectory {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.0).unwrap();
    }
}

#[test]
fn level_four_uses_the_configured_fixed_relative_destination() {
    let _cwd_guard = super::cwd_lock();
    // This integration-test binary is process-isolated; changing its working
    // directory cannot race other test targets or affect the parent process.
    let directory = std::env::temp_dir().join(format!(
        "modsec-debug-relative-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let original_directory = std::env::current_dir().unwrap();
    std::env::set_current_dir(&directory).unwrap();
    let restore_directory = RestoreDirectory(original_directory);

    {
        let rules = Engine
            .load(concat!(
                "SecDebugLogLevel 4\n",
                "SecDebugLog debug.log\n",
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq PUT\" \"id:51901,phase:1,pass,log,msg:'apple marker'\"\n",
                "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:51902,phase:1,pass,log,msg:'pear marker'\"\n",
            ))
            .unwrap();
        for method in ["PUT", "GET", "PATCH"] {
            let mut transaction = rules.transaction(Request::new(method));
            transaction.process_request_headers().unwrap();
        }
        let output = fs::read_to_string("debug.log").unwrap();
        assert!(output.contains("rule:51901:matched:true"));
        assert!(output.contains("rule:51902:matched:false"));
        assert!(output.contains("rule:51901:matched:false"));
        assert!(output.contains("rule:51902:matched:true"));
        assert!(!output.contains("apple marker"));
        assert!(!output.contains("pear marker"));
    }

    drop(restore_directory);
    fs::remove_dir_all(directory).unwrap();
}
