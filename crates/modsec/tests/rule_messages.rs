//! Regression for ordered transaction-local rule messages and logging actions.

use modsec::Engine;

#[test]
fn reproduce_log_msg_load_discrepancy() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" ",
        "\"id:11,phase:1,deny,status:402,log,msg:'paired diagnostic'\"\n",
    );
    let error = Engine.load(source).unwrap_err();
    assert!(error.to_string().contains("unsupported action `log`"));
}
