use modsec::{Engine, Header, Outcome, Request};

fn assert_observations(source: &str, expected: &str) {
    let rules = Engine.load(source).unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.invalid",
    }];
    for line in expected.lines() {
        let mut fields = line.split('\t');
        let uri = fields.next().unwrap();
        let expected = fields.collect::<Vec<_>>();
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual = tx
            .messages()
            .iter()
            .map(|message| message.logdata.as_deref().unwrap_or(""))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{uri}");
    }
}

#[test]
fn physical_identity_context_and_candidate_captures() {
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS.conf"),
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS.native.txt"),
    );
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET.conf"),
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET.native.txt"),
    );
}

#[test]
fn first_seen_name_groups_keep_captures_paired() {
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS-groups.conf"),
        include_str!(
            "../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS-groups.native.txt"
        ),
    );
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET-groups.conf"),
        include_str!(
            "../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET-groups.native.txt"
        ),
    );
}

#[test]
fn invalid_name_pattern_reports_load_error() {
    for family in ["ARGS", "ARGS_GET"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {family}:/[/ \"@streq pear\" \"id:6813,phase:1,pass,log\"\n"
                ))
                .is_err()
        );
    }
}

#[test]
fn simple_effects_keep_adjacent_candidate_major_writes() {
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS-plain.conf"),
        include_str!(
            "../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS-plain.native.txt"
        ),
    );
    assert_observations(
        include_str!("../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET-plain.conf"),
        include_str!(
            "../../../../verification/gaps/ARGS-PATTERN-CONTEXT-001/ARGS_GET-plain.native.txt"
        ),
    );
}
