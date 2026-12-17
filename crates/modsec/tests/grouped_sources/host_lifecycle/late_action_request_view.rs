use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};

#[derive(Debug)]
struct Inspect;
impl Action for Inspect {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn execute_with_view(
        &self,
        c: &mut ActionContext<'_>,
        request: Option<&Request<'_>>,
        phase: modsec::defaults::Phase,
    ) -> Result<(), ActionError> {
        let label = match request {
            None => "missing".to_owned(),
            Some(r) => format!(
                "{phase:?}:{}:{}:{}",
                r.headers().len(),
                r.headers()
                    .first()
                    .map(|h| h.value.len())
                    .unwrap_or(usize::MAX),
                r.request_body()
                    .map_or("missing".to_owned(), |b| format!("present:{}", b.len()))
            ),
        };
        c.add_label(label);
        Ok(())
    }
}

#[test]
fn later_conditional_action_receives_original_borrowed_request_view() {
    let mut actions = ActionRegistry::new();
    actions.register("inspect", Inspect).unwrap();
    let rules = Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:88001,phase:2,pass,inspect\"", &actions).unwrap();
    let header = b"borrowed-header";
    let value = b"bytes";
    let headers = [modsec::Header {
        name: header,
        value,
    }];
    let body = vec![0xff, 0, b'x'];
    let request = Request::new("GET")
        .with_headers(&headers)
        .with_request_body(&body);
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.labels(), &["RequestBody:1:5:present:3"]);

    let empty = Vec::<u8>::new();
    let request = Request::new("GET")
        .with_headers(&headers)
        .with_request_body(&empty);
    let mut fresh = rules.transaction(request);
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    assert_eq!(fresh.labels(), &["RequestBody:1:5:present:0"]);
}

#[test]
fn missing_body_remains_distinct_from_present_empty_body() {
    let mut actions = ActionRegistry::new();
    actions.register("inspect", Inspect).unwrap();
    let rules = Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:88002,phase:2,pass,inspect\"", &actions).unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    missing.process_request_headers().unwrap();
    missing.process_request_body().unwrap();
    assert_eq!(
        missing.labels(),
        &["RequestBody:0:18446744073709551615:present:0"]
    );
    let empty = Vec::<u8>::new();
    let empty_header = [modsec::Header {
        name: b"x-empty",
        value: &empty,
    }];
    let mut present = rules.transaction(
        Request::new("GET")
            .with_headers(&empty_header)
            .with_request_body(&empty),
    );
    present.process_request_headers().unwrap();
    present.process_request_body().unwrap();
    assert_eq!(present.labels(), &["RequestBody:1:0:present:0"]);
}
