use modsec::{Engine, Header, Operator, OperatorError, OperatorRegistry, Outcome, Request};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Debug)]
struct Fruit(Arc<AtomicUsize>);
impl Operator for Fruit {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(value == b"pear" && parameter == b"pear")
    }
}

#[test]
fn text_builtin_reservation_is_case_insensitive_and_extensions_execute() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = OperatorRegistry::new();
    for builtin in [
        "containsWord",
        "CONTAINSWORD",
        "strmatch",
        "STRMATCH",
        "streq",
        "STREQ",
    ] {
        assert!(matches!(
            registry.register(builtin, Fruit(calls.clone())),
            Err(modsec::OperatorRegistrationError::Builtin(_))
        ));
    }
    registry
        .register("FruitLabel", Fruit(calls.clone()))
        .unwrap();
    assert!(matches!(
        registry.register("fruitlabel", Fruit(calls.clone())),
        Err(modsec::OperatorRegistrationError::Duplicate(_))
    ));
    let rules = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@FRUITLABEL pear\" \"id:917001,phase:1,deny,status:403\"\n",
        &registry,
    ).unwrap();
    for (value, denied) in [
        (b"pear".as_slice(), true),
        (b"plum".as_slice(), false),
        (b"pear".as_slice(), true),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if denied {
                Outcome::Deny {
                    status: 403,
                    rule_id: 917001,
                }
            } else {
                Outcome::Continue
            }
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[test]
fn case_insensitive_registry_lookup_and_builtin_text_operators_compile_normally() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = OperatorRegistry::new();
    registry
        .register("FruitNear", Fruit(calls.clone()))
        .unwrap();
    assert!(registry.get("FRUITNEAR").is_some());
    let rules = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:917002,phase:1,pass,nolog\"\nSecRule REQUEST_HEADERS:X-Fruit \"@containsWord pear\" \"id:917003,phase:1,pass,nolog\"\nSecRule REQUEST_HEADERS:X-Fruit \"@StRmAtCh plum\" \"id:917004,phase:1,pass,nolog\"\nSecRule REQUEST_HEADERS:X-Fruit \"@FRUITNEAR pear\" \"id:917005,phase:1,pass,nolog\"\n",
        &registry,
    ).unwrap();
    for (method, value) in [("POST", "pear"), ("GET", "plum"), ("GET", "pear")] {
        let headers = [Header {
            name: b"X-Fruit",
            value: value.as_bytes(),
        }];
        let mut tx = rules.transaction(Request::new(method).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
