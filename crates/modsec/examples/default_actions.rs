use modsec::{Engine, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Synthetic fruit labels only; no network or external targets.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
        "SecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:95301,phase:1,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:95302,phase:2,pass,nolog\"\n",
    );
    let rules = Engine.load(source)?;
    for (method, expected) in [
        ("POST", Some(&b"pear"[..])),
        ("GET", None),
        ("POST", Some(&b"pear"[..])),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers()?;
        let phase1 = tx.tx_get("TX.fruit")?.map(<[u8]>::to_vec);
        tx.process_request_body()?;
        let phase2 = tx.tx_get("TX.fruit")?.map(<[u8]>::to_vec);
        assert_eq!(
            phase1.as_deref(),
            (method == "POST").then_some(&b"apple"[..])
        );
        assert_eq!(phase2.as_deref(), expected);
        println!("method={method} phase1={phase1:?} phase2={phase2:?}");
    }
    Ok(())
}
