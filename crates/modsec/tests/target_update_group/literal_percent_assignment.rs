use modsec::{Engine, Request};

#[test]
fn ordinary_assignment_keeps_literal_percent_and_runtime_macros_expand() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:294200,phase:1,pass,nolog,setvar:TX.sentinel=lime\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:294202,phase:1,pass,nolog,setvar:IP.payload=100% literal\"\n",
            "SecAction \"id:294203,phase:1,pass,log,msg:ordinary,logdata:'left/%{IP.payload}/right'\"\n",
            "SecRule IP:payload \"@streq 100% literal\" \"id:294204,phase:1,pass,log,msg:readback\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:294205,phase:1,pass,nolog,setvar:TX.runtime=%{REQUEST_METHOD}\"\n",
            "SecRule TX:runtime \"@streq POST\" \"id:294206,phase:1,pass,log,msg:runtime\"\n",
        ))
        .expect("literal percent assignment configuration loads");
    let mut tx = engine.transaction(Request::new("POST"));
    tx.process_request_headers()
        .expect("assignment phase completes");
    assert_eq!(
        tx.readback(b"TX:runtime").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"POST"
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [294203, 294204, 294206]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("left/100% literal/right")
    );
}
