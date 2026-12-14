//! Adapter for the native engine's documented public API.
#![forbid(unsafe_code)]

use modsec::Engine;
use std::io::{self, BufRead};

fn decode(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 { return Err("odd hex".into()); }
    s.as_bytes().chunks_exact(2).map(|p| {
        let n = |c| match c { b'0'..=b'9' => Some(c-b'0'), b'a'..=b'f' => Some(c-b'a'+10), _ => None };
        Ok(n(p[0]).ok_or("invalid hex")? * 16 + n(p[1]).ok_or("invalid hex")?)
    }).collect()
}
fn hex(s: &str) -> String { s.as_bytes().iter().map(|b| format!("{b:02x}")).collect() }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (rule, methods) = line.split_once('\t').ok_or("missing TAB")?;
        let rule = decode(rule)?;
        let source = String::from_utf8(rule)?;
        let engine = Engine::new();
        match engine.load_rules(&source) {
            Err(e) => println!("load=0;accepted=0;reason={};scope=load-only", hex(&e.to_string())),
            Ok(rules) => {
                let methods = if methods.is_empty() { vec![] } else { methods.split(',').map(decode).collect::<Result<Vec<_>,_>>()? };
                // `load=1` is this API's boolean acceptance, not the reference
                // API's successful rule count. Preserve it and expose only the
                // common accepted/rejected fact for paired comparison.
                let mut out = format!("load=1;accepted=1;reason=;scope=load,method,intervention-id,status");
                for (i, method) in methods.iter().enumerate() {
                    let mut tx = engine.transaction(&rules, method, b"/example");
                    let obs = tx.process_request_headers();
                    match obs { Some(o) => out.push_str(&format!(";tx={i};intervention=1;id={};status={}", o.rule_id, o.status)), None => out.push_str(&format!(";tx={i};intervention=0;id=unavailable;status=unavailable")) }
                }
                println!("{out}");
            }
        }
    }
    Ok(())
}
