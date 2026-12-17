use modsec::{Engine, Outcome, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:198401,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear,setvar:TX.fruit_request=GET\"\n",
        "SecRule TX:/^fruit_/ \"@streq %{REQUEST_METHOD}\" \"id:198402,phase:1,pass,log,msg:'fruit-method-hit',setvar:TX.hit=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:/^fruit_/ \"@streq plum\" \"id:198403,phase:1,pass,log,msg:'fruit-value-hit'\"\n",
    );
    let rules = Engine.load(source)?;
    println!("load=ok source_bytes={}", source.len());
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
        let outcome = tx.process_request_headers()?;
        let hit = tx.tx_get("hit")?;
        println!("method={method} outcome={outcome:?} hit={hit:?} apple={:?} pear={:?} messages={:?}", tx.tx_get("fruit_apple")?, tx.tx_get("fruit_pear")?, tx.messages());
        assert_eq!(outcome, Outcome::Continue);
    }
    Ok(())
}
