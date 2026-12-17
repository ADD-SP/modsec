use modsec::{
    Action, ActionContext, ActionError, Engine, EngineConfig, Outcome, Request, Variable,
    VariableError,
};
use std::{
    error::Error,
    fmt, fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
struct Fruit;
#[derive(Debug)]
struct Mark;
#[derive(Debug)]
struct Later;
impl Action for Later {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label("later");
        Ok(())
    }
}
impl Action for Mark {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label("matched");
        Ok(())
    }
}
#[derive(Debug, PartialEq, Eq)]
struct FruitFailure;
impl fmt::Display for FruitFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fruit unavailable")
    }
}
impl Error for FruitFailure {}
impl Variable for Fruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &Request<'_>,
    ) -> Result<Option<Vec<modsec::CustomVariableValue>>, VariableError> {
        // Custom providers receive the complete selector, including the
        // existing collection-key syntax after `:`.
        if selector != b"FRUIT:key" {
            return Ok(None);
        }
        match request.method() {
            b"ERR" => Err(VariableError::new(FruitFailure)),
            b"EMPTY" => Ok(Some(vec![])),
            b"GET" => Ok(Some(vec![modsec::CustomVariableValue {
                key: Some(b"key".to_vec()),
                value: b"pear".to_vec(),
            }])),
            _ => Ok(None),
        }
    }
}

fn rules() -> modsec::RuleSet {
    let mut config = EngineConfig::new();
    config.variables_mut().register("fruit", Fruit).unwrap();
    config.actions_mut().register("mark", Mark).unwrap();
    config.actions_mut().register("later", Later).unwrap();
    Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT:key \"@streq pear\" \"id:1,phase:1,mark,pass\"\nSecAction \"id:2,phase:1,later,pass\"",
        &config,
    ).unwrap()
}

fn file_rules() -> (PathBuf, modsec::RuleSet) {
    let root = std::env::temp_dir().join(format!(
        "modsec-fallible-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("child.conf"),
        "SecRule FRUIT:key \"@streq pear\" \"id:3,phase:1,mark,pass\"\nSecAction \"id:4,phase:1,later,pass\"\n",
    )
    .unwrap();
    fs::write(
        root.join("main.conf"),
        "SecRuleEngine On\nInclude child.conf\n",
    )
    .unwrap();
    let mut config = EngineConfig::new();
    config.variables_mut().register("fruit", Fruit).unwrap();
    config.actions_mut().register("mark", Mark).unwrap();
    config.actions_mut().register("later", Later).unwrap();
    let loaded = Engine
        .load_file_with_config(root.join("main.conf"), &config)
        .unwrap();
    (root, loaded)
}

#[test]
fn fallible_request_provider_distinguishes_empty_missing_and_error() {
    let rules = rules();
    let mut success = rules.transaction(Request::new("GET"));
    assert_eq!(
        success.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(success.labels(), ["matched", "later"]);
    let mut empty = rules.transaction(Request::new("EMPTY"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.labels(), ["later"]);
    let mut missing = rules.transaction(Request::new("OTHER"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(missing.labels(), ["later"]);
    let mut failed = rules.transaction(Request::new("ERR"));
    let err = failed.process_request_headers().unwrap_err();
    let modsec::TransactionError::Variable(provider) = err else {
        panic!("unexpected error variant")
    };
    assert!(
        provider
            .source()
            .is_some_and(|source| source.downcast_ref::<FruitFailure>().is_some())
    );
    assert!(failed.labels().is_empty());
    let mut later = rules.transaction(Request::new("GET"));
    assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(later.labels(), ["matched", "later"]);
}

#[test]
fn provider_is_used_for_include_loaded_rules_and_scoped_threads() {
    let (root, rules) = file_rules();
    std::thread::scope(|scope| {
        let handles: Vec<_> = ["GET", "EMPTY", "OTHER", "ERR"]
            .into_iter()
            .map(|method| {
                let rules = &rules;
                scope.spawn(move || {
                    let mut tx = rules.transaction(Request::new(method));
                    let result = tx.process_request_headers();
                    if method == "ERR" {
                        let modsec::TransactionError::Variable(error) = result.unwrap_err() else {
                            panic!("wrong error")
                        };
                        assert!(
                            error.source().is_some_and(|source| source
                                .downcast_ref::<FruitFailure>()
                                .is_some())
                        );
                    } else {
                        assert_eq!(result.unwrap(), Outcome::Continue);
                        let expected: &[&str] = if method == "GET" {
                            &["matched", "later"]
                        } else {
                            &["later"]
                        };
                        assert_eq!(tx.labels(), expected);
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
    });
    fs::remove_dir_all(root).unwrap();
}
