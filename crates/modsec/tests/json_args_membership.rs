//! Public API regression for combined JSON arguments versus form-only ARGS_POST.
use modsec::{Engine, Header, Outcome, Request};

fn run(target: &str, body: &[u8], content_type: &[u8]) -> Outcome {
    run_uri(target, b"POST", b"/", body, content_type)
}

fn run_uri(target: &str, method: &[u8], uri: &[u8], body: &[u8], content_type: &[u8]) -> Outcome {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:810001,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"@streq ripe\" \"id:810002,phase:2,deny,status:403\"\n"
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: content_type,
    }];
    let mut tx = rules.transaction(
        Request::with_uri(method, uri)
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap()
}

fn run_predicate(target: &str, operator: &str, body: &[u8], content_type: &[u8]) -> Outcome {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:810011,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"{operator}\" \"id:810012,phase:2,deny,status:403\"\n"
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: content_type,
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap()
}

#[test]
fn explicit_json_arguments_are_combined_but_not_post_form_arguments() {
    let json = br#"{"apple":"ripe"}"#;
    assert_eq!(
        run("ARGS:json.apple", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run("ARGS", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run("ARGS_NAMES:json.apple", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS_POST:json.apple", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS_POST", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS:apple", json, b"application/json"),
        Outcome::Continue
    );
    // Native selectors distinguish the actual JSON path (`json.apple`) from
    // the unprefixed key; ordinary aggregate ARGS remains fully visible.
    assert_eq!(
        run("ARGS:json.apple", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_predicate("ARGS:json.apple", "@streq ripe", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate("ARGS:apple", "@streq ripe", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run_predicate(
            "ARGS_NAMES:json.apple",
            "@streq json.apple",
            json,
            b"application/json"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST:json.apple",
            "@streq ripe",
            json,
            b"application/json"
        ),
        Outcome::Continue
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST_NAMES:json.apple",
            "@streq json.apple",
            json,
            b"application/json"
        ),
        Outcome::Continue
    );

    // The literal json.apple key in URL-encoded form remains a POST argument,
    // and does not require JSON body-processor activation.
    assert_eq!(
        run(
            "ARGS_POST:json.apple",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST:json.apple",
            "@streq ripe",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST_NAMES:json.apple",
            "@streq json.apple",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );

    // Query arguments remain combined ARGS, not POST-specific arguments.
    assert_eq!(
        run_uri(
            "ARGS:pear",
            b"GET",
            b"/?pear=ripe",
            b"",
            b"application/json"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_uri(
            "ARGS_POST:pear",
            b"GET",
            b"/?pear=ripe",
            b"",
            b"application/json"
        ),
        Outcome::Continue
    );
}
