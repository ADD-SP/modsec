use modsec::{Engine, Header, Outcome, Request};

type RunResult = (
    bool,
    Option<String>,
    usize,
    Outcome,
    Vec<(String, Option<String>)>,
    Option<bool>,
);

fn run(body: &'static [u8]) -> RunResult {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecArgumentsLimit 3\n",
            "SecAction \"id:982700,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@eq 0\" \"id:982707,phase:2,pass,log,msg:'processor-ok'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@eq 1\" \"id:982708,phase:2,pass,log,msg:'processor-failed'\"\n",
            "SecRule REQBODY_ERROR \"@eq 1\" \"id:982709,phase:2,pass,log,msg:'body-error'\"\n",
            "SecRule ARGS_COUNT \"@eq 3\" \"id:982701,phase:2,pass\"\n",
            "SecRule ARGS:apple \"@streq query\" \"id:982705,phase:2,pass\"\n",
            "SecRule ARGS:json.apple \"@streq red\" \"id:982704,phase:2,pass,log,msg:'apple retained'\"\n",
            "SecRule ARGS:json.apple \"@streq red\" \"id:982702,phase:2,pass\"\n",
            "SecRule ARGS:json.pear \"@streq green\" \"id:982703,phase:2,pass\"\n",
            "SecRule ARGS:json.plum \"@streq purple\" \"id:982706,phase:2,pass\"\n",
        ))
        .unwrap();
    let request = Request::with_uri(b"POST", b"/fruit?apple=query")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"application/json",
        }])
        .with_request_body(body);
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    let outcome = tx.process_request_body().unwrap();
    (
        tx.request_body_error(),
        tx.request_body_error_message().map(str::to_owned),
        tx.request_body().unwrap().len(),
        outcome,
        tx.messages()
            .iter()
            .map(|message| (message.rule_id.to_string(), message.logdata.clone()))
            .collect(),
        tx.request_body_processor_error(),
    )
}

#[test]
fn json_count_caps_combined_arguments_and_preserves_processor_error() {
    let (error, _, length, outcome, messages, processor_error) =
        run(br#"{"apple":"red","pear":"green"}"#);
    assert!(!error);
    assert_eq!(processor_error, Some(false));
    assert_eq!(length, 30);
    assert_eq!(outcome, Outcome::Continue);
    assert!(messages.iter().any(|(id, _)| id == "982707"));
    assert!(!messages.iter().any(|(id, _)| id == "982708"));
    assert!(!messages.iter().any(|(id, _)| id == "982709"));
    for id in ["982701", "982703", "982705"] {
        assert!(
            messages.iter().any(|(actual, _)| actual == id),
            "{messages:?}"
        );
    }
    assert!(
        !messages.iter().any(|(id, _)| id == "982706"),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|(id, _)| id == "982702"),
        "{messages:?}"
    );
    let (error, message, length, outcome, messages, processor_error) =
        run(br#"{"apple":"red","pear":"green","plum":"purple"}"#);
    assert!(error);
    assert_eq!(processor_error, Some(true));
    assert!(message.unwrap().contains("SecArgumentsLimit"));
    assert_eq!(length, 46);
    for id in ["982701", "982703", "982705", "982702"] {
        assert!(
            messages.iter().any(|(actual, _)| actual == id),
            "{messages:?}"
        );
    }
    assert!(
        !messages.iter().any(|(id, _)| id == "982706"),
        "{messages:?}"
    );
    assert_eq!(outcome, Outcome::Continue);
    assert!(messages.iter().any(|(id, _)| id == "982708"));
    assert!(messages.iter().any(|(id, _)| id == "982709"));
    assert!(!messages.iter().any(|(id, _)| id == "982707"));
}

#[test]
fn non_json_body_processor_status_stays_empty() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecAction \"id:982720,phase:1,pass,nolog,ctl:requestBodyProcessor=URLENCODED\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^$\" \"id:982721,phase:2,pass,log,msg:'empty-status'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^0$\" \"id:982722,phase:2,pass,log,msg:'numeric-zero'\"\n",
        ))
        .unwrap();
    let request = Request::with_uri(b"POST", b"/fruit")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }])
        .with_request_body(b"apple=red&pear=green");
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body_processor_error(), None);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id.to_string())
        .collect();
    assert!(ids.iter().any(|id| id == "982721"), "{ids:?}");
    assert!(!ids.iter().any(|id| id == "982722"), "{ids:?}");
}

#[test]
fn plain_unknown_format_status_is_zero_through_phase_three() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^0$\" \"id:982723,phase:2,pass,log,msg:'plain-p2-zero'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^$\" \"id:982724,phase:2,pass,log,msg:'plain-p2-empty'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^0$\" \"id:982725,phase:3,pass,log,msg:'plain-p3-zero'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^$\" \"id:982726,phase:3,pass,log,msg:'plain-p3-empty'\"\n",
        ))
        .unwrap();
    let request = Request::with_uri(b"POST", b"/fruit")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"text/plain",
        }])
        .with_request_body(b"apple pear");
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body_processor_error(), Some(false));
    tx.process_response_headers().unwrap();
    assert_eq!(tx.request_body_processor_error(), Some(false));
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id.to_string())
        .collect();
    assert!(ids.iter().any(|id| id == "982723"), "{ids:?}");
    assert!(!ids.iter().any(|id| id == "982724"), "{ids:?}");
    assert!(ids.iter().any(|id| id == "982725"), "{ids:?}");
    assert!(!ids.iter().any(|id| id == "982726"), "{ids:?}");
}

#[test]
fn processor_error_message_is_distinct_from_body_policy_diagnostic() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 1024\n",
            "SecRequestBodyNoFilesLimit 16\nSecRequestBodyLimitAction ProcessPartial\n",
            "SecAction \"id:982730,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR_MSG \"@rx ^$\" \"id:982735,phase:1,pass,log,msg:'empty-processor-before-body',logdata:'processor=%{REQBODY_PROCESSOR_ERROR_MSG}'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR_MSG \"@contains JSON parsing error\" \"id:982731,phase:2,pass,log,msg:'processor=%{REQBODY_PROCESSOR_ERROR_MSG}',logdata:'body=%{REQBODY_ERROR_MSG}'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR_MSG \"@rx ^$\" \"id:982732,phase:2,pass,log,msg:'empty-processor-diagnostic'\"\n",
        ))
        .unwrap();
    let request = |body: &'static [u8]| {
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"application/json",
            }])
            .with_request_body(body)
    };

    let mut malformed = rules.transaction(request(br#"{"fruit":"#));
    malformed.process_request_headers().unwrap();
    assert!(malformed.messages().iter().any(|message| {
        message.rule_id == 982735 && message.logdata.as_deref() == Some("processor=")
    }));
    malformed.process_request_body().unwrap();
    let diagnostic = malformed
        .messages()
        .iter()
        .find(|m| m.rule_id == 982731)
        .unwrap();
    assert_eq!(
        diagnostic.message.as_deref(),
        Some("processor=JSON parsing error: parse error: premature EOF\n"),
        "{:?}",
        diagnostic.message
    );
    assert_eq!(
        diagnostic.logdata.as_deref(),
        Some("body=JSON parsing error: parse error: premature EOF\n")
    );
    assert_eq!(malformed.request_body_processor_error(), Some(true));
    assert!(malformed.request_body_error());

    let mut valid = rules.transaction(request(br#"{"fruit":"pear"}"#));
    valid.process_request_headers().unwrap();
    assert!(
        valid
            .messages()
            .iter()
            .any(|message| message.rule_id == 982735)
    );
    valid.process_request_body().unwrap();
    assert!(valid.messages().iter().any(|m| m.rule_id == 982732));
    assert_eq!(valid.request_body_processor_error(), Some(false));
    assert!(!valid.request_body_error());

    let empty_request = Request::with_uri(b"POST", b"/fruit")
        .with_headers(&[
            Header {
                name: b"Content-Type",
                value: b"application/json",
            },
            Header {
                name: b"Content-Length",
                value: b"0",
            },
        ])
        .with_request_body(b"");
    let mut empty = rules.transaction(empty_request);
    empty.process_request_headers().unwrap();
    empty.process_request_body().unwrap();
    assert!(
        empty.messages().iter().any(|m| m.rule_id == 982732),
        "status={:?}, messages={:?}",
        empty.request_body_processor_error(),
        empty.messages()
    );
    assert_eq!(empty.request_body_processor_error(), Some(false));
    assert!(!empty.request_body_error());

    // The body-policy diagnostic remains distinct from the processor message.
    let policy_rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 1024\n",
            "SecRequestBodyNoFilesLimit 16\nSecRequestBodyLimitAction ProcessPartial\n",
            "SecAction \"id:982733,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR_MSG \"@rx ^$\" \"id:982734,phase:2,pass,log,msg:'empty-processor-message-on-policy-limit'\"\n",
        ))
        .unwrap();
    let mut policy = policy_rules.transaction(request(br#"{"fruit":"banana"}"#));
    policy.process_request_headers().unwrap();
    policy.process_request_body().unwrap();
    // Processor-status parity is a separate task; this regression isolates
    // the request-body policy path without changing parser behavior here.
    assert!(policy.request_body_error());
    assert!(
        policy
            .messages()
            .iter()
            .any(|message| message.rule_id == 982734)
    );
}

#[test]
fn original_t1318_common_fixture_loads_without_running_phases() {
    let rules = include_str!("../../../../verification/gaps/t1318/common.conf");
    assert!(Engine.load(rules).is_ok());
}

#[test]
fn retained_logdata_expands_request_processor_state_and_preserves_unset() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:982729,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:982730,phase:1,pass,log,logdata:'p1:%{REQBODY_PROCESSOR}|%{REQBODY_PROCESSOR_ERROR}'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:982731,phase:2,pass,log,logdata:'p2:%{REQBODY_PROCESSOR}|%{REQBODY_PROCESSOR_ERROR}'\"\n",
        ))
        .unwrap();
    let request = Request::with_uri(b"POST", b"/fruit")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"application/json",
        }])
        .with_request_body(br#"{"fruit":"fig"}"#);
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    let phase_one = tx.messages().iter().find(|m| m.rule_id == 982730).unwrap();
    assert_eq!(phase_one.logdata.as_deref(), Some("p1:JSON|"));
    tx.process_request_body().unwrap();
    let phase_two = tx.messages().iter().find(|m| m.rule_id == 982731).unwrap();
    assert_eq!(phase_two.logdata.as_deref(), Some("p2:JSON|0"));
}

#[test]
fn json_no_files_cap_sets_body_error_without_failing_the_processor() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRequestBodyNoFilesLimit 16\n",
            "SecAction \"id:982740,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_ERROR \"@streq 1\" \"id:982741,phase:2,pass,log,msg:'body-error',logdata:'body-error=%{REQBODY_ERROR}'\"\n",
            "SecRule REQBODY_ERROR \"@streq 0\" \"id:982742,phase:2,pass,log,msg:'body-ok'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@rx ^$\" \"id:982743,phase:2,pass,log,msg:'processor-unset'\"\n",
            "SecRule REQBODY_PROCESSOR_ERROR \"@streq 0\" \"id:982744,phase:2,pass,log,msg:'processor-ok'\"\n",
        ))
        .unwrap();
    let run = |body: &'static [u8], content_length: &'static [u8]| {
        let headers = [
            Header {
                name: b"Content-Type",
                value: b"application/json",
            },
            Header {
                name: b"Content-Length",
                value: content_length,
            },
        ];
        let request = Request::with_uri(b"POST", b"/fruit?q=plum")
            .with_headers(&headers)
            .with_request_body(body);
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        let outcome = tx.process_request_body().unwrap();
        let messages: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| (message.rule_id, message.logdata.clone()))
            .collect();
        (
            outcome,
            tx.request_body_error(),
            tx.request_body_processor_error(),
            messages,
        )
    };

    // Both bodies are valid JSON; the first is exactly one byte over the cap.
    let (over_outcome, over_error, over_processor, over_ids) = run(br#"{"fruit":"peach"}"#, b"17");
    assert_eq!(over_outcome, Outcome::Continue);
    assert!(over_error);
    assert_eq!(over_processor, None);
    assert!(over_ids.iter().any(|(id, _)| *id == 982741), "{over_ids:?}");
    assert!(over_ids.iter().any(|(id, _)| *id == 982743), "{over_ids:?}");
    assert_eq!(
        over_ids
            .iter()
            .find(|(id, _)| *id == 982741)
            .unwrap()
            .1
            .as_deref(),
        Some("body-error=1")
    );
    assert!(
        !over_ids.iter().any(|(id, _)| *id == 982742),
        "{over_ids:?}"
    );
    assert!(
        !over_ids.iter().any(|(id, _)| *id == 982744),
        "{over_ids:?}"
    );

    let (control_outcome, control_error, control_processor, control_ids) = run(br#"{"x":1}"#, b"7");
    assert_eq!(control_outcome, Outcome::Continue);
    assert!(!control_error);
    assert_eq!(control_processor, Some(false));
    assert!(
        control_ids.iter().any(|(id, _)| *id == 982742),
        "{control_ids:?}"
    );
    assert!(
        control_ids.iter().any(|(id, _)| *id == 982744),
        "{control_ids:?}"
    );
    assert!(
        !control_ids.iter().any(|(id, _)| *id == 982741),
        "{control_ids:?}"
    );
    assert!(
        !control_ids.iter().any(|(id, _)| *id == 982743),
        "{control_ids:?}"
    );
}
