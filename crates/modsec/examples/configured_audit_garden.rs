//! Ordinary public-API configured storage receipt in a private temporary tree.
use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parent = std::env::temp_dir().join(format!("modsec-configured-garden-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    { use std::os::unix::fs::DirBuilderExt; builder.mode(0o700); }
    builder.create(&parent)?;
    let result = run(&parent);
    std::fs::remove_dir_all(&parent)?;
    result
}
fn run(parent: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let config = format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLog {}/index.log\nSecAuditLogStorageDir {}/records\n", parent.display(), parent.display());
    println!("CONFIG\n{config}");
    let rules = Engine.load(&config)?;
    for id in ["apple", "pear"] {
        let request = Request::with_uri(b"GET", b"/garden")
            .with_unique_id(id.as_bytes())
            .with_remote_addr(b"192.0.2.1").with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2").with_server_port(b"80");
        let mut tx = rules.transaction(request);
        println!("TX {id} headers={:?} logging={:?}", tx.process_request_headers(), tx.process_logging());
    }
    println!("INDEX_EXISTS {} RECORDS_EXIST {}", parent.join("index.log").exists(), parent.join("records").exists());
    Ok(())
}
