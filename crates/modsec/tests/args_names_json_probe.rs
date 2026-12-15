//! Public-Engine counterpart to verification/gaps/ARGS-NAMES-JSON-001.
use modsec::{Engine, Header, Outcome, Request};

fn json_selector_outcome(target: &str, expected: &str, body: &[u8]) -> Outcome {
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:209980,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"@streq {expected}\" \"id:209981,phase:2,deny,status:403\"\n"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap()
}

#[test]
fn json_argument_name_selector_and_prefix_observation() {
    // A JSON argument's effective public name includes the processor prefix;
    // retain the bare selectors as explicit negative controls.
    assert_eq!(
        json_selector_outcome("ARGS_NAMES:fruit", "fruit", br#"{"fruit":"ripe"}"#),
        Outcome::Continue
    );
    assert_eq!(
        json_selector_outcome(
            "ARGS_NAMES:json.fruit",
            "json.fruit",
            br#"{"fruit":"ripe"}"#
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 209981
        }
    );
    assert_eq!(
        json_selector_outcome(
            "ARGS_NAMES:json.grove.plum",
            "json.grove.plum",
            br#"{"grove":{"plum":"ripe"}}"#
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 209981
        }
    );
    assert_eq!(
        json_selector_outcome(
            "ARGS_NAMES:grove.plum",
            "grove.plum",
            br#"{"grove":{"plum":"ripe"}}"#
        ),
        Outcome::Continue
    );
    assert_eq!(
        json_selector_outcome(
            "ARGS_NAMES:JSON.grove.plum",
            "json.grove.plum",
            br#"{"grove":{"plum":"ripe"}}"#
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 209981
        }
    );
}
