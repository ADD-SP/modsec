use modsec::{Engine, Header, Request, TransactionError, UploadFileOperation};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "upload-design-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn rules(&self, save: &str, access: &str) -> String {
        format!(
            "SecRuleEngine On\nSecRequestBodyAccess {access}\nSecTmpSaveUploadedFiles {save}\nSecUploadDir \"{}\"\n",
            self.0.display()
        )
    }
    fn count(&self) -> usize {
        std::fs::read_dir(&self.0).unwrap().count()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
const HEADERS: &[Header<'_>] = &[Header {
    name: b"Content-Type",
    value: b"multipart/form-data; boundary=herb",
}];
const BODY: &[u8] = b"--herb\r\nContent-Disposition: form-data; name=\"leaf\"; filename=\"../../outside\"\r\n\r\nmint\0\xff\r\n--herb\r\nContent-Disposition: form-data; name=\"stem\"; filename=\"empty.txt\"\r\n\r\n\r\n--herb--\r\n";
fn request() -> Request<'static> {
    Request::new("POST")
        .with_headers(HEADERS)
        .with_request_body(BODY)
}

#[test]
fn on_off_inspection_disabled_and_transaction_drop() {
    for access in ["On", "Off"] {
        for (save, count) in [("On", 2), ("Off", 0), ("oN", 2), ("oFf", 0)] {
            let scratch = Scratch::new();
            let rules = Engine.load(&scratch.rules(save, access)).unwrap();
            {
                let mut tx = rules.transaction(request());
                tx.process_request_headers().unwrap();
                assert_eq!(scratch.count(), 0);
                tx.process_request_body().unwrap();
                assert_eq!(scratch.count(), count);
                let paths: Vec<_> = tx.uploaded_file_paths().map(PathBuf::from).collect();
                if count != 0 {
                    assert_eq!(std::fs::read(&paths[0]).unwrap(), b"mint\0\xff");
                    assert_eq!(std::fs::read(&paths[1]).unwrap(), b"");
                    assert!(
                        paths
                            .iter()
                            .all(|p| p.parent() == Some(scratch.0.as_path()))
                    );
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        assert_eq!(
                            std::fs::metadata(&paths[0]).unwrap().permissions().mode() & 0o777,
                            0o600
                        );
                    }
                }
                tx.process_request_body().unwrap();
                assert_eq!(scratch.count(), count);
                tx.process_logging().unwrap();
                assert_eq!(scratch.count(), count);
            }
            assert_eq!(scratch.count(), 0);
        }
    }
}

#[test]
fn default_off_validation_and_missing_directory_error() {
    assert!(Engine.load("SecTmpSaveUploadedFiles perhaps").is_err());
    let scratch = Scratch::new();
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecUploadDir {}",
            scratch.0.display()
        ))
        .unwrap();
    let mut tx = rules.transaction(request());
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(scratch.count(), 0);
    let rules = Engine
        .load(&scratch.rules("On", "On").replace(
            &scratch.0.display().to_string(),
            &scratch.0.join("missing").display().to_string(),
        ))
        .unwrap();
    let mut tx = rules.transaction(request());
    tx.process_request_headers().unwrap();
    let error = tx.process_request_body().unwrap_err();
    assert!(
        matches!(error, TransactionError::UploadedFile(ref e) if e.operation == UploadFileOperation::Create && e.source.kind() == std::io::ErrorKind::NotFound)
    );
    assert!(tx.process_request_body().is_err());
    assert_eq!(scratch.count(), 0);
}

#[test]
fn keep_files_accepts_only_on_off_and_controls_extraction_and_retention() {
    for invalid in ["", "RelevantOnly", "perhaps", "true", "1", "On extra"] {
        assert!(
            Engine
                .load(&format!("SecUploadKeepFiles {invalid}"))
                .is_err(),
            "{invalid:?}"
        );
    }
    for (keep, save, expected_after_drop) in [("On", "Off", 2), ("Off", "On", 0), ("Off", "Off", 0)]
    {
        let scratch = Scratch::new();
        let rules = Engine
            .load(&format!(
                "{}\nSecUploadKeepFiles {keep}",
                scratch.rules(save, "On")
            ))
            .unwrap();
        let paths = {
            let mut tx = rules.transaction(request());
            tx.process_request_headers().unwrap();
            tx.process_request_body().unwrap();
            let expected = if keep == "On" || save == "On" { 2 } else { 0 };
            assert_eq!(scratch.count(), expected);
            let paths = tx
                .uploaded_file_paths()
                .map(PathBuf::from)
                .collect::<Vec<_>>();
            if expected != 0 {
                assert_eq!(std::fs::read(&paths[0]).unwrap(), b"mint\0\xff");
            }
            paths
        };
        assert_eq!(scratch.count(), expected_after_drop);
        if keep == "On" {
            assert!(paths.iter().all(|path| path.exists()));
            for path in paths {
                std::fs::remove_file(path).unwrap();
            }
            assert_eq!(scratch.count(), 0);
        }
    }
}

#[cfg(unix)]
#[test]
fn upload_file_mode_uses_native_decimal_number_and_validates_uint32() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new();
    for (configured, expected) in [("0", 0o600), ("384", 0o600), ("420", 0o644), ("600", 0o130)] {
        let rules = Engine
            .load(&format!(
                "{}\nSecUploadFileMode {configured}",
                scratch.rules("On", "On")
            ))
            .unwrap();
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        let paths: Vec<_> = tx.uploaded_file_paths().map(PathBuf::from).collect();
        assert_eq!(
            std::fs::metadata(&paths[0]).unwrap().permissions().mode() & 0o777,
            expected
        );
        drop(tx);
        assert_eq!(scratch.count(), 0);
    }
    for invalid in ["", "-1", "+1", "0x180", "4294967296", "1 2"] {
        assert!(
            Engine
                .load(&format!("SecUploadFileMode {invalid}"))
                .is_err(),
            "{invalid:?}"
        );
    }
    let rules = Engine.load("SecUploadFileMode 0600").unwrap();
    let scratch = Scratch::new();
    let _ = (rules, scratch);
}

#[test]
fn cleanup_is_explicit_fallible_retryable_and_idempotent() {
    let scratch = Scratch::new();
    let rules = Engine.load(&scratch.rules("On", "On")).unwrap();
    let mut tx = rules.transaction(request());
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    let path = tx.uploaded_file_paths().next().unwrap().to_owned();
    // Simulate an external host mutation to exercise the otherwise rare remove error.
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(
        matches!(tx.cleanup_uploaded_files(), Err(TransactionError::UploadedFile(ref e)) if e.operation == UploadFileOperation::Remove)
    );
    assert_eq!(scratch.count(), 1); // cleanup still attempted the other file
    std::fs::remove_dir(&path).unwrap();
    tx.cleanup_uploaded_files().unwrap();
    tx.cleanup_uploaded_files().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(scratch.count(), 0);
}

#[test]
fn concurrent_transactions_are_independent_and_send() {
    let scratch = Scratch::new();
    let rules = Engine.load(&scratch.rules("On", "On")).unwrap();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..8 {
            let mut tx = rules.transaction(request());
            handles.push(scope.spawn(move || {
                tx.process_request_headers().unwrap();
                tx.process_request_body().unwrap();
                let paths: Vec<_> = tx.uploaded_file_paths().map(PathBuf::from).collect();
                assert_eq!(std::fs::read(&paths[0]).unwrap(), b"mint\0\xff");
                paths
            }));
        }
        let all: Vec<_> = handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect();
        let unique: std::collections::HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), 16);
    });
    assert_eq!(scratch.count(), 0);
}

#[test]
fn text_parts_and_unfinished_file_do_not_invent_payloads() {
    let scratch = Scratch::new();
    let rules = Engine.load(&scratch.rules("On", "On")).unwrap();
    for body in [
        b"--herb\r\nContent-Disposition: form-data; name=\"leaf\"\r\n\r\nmint\r\n--herb--\r\n".as_slice(),
        b"--herb\r\nContent-Disposition: form-data; name=\"leaf\"; filename=\"leaf.txt\"\r\n\r\nmint".as_slice(),
    ] {
        let mut tx = rules.transaction(Request::new("POST").with_headers(HEADERS).with_request_body(body));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(tx.uploaded_file_paths().count(), 0);
        assert_eq!(scratch.count(), 0);
    }
}
