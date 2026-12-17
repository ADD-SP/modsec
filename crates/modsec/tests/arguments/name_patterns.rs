use modsec::{Engine, Header, Request};

const RULES: &str =
    include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/garden.conf");
const QUERY: &[u8] = b"/garden?garden_pear=1&GARDEN_Plum=2&garden_pear=3";
const PARTS: &[u8] = b"--garden\r\nContent-Disposition: form-data; name=\"garden_rose\"\r\n\r\n4\r\n--garden\r\nContent-Disposition: form-data; name=\"GARDEN_Lily\"\r\n\r\n5\r\n--garden--\r\n";

fn check(uri: &[u8], content_type: &[u8], body: &[u8], expected: &str, post_names: &[&[u8]]) {
    let rules = Engine.load(RULES).unwrap();
    let mut events = Vec::new();
    for index in 0..2 {
        let headers = [Header {
            name: b"Content-Type",
            value: if index == 0 {
                content_type
            } else {
                b"application/x-www-form-urlencoded"
            },
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", if index == 0 { uri } else { b"/garden" })
                .with_headers(&headers)
                .with_request_body(if index == 0 { body } else { b"" }),
        );
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
        tx.process_request_body().unwrap();
        for message in tx.messages() {
            events.push(format!(
                "event={}:{}",
                message.rule_id,
                message.message.as_deref().unwrap()
            ));
        }
        let names = tx.readback(b"ARGS_POST_NAMES").unwrap().unwrap();
        assert_eq!(
            names.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            if index == 0 { post_names } else { &[] }
        );
        // Host readback remains physical-order/literal, not a rule regex API.
        assert!(
            tx.readback(b"ARGS_NAMES:/^garden_/")
                .unwrap()
                .unwrap()
                .is_empty()
        );
        let literal = tx.readback(b"ARGS_NAMES:GARDEN_PEAR").unwrap().unwrap();
        let expected_count = if index == 0 {
            uri.windows(11)
                .filter(|name| name.eq_ignore_ascii_case(b"garden_pear"))
                .count()
                + post_names
                    .iter()
                    .filter(|name| name.eq_ignore_ascii_case(b"garden_pear"))
                    .count()
        } else {
            0
        };
        assert_eq!(literal.len(), expected_count);
        assert!(
            literal
                .iter()
                .all(|value| value.bytes.as_ref() == b"garden_pear")
        );
    }
    assert_eq!(
        events,
        expected
            .lines()
            .filter(|line| line.starts_with("event="))
            .collect::<Vec<_>>()
    );
}

#[test]
fn query_pattern_and_literal_bare_controls() {
    check(
        QUERY,
        b"application/x-www-form-urlencoded",
        b"",
        include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/native-query.txt"),
        &[],
    );
}
#[test]
fn urlencoded_patterns_counts_case_and_order() {
    check(
        QUERY,
        b"application/x-www-form-urlencoded",
        b"garden_rose=4&GARDEN_Lily=5",
        include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/native-form.txt"),
        &[b"garden_rose", b"GARDEN_Lily"],
    );
}
#[test]
fn text_multipart_patterns_counts_case_and_order() {
    check(
        QUERY,
        b"multipart/form-data; boundary=garden",
        PARTS,
        include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/native-multipart.txt"),
        &[b"garden_rose", b"GARDEN_Lily"],
    );
}
#[test]
fn reversed_names_and_case_reset() {
    check(
        b"/garden?GARDEN_Plum=1&garden_pear=2",
        b"application/x-www-form-urlencoded",
        b"GARDEN_Lily=5&garden_rose=4",
        include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/native-reverse.txt"),
        &[b"GARDEN_Lily", b"garden_rose"],
    );
}
#[test]
fn missing_pattern_and_fresh_transaction() {
    check(
        b"/garden?flower=1",
        b"application/x-www-form-urlencoded",
        b"petal=2",
        include_str!("../../../../verification/gaps/T2562-NAME-PATTERN-001/native-absent.txt"),
        &[b"petal"],
    );
}
#[test]
fn invalid_name_pattern_is_a_load_error_not_a_selection_miss() {
    for family in ["ARGS_NAMES", "ARGS_POST_NAMES"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {family}:/[/ \"@unconditionalMatch\" \"id:256260,phase:2,pass,log\"\n"
                ))
                .is_err()
        );
    }
}
#[test]
fn combined_name_group_retains_first_seen_grouping_across_sources() {
    check(
        QUERY,
        b"application/x-www-form-urlencoded",
        b"garden_pear=4",
        include_str!(
            "../../../../verification/gaps/T2562-NAME-PATTERN-001/native-shared-group.txt"
        ),
        &[b"garden_pear"],
    );
}
