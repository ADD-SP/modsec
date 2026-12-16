use std::sync::Arc;

use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn active_transaction_keeps_borrowed_bytes_and_original_rules_across_versions() {
    fn rules(id: u32, label: &str) -> modsec::RuleSet {
        Engine
            .load(&format!(
                "SecRuleEngine On\nSecResponseBodyAccess On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,setvar:tx.version={label}\"\nSecRule RESPONSE_BODY \"@contains S\" \"id:{},phase:4,deny,status:{}\"\n",
                id + 1,
                if label == "old" { 418 } else { 419 }
            ))
            .unwrap()
    }

    let old_rules = Arc::new(rules(7101, "old"));
    let method = b"GET";
    let uri = b"/bytes?raw=%ff";
    let request_body = [0xff, 0x00, b'R'];
    let response_body = [0xfe, 0x00, b'S'];
    let request_header_name = b"X-Fruit-Raw".to_vec();
    let request_header_value = [0xfd, 0, b'Q'].to_vec();
    let fruit_name = b"X-Fruit".to_vec();
    let fruit_value = b"pear".to_vec();
    let request_headers: Vec<Header<'_>> = vec![
        Header {
            name: &request_header_name,
            value: &request_header_value,
        },
        Header {
            name: &fruit_name,
            value: &fruit_value,
        },
    ];
    let response_header_name = b"X-Fruit-Response".to_vec();
    let response_header_value = [0xfc, 0, b'P'].to_vec();
    let response_headers: Vec<Header<'_>> = vec![Header {
        name: &response_header_name,
        value: &response_header_value,
    }];
    let request = Request::with_uri(method, uri)
        .with_headers(&request_headers)
        .with_request_body(&request_body)
        .with_response_headers(&response_headers)
        .with_response_body(&response_body);

    std::thread::scope(|scope| {
        let mut old_tx = old_rules.transaction(request);
        assert_eq!(old_tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(old_tx.messages().iter().any(|m| m.rule_id == 7101));

        // Compile synchronously on another scoped thread while the original
        // transaction continues borrowing caller-owned request bytes.
        let compile_worker = scope.spawn(|| rules(7201, "new"));
        let replacement = Arc::new(compile_worker.join().unwrap());

        // A newly loaded version is independently usable while the old TX lives.
        let mut replacement_tx = replacement.transaction(
            Request::with_uri(method, uri)
                .with_response_headers(&response_headers)
                .with_response_body(&response_body),
        );
        assert_eq!(
            replacement_tx.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            replacement_tx.tx_get("version").unwrap(),
            Some(b"new".as_slice())
        );
        let request_body_ptr = request_body.as_ptr() as usize;
        let request_headers_ptr = request_headers.as_ptr() as usize;
        let response_body_ptr = response_body.as_ptr() as usize;
        let response_headers_ptr = response_headers.as_ptr() as usize;
        let request_header_name_ptr = request_header_name.as_ptr() as usize;
        let request_header_value_ptr = request_header_value.as_ptr() as usize;
        let fruit_name_ptr = request_headers[1].name.as_ptr() as usize;
        let fruit_value_ptr = request_headers[1].value.as_ptr() as usize;
        let response_header_name_ptr = response_header_name.as_ptr() as usize;
        let response_header_value_ptr = response_header_value.as_ptr() as usize;

        let rendezvous = Arc::new(std::sync::Barrier::new(2));
        let worker_barrier = Arc::clone(&rendezvous);
        let worker = scope.spawn(move || {
            // Rendezvous before fallible checks so a failing assertion cannot
            // strand the parent on the barrier. Both generations then proceed
            // concurrently through their remaining phases.
            worker_barrier.wait();
            assert_eq!(
                old_tx.request_body().unwrap().as_ptr() as usize,
                request_body_ptr
            );
            assert_eq!(
                old_tx.request_headers().as_ptr() as usize,
                request_headers_ptr
            );
            assert_eq!(
                old_tx.response_headers().unwrap().as_ptr() as usize,
                response_headers_ptr
            );
            assert_eq!(
                old_tx.response_body().unwrap().as_ptr() as usize,
                response_body_ptr
            );
            assert_eq!(old_tx.request_body().unwrap(), &request_body);
            assert_eq!(
                old_tx.request_headers()[0].name.as_ptr() as usize,
                request_header_name_ptr
            );
            assert_eq!(
                old_tx.request_headers()[0].value.as_ptr() as usize,
                request_header_value_ptr
            );
            assert_eq!(old_tx.request_headers()[0].name, b"X-Fruit-Raw");
            assert_eq!(old_tx.request_headers()[0].value, &[0xfd, 0, b'Q']);
            assert_eq!(
                old_tx.request_headers()[1].name.as_ptr() as usize,
                fruit_name_ptr
            );
            assert_eq!(
                old_tx.request_headers()[1].value.as_ptr() as usize,
                fruit_value_ptr
            );
            assert_eq!(old_tx.request_headers()[1].name, b"X-Fruit");
            assert_eq!(old_tx.request_headers()[1].value, b"pear");
            assert_eq!(
                old_tx.response_headers().unwrap()[0].name.as_ptr() as usize,
                response_header_name_ptr
            );
            assert_eq!(
                old_tx.response_headers().unwrap()[0].value.as_ptr() as usize,
                response_header_value_ptr
            );
            assert_eq!(
                old_tx.response_headers().unwrap()[0].value,
                &[0xfc, 0, b'P']
            );
            assert_eq!(
                old_tx.response_headers().unwrap()[0].name,
                b"X-Fruit-Response"
            );
            assert_eq!(old_tx.response_body().unwrap(), &response_body);
            assert_eq!(
                old_tx.process_response_headers().unwrap(),
                Outcome::Continue
            );
            assert_eq!(
                old_tx.process_response_body().unwrap(),
                Outcome::Deny {
                    status: 418,
                    rule_id: 7102
                }
            );
            assert_eq!(old_tx.tx_get("version").unwrap(), Some(b"old".as_slice()));
            assert_eq!(old_tx.process_logging().unwrap(), Outcome::Continue);
            old_tx
        });

        rendezvous.wait();
        assert_eq!(
            replacement_tx.process_response_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            replacement_tx.process_response_body().unwrap(),
            Outcome::Deny {
                status: 419,
                rule_id: 7202
            }
        );
        assert_eq!(replacement_tx.process_logging().unwrap(), Outcome::Continue);
        assert!(replacement_tx.messages().iter().any(|m| m.rule_id == 7202));
        let old_tx = worker.join().unwrap();
        assert!(!old_tx.messages().iter().any(|m| m.rule_id == 7201));
        assert!(old_tx.messages().iter().any(|m| m.rule_id == 7102));

        let mut new_tx = replacement.transaction(
            Request::with_uri(method, uri)
                .with_response_headers(&response_headers)
                .with_response_body(&response_body),
        );
        assert_eq!(new_tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            new_tx.process_response_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            new_tx.process_response_body().unwrap(),
            Outcome::Deny {
                status: 419,
                rule_id: 7202
            }
        );
        assert_eq!(new_tx.process_logging().unwrap(), Outcome::Continue);
        assert!(new_tx.messages().iter().any(|m| m.rule_id == 7202));
        assert!(!new_tx.messages().iter().any(|m| m.rule_id == 7101));

        // Rejecting a later generation is typed and cannot affect the live
        // generation or a transaction already bound to it.
        let invalid = Engine.load("SecRuleEngine On\nSecRule broken");
        assert!(matches!(invalid, Err(ref error) if error.kind() == LoadErrorKind::Syntax));
        let mut after_rejection = old_rules
            .transaction(Request::with_uri(method, uri).with_response_body(&response_body));
        assert_eq!(
            after_rejection.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            after_rejection.tx_get("version").unwrap(),
            Some(b"old".as_slice())
        );
        assert_eq!(
            after_rejection.process_response_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            after_rejection.process_response_body().unwrap(),
            Outcome::Deny {
                status: 418,
                rule_id: 7102
            }
        );
    });
}
