use modsec::{Engine, Header, Request};

const RULES: &str = concat!(
    "SecRuleEngine On\n",
    "SecRule &REQUEST_HEADERS:/^X-Fruit-((Pomelo))$/ \"@ge 0\" \"id:882001,phase:1,pass,log,msg:'pattern-value-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
    "SecRule &REQUEST_HEADERS:x-fruit-pomelo \"@ge 0\" \"id:882002,phase:1,pass,log,msg:'keyed-value-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
    "SecRule &REQUEST_HEADERS_NAMES:/^X-Fruit-((Pomelo))$/ \"@ge 0\" \"id:882003,phase:1,pass,log,msg:'pattern-name-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
    "SecRule &REQUEST_HEADERS_NAMES:x-fruit-pomelo \"@ge 0\" \"id:882004,phase:1,pass,log,msg:'keyed-name-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
);

fn run(rules: &modsec::RuleSet, fields: &[(&[u8], &[u8])]) -> Vec<(u64, String)> {
    let headers: Vec<_> = fields
        .iter()
        .map(|(name, value)| Header { name, value })
        .collect();
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.messages()
        .iter()
        .map(|message| (message.rule_id, message.logdata.clone().unwrap()))
        .collect()
}

type HeaderCase = (
    &'static str,
    &'static [(&'static [u8], &'static [u8])],
    usize,
);

#[test]
fn ordinary_request_header_pattern_counts_physical_occurrences_and_metadata() {
    let cases: &[HeaderCase] = &[
        (
            "positive",
            &[
                (b"X-Fruit-Pomelo", b"PoMeLo"),
                (b"X-Fruit-Quince", b"QUINCE"),
                (b"x-fruit-pomelo", b"KUMQUAT"),
                (b"X-Fruit-Pomelo", b"YUZU"),
                (b"X-Fruit-Other", b"Pomelo"),
            ],
            3,
        ),
        (
            "reverse",
            &[
                (b"X-Fruit-Pomelo", b"YUZU"),
                (b"x-fruit-pomelo", b"KUMQUAT"),
                (b"X-Fruit-Quince", b"QUINCE"),
                (b"X-Fruit-Pomelo", b"PoMeLo"),
                (b"X-Fruit-Other", b"Pomelo"),
            ],
            3,
        ),
        (
            "negative value, name still counts",
            &[
                (b"X-Fruit-Pomelo", b"melon"),
                (b"X-Fruit-Quince", b"apricot"),
                (b"X-Fruit-Other", b"Pomelo"),
            ],
            1,
        ),
        ("absent", &[], 0),
        ("fresh", &[(b"X-Fruit-Other", b"YUZU")], 0),
    ];
    let rules = Engine.load(RULES).unwrap();
    for (label, headers, expected) in cases {
        let observed = run(&rules, headers);
        assert_eq!(
            observed.iter().map(|x| x.0).collect::<Vec<_>>(),
            [882001, 882002, 882003, 882004],
            "{label}"
        );
        assert_eq!(
            observed[0].1,
            format!("{expected};REQUEST_HEADERS:regex(^X-Fruit-((Pomelo))$)"),
            "{label}"
        );
        assert_eq!(
            observed[1].1,
            format!("{expected};REQUEST_HEADERS:x-fruit-pomelo"),
            "{label}"
        );
        assert_eq!(
            observed[2].1,
            format!("{expected};REQUEST_HEADERS_NAMES:regex(^X-Fruit-((Pomelo))$)"),
            "{label}"
        );
        assert_eq!(
            observed[3].1,
            format!("{expected};REQUEST_HEADERS_NAMES:x-fruit-pomelo"),
            "{label}"
        );
    }
}

#[test]
fn plural_header_match_metadata_survives_tx_assignment_for_later_rule() {
    const RULES: &str = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:/^X-Fruit-Kiwi$/ \"@rx .+\" \"id:894001,phase:1,pass,log,msg:'selected',logdata:'%{MATCHED_VAR}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}|%{MATCHED_VARS_NAMES}',setvar:'tx.trace=%{MATCHED_VAR}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}|%{MATCHED_VARS_NAMES}'\"\n",
        "SecAction \"id:894002,phase:2,pass,log,msg:'later',logdata:'%{tx.trace}'\"\n",
    );
    let rules = Engine.load(RULES).unwrap();
    let matched = run_trace(
        &rules,
        &[(b"X-Fruit-Kiwi", b"PEAR"), (b"x-fruit-kiwi", b"PlUm")],
    );
    assert_eq!(
        matched,
        [
            (
                894001,
                "PlUm|REQUEST_HEADERS:x-fruit-kiwi|PEAR|REQUEST_HEADERS:X-Fruit-Kiwi".into()
            ),
            (
                894002,
                "PlUm|REQUEST_HEADERS:x-fruit-kiwi|PEAR|REQUEST_HEADERS:X-Fruit-Kiwi".into()
            ),
        ]
    );
    let nohit = run_trace(&rules, &[(b"X-Fruit-Other", b"X-Fruit-Kiwi")]);
    assert_eq!(nohit, [(894002, String::new())]);

    let fresh = run_trace(&rules, &[(b"X-Fruit-Kiwi", b"APRICOT")]);
    assert_eq!(
        fresh,
        [
            (
                894001,
                "APRICOT|REQUEST_HEADERS:X-Fruit-Kiwi|APRICOT|REQUEST_HEADERS:X-Fruit-Kiwi".into()
            ),
            (
                894002,
                "APRICOT|REQUEST_HEADERS:X-Fruit-Kiwi|APRICOT|REQUEST_HEADERS:X-Fruit-Kiwi".into()
            ),
        ]
    );
}

#[test]
fn ordinary_header_chain_tx_readback_preserves_candidate_pairs() {
    let cases: &[&[(&[u8], &[u8])]] = &[
        &[
            (b"X-Fruit-Rambutan", b"MaNgO"),
            (b"x-fruit-rambutan", b"LiMe"),
        ],
        &[
            (b"x-fruit-rambutan", b"LiMe"),
            (b"X-Fruit-Rambutan", b"MaNgO"),
        ],
        &[(b"X-Fruit-Other", b"X-Fruit-Rambutan")],
        &[(b"X-Fruit-Rambutan", b"PeAr")],
        &[
            (b"X-Fruit-Rambutan", b"MaNgO"),
            (b"X-Fruit-Rambutan", b"LiMe"),
        ],
        &[],
        &[
            (b"X-Fruit-Rambutan", b"MaNgO"),
            (b"x-fruit-rambutan", b"LiMe"),
        ],
        &[
            (b"X-Fruit-Rambutan", b""),
            (b"x-fruit-rambutan", b"pEaR"),
            (b"X-Fruit-Rambutan", b""),
        ],
    ];
    for (source, expected, variant) in [
        (
            include_str!("../../../../verification/gaps/T-2475-chain/rules.conf"),
            include_str!("../../../../verification/gaps/T-2475-chain/native.stdout"),
            false,
        ),
        (
            include_str!("../../../../verification/gaps/T-2475-chain/variant.conf"),
            include_str!("../../../../verification/gaps/T-2475-chain/native-variant.stdout"),
            true,
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut observed = String::new();
        for (row, fields) in cases.iter().enumerate() {
            let method: &[u8] = if row == 6 { b"POST" } else { b"GET" };
            let owned: Vec<_> = fields
                .iter()
                .map(|(name, value)| {
                    let name = String::from_utf8_lossy(name);
                    let name = if variant {
                        name.replace("Rambutan", "Papaya")
                            .replace("rambutan", "papaya")
                    } else {
                        name.into_owned()
                    };
                    (name.into_bytes(), *value)
                })
                .collect();
            let fields: Vec<_> = owned
                .iter()
                .map(|(name, value)| (name.as_slice(), *value))
                .collect();
            for (id, data) in run_trace_method(&rules, &fields, method) {
                let phase = match id {
                    947304 | 947404 => 1,
                    947310 | 947410 => 2,
                    947311 | 947411 => 5,
                    _ => panic!("unexpected rule {id}"),
                };
                observed.push_str(&format!("OBS|{row}|{phase}|{id}|{data}\n"));
            }
        }
        print!("{observed}");
        assert_eq!(observed, expected);
    }
}

fn run_trace(rules: &modsec::RuleSet, fields: &[(&[u8], &[u8])]) -> Vec<(u64, String)> {
    run_trace_method(rules, fields, b"GET")
}

fn run_trace_method(
    rules: &modsec::RuleSet,
    fields: &[(&[u8], &[u8])],
    method: &[u8],
) -> Vec<(u64, String)> {
    let headers: Vec<_> = fields
        .iter()
        .map(|(name, value)| Header { name, value })
        .collect();
    let response = [Header {
        name: b"X-Fruit-Reply",
        value: b"nectarine",
    }];
    let request = Request::with_uri(method, b"/fruit-conformance")
        .with_protocol(b"HTTP/1.1")
        .with_headers(&headers)
        .with_request_body(b"")
        .with_remote_addr(b"127.0.0.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"127.0.0.1")
        .with_server_port(b"80")
        .with_response_status(200)
        .with_response_protocol(b"HTTP/1.1")
        .with_response_headers(&response)
        .with_response_body(b"");
    let mut tx = rules.transaction(request);
    tx.process_connection().unwrap();
    let mut messages = Vec::new();
    macro_rules! process_phase {
        ($phase:expr) => {{
            $phase.unwrap();
            messages.extend(
                tx.messages()[messages.len()..]
                    .iter()
                    .map(|m| (m.rule_id, m.logdata.clone().unwrap_or_default())),
            );
        }};
    }
    process_phase!(tx.process_request_headers());
    process_phase!(tx.process_request_body());
    process_phase!(tx.process_response_headers());
    process_phase!(tx.process_response_body());
    process_phase!(tx.process_logging());
    messages
}
