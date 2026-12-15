use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};

#[derive(Debug)]
struct LabelFromHeader;
impl Action for LabelFromHeader {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn execute_with_view(
        &self,
        context: &mut ActionContext<'_>,
        request: Option<&Request<'_>>,
        phase: modsec::defaults::Phase,
    ) -> Result<(), ActionError> {
        assert_eq!(phase, modsec::defaults::Phase::RequestHeaders);
        if let Some(header) = request.and_then(|r| {
            r.headers()
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(b"x-fruit"))
        }) {
            context.add_label(String::from_utf8_lossy(header.value).into_owned());
        }
        Ok(())
    }
}

#[test]
fn custom_action_receives_borrowed_request_and_phase_without_state_leakage() {
    let mut actions = ActionRegistry::new();
    actions.register("fruit_label", LabelFromHeader).unwrap();
    let rules = Engine.load_with_actions(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,fruit_label\"",
        &actions,
    ).unwrap();
    let first = [modsec::Header {
        name: b"x-fruit",
        value: b"plum",
    }];
    let second = [modsec::Header {
        name: b"x-fruit",
        value: b"mango",
    }];
    for (headers, expected) in [(&first[..], "plum"), (&second[..], "mango")] {
        let mut tx = rules.transaction(Request::new("GET").with_headers(headers));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.labels(), [expected]);
    }
}
