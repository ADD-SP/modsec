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

#[derive(Debug)]
struct ObserveRequest;
impl Action for ObserveRequest {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn execute_with_view(
        &self,
        c: &mut ActionContext<'_>,
        request: Option<&Request<'_>>,
        phase: modsec::defaults::Phase,
    ) -> Result<(), ActionError> {
        let bytes = request
            .and_then(|r| r.headers().first())
            .map(|h| format!("{:02x?}", h.value))
            .unwrap_or_default();
        c.add_label(format!("{:?}:{}:{bytes}", phase, request.is_some()));
        Ok(())
    }
}

#[test]
fn view_handles_absent_headers_raw_bytes_misses_failed_chains_and_unconditional_rules() {
    let mut actions = ActionRegistry::new();
    actions.register("observe", ObserveRequest).unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:2,phase:1,pass,observe\"\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:3,phase:1,chain,pass,observe\"\n",
                "SecRule REQUEST_METHOD \"@streq DELETE\" \"t:none\"\n",
                "SecAction \"id:4,phase:1,pass,observe\"\n",
            ),
            &actions,
        )
        .unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    missing.process_request_headers().unwrap();
    assert_eq!(
        missing.labels(),
        ["RequestHeaders:true:", "RequestHeaders:false:"]
    );

    let raw = [modsec::Header {
        name: b"x-fruit",
        value: &[0xff, 0, b'k'],
    }];
    let mut arbitrary_bytes = rules.transaction(Request::new("GET").with_headers(&raw));
    arbitrary_bytes.process_request_headers().unwrap();
    assert_eq!(
        arbitrary_bytes.labels(),
        ["RequestHeaders:true:[ff, 00, 6b]", "RequestHeaders:false:"]
    );

    let mut miss = rules.transaction(Request::new("PUT"));
    miss.process_request_headers().unwrap();
    assert_eq!(miss.labels(), ["RequestHeaders:false:"]);
    let mut failed_chain = rules.transaction(Request::new("POST"));
    failed_chain.process_request_headers().unwrap();
    assert_eq!(failed_chain.labels(), ["RequestHeaders:false:"]);
}

#[derive(Debug)]
struct PhaseView;
impl Action for PhaseView {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn execute_with_view(
        &self,
        c: &mut ActionContext<'_>,
        request: Option<&Request<'_>>,
        phase: modsec::defaults::Phase,
    ) -> Result<(), ActionError> {
        c.add_label(format!("{:?}:{}", phase, request.is_some()));
        Ok(())
    }
}

#[test]
fn borrowed_view_is_available_in_later_phase_and_scoped_threads() {
    let mut actions = ActionRegistry::new();
    actions.register("observe", PhaseView).unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:5,phase:1,pass,observe\"\n",
                "SecAction \"id:6,phase:2,pass,observe\"\n",
            ),
            &actions,
        )
        .unwrap();
    let headers = [modsec::Header {
        name: b"x",
        value: b"y",
    }];
    std::thread::scope(|scope| {
        let rules = &rules;
        scope
            .spawn(move || {
                let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
                tx.process_request_headers().unwrap();
                tx.process_request_body().unwrap();
                assert_eq!(tx.labels(), ["RequestHeaders:false", "RequestBody:false"]);
            })
            .join()
            .unwrap();
    });
}

#[derive(Debug)]
struct ReadTx;
impl Action for ReadTx {
    fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
        let value = c
            .tx_value("fruit")
            .map_err(|e| ActionError(e.to_string()))?;
        c.add_label(format!(
            "{}:{}",
            value.is_some(),
            value.map_or(0, <[u8]>::len)
        ));
        Ok(())
    }
}

#[test]
fn action_reads_effective_tx_value_at_its_point_in_action_order() {
    let mut actions = ActionRegistry::new();
    actions.register("read_tx", ReadTx).unwrap();
    let rules = Engine.load_with_actions(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8,phase:1,pass,setvar:tx.fruit='',read_tx,setvar:tx.fruit='pear'\"\n",
    ), &actions).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.labels(), ["true:2"]);
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"'pear'".as_slice()));
}

#[derive(Debug)]
struct FailingView;
impl Action for FailingView {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn execute_with_view(
        &self,
        _: &mut ActionContext<'_>,
        _: Option<&Request<'_>>,
        _: modsec::defaults::Phase,
    ) -> Result<(), ActionError> {
        Err(ActionError("view failure".into()))
    }
}

#[test]
fn view_action_errors_keep_existing_action_error_path() {
    let mut actions = ActionRegistry::new();
    actions.register("fail_view", FailingView).unwrap();
    let rules = Engine.load_with_actions(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass,fail_view\"",
        &actions,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(
        matches!(tx.process_request_headers(), Err(modsec::TransactionError::Action(ref e)) if e.0 == "view failure")
    );
}
