use modsec::{Engine, Outcome, Request};

#[test]
fn bare_query_singular_context_and_candidate_effects() {
    // Native 3.0.17: bare collections retain the final successful physical
    // name-group candidate; literal-key lookup retains the first. The separate
    // keyed effect-order gap is deliberately left unchanged.
    let cases: &[(&str, &[(&str, &str)])] = &[
        (
            "/garden?a=rose&b=rosemary",
            &[("a", "rose"), ("b", "rosemary")],
        ),
        (
            "/garden?b=rosemary&a=rose",
            &[("b", "rosemary"), ("a", "rose")],
        ),
        (
            "/garden?a=rose&a=rosemary",
            &[("a", "rose"), ("a", "rosemary")],
        ),
        (
            "/garden?a=rosemary&a=rose",
            &[("a", "rosemary"), ("a", "rose")],
        ),
        (
            "/garden?a=plum&b=rose&c=rosemary",
            &[("b", "rose"), ("c", "rosemary")],
        ),
        ("/garden?a=rose&b=plum", &[("a", "rose")]),
        ("/garden?a=plum&b=rose", &[("b", "rose")]),
        ("/garden?a=rose&a=plum", &[("a", "rose")]),
        ("/garden?a=plum&a=rose", &[("a", "rose")]),
        ("/garden?a=rose&a=rose", &[("a", "rose"), ("a", "rose")]),
        (
            "/garden?fern=plum&oak=rose&fern=rosebud",
            &[("fern", "rosebud"), ("oak", "rose")],
        ),
        ("/garden?a=plum", &[]),
        ("/garden", &[]),
        ("/garden?a=&b=rose", &[("b", "rose")]),
        (
            "/garden?fern=rose&oak=rosemary&fern=rosebud",
            &[("fern", "rose"), ("fern", "rosebud"), ("oak", "rosemary")],
        ),
    ];
    for target in ["ARGS", "ARGS:a"] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains rose\" \"id:260601,phase:1,pass,log,t:none,msg:garden,logdata:'direct=%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}',setvar:TX.n=+1,setvar:'TX.path=%{{TX.path}}/%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}'\"\nSecAction \"id:260602,phase:1,pass,log,msg:readback,logdata:'n=%{{TX.n}};path=%{{TX.path}}'\"\n")).unwrap();
        for (uri, matches) in cases {
            let mut expected = matches.to_vec();
            if target == "ARGS:a" {
                expected.retain(|(name, _)| *name == "a");
                // The keyed TX replay discrepancy is independently retained as
                // ARGS-KEYED-TX-ORDER-001; this singular-context fix leaves those
                // existing effects untouched.
            }
            let family = target.split(':').next().unwrap();
            let path: String = expected
                .iter()
                .map(|(name, value)| format!("/{family}:{name}:{value}"))
                .collect();
            let readback = if expected.is_empty() {
                "n=;path=".to_owned()
            } else {
                format!("n={};path={path}", expected.len())
            };
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().len(),
                usize::from(!expected.is_empty()) + 1,
                "{target} {uri}"
            );
            let singular = if target == "ARGS:a" {
                expected.first()
            } else {
                expected.last()
            };
            if let Some((name, value)) = singular {
                assert_eq!(
                    tx.messages()[0].logdata.as_deref(),
                    Some(format!("direct={family}:{name}:{value}").as_str()),
                    "{target} {uri}"
                );
            }
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some(readback.as_str()),
                "{target} {uri}"
            );
            assert_eq!(
                tx.tx_get("TX.path").unwrap(),
                if expected.is_empty() {
                    None
                } else {
                    Some(path.as_bytes())
                }
            );
            let count = tx.messages().len();
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), count);
        }
    }
}
