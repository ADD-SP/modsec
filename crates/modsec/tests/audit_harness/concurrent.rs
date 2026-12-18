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

fn index_context() -> modsec::AuditSerialContext<'static> {
    modsec::AuditSerialContext {
        boundary: "garden",
        timestamp: "18/Dec/2026:12:34:56",
        utc_offset_minutes: -210,
        time_provenance: modsec::AuditTimeProvenance::Synthetic,
    }
}

#[test]
fn http_index_az_snapshot_fields_and_absent_headers() {
    use modsec::Header;
    let scratch = Scratch::new();
    for present in [false, true] {
        let root = scratch.0.join(if present { "present" } else { "absent" });
        let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
        let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\nSecAuditLogParts AZ\n").unwrap();
        let headers = [
            Header {
                name: b"Host",
                value: b"garden.test",
            },
            Header {
                name: b"Referer",
                value: b"/seed",
            },
            Header {
                name: b"User-Agent",
                value: b"garden agent",
            },
            Header {
                name: b"Authorization",
                value: b"Basic YXBwbGU6cGVhcg==",
            },
        ];
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let request = Request::with_uri(b"PATCH", b"/orchard?q=pear")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"192.0.2.9")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit")
            .with_response_status(207)
            .with_headers(if present { &headers } else { &[] })
            .with_response_headers(&response_headers)
            .with_response_body(b"pear");
        let mut tx = rules.transaction(request);
        assert!(tx.http_audit_index().unwrap().is_none());
        tx.process_request_headers().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_logging().unwrap();
        let mut sink = store
            .http_sink(tx.http_audit_index().unwrap().unwrap(), index_context())
            .unwrap();
        let record = tx.serialize_audit_serial(index_context()).unwrap().unwrap();
        assert_eq!(record, b"---garden---A--\n[18/Dec/2026:12:34:56 -0330] fruit 192.0.2.9 1234 192.0.2.2 80\n\n---garden---Z--\n\n");
        tx.dispatch_audit_record(&record, &mut sink)
            .unwrap()
            .unwrap();
        let row = std::fs::read_to_string(root.join("index.tsv")).unwrap();
        let expected = if present {
            "garden.test 192.0.2.9 apple [18/Dec/2026:12:34:56 -0330] \"PATCH /orchard?q=pear HTTP/1.1\" 207 4 /seed \"garden agent\" fruit /seed "
        } else {
            "- 192.0.2.9 - [18/Dec/2026:12:34:56 -0330] \"PATCH /orchard?q=pear HTTP/1.1\" 207 4 - \"-\" fruit - "
        };
        assert!(row.starts_with(expected), "{row}");
        let record_path = root.join("20261218/20261218-1234/20261218-123456-fruit");
        assert!(row.contains(record_path.to_str().unwrap()));
        assert!(
            row.ends_with(" 0 97.000000 md5:41dd920feb483737a4cae6e02e26b521\n"),
            "{row}"
        );
        assert_eq!(std::fs::read(record_path).unwrap(), record);
    }
}

#[test]
fn http_index_errors_and_parallel_identity_association() {
    let scratch = Scratch::new();
    let root = scratch.0.join("http");
    let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\nSecAuditLogParts AZ\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(matches!(
        tx.http_audit_index(),
        Err(modsec::AuditTextError::MissingTransactionIdentity)
    ));
    std::thread::scope(|scope| {
        for n in 0..8 {
            let store = &store;
            let rules = &rules;
            scope.spawn(move || {
                let id = format!("fruit{n}");
                let uri = format!("/fruit/{n}");
                let mut tx = rules.transaction(
                    Request::with_uri(b"GET", uri.as_bytes())
                        .with_unique_id(id.as_bytes())
                        .with_protocol(b"HTTP/2.0"),
                );
                tx.process_request_headers().unwrap();
                tx.process_logging().unwrap();
                let mut invalid = index_context();
                invalid.timestamp = "31/Feb/2026:12:34:56";
                assert!(matches!(
                    store.http_sink(tx.http_audit_index().unwrap().unwrap(), invalid),
                    Err(ConcurrentAuditError::InvalidMetadata)
                ));
                invalid = index_context();
                invalid.utc_offset_minutes = 1440;
                assert!(matches!(
                    store.http_sink(tx.http_audit_index().unwrap().unwrap(), invalid),
                    Err(ConcurrentAuditError::InvalidMetadata)
                ));
                let mut sink = store
                    .http_sink(tx.http_audit_index().unwrap().unwrap(), index_context())
                    .unwrap();
                tx.dispatch_audit_record(id.as_bytes(), &mut sink)
                    .unwrap()
                    .unwrap();
            });
        }
    });
    let rows = std::fs::read_to_string(root.join("index.tsv")).unwrap();
    assert_eq!(rows.lines().count(), 8);
    for n in 0..8 {
        let id = format!("fruit{n}");
        let row = rows
            .lines()
            .find(|row| row.contains(&format!(" {id} - ")))
            .unwrap();
        assert!(row.contains(&format!("\"GET /fruit/{n} HTTP/2.0\" 200 0")));
        let path = root.join(format!("20261218/20261218-1234/20261218-123456-{id}"));
        assert_eq!(std::fs::read(path).unwrap(), id.as_bytes());
    }
}

#[test]
fn http_index_response_stream_and_auth_variants() {
    use modsec::Header;
    let cases = [
        (
            "off",
            "SecResponseBodyAccess Off\n",
            b"text/plain".as_slice(),
            b"".as_slice(),
            b"-".as_slice(),
            4,
        ),
        (
            "on",
            "SecResponseBodyAccess On\n",
            b"text/plain",
            b"",
            b"-",
            4,
        ),
        (
            "partial",
            "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction ProcessPartial\n",
            b"text/plain",
            b"",
            b"-",
            2,
        ),
        (
            "reject",
            "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction Reject\n",
            b"text/plain",
            b"",
            b"-",
            0,
        ),
        (
            "unselected",
            "SecResponseBodyMimeType text/plain\n",
            b"image/png",
            b"",
            b"-",
            0,
        ),
        (
            "cleared",
            "SecResponseBodyMimeTypesClear\n",
            b"image/png",
            b"",
            b"-",
            4,
        ),
        ("empty", "", b"text/plain", b"Basic OnBlYXI=", b"-", 4),
        ("invalid", "", b"text/plain", b"Basic a:bad", b"-", 4),
        (
            "lower",
            "",
            b"text/plain",
            b"basic YXBwbGU6cGVhcg==",
            b"-",
            4,
        ),
        ("nonutf8", "", b"text/plain", b"Basic /zpwZWFy", b"\xff", 4),
    ];
    let scratch = Scratch::new();
    for (id, config, media, auth, user, body_len) in cases {
        let root = scratch.0.join(id);
        let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
        let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\nSecAuditLogParts AZ\n{config}")).unwrap();
        let headers = [Header {
            name: b"Authorization",
            value: auth,
        }];
        let response = [Header {
            name: b"Content-Type",
            value: media,
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"PUT", b"/variants")
                .with_protocol(b"HTTP/1.0")
                .with_unique_id(id.as_bytes())
                .with_remote_addr(b"192.0.2.9")
                .with_headers(&headers)
                .with_response_headers(&response)
                .with_response_status(209)
                .with_response_body(b"pear"),
        );
        tx.process_request_headers().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        let mut context = index_context();
        context.utc_offset_minutes = 345;
        let mut sink = store
            .http_sink(tx.http_audit_index().unwrap().unwrap(), context)
            .unwrap();
        tx.dispatch_audit_record(b"AZ", &mut sink).unwrap().unwrap();
        let row = std::fs::read(root.join("index.tsv")).unwrap();
        let mut prefix = b"- 192.0.2.9 ".to_vec();
        prefix.extend_from_slice(user);
        prefix.extend_from_slice(format!(" [18/Dec/2026:12:34:56 +0545] \"PUT /variants HTTP/1.0\" 209 {body_len} - \"-\" {id} - ").as_bytes());
        assert!(row.starts_with(&prefix), "{id}: {row:?}");
    }
}

#[test]
fn http_index_submitted_response_bodies_and_segments_preserve_stream_length() {
    use modsec::{Header, RequestBodyBuffer, RequestBodySegments};
    let scratch = Scratch::new();
    // Same native append/configuration cases as native-variants.txt. Inspection
    // retention differs from the appended stream, notably when access is Off.
    let cases = [
        (
            "on",
            "SecResponseBodyAccess On\n",
            b"text/plain".as_slice(),
            4,
            4,
        ),
        ("off", "SecResponseBodyAccess Off\n", b"text/plain", 4, 0),
        (
            "partial",
            "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction ProcessPartial\n",
            b"text/plain",
            2,
            2,
        ),
        (
            "reject",
            "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction Reject\n",
            b"text/plain",
            0,
            0,
        ),
        (
            "unselected",
            "SecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n",
            b"image/png",
            0,
            0,
        ),
        (
            "cleared",
            "SecResponseBodyMimeTypesClear\n",
            b"image/png",
            4,
            0,
        ),
    ];
    for (name, config, media, index_len, retained_len) in cases {
        for segmented in [false, true] {
            let id = format!("{name}-{}", if segmented { "segments" } else { "submit" });
            let root = scratch.0.join(&id);
            let store = ConcurrentAuditStore::create(&root, destination()).unwrap();
            let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\nSecAuditLogParts AZ\n{config}")).unwrap();
            let response = [Header {
                name: b"Content-Type",
                value: media,
            }];
            let mut pieces = RequestBodySegments::new();
            pieces.append(b"pe").unwrap();
            pieces.append(b"ar").unwrap();
            let mut storage = RequestBodyBuffer::new();
            let mut tx = rules.transaction(
                Request::with_uri(b"PUT", b"/variants")
                    .with_protocol(b"HTTP/1.0")
                    .with_unique_id(id.as_bytes())
                    .with_remote_addr(b"192.0.2.9")
                    .with_response_headers(&response)
                    .with_response_status(209),
            );
            assert_eq!(tx.response_body(), None);
            tx.process_request_headers().unwrap();
            tx.process_response_headers().unwrap();
            let submission = if segmented {
                tx.submit_response_body_segments(&pieces, &mut storage)
                    .unwrap()
            } else {
                tx.submit_response_body(b"pear").unwrap()
            };
            assert_eq!(submission.retained_len, retained_len, "{id}");
            assert_eq!(
                submission.intervention_status,
                (name == "reject").then_some(403),
                "{id}"
            );
            // Submission updates the transaction's Request, not just its retained
            // snapshot. Both APIs expose the original borrowed bytes afterward.
            assert_eq!(tx.response_body(), Some(&b"pear"[..]), "{id}");
            assert_eq!(
                tx.retained_response_body(),
                Some(&b"pear"[..retained_len]),
                "{id}"
            );
            tx.process_response_body().unwrap();
            tx.process_logging().unwrap();
            assert_eq!(tx.response_body(), Some(&b"pear"[..]), "{id}");
            let mut sink = store
                .http_sink(tx.http_audit_index().unwrap().unwrap(), index_context())
                .unwrap();
            tx.dispatch_audit_record(b"AZ", &mut sink).unwrap().unwrap();
            let row = std::fs::read_to_string(root.join("index.tsv")).unwrap();
            assert!(row.starts_with(&format!("- 192.0.2.9 - [18/Dec/2026:12:34:56 -0330] \"PUT /variants HTTP/1.0\" 209 {index_len} - \"-\" {id} - ")), "{id}: {row}");
        }
    }
}

fn configured_rules(parent: &std::path::Path, extra: &str) -> modsec::RuleSet {
    Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLog {}/index.log\nSecAuditLogStorageDir {}/records\n{extra}", parent.display(), parent.display())).unwrap()
}
fn configured_request(id: &[u8]) -> Request<'_> {
    Request::with_uri(b"GET", b"/garden")
        .with_protocol(b"HTTP/1.1")
        .with_unique_id(id)
        .with_remote_addr(b"192.0.2.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"192.0.2.2")
        .with_server_port(b"80")
}
fn indexed_records(parent: &std::path::Path, name: &str) -> Vec<(PathBuf, usize)> {
    std::fs::read_to_string(parent.join(name))
        .unwrap()
        .lines()
        .map(|line| {
            let fields: Vec<_> = line.split(' ').collect();
            let path = PathBuf::from(fields[fields.len() - 4]);
            let length = fields[fields.len() - 2]
                .strip_suffix(".000000")
                .unwrap()
                .parse()
                .unwrap();
            assert!(path.starts_with(parent));
            assert!(fields.last().unwrap().starts_with("md5:"));
            (path, length)
        })
        .collect()
}
#[test]
fn configured_runtime_uses_paths_and_http_index_without_explicit_dispatch() {
    let scratch = Scratch::new();
    let loaded = configured_rules(&scratch.0, "");
    assert!(!scratch.0.join("index.log").exists());
    let rules = loaded.with_configured_audit(&scratch.0).unwrap();
    let cloned = rules.clone();
    for (id, rules) in [(b"apple".as_slice(), &rules), (b"pear", &cloned)] {
        let mut tx = rules.transaction(configured_request(id));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx.process_logging().unwrap(); // default lifecycle stays idempotent
    }
    let rows = indexed_records(&scratch.0, "index.log");
    assert_eq!(rows.len(), 2);
    for ((path, len), id) in rows.iter().zip(["apple", "pear"]) {
        let record = std::fs::read(path).unwrap();
        assert_eq!(record.len(), *len);
        assert!(String::from_utf8_lossy(&record).contains(id));
        assert!(path.starts_with(scratch.0.join("records")));
    }
    assert!(!scratch.0.join("records/index.tsv").exists());
}
#[test]
fn configured_runtime_secondary_index_reopen_and_ordinary_modes() {
    let scratch = Scratch::new();
    let extra = format!(
        "SecAuditLog2 {}/secondary.log\nSecAuditLogFileMode 0600\nSecAuditLogDirMode 0700\n",
        scratch.0.display()
    );
    for _ in 0..2 {
        let rules = configured_rules(&scratch.0, &extra)
            .with_configured_audit(&scratch.0)
            .unwrap();
        let mut tx = rules.transaction(configured_request(b"apple"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
    }
    assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), b"");
    let rows = indexed_records(&scratch.0, "secondary.log");
    assert_eq!(rows.len(), 2);
    for (path, len) in &rows {
        let expected = rows
            .iter()
            .filter(|(p, _)| p == path)
            .map(|(_, len)| len)
            .sum::<usize>();
        assert_eq!(std::fs::metadata(path).unwrap().len(), expected as u64);
        assert!(*len > 0);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                std::fs::metadata(path.parent().unwrap())
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
        }
    }
}
#[test]
fn configured_runtime_off_and_relevant_selection_do_not_write_records() {
    for extra in ["SecAuditEngine Off\n", "SecAuditEngine RelevantOnly\n"] {
        let scratch = Scratch::new();
        let rules = configured_rules(&scratch.0, extra)
            .with_configured_audit(&scratch.0)
            .unwrap();
        let mut tx = rules.transaction(configured_request(b"apple"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        if extra.contains("Off") {
            assert!(!scratch.0.join("index.log").exists());
            assert!(!scratch.0.join("records").exists());
            continue;
        }
        assert!(
            std::fs::read(scratch.0.join("index.log"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            std::fs::read_dir(scratch.0.join("records"))
                .unwrap()
                .count(),
            0
        );
    }
}
#[test]
fn configured_runtime_generates_missing_identity_and_reports_incomplete_facts() {
    use modsec::concurrent_audit::ConfiguredAuditError;
    let scratch = Scratch::new();
    let rules = configured_rules(&scratch.0, "")
        .with_configured_audit(&scratch.0)
        .unwrap();
    let request = Request::with_uri(b"GET", b"/garden")
        .with_protocol(b"HTTP/1.1")
        .with_remote_addr(b"192.0.2.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"192.0.2.2")
        .with_server_port(b"80");
    for _ in 0..2 {
        let mut tx = rules.transaction(request);
        assert!(tx.correlation_id().is_some());
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
    }
    let rows = indexed_records(&scratch.0, "index.log");
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].0, rows[1].0);
    let mut incomplete = rules.transaction(Request::new("GET"));
    incomplete.process_request_headers().unwrap();
    assert!(matches!(
        incomplete.process_logging(),
        Err(modsec::TransactionError::ConfiguredAudit(
            ConfiguredAuditError::Serialization(modsec::AuditTextError::IncompleteConnectionFacts)
        ))
    ));
    assert!(matches!(
        incomplete.process_logging(),
        Err(modsec::TransactionError::ConfiguredAudit(
            ConfiguredAuditError::PreviousFailure
        ))
    ));
    assert_eq!(indexed_records(&scratch.0, "index.log").len(), 2);
}
#[test]
fn configured_runtime_rejects_unauthorized_or_missing_configuration_without_io() {
    use modsec::concurrent_audit::ConfiguredAuditError;
    let scratch = Scratch::new();
    assert!(matches!(
        Engine
            .load("SecAuditEngine On\n")
            .unwrap()
            .with_configured_audit(&scratch.0),
        Err(ConfiguredAuditError::Configuration)
    ));
    // Ordinary authorizing-parent mismatch, not an adversarial path experiment.
    let child = scratch.0.join("child");
    std::fs::create_dir(&child).unwrap();
    assert!(matches!(
        configured_rules(&scratch.0, "").with_configured_audit(&child),
        Err(ConfiguredAuditError::OutsideRoot)
    ));
    assert!(!scratch.0.join("index.log").exists());
    let bad = Engine.load("SecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog missing/index.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n").unwrap();
    let rules = bad.with_configured_audit(&scratch.0).unwrap();
    assert_eq!(rules.configured_audit_diagnostics().len(), 1);
    let diagnostic = &rules.configured_audit_diagnostics()[0];
    assert_eq!(diagnostic.source.kind(), std::io::ErrorKind::NotFound);
    assert!(diagnostic.to_string().contains("Failed to open file"));
    let mut tx = rules.transaction(configured_request(b"missing"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert!(!scratch.0.join("records").exists());
}
#[test]
fn configured_runtime_relative_paths_and_secondary_only() {
    let scratch = Scratch::new();
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog2 secondary.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n").unwrap().with_configured_audit(&scratch.0).unwrap();
    let mut tx = rules.transaction(configured_request(b"pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(indexed_records(&scratch.0, "secondary.log").len(), 1);
}

#[test]
fn configured_runtime_ordinary_punctuation_id_and_existing_permissions_are_retained() {
    let scratch = Scratch::new();
    for modes in [
        "SecAuditLogFileMode 0600\nSecAuditLogDirMode 0700\n",
        "SecAuditLogFileMode 0640\nSecAuditLogDirMode 0750\n",
    ] {
        let rules = configured_rules(&scratch.0, modes)
            .with_configured_audit(&scratch.0)
            .unwrap();
        for id in [b"a".as_slice(), b"garden.one"] {
            let mut tx = rules.transaction(configured_request(id));
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
        }
    }
    let rows = indexed_records(&scratch.0, "index.log");
    assert_eq!(rows.len(), 4);
    // Modes apply to creation, never chmod existing retained files/directories.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(scratch.0.join("records"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(&rows[0].0).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn configured_runtime_storage_only_writes_records_without_an_index() {
    let scratch = Scratch::new();
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n").unwrap().with_configured_audit(&scratch.0).unwrap();
    assert!(rules.audit_destination().is_none());
    let mut tx = rules.transaction(configured_request(b"pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let dirs = std::fs::read_dir(scratch.0.join("records")).unwrap();
    let mut files = Vec::new();
    for day in dirs {
        for minute in std::fs::read_dir(day.unwrap().path()).unwrap() {
            for record in std::fs::read_dir(minute.unwrap().path()).unwrap() {
                files.push(record.unwrap().path());
            }
        }
    }
    assert_eq!(files.len(), 1);
    assert!(std::fs::read_to_string(&files[0]).unwrap().contains("pear"));
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), 1);
}

#[test]
fn configured_missing_secondary_parent_disables_writer_until_explicit_retry() {
    let scratch = Scratch::new();
    let rules = configured_rules(&scratch.0, "SecAuditLog2 missing/second.log\n")
        .with_configured_audit(&scratch.0)
        .unwrap();
    assert_eq!(rules.configured_audit_diagnostics().len(), 1);
    assert!(
        rules.configured_audit_diagnostics()[0]
            .path
            .ends_with("missing/second.log")
    );
    assert!(
        std::fs::read(scratch.0.join("index.log"))
            .unwrap()
            .is_empty()
    );
    // Creating the parent later must not silently re-enable this ruleset's writer.
    std::fs::create_dir(scratch.0.join("missing")).unwrap();
    let mut tx = rules.transaction(configured_request(b"secondary"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(!scratch.0.join("records").exists());
    assert!(!scratch.0.join("missing/second.log").exists());
    drop(tx);
    let rules = rules.with_configured_audit(&scratch.0).unwrap();
    assert!(rules.configured_audit_diagnostics().is_empty());
    let mut tx = rules.transaction(configured_request(b"retry"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(indexed_records(&scratch.0, "missing/second.log").len(), 1);
}

#[test]
fn configured_h_persists_zero_rule_and_matched_records() {
    for extra in [
        "",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:279506,phase:1,pass,log,msg:'garden',logdata:'%{UNIQUE_ID}'\"\n",
    ] {
        let scratch = Scratch::new();
        let rules = configured_rules(&scratch.0, &format!("SecAuditLogParts AHZ\n{extra}"))
            .with_configured_audit(&scratch.0)
            .unwrap();
        let mut tx = rules.transaction(configured_request(b"h-garden"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx.process_logging().unwrap();
        let rows = indexed_records(&scratch.0, "index.log");
        assert_eq!(rows.len(), 1);
        let record = std::fs::read(&rows[0].0).unwrap();
        assert_eq!(record.len(), rows[0].1);
        let record = String::from_utf8(record).unwrap();
        assert!(record.contains("---H--\n"));
        if !extra.is_empty() {
            for field in [
                "[id \"279506\"]",
                "[msg \"garden\"]",
                "[data \"h-garden\"]",
                "[uri \"/garden\"]",
                "[unique_id \"h-garden\"]",
            ] {
                assert!(record.contains(field), "{field}: {record}");
            }
        }
    }
}

#[test]
fn configured_recommended_and_placeholder_parts_have_byte_exact_readback() {
    let scratch = Scratch::new();
    let rules = configured_rules(&scratch.0, "SecAuditLogParts AKJIHGFEDCBZ\n")
        .with_configured_audit(&scratch.0)
        .unwrap();
    let mut tx = rules.transaction(
        configured_request(b"pear")
            .with_response_headers(&[])
            .with_response_protocol(b"HTTP/1.1")
            .with_response_status(200)
            .with_request_body(b"pear\x00\xff"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let records = indexed_records(&scratch.0, "index.log");
    assert_eq!(records.len(), 1);
    let bytes = std::fs::read(&records[0].0).unwrap();
    assert_eq!(bytes.len(), records[0].1);
    assert!(bytes.windows(8).any(|part| part == b"pear\x00\xff\n\n"));
    let markers = [
        b"---D--\n\n".as_slice(),
        b"---G--\n\n",
        b"---H--\n\n",
        b"---I--\n\n",
        b"---J--\n\n",
        b"---K--\n\n",
        b"---Z--\n\n",
    ];
    let mut previous = 0;
    for marker in markers {
        let position = bytes
            .windows(marker.len())
            .position(|part| part == marker)
            .unwrap();
        assert!(position > previous);
        previous = position;
    }
    tx.process_logging().unwrap();
    assert_eq!(indexed_records(&scratch.0, "index.log").len(), 1);
    assert_eq!(std::fs::read(&records[0].0).unwrap(), bytes);
}

#[test]
fn configured_initialization_failures_are_nonfatal_and_retain_typed_diagnostics() {
    for case in [
        "directory-primary",
        "directory-secondary",
        "missing-storage-parent",
        "blocked-storage-parent",
    ] {
        let scratch = Scratch::new();
        let (extra, path, operation, kind) = match case {
            "directory-primary" => {
                std::fs::create_dir(scratch.0.join("index.log")).unwrap();
                (
                    "",
                    "index.log",
                    "open configured index",
                    std::io::ErrorKind::IsADirectory,
                )
            }
            "directory-secondary" => {
                std::fs::create_dir(scratch.0.join("second.log")).unwrap();
                (
                    "SecAuditLog2 second.log\n",
                    "second.log",
                    "open configured secondary index",
                    std::io::ErrorKind::IsADirectory,
                )
            }
            "missing-storage-parent" => (
                "SecAuditLogStorageDir missing/records\n",
                "missing/records",
                "create configured storage directory",
                std::io::ErrorKind::NotFound,
            ),
            _ => {
                std::fs::write(scratch.0.join("blocked"), b"garden\n").unwrap();
                (
                    "SecAuditLogStorageDir blocked/records\n",
                    "blocked/records",
                    "create configured storage directory",
                    std::io::ErrorKind::NotADirectory,
                )
            }
        };
        let rules = configured_rules(&scratch.0, extra)
            .with_configured_audit(&scratch.0)
            .unwrap();
        let [diagnostic] = rules.configured_audit_diagnostics() else {
            panic!("one initialization diagnostic required for {case}")
        };
        assert_eq!(diagnostic.path, scratch.0.join(path), "{case}");
        assert_eq!(diagnostic.operation, operation, "{case}");
        assert_eq!(diagnostic.source.kind(), kind, "{case}");
        for id in [b"apple".as_slice(), b"pear"] {
            let mut tx = rules.transaction(configured_request(id));
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
            tx.process_logging().unwrap();
        }
        assert!(!scratch.0.join("records").exists(), "{case}");
        assert!(!scratch.0.join("missing").exists(), "{case}");
        if case != "directory-primary" {
            assert!(
                std::fs::read(scratch.0.join("index.log"))
                    .unwrap()
                    .is_empty(),
                "{case}"
            );
        }
        if case == "blocked-storage-parent" {
            assert_eq!(
                std::fs::read(scratch.0.join("blocked")).unwrap(),
                b"garden\n"
            );
        }
    }
}

#[test]
fn configured_absolute_index_failures_stop_initialization_in_native_order() {
    // Native relative paths use CWD, whereas authorization resolves relative paths
    // beneath the host root. Absolute paths make the paired contract unambiguous.
    for (primary, secondary, directories, blocked, failed_path, operation, kind) in [
        (
            Some("index.log"),
            Some("second.log"),
            vec!["second.log"],
            None,
            "second.log",
            "open configured secondary index",
            std::io::ErrorKind::IsADirectory,
        ),
        (
            Some("index.log"),
            Some("second.log"),
            vec!["second.log", "records"],
            None,
            "second.log",
            "open configured secondary index",
            std::io::ErrorKind::IsADirectory,
        ),
        (
            None,
            Some("second.log"),
            vec!["second.log"],
            None,
            "second.log",
            "open configured index",
            std::io::ErrorKind::IsADirectory,
        ),
        (
            None,
            Some("missing/second.log"),
            vec![],
            None,
            "missing/second.log",
            "open configured index",
            std::io::ErrorKind::NotFound,
        ),
        (
            Some("index.log"),
            Some("blocked/second.log"),
            vec![],
            Some("blocked"),
            "blocked/second.log",
            "open configured secondary index",
            std::io::ErrorKind::NotADirectory,
        ),
        (
            Some("index.log"),
            Some("second.log"),
            vec!["index.log", "second.log"],
            None,
            "index.log",
            "open configured index",
            std::io::ErrorKind::IsADirectory,
        ),
        (
            Some("missing/index.log"),
            Some("second.log"),
            vec![],
            None,
            "missing/index.log",
            "open configured index",
            std::io::ErrorKind::NotFound,
        ),
    ] {
        let scratch = Scratch::new();
        for directory in &directories {
            std::fs::create_dir(scratch.0.join(directory)).unwrap();
        }
        if let Some(blocked) = blocked {
            std::fs::write(scratch.0.join(blocked), b"garden\n").unwrap();
        }
        let mut config = format!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLogStorageDir {}\n",
            scratch.0.join("records").display()
        );
        for (directive, path) in [("SecAuditLog", primary), ("SecAuditLog2", secondary)] {
            if let Some(path) = path {
                config.push_str(&format!("{directive} {}\n", scratch.0.join(path).display()));
            }
        }
        let rules = Engine
            .load(&config)
            .unwrap()
            .with_configured_audit(&scratch.0)
            .unwrap();
        let [diagnostic] = rules.configured_audit_diagnostics() else {
            panic!("one initialization diagnostic required: {config}")
        };
        assert_eq!(diagnostic.path, scratch.0.join(failed_path));
        assert_eq!(diagnostic.operation, operation);
        assert_eq!(diagnostic.source.kind(), kind);
        for id in [b"apple".as_slice(), b"pear"] {
            let mut tx = rules.transaction(configured_request(id));
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
            assert!(tx.configured_audit_runtime_diagnostics().is_empty());
        }
        if directories.contains(&"records") {
            assert_eq!(
                std::fs::read_dir(scratch.0.join("records"))
                    .unwrap()
                    .count(),
                0
            );
        } else {
            assert!(!scratch.0.join("records").exists());
        }
        if failed_path == "index.log" || failed_path == "missing/index.log" {
            // Failure opening primary must not even create the secondary index.
            if !directories.contains(&"second.log") {
                assert!(!scratch.0.join("second.log").exists());
            }
        } else if primary.is_some() {
            assert!(
                std::fs::read(scratch.0.join("index.log"))
                    .unwrap()
                    .is_empty()
            );
        }
        if let Some(blocked) = blocked {
            assert_eq!(std::fs::read(scratch.0.join(blocked)).unwrap(), b"garden\n");
        }
    }
}

#[test]
fn configured_existing_storage_file_defers_failure_to_each_transaction() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("records"), b"garden\n").unwrap();
    let rules = configured_rules(&scratch.0, "SecAuditLog2 second.log\n")
        .with_configured_audit(&scratch.0)
        .unwrap();
    assert!(rules.configured_audit_diagnostics().is_empty());
    for id in [b"apple".as_slice(), b"pear"] {
        let mut tx = rules.transaction(configured_request(id));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let [modsec::concurrent_audit::ConcurrentAuditError::Io { operation, source }] =
            tx.configured_audit_runtime_diagnostics()
        else {
            panic!("one typed runtime diagnostic required")
        };
        assert_eq!(*operation, "create record directory");
        assert_eq!(source.kind(), std::io::ErrorKind::NotADirectory);
        tx.process_logging().unwrap();
        assert_eq!(tx.configured_audit_runtime_diagnostics().len(), 1);
    }
    assert_eq!(
        std::fs::read(scratch.0.join("records")).unwrap(),
        b"garden\n"
    );
    for index in ["index.log", "second.log"] {
        assert!(std::fs::read(scratch.0.join(index)).unwrap().is_empty());
    }
}

// The typed host API is not a native log channel: disabling debug output must
// never discard the retained cause of an unsuccessful record delivery.
#[test]
fn configured_storage_file_diagnostics_are_retained_independently_of_debug_level() {
    for level in [None, Some(0), Some(1)] {
        for case in ["healthy", "storage-file", "parent-file"] {
            let scratch = Scratch::new();
            if case != "healthy" {
                std::fs::write(scratch.0.join("records"), b"garden\n").unwrap();
            }
            let mut extra = "SecAuditLog2 second.log\n".to_owned();
            if case == "parent-file" {
                extra.push_str(&format!(
                    "SecAuditLogStorageDir {}/records/child\n",
                    scratch.0.display()
                ));
            }
            if let Some(level) = level {
                extra.push_str(&format!(
                    "SecDebugLog {}/debug.log\nSecDebugLogLevel {level}\n",
                    scratch.0.display()
                ));
            }
            let rules = configured_rules(&scratch.0, &extra)
                .with_configured_audit(&scratch.0)
                .unwrap();
            assert_eq!(
                rules.configured_audit_diagnostics().len(),
                usize::from(case == "parent-file")
            );
            let mut transaction_ids = Vec::new();
            for id in [b"apple".as_slice(), b"pear", b"plum"] {
                let mut tx = rules.transaction(configured_request(id));
                transaction_ids.push(tx.observer_transaction_id());
                tx.process_request_headers().unwrap();
                tx.process_logging().unwrap();
                assert_eq!(
                    tx.configured_audit_runtime_diagnostics().len(),
                    usize::from(case == "storage-file")
                );
                if case == "storage-file" {
                    let [ConcurrentAuditError::Io { operation, source }] =
                        tx.configured_audit_runtime_diagnostics()
                    else {
                        panic!("typed I/O cause required")
                    };
                    assert_eq!(*operation, "create record directory");
                    assert_eq!(source.kind(), std::io::ErrorKind::NotADirectory);
                    assert!(
                        std::error::Error::source(&tx.configured_audit_runtime_diagnostics()[0])
                            .is_some()
                    );
                }
            }
            let log = if level.is_some() {
                std::fs::read_to_string(scratch.0.join("debug.log")).unwrap()
            } else {
                String::new()
            };
            assert_eq!(
                log.matches("Cannot save the audit log:").count(),
                if level == Some(1) && case == "storage-file" {
                    3
                } else {
                    0
                }
            );
            if level == Some(1) && case == "storage-file" {
                for id in transaction_ids {
                    assert_eq!(
                        log.matches(&format!("transaction:{id} Cannot save the audit log:"))
                            .count(),
                        1
                    );
                }
            }
            if case != "healthy" {
                assert_eq!(
                    std::fs::read(scratch.0.join("records")).unwrap(),
                    b"garden\n"
                );
                for index in ["index.log", "second.log"] {
                    assert!(std::fs::read(scratch.0.join(index)).unwrap().is_empty());
                }
            }
        }
    }
}
