use modsec::{Engine, Outcome, Request, request_body::BodyAccess};

fn source(initial: &str, action: &str) -> String {
    format!(
        "SecRuleEngine On\nSecAuditEngine Off\nSecRequestBodyAccess {initial}\n\
         {action}\nSecAction \"id:296702,phase:2,pass,log,msg:'body-phase'\"\n"
    )
}

#[test]
fn conditional_body_access_is_effective_and_isolated_in_reused_ruleset() {
    for initial in ["On", "Off"] {
        for control in ["On", "Off", "on", "OFF"] {
            let source = source(
                initial,
                &format!(
                    "SecRule REQUEST_METHOD \"@streq POST\" \"id:296701,phase:1,pass,nolog,ctl:requestBodyAccess={control}\""
                ),
            );
            let rules = Engine.load(&source).unwrap();
            let configured = rules.request_body_policy();
            let mut first = rules.transaction(Request::new("POST"));
            let mut other = rules.transaction(Request::new("GET"));
            assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
            for (tx, enabled) in [
                (&mut other, initial == "On"),
                (&mut first, control.eq_ignore_ascii_case("On")),
            ] {
                tx.attach_request_body(b"pear").unwrap();
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(
                    tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    if enabled { vec![296702] } else { vec![] },
                    "{source}"
                );
                assert_eq!(tx.request_body(), Some(b"pear".as_slice()));
            }
            // Completed and simultaneously live transactions do not alter the default.
            let mut fresh = rules.transaction(Request::new("GET"));
            fresh.process_request_headers().unwrap();
            fresh.attach_request_body(b"pear").unwrap();
            fresh.process_request_body().unwrap();
            assert_eq!(fresh.messages().len(), usize::from(initial == "On"));
            assert_eq!(rules.request_body_policy(), configured);
        }
    }
}

#[test]
fn unconditional_controls_use_last_action_and_cover_empty_body_boundary() {
    for initial in ["On", "Off"] {
        for (controls, enabled) in [
            ("Off,ctl:requestBodyAccess=On", true),
            ("On,ctl:requestBodyAccess=Off", false),
        ] {
            let rules = Engine.load(&source(initial, &format!("SecAction \"id:296701,phase:1,pass,nolog,ctl:requestBodyAccess={controls}\""))).unwrap();
            for body in [None, Some(b"".as_slice()), Some(b"pear".as_slice())] {
                let mut tx = rules.transaction(Request::new("POST"));
                tx.process_request_headers().unwrap();
                if let Some(body) = body {
                    tx.attach_request_body(body).unwrap();
                }
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(tx.messages().len(), usize::from(enabled));
            }
        }
    }
}

#[test]
fn invalid_values_and_unimplemented_controls_are_explicit_load_errors() {
    for kind in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
        for control in [
            "requestBodyAccess=",
            "requestBodyAccess=true",
            "requestBodyAccess=false",
            "requestBodyAccess=Maybe",
            "requestBodyAccess=DetectionOnly",
            "requestBodyAccess=On;extra",
            "responseBodyAccess=On",
        ] {
            assert!(
                Engine
                    .load(&source(
                        "On",
                        &format!("{kind} \"id:296701,phase:1,pass,ctl:{control}\"")
                    ))
                    .is_err(),
                "{kind}: {control}"
            );
        }
    }
    assert_eq!(
        Engine
            .load("SecRequestBodyAccess Off\n")
            .unwrap()
            .request_body_policy()
            .access,
        BodyAccess::Off
    );
}
