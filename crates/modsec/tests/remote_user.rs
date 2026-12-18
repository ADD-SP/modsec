use modsec::{Engine, Request};

#[test]
fn remote_user_is_a_host_supplied_label_and_missing_is_empty() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REMOTE_USER \"@streq synthetic-label\" \"id:332201,phase:1,pass,msg:'remote-user-label'\"\n",
        )
        .expect("REMOTE_USER rule should load");

    let mut present = rules.transaction(Request::new("GET").with_remote_user(b"synthetic-label"));
    present.process_request_headers().expect("phase should run");
    assert_eq!(
        present.readback(b"REMOTE_USER").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"synthetic-label"
    );

    let mut absent = rules.transaction(Request::new("GET"));
    absent.process_request_headers().expect("phase should run");
    assert!(absent.readback(b"REMOTE_USER").unwrap().is_none());
}
