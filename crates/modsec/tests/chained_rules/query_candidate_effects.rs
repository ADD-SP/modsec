use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_query_chain_candidate_effects() {
    let cases = [
        (
            "starter",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "starter",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "starter",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "later_miss",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
    ];
    for body_access in [false, true] {
        for fixture in ["starter", "middle", "later_miss"] {
            let source = match fixture {
                "starter" => include_str!("query_candidate_effects/starter.conf"),
                "middle" => include_str!("query_candidate_effects/middle.conf"),
                _ => include_str!("query_candidate_effects/later_miss.conf"),
            };
            let source = if body_access {
                source.replace("SecRequestBodyAccess Off", "SecRequestBodyAccess On")
            } else {
                source.to_string()
            };
            let rules = Engine.load(&source).unwrap();
            for &(name, uri, expected, chain) in &cases {
                if name != fixture {
                    continue;
                }
                let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let after = tx.messages().iter().find(|m| m.rule_id == 207902).unwrap();
                assert_eq!(after.logdata.as_deref(), Some(expected), "{fixture} {uri}");
                assert_eq!(
                    tx.messages().iter().filter(|m| m.rule_id == 207901).count(),
                    usize::from(chain),
                    "{fixture} {uri}"
                );
                for field in expected.split(';') {
                    let (key, value) = field.split_once('=').unwrap();
                    let key = if key == "capture" { "1" } else { key };
                    let actual = tx.tx_get(key).unwrap().unwrap_or_default();
                    assert_eq!(actual, value.as_bytes(), "{fixture} {uri} {key}");
                }
                let retained = tx.messages().to_vec();
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(&tx.messages()[..retained.len()], retained.as_slice());
                assert_eq!(
                    tx.messages().iter().filter(|m| m.rule_id == 207903).count(),
                    usize::from(body_access)
                );
                if body_access {
                    assert_eq!(
                        tx.messages().last().unwrap().logdata.as_deref(),
                        Some(expected)
                    );
                }
            }
        }
    }
}

#[test]
fn ordinary_query_chain_rejects_invalid_rule_source() {
    let error = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_GET:fruit \"@rx [\" \"id:207904,phase:1,pass,chain\"\nSecRule TX.hits \"@eq 2\" \"pass\"\n",
        )
        .expect_err("malformed regular expression must be rejected during load");
    assert!(!error.to_string().is_empty());
}
