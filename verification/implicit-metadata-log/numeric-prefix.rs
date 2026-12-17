use modsec::{Engine, Outcome, Request};
fn main() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:886,phase:1,pass,accuracy:12x,maturity:-7tail\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:887,phase:1,pass,accuracy:+9.ignored,maturity:0x\"\n",
    );
    let rules = Engine.load(source).unwrap();
    println!("source={source}load=accepted");
    println!("886={:?} 887={:?}", rules.rule_label(886), rules.rule_label(887));
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    println!("headers=Continue messages={:?}", tx.messages());
}
