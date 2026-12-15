use modsec::{Engine, EngineConfig, Outcome, Request, Variable};

#[derive(Debug)]
struct Fruit;

impl Variable for Fruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }

    fn try_resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &Request<'_>,
    ) -> Result<Option<Vec<modsec::CustomVariableValue>>, modsec::VariableError> {
        if selector != b"FRUIT" {
            return Ok(None);
        }
        let values = match request.method() {
            b"GET" => vec![
                modsec::CustomVariableValue {
                    key: Some(vec![0xff]),
                    value: vec![0x80],
                },
                modsec::CustomVariableValue {
                    key: Some(vec![0xff]),
                    value: vec![0x80],
                },
            ],
            b"EMPTY" => vec![],
            b"ONE" => vec![modsec::CustomVariableValue {
                key: None,
                value: vec![0],
            }],
            _ => return Ok(None),
        };
        Ok(Some(values))
    }
}

fn rules() -> modsec::RuleSet {
    let mut config = EngineConfig::new();
    config.variables_mut().register("fruit", Fruit).unwrap();
    Engine.load_with_config(
        "SecRuleEngine On\nSecRule &FRUIT \"@eq 2\" \"id:1,phase:1,deny,status:418\"\nSecRule &FRUIT \"@eq 0\" \"id:2,phase:1,pass\"",
        &config,
    ).unwrap()
}

#[test]
fn custom_collection_count_counts_provider_values_without_text_decoding() {
    let rules = rules();
    for (method, expected) in [
        (
            "GET",
            Outcome::Deny {
                status: 418,
                rule_id: 1,
            },
        ),
        ("EMPTY", Outcome::Continue),
        ("ONE", Outcome::Continue),
        ("MISS", Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), expected, "{method}");
    }
}
