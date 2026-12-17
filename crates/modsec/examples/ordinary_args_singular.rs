use modsec::{Engine, Request};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let target = &args[1];
    let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains rose\" \"id:260601,phase:1,pass,log,t:none,msg:garden,logdata:'direct=%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}',setvar:TX.n=+1,setvar:'TX.path=%{{TX.path}}/%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}'\"\nSecAction \"id:260602,phase:1,pass,log,msg:readback,logdata:'n=%{{TX.n}};path=%{{TX.path}}'\"\n")).unwrap();
    for uri in &args[2..] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        println!("URI {uri}");
        println!("outcome={:?}", tx.process_request_headers().unwrap());
        for m in tx.messages() {
            println!(
                "{} data={}",
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
