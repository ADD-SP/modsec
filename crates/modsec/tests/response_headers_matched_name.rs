use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = concat!(
    "SecRuleEngine On\n",
    "SecRule RESPONSE_HEADERS \"@streq orchard\" \"id:6801,phase:3,deny,status:451,chain\"\n",
    "SecRule MATCHED_VAR_NAME \"@streq RESPONSE_HEADERS:X-Quince\" \"id:6802,phase:3,nolog\"\n",
);

fn run(headers: &[Header<'_>]) -> Outcome {
    let rules = Engine.load(RULES).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(headers));
    tx.process_response_headers().unwrap()
}

#[test]
fn unkeyed_response_header_chain_projects_exact_selected_name() {
    let selected = [
        Header {
            name: b"X-Quince",
            value: b"orchard",
        },
        Header {
            name: b"X-Other",
            value: b"orchard",
        },
    ];
    assert_eq!(
        run(&selected),
        Outcome::Deny {
            status: 451,
            rule_id: 6801
        }
    );

    let different_case = [Header {
        name: b"x-qUINCE",
        value: b"orchard",
    }];
    assert_eq!(run(&different_case), Outcome::Continue);

    let wrong_identity = [Header {
        name: b"X-Other",
        value: b"orchard",
    }];
    assert_eq!(run(&wrong_identity), Outcome::Continue);

    let wrong_value = [Header {
        name: b"X-Quince",
        value: b"pear",
    }];
    assert_eq!(run(&wrong_value), Outcome::Continue);
    assert_eq!(run(&[]), Outcome::Continue);
}

#[test]
fn response_header_chain_context_is_transaction_local() {
    let hit = [Header {
        name: b"X-Quince",
        value: b"orchard",
    }];
    let miss = [Header {
        name: b"X-Quince",
        value: b"pear",
    }];
    assert_eq!(
        run(&hit),
        Outcome::Deny {
            status: 451,
            rule_id: 6801
        }
    );
    assert_eq!(run(&miss), Outcome::Continue);
    assert_eq!(
        run(&hit),
        Outcome::Deny {
            status: 451,
            rule_id: 6801
        }
    );
}

#[test]
fn unkeyed_response_header_retains_first_match_for_tx_action() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS \"@rx ^(pear|apple)$\" \"id:6811,phase:3,pass,nolog,setvar:TX.saved=%{MATCHED_VAR}\"\n",
            "SecRule TX:saved \"@streq apple\" \"id:6812,phase:3,deny,status:452\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 6812
        }
    );
}
