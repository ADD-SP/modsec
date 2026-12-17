use modsec::{Argument, Engine, Outcome, Request};
use std::borrow::Cow;

const XML: &[u8] = b"<fruit><name>pear</name></fruit>";

fn rule_source(mode: &str, processor: &str, key: &str, host: bool) -> String {
    let mut source = format!(
        "SecRuleEngine On\nSecParseXmlIntoArgs {mode}\nSecAction \"id:100,phase:1,pass,nolog,ctl:requestBodyProcessor={processor}\"\n"
    );
    let size = key.len() + 4 + if host { 8 } else { 0 };
    let post_count = usize::from(host || processor == "URLENCODED");
    for phase in [2, 3, 5] {
        source += &format!(
            "SecRule ARGS_POST_NAMES \"@rx .\" \"id:{},phase:{phase},pass,nolog,setvar:tx.names{phase}=present\"\n",
            2000 + phase
        );
        for (index, (selector, expected)) in [
            (format!("ARGS:{key}"), "pear".to_owned()),
            (format!("ARGS_NAMES:{key}"), key.to_owned()),
            ("&ARGS_POST".to_owned(), post_count.to_string()),
            ("ARGS_POST_COUNT".to_owned(), post_count.to_string()),
            ("ARGS_COMBINED_SIZE".to_owned(), size.to_string()),
        ]
        .into_iter()
        .enumerate()
        {
            let operator = if index >= 2 { "@eq" } else { "@streq" };
            source += &format!(
                "SecRule {selector} \"{operator} {expected}\" \"id:{},phase:{phase},pass,nolog,setvar:tx.p{phase}_{index}=ok\"\n",
                1000 + phase * 10 + index as u32
            );
        }
    }
    source
}

fn assert_phase(tx: &modsec::Transaction<'_, '_>, phase: u32, key: &str, post_key: Option<&[u8]>) {
    for index in 0..5 {
        assert_eq!(
            tx.tx_get(&format!("p{phase}_{index}")).unwrap(),
            Some(&b"ok"[..]),
            "phase {phase}, check {index}, key {key}"
        );
    }
    let expected_names = if post_key == Some(b"host") || key == "fruit.name" {
        Some(&b"present"[..])
    } else {
        None
    };
    assert_eq!(tx.tx_get(&format!("names{phase}")).unwrap(), expected_names);
    let args = tx
        .readback(format!("ARGS:{key}").as_bytes())
        .unwrap()
        .unwrap();
    assert_eq!(args.len(), 1);
    assert_eq!(args[0].bytes.as_ref(), b"pear");
    assert!(matches!(args[0].bytes, Cow::Borrowed(_)));
    let owned = tx.request_body_arguments().unwrap();
    assert_eq!(args[0].bytes.as_ptr(), owned[0].value.as_bytes().as_ptr());
    let post = tx.readback(b"ARGS_POST").unwrap().unwrap();
    if let Some(post_key) = post_key {
        assert_eq!(post.len(), 1);
        assert_eq!(post[0].key, Some(post_key));
    } else {
        assert!(
            post.is_empty(),
            "XML must not masquerade as form on host readback"
        );
    }
    if post_key == Some(b"host") {
        let combined = tx.readback(b"ARGS").unwrap().unwrap();
        assert_eq!(combined.len(), 2);
        assert_eq!(combined[0].key, Some(&b"host"[..]));
        assert_eq!(combined[1].key, Some(key.as_bytes()));
    }
    // Name selectors project the same combined readback source: explicit host
    // form first, then the transaction-prepared XML argument when present.
    let names = tx.readback(b"ARGS_NAMES").unwrap().unwrap();
    assert_eq!(names.len(), if post_key == Some(b"host") { 2 } else { 1 });
    assert_eq!(names.last().unwrap().bytes.as_ref(), key.as_bytes());
}

#[test]
fn xml_origin_trial_retains_combined_only_projection_and_borrowed_host_reads() {
    for mode in ["On", "OnlyArgs"] {
        for explicit_host_form in [false, true] {
            let rules = Engine
                .load(&rule_source(
                    mode,
                    "XML",
                    "xml.fruit.name",
                    explicit_host_form,
                ))
                .unwrap();
            let host = [Argument {
                name: b"host",
                value: b"pear",
            }];
            let request = Request::new("POST").with_request_body(XML);
            let request = if explicit_host_form {
                request.with_argument_sources(None, Some(&host))
            } else {
                request
            };
            let mut tx = rules.transaction(request);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_phase(
                &tx,
                2,
                "xml.fruit.name",
                explicit_host_form.then_some(b"host"),
            );
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_phase(
                &tx,
                3,
                "xml.fruit.name",
                explicit_host_form.then_some(b"host"),
            );
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            assert_phase(
                &tx,
                5,
                "xml.fruit.name",
                explicit_host_form.then_some(b"host"),
            );
        }
    }
}

#[test]
fn xml_origin_trial_compares_existing_json_and_form_semantics() {
    for (processor, key, body) in [
        (
            "JSON",
            "json.fruit.name",
            &br#"{"fruit":{"name":"pear"}}"#[..],
        ),
        ("URLENCODED", "fruit.name", &b"fruit.name=pear"[..]),
    ] {
        let rules = Engine
            .load(&rule_source("On", processor, key, false))
            .unwrap();
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        // Existing host readback puts JSON in ARGS_POST even though ordinary
        // evaluation does not. Preserve and report, do not silently repair it.
        assert_phase(&tx, 2, key, Some(key.as_bytes()));
        tx.process_response_headers().unwrap();
        assert_phase(&tx, 3, key, Some(key.as_bytes()));
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_phase(&tx, 5, key, Some(key.as_bytes()));
    }
}

#[test]
fn xml_origin_trial_uses_parsed_origin_not_later_selected_processor() {
    for explicit_host_form in [false, true] {
        let mut source = rule_source("On", "XML", "xml.fruit.name", explicit_host_form);
        source += "SecAction \"id:3000,phase:2,pass,nolog,ctl:requestBodyProcessor=JSON\"\n";
        let rules = Engine.load(&source).unwrap();
        let host = [Argument {
            name: b"host",
            value: b"pear",
        }];
        let request = Request::new("POST").with_request_body(XML);
        let request = if explicit_host_form {
            request.with_argument_sources(None, Some(&host))
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(tx.request_body_processor(), "JSON");
        assert_phase(
            &tx,
            2,
            "xml.fruit.name",
            explicit_host_form.then_some(b"host"),
        );
        tx.process_response_headers().unwrap();
        assert_phase(
            &tx,
            3,
            "xml.fruit.name",
            explicit_host_form.then_some(b"host"),
        );
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_phase(
            &tx,
            5,
            "xml.fruit.name",
            explicit_host_form.then_some(b"host"),
        );
    }
}
