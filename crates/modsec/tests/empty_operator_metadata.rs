use modsec::Engine;

#[test]
fn empty_streq_parameter_and_empty_logdata_are_rejected_independently() {
    let engine = Engine::default();
    for rule in [
        "SecRule REQUEST_METHOD \"@streq \" \"id:55124,phase:1,pass,logdata:'pear'\"",
        "SecRule REQUEST_METHOD \"@streq pear\" \"id:55124,phase:1,pass,logdata:''\"",
        "SecRule REQUEST_METHOD \"@streq \" \"id:55124,phase:1,pass,logdata:''\"",
    ] {
        assert!(engine.load(rule).is_err(), "unexpectedly accepted {rule}");
    }
}

#[test]
fn nonempty_and_omitted_controls_remain_accepted() {
    let engine = Engine::default();
    for rule in [
        "SecRule REQUEST_METHOD \"@streq pear\" \"id:55125,phase:1,pass,logdata:'pear'\"",
        "SecRule REQUEST_METHOD \"@streq pear\" \"id:55126,phase:1,pass\"",
    ] {
        assert!(engine.load(rule).is_ok(), "unexpectedly rejected {rule}");
    }
}
