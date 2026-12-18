//! Ordinary public-API configured storage matrix in a private temporary tree.
use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parent =
        std::env::temp_dir().join(format!("modsec-configured-garden-{}", std::process::id()));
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
    for name in [
        "plain",
        "repeat",
        "reopen",
        "secondary",
        "secondary-only",
        "storage-only",
        "modes",
        "off",
        "relevant",
    ] {
        let root = parent.join(name);
        std::fs::create_dir(&root)?;
        let engine = match name {
            "off" => "Off",
            "relevant" => "RelevantOnly",
            _ => "On",
        };
        let mut config = format!(
            "SecRuleEngine On\nSecAuditEngine {engine}\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLogStorageDir {}/records\n",
            root.display()
        );
        if name != "secondary-only" && name != "storage-only" {
            config += &format!("SecAuditLog {}/index.log\n", root.display());
        }
        if matches!(name, "secondary" | "secondary-only") {
            config += &format!("SecAuditLog2 {}/secondary.log\n", root.display());
        }
        if name == "modes" {
            config += "SecAuditLogFileMode 0600\nSecAuditLogDirMode 0700\n";
        }
        println!("CASE {name}\nCONFIG\n{config}");
        for _ in 0..if name == "reopen" { 2 } else { 1 } {
            let rules = Engine.load(&config)?.with_configured_audit(&root)?;
            println!("LOAD accepted");
            for i in 0..if name == "reopen" { 1 } else { 2 } {
                let id = if i == 0 || name == "repeat" {
                    "apple"
                } else {
                    "pear"
                };
                let request = Request::with_uri(b"GET", b"/garden")
                    .with_protocol(b"HTTP/1.1")
                    .with_unique_id(id.as_bytes())
                    .with_remote_addr(b"192.0.2.1")
                    .with_remote_port(b"1234")
                    .with_server_addr(b"192.0.2.2")
                    .with_server_port(b"80");
                let mut tx = rules.transaction(request);
                let headers = tx.process_request_headers()?;
                let logging = tx.process_logging()?;
                println!("TX {id} headers={headers:?} logging={logging:?}");
            }
        }
        print_files(&root, &root)?;
        println!("END_CASE");
    }
    Ok(())
}
fn print_files(root: &std::path::Path, path: &std::path::Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(path)? {
        let path = entry?.path();
        let relative = path.strip_prefix(root).map_err(std::io::Error::other)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            println!(
                "MODE {} {:o}",
                relative.display(),
                std::fs::metadata(&path)?.permissions().mode() & 0o777
            );
        }
        if path.is_dir() {
            print_files(root, &path)?;
        } else {
            println!(
                "FILE {}\n{}END_FILE",
                relative.display(),
                String::from_utf8_lossy(&std::fs::read(&path)?)
            );
        }
    }
    Ok(())
}
