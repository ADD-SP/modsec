use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_HEADERS \"@streq orchard\" \"id:771,phase:1,pass,nolog,setvar:TX.seen=%{MATCHED_VAR_NAME}\"\nSecRule TX:seen \"@streq REQUEST_HEADERS:Fruit\" \"id:772,phase:1,deny,status:451\"\n";

fn run(headers: &[Header<'_>]) -> Outcome {
    let rules = Engine.load(RULES).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_headers(headers));
    tx.process_request_headers().unwrap()
}

#[test]
fn ordinary_request_headers_projects_selected_field_into_macro() {
    let fruit = [Header {
        name: b"Fruit",
        value: b"orchard",
    }];
    assert_eq!(
        run(&fruit),
        Outcome::Deny {
            status: 451,
            rule_id: 772,
        }
    );

    let later_candidate = [
        Header {
            name: b"X-Other",
            value: b"other",
        },
        Header {
            name: b"Fruit",
            value: b"orchard",
        },
    ];
    assert_eq!(
        run(&later_candidate),
        Outcome::Deny {
            status: 451,
            rule_id: 772,
        }
    );

    let duplicate = [
        Header {
            name: b"Fruit",
            value: b"other",
        },
        Header {
            name: b"Fruit",
            value: b"orchard",
        },
    ];
    assert_eq!(
        run(&duplicate),
        Outcome::Deny {
            status: 451,
            rule_id: 772,
        }
    );
}

#[test]
fn ordinary_request_headers_miss_has_no_name_and_transactions_are_fresh() {
    let miss = [Header {
        name: b"Fruit",
        value: b"other",
    }];
    assert_eq!(run(&miss), Outcome::Continue);

    let fruit = [Header {
        name: b"Fruit",
        value: b"orchard",
    }];
    assert_eq!(
        run(&fruit),
        Outcome::Deny {
            status: 451,
            rule_id: 772
        }
    );
    assert_eq!(run(&miss), Outcome::Continue);
}
