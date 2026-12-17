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
