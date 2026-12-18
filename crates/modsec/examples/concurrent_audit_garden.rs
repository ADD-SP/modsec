//! Bounded synthetic concurrent storage example; creates and cleans its own private tree.
use modsec::concurrent_audit::ConcurrentAuditStore;
use modsec::{AuditSerialContext, AuditTimeProvenance, Engine, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parent = std::env::temp_dir().join(format!("modsec-rust-garden-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&parent)?;
    let result = run(&parent);
    std::fs::remove_dir_all(&parent)?;
    result
}
fn run(parent: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog garden-route\nSecAuditLogParts AZ\n")?;
    let destination = rules
        .audit_destination()
        .ok_or("missing destination")?
        .clone();
    let root = parent.join("records");
    let store = ConcurrentAuditStore::create(&root, destination)?;
    for id in ["apple", "pear"] {
        let request = Request::with_uri(b"GET", b"/garden")
            .with_unique_id(id.as_bytes())
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80");
        let mut tx = rules.transaction(request);
        tx.process_request_headers()?;
        tx.process_logging()?;
        let record = tx
            .serialize_audit_serial(AuditSerialContext {
                boundary: "gardenbn",
                timestamp: "18/Dec/2026:12:00:00",
                utc_offset_minutes: 0,
                time_provenance: AuditTimeProvenance::Synthetic,
            })?
            .ok_or("missing eligible record")?;
        let mut sink = store.sink(id, "20261218-120000")?;
        tx.dispatch_audit_record(&record, &mut sink)
            .ok_or("missing delivery")??;
        let relative = format!("20261218/20261218-1200/20261218-120000-{id}");
        assert_eq!(std::fs::read(root.join(&relative))?, record);
        println!("FILE {relative}\n{}END_FILE", String::from_utf8(record)?);
    }
    println!(
        "INDEX\n{}END_INDEX",
        std::fs::read_to_string(root.join("index.tsv"))?
    );
    drop(store);
    Ok(())
}
