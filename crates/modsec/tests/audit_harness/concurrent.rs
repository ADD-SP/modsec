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
