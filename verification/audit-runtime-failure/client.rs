// Verification-only public API client; never authorizes paths beyond supplied private tree.
use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let config = std::fs::read_to_string(&args[1])?;
    let rules = Engine.load(&config)?;
    println!("LOAD accepted");
    let rules = match rules.with_configured_audit(&args[2]) {
        Ok(rules) => rules,
        Err(error) => {
            println!("AUTHORIZE ERROR {error:?}");
            return Ok(());
        }
    };
    for diagnostic in rules.configured_audit_diagnostics() {
        println!("DIAGNOSTIC {diagnostic}");
    }
    for id in [b"apple".as_slice(), b"pear"] {
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden")
                .with_protocol(b"HTTP/1.1")
                .with_unique_id(id)
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80"),
        );
        println!(
            "TX {id:?} headers={:?} logging={:?}",
            tx.process_request_headers(),
            tx.process_logging()
        );
        for diagnostic in tx.configured_audit_runtime_diagnostics() {
            println!("RUNTIME DIAGNOSTIC {diagnostic:?}");
        }
        if args.get(3).is_some_and(|arg| arg == "repeat") && id == b"apple" {
            println!("REPEAT {:?}", tx.process_logging());
            println!(
                "RETAINED {}",
                tx.configured_audit_runtime_diagnostics().len()
            );
        }
    }
    fn entries(root: &std::path::Path, path: &std::path::Path) -> std::io::Result<()> {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            println!(
                "ENTRY {} {}",
                entry.path().strip_prefix(root).unwrap().display(),
                if entry.file_type()?.is_dir() {
                    "directory"
                } else {
                    "file"
                }
            );
            if entry.file_type()?.is_dir() {
                entries(root, &entry.path())?;
            } else {
                println!("BYTES {}", entry.metadata()?.len());
            }
        }
        Ok(())
    }
    entries(
        std::path::Path::new(&args[2]),
        std::path::Path::new(&args[2]),
    )?;
    Ok(())
}
