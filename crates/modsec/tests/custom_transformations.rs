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

#[derive(Debug)]
struct TypedTransform;
#[derive(Debug)]
struct ProviderCause(&'static str);
#[derive(Debug)]
struct OtherProviderCause(&'static str);
impl std::fmt::Display for OtherProviderCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for OtherProviderCause {}
impl std::fmt::Display for ProviderCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for ProviderCause {}
impl modsec::CustomTransformation for TypedTransform {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        unreachable!("typed hook is used")
    }
    fn try_transform(&self, input: &[u8]) -> Result<Vec<u8>, modsec::TransformationFailure> {
        if input == b"FAIL" {
            Err(modsec::TransformationFailure::new(ProviderCause(
                "typed transform fault",
            )))
        } else {
            Ok(input.to_ascii_lowercase())
        }
    }
}

#[test]
fn typed_transformation_failure_is_downcastable_and_success_and_miss_work() {
    use std::error::Error;
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("typed", TypedTransform)
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq deny\" \"id:87004,phase:1,deny,status:403,t:typed\"", &config).unwrap();
    for (method, expected_deny) in [("DENY", true), ("GET", false)] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { .. }),
            expected_deny
        );
    }
    let mut tx = rules.transaction(Request::new("FAIL"));
    let error = tx.process_request_headers().unwrap_err();
    assert_eq!(
        error.to_string(),
        "custom transformation failed: typed transform fault"
    );
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<modsec::TransformationFailure>()
            .unwrap()
            .source()
            .unwrap()
            .downcast_ref::<ProviderCause>()
            .is_some()
    );

    // A failed transaction must not poison a later transaction using the same
    // immutable ruleset. The new request takes the normal transformation/miss path.
    let mut fresh_tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        fresh_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[derive(Debug)]
struct OtherTypedTransform;
impl modsec::CustomTransformation for OtherTypedTransform {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        unreachable!("typed hook is used")
    }
    fn try_transform(&self, _: &[u8]) -> Result<Vec<u8>, modsec::TransformationFailure> {
        Err(modsec::TransformationFailure::new(OtherProviderCause(
            "other typed fault",
        )))
    }
}

#[derive(Debug)]
struct Marker(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl modsec::Action for Marker {
    fn execute(&self, _: &mut modsec::ActionContext<'_>) -> Result<(), modsec::ActionError> {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn typed_failure_preserves_distinct_provider_type_and_skips_later_actions() {
    use std::error::Error;
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("other", OtherTypedTransform)
        .unwrap();
    let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    config
        .actions_mut()
        .register("after_failure", Marker(called.clone()))
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:87006,phase:1,pass,t:other,after_failure\"", &config
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let err = tx.process_request_headers().unwrap_err();
    let source = err
        .source()
        .unwrap()
        .downcast_ref::<modsec::TransformationFailure>()
        .unwrap();
    assert!(
        source
            .source()
            .unwrap()
            .downcast_ref::<OtherProviderCause>()
            .is_some()
    );
    assert!(!called.load(std::sync::atomic::Ordering::SeqCst));
}
