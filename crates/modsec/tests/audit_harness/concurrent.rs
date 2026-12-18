use modsec::concurrent_audit::{ConcurrentAuditError, ConcurrentAuditStore};
use modsec::{AuditDestination, AuditLogFormat, AuditLogType, AuditSink, Engine, Request};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "modsec-garden-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn destination() -> AuditDestination {
    AuditDestination {
        log_type: AuditLogType::Concurrent,
        format: AuditLogFormat::Native,
        path: "garden-route".into(),
    }
}

#[test]
fn opt_in_logging_selection_and_no_automatic_delivery() {
    let scratch = Scratch::new();
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\n")
        .unwrap();
    let root = scratch.0.join("records");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(!root.exists());
    let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
    let mut sink = store.sink("apple", "20261218-120000").unwrap();
    assert!(std::fs::read(root.join("index.tsv")).unwrap().is_empty());
    assert!(
        tx.dispatch_audit_record(b"garden", &mut sink)
            .unwrap()
            .is_ok()
    );
    let relative = "20261218/20261218-1200/20261218-120000-apple";
    assert_eq!(std::fs::read(root.join(relative)).unwrap(), b"garden");
    assert_eq!(
        std::fs::read_to_string(root.join("index.tsv")).unwrap(),
        format!("apple\t{relative}\t6\tmd5:e2704f30f596dbe4e22d1d443b10e004\n")
    );
    let off = Engine
        .load("SecAuditEngine Off\nSecAuditLogType Concurrent\nSecAuditLog garden-route\n")
        .unwrap();
    let mut tx = off.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(tx.dispatch_audit_record(b"pear", &mut sink).is_none());
    drop(sink);
    drop(store);
    // Dropping closes handles, not host-owned retained records.
    assert!(root.join(relative).is_file());
}

#[test]
fn bounded_parallel_transactions_preserve_bytes_index_and_identity() {
    let scratch = Scratch::new();
    let root = scratch.0.join("records");
    let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\n")
        .unwrap();
    std::thread::scope(|scope| {
        for i in 0..8 {
            let store = &store;
            let rules = &rules;
            scope.spawn(move || {
                let id = format!("garden-{i}");
                let mut tx = rules.transaction(
                    Request::with_uri(b"GET", b"/garden").with_unique_id(id.as_bytes()),
                );
                tx.process_request_headers().unwrap();
                tx.process_logging().unwrap();
                let mut sink = store.sink(&id, "20261218-120001").unwrap();
                let bytes = [b'g', i, 0, 255];
                assert!(tx.dispatch_audit_record(&bytes, &mut sink).unwrap().is_ok());
            });
        }
    });
    let index = std::fs::read_to_string(root.join("index.tsv")).unwrap();
    let rows: Vec<_> = index.lines().collect();
    assert_eq!(rows.len(), 8);
    let mut ids = std::collections::HashSet::new();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 4);
        assert!(ids.insert(fields[0]));
        let i: u8 = fields[0].strip_prefix("garden-").unwrap().parse().unwrap();
        let bytes = std::fs::read(root.join(fields[1])).unwrap();
        assert_eq!(bytes, [b'g', i, 0, 255]);
        assert_eq!(fields[2], "4");
        use md5::Digest;
        let digest: String = md5::Md5::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(fields[3], format!("md5:{digest}"));
    }
}

#[test]
fn metadata_boundaries_empty_record_and_typed_errors_do_not_overwrite() {
    let scratch = Scratch::new();
    let root = scratch.0.join("records");
    let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
    assert!(matches!(
        ConcurrentAuditStore::create(&root, destination()),
        Err(ConcurrentAuditError::Io {
            operation: "create root",
            ..
        })
    ));
    let mut serial = destination();
    serial.log_type = AuditLogType::Serial;
    assert!(matches!(
        ConcurrentAuditStore::create(scratch.0.join("serial"), serial.clone()),
        Err(ConcurrentAuditError::DestinationMismatch)
    ));
    for id in ["".to_owned(), "g".repeat(129)] {
        assert!(matches!(
            store.sink(&id, "20261218-120000"),
            Err(ConcurrentAuditError::InvalidMetadata)
        ));
    }
    for time in ["", "20261218", "20261218_120000"] {
        assert!(matches!(
            store.sink("garden", time),
            Err(ConcurrentAuditError::InvalidMetadata)
        ));
    }
    let mut sink = store.sink(&"g".repeat(128), "20261218-120000").unwrap();
    assert!(matches!(
        sink.write_record(&serial, b"garden"),
        Err(ConcurrentAuditError::DestinationMismatch)
    ));
    sink.write_record(&destination(), b"").unwrap();
    assert!(matches!(
        sink.write_record(&destination(), b"pear"),
        Err(ConcurrentAuditError::Io {
            operation: "create record",
            ..
        })
    ));
    let index = std::fs::read_to_string(root.join("index.tsv")).unwrap();
    assert_eq!(index.lines().count(), 1);
    let fields: Vec<_> = index.trim_end().split('\t').collect();
    assert_eq!(std::fs::read(root.join(fields[1])).unwrap(), b"");
    assert_eq!(fields[2], "0");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&root).unwrap().permissions().mode() & 0o077,
            0
        );
        assert_eq!(
            std::fs::metadata(root.join(fields[1]))
                .unwrap()
                .permissions()
                .mode()
                & 0o177,
            0
        );
    }
}
