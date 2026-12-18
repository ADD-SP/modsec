use modsec::Engine;
#[test]
fn preserved_original_and_reduced_are_rejected_before_implementation() {
    for (name, source) in [
        ("original", "SecRuleEngine On\nSecAuditEngine Off\nSecRequestBodyAccess Off\nSecRule REQUEST_METHOD \"@streq POST\" \"id:296701,phase:1,pass,nolog,ctl:requestBodyAccess=On\"\nSecAction \"id:296702,phase:2,pass,log,msg:'body-phase'\"\n"),
        ("reduced", "SecAction \"id:296701,phase:1,pass,nolog,ctl:requestBodyAccess=On\"\n"),
    ] {
        let result = Engine.load(source);
        println!("{name}: {result:?}");
        assert!(result.is_err());
    }
}
