use modsec::{Engine, Request};

#[test]
fn ordinary_assignment_keeps_literal_percent_and_runtime_macros_expand() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:294202,phase:1,pass,nolog,setvar:TX.payload=100% literal\"\n",
            "SecRule TX:payload \"@streq 100% literal\" \"id:294204,phase:1,pass,log,msg:readback,logdata:'left/%{TX.payload}/right'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:294205,phase:1,pass,nolog,setvar:TX.runtime=%{REQUEST_METHOD}\"\n",
            "SecRule TX:runtime \"@streq POST\" \"id:294206,phase:1,pass,log,msg:runtime\"\n",
        ))
        .expect("literal percent assignment configuration loads");
    let mut tx = engine.transaction(Request::new("POST"));
    tx.process_request_headers()
        .expect("assignment phase completes");
    assert_eq!(
        tx.readback(b"TX:payload").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"100% literal"
    );
    assert_eq!(
        tx.readback(b"TX:runtime").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"POST"
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [294204, 294206]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("left/100% literal/right")
    );
}
