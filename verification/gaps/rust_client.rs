use modsec::Engine;
fn main() {
    for n in 1..=5 {
        let rules = Engine.load_file(format!("verification/gaps/webappid-spacing/fixtures/{n}.conf")).unwrap();
        let bytes = rules.web_app_id().as_bytes();
        println!("{n} bytes={} value={}", bytes.len(), rules.web_app_id().replace('"', "<DQ>"));
    }
}
