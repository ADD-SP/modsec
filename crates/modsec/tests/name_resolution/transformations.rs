use modsec::{
    CustomTransformation, Engine, EngineConfig, Request, TransformationError,
    TransformationRegistrationError, TransformationRegistry, apply_prepared,
    apply_prepared_sequence,
};

#[derive(Debug)]
struct Prefix;
impl CustomTransformation for Prefix {
    fn transform(&self, input: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Ok([b"x:".as_slice(), input].concat())
    }
}

#[test]
fn registry_names_are_ascii_case_insensitive_and_none_is_builtin() {
    let mut registry = TransformationRegistry::new();
    registry.register("FrUiT_1", Prefix).unwrap();
    assert!(matches!(
        registry.register("fruit_1", Prefix),
        Err(TransformationRegistrationError::Duplicate(_))
    ));
    assert!(matches!(
        registry.register("NoNe", Prefix),
        Err(TransformationRegistrationError::Builtin(_))
    ));
    assert_eq!(
        apply_prepared(b"pear", &registry.prepare("FRUIT_1").unwrap()).unwrap(),
        b"x:pear"
    );
    assert_eq!(
        apply_prepared(b"pear", &registry.prepare("nOnE").unwrap()).unwrap(),
        b"pear"
    );
    assert!(registry.prepare("").is_err());
    assert!(registry.prepare("missing").is_err());
    let reset = registry.prepare("NONE").unwrap();
    let lower = registry.prepare("lowercase").unwrap();
    assert_eq!(
        apply_prepared_sequence(
            b"PEAR",
            &[lower.clone(), reset, registry.prepare("FRUIT_1").unwrap()],
            None
        )
        .unwrap()
        .as_ref(),
        b"x:PEAR"
    );
    assert!(
        std::borrow::Cow::Borrowed(b"PEAR" as &[u8])
            == apply_prepared_sequence(b"PEAR", &[registry.prepare("NoNe").unwrap()], None)
                .unwrap()
    );
}

#[test]
fn sec_language_rule_and_update_reset_controls_remain_ordered() {
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("fruit", Prefix)
        .unwrap();
    let engine = Engine;
    let rules = engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq x:GET\" \"id:99101,phase:1,deny,status:451,t:fruit\"\n",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 451,
            rule_id: 99101
        }
    );
    assert!(
        engine
            .load_with_config(
                "SecRuleEngine On\nSecDefaultAction \"phase:1,pass\" \"t:NoNe\"\n",
                &config
            )
            .is_err()
    );
}
