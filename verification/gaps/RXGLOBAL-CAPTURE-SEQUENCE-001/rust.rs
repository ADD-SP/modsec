use modsec::{Engine, Outcome, Request};
fn main() {
    for op in ["@rx", "@rxGlobal"] { for grouped in [false,true] { for deny in [false,true] {
        let pattern = if grouped { "(apple|pear)" } else { "apple|pear" };
        let action = if deny { "deny,status:418" } else { "pass" };
        let source = format!("SecRuleEngine On\nSecRule REQUEST_URI \"{op} {pattern}\" \"id:98101,phase:1,pass,capture,log,msg:'word',setvar:TX.hit=+1\"\nSecRule &TX:4 \"@eq 0\" \"id:98102,phase:1,pass,nolog,setvar:TX.missing=1\"\nSecRule TX:2 \"@streq pear\" \"id:98103,phase:1,{action},log,msg:'later',setvar:TX.later=1\"\n");
        let rules=Engine.load(&source).unwrap();
        for uri in ["/apple-pear","/pear","/plum","/apple-pear"] {
            let mut tx=rules.transaction(Request::with_uri(b"GET",uri.as_bytes()));
            let outcome=tx.process_request_headers().unwrap();
            let (status,interrupted)=match outcome { Outcome::Continue => (200,0),Outcome::Deny{status,..} => (status,1),_=>panic!("unexpected outcome") };
            print!("{op} grouped={} deny={} uri={uri} status={status} interrupted={interrupted}",u8::from(grouped),u8::from(deny));
            for key in ["0","1","2","3","4","hit","missing","later"] { print!(" {key}={}",tx.tx_get(key).unwrap().map(|v|String::from_utf8_lossy(v)).unwrap_or("<absent>".into())); }
            println!(" messages={}",tx.messages().len());
        }
    }}}
}
