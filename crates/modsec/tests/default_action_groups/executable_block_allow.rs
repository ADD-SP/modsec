use modsec::{Engine, LoadErrorKind, Outcome, Request};

#[test]
fn executable_block_marker_requires_and_runs_a_real_default() {
    for extra in ["block,deny", "deny,block", "block,block,deny"] {
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,log,{extra},status:400\"\nSecRule REQUEST_URI \"@contains path1\" \"phase:1,block,id:5\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/path1"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Deny { status: 400, rule_id: 5 });
        let mut control = rules.transaction(Request::with_uri(b"GET", b"/other"));
        assert_eq!(control.process_request_headers().unwrap(), Outcome::Continue);
    }
    let error = Engine.load("SecDefaultAction \"phase:1,log,block,status:404\"\n").unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
}
