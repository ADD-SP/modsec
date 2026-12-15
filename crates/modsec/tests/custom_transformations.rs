use modsec::{Engine, EngineConfig, Outcome, Request, TransformationError};

#[derive(Debug)]
struct Fruit;
impl modsec::CustomTransformation for Fruit {
    fn transform(&self, input: &[u8]) -> Result<Vec<u8>, TransformationError> {
        let mut out = b"fruit:".to_vec();
        out.extend_from_slice(input);
        Ok(out)
    }
}

#[test]
fn registered_transformation_is_compiled_and_evaluated_in_ordinary_rule() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq fruit:fuji\" \"id:87001,phase:1,deny,status:403,t:lowercase,t:fruit\"\n";
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("fruit", Fruit)
        .unwrap();
    let rules = Engine.load_with_config(source, &config).unwrap();
    let mut tx = rules.transaction(Request::new("FUJI"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 87001
        }
    );

    // The configured registry is scoped to compilation, not the Engine or later loads.
    assert!(Engine.load(source).is_err());
    assert!(
        Engine
            .load_with_config(
                "SecRule REQUEST_METHOD \"@streq x\" \"id:87002,phase:1,pass,t:missing\"",
                &config
            )
            .is_err()
    );
}

#[derive(Debug)]
struct Broken;
impl modsec::CustomTransformation for Broken {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Err(TransformationError("fruit failure".into()))
    }
}

#[test]
fn custom_transformation_errors_propagate_at_evaluation() {
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("broken", Broken)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:87003,phase:1,pass,t:broken\"", &config
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Transformation(_))
    ));
}
