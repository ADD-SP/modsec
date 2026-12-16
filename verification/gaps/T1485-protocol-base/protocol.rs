use modsec::{Engine, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let source = fs::read_to_string(&args[1])?;
    let labels = fs::read_to_string(&args[2])?;
    let rules = Engine.load(&source)?;
    println!("LOAD=ok");
    for row in labels.lines() {
        let f: Vec<_> = row.split('\t').collect();
        let mut request = Request::with_uri(f[2].as_bytes(), b"/labels");
        if f[1] != "-" {
            request = request.with_protocol(f[1].as_bytes());
        }
        if f[3] != "-" {
            request = request.with_request_line(f[3].as_bytes());
        }
        if f[1] != "-" {
            let borrowed = request.protocol().ok_or("protocol missing")?;
            assert_eq!(borrowed.as_ptr(), f[1].as_bytes().as_ptr());
            assert_eq!(borrowed, f[1].as_bytes());
        }
        if f[3] != "-" {
            assert_eq!(
                request.request_line().ok_or("line missing")?.as_ptr(),
                f[3].as_bytes().as_ptr()
            );
        }
        let mut tx = rules.transaction(request);
        println!("CASE {} input={} method={}", f[0], f[1], f[2]);
        let p1 = tx.process_request_headers();
        println!("P1={p1:?}");
        if f[1] == "-" {
            assert!(p1.is_err());
            assert!(tx.tx_get("TX.protocol")?.is_none());
        } else {
            assert!(p1.is_ok());
            // Baseline characterization: prefixed host input currently doubles only in macros.
            let macro_value = format!("HTTP/{}", f[1]);
            assert_eq!(tx.tx_get("TX.protocol")?, Some(macro_value.as_bytes()));
            let composed = format!(
                "{} /labels HTTP/{}",
                f[2],
                f[1].strip_prefix("HTTP/").unwrap_or(f[1])
            );
            let expected_line = if f[3] == "-" {
                composed.as_bytes()
            } else {
                f[3].as_bytes()
            };
            assert_eq!(tx.tx_get("TX.line")?, Some(expected_line));
        }
        for key in ["TX.protocol", "TX.line"] {
            println!("{key}={:?}", tx.tx_get(key)?.map(String::from_utf8_lossy));
        }
        let p2 = tx.process_request_body();
        println!("P2={p2:?}");
        assert_eq!(p2.is_err(), f[1] == "-");
        if f[1] != "-" {
            let direct_id = if f[1].ends_with("1.1") { 98502 } else { 98503 };
            assert!(tx.messages().iter().any(|m| m.rule_id == direct_id));
            assert_eq!(
                tx.messages().iter().any(|m| m.rule_id == 98505),
                f[2] == "GET"
            );
            let phase2_message = format!("p2=[HTTP/{}]", f[1]);
            assert!(tx.messages().iter().any(
                |m| m.rule_id == 98506 && m.message.as_deref() == Some(phase2_message.as_str())
            ));
        }
        for m in tx.messages() {
            println!(
                "RULE={} MSG={} DATA={}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
