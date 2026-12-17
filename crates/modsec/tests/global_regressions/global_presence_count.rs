//! Real-rule count behavior from the local ModSecurity 3.0.17 paired fixture.
use modsec::{Engine, Outcome, Request};

const RULES: &str =
    include_str!("../../../../verification/gaps/evidence/global-presence-count/native/rules.conf");
const URIS: &str =
    include_str!("../../../../verification/gaps/evidence/global-presence-count/native/uris.txt");
const NEGATIVE: &str = include_str!(
    "../../../../verification/gaps/evidence/global-presence-count/native/negative.conf"
);

#[test]
fn paired_literal_global_member_counts_and_controls() {
    let rules = Engine.load(RULES).expect("the paired positive input loads");
    let expected: [&[u64]; 14] = [
        &[154010, 154030, 154040, 154050, 154070],
        &[
            154010, 154020, 154031, 154041, 154050, 154060, 154063, 154070,
        ],
        &[154011, 154031, 154041, 154050, 154060, 154063, 154070],
        &[
            154011, 154021, 154031, 154041, 154050, 154061, 154063, 154070,
        ],
        &[154011, 154031, 154041, 154050, 154061, 154063, 154070],
        &[154011, 154022, 154030, 154041, 154050, 154063, 154070],
        &[154010, 154022, 154030, 154041, 154050, 154063, 154070],
        &[154010, 154030, 154041, 154050, 154063, 154070],
        &[
            154010, 154023, 154030, 154041, 154051, 154063, 154064, 154070,
        ],
        &[154010, 154030, 154041, 154051, 154063, 154064, 154070],
        &[154010, 154030, 154040, 154050, 154070],
        &[154010, 154030, 154041, 154051, 154063, 154064, 154070],
        &[
            154010, 154024, 154031, 154041, 154051, 154062, 154063, 154064, 154070,
        ],
        &[
            154011, 154031, 154041, 154051, 154062, 154063, 154064, 154070,
        ],
    ];
    let uris: Vec<_> = URIS
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(uris.len(), expected.len());
    for (uri, expected_ids) in uris.into_iter().zip(expected) {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(ids, expected_ids, "{uri}");
    }
}

#[test]
fn paired_malformed_initcol_has_typed_load_error() {
    let error = Engine
        .load(NEGATIVE)
        .expect_err("malformed initcol is rejected");
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
}

#[test]
fn dot_spelling_reads_literal_global_member_count() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:154100,phase:1,pass,nolog,initcol:global=dot-fruit\"\n",
            "SecRule &GLOBAL.label \"@eq 0\" \"id:154101,phase:1,pass,log,msg:'dot absent'\"\n",
            "SecRule REQUEST_URI \"@streq /set\" \"id:154102,phase:1,pass,nolog,setvar:GLOBAL.label=apple\"\n",
            "SecRule &GLOBAL.label \"@eq 1\" \"id:154103,phase:1,pass,log,msg:'dot present'\"\n",
        ))
        .expect("dot selector rule loads");
    for (uri, ids) in [
        ("/unset", vec![154101]),
        ("/set", vec![154101, 154103]),
        // The reused ruleset retains GLOBAL across transactions; this is a
        // presence check after the preceding transaction's literal write.
        ("/unset", vec![154103]),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            ids
        );
    }
}
