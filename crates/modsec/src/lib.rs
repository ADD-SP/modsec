//! Native Rust ModSecurity-compatible rule engine.

use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    /// Configured uppercase request method.
    pub method: String,
    /// Configured rule identifier.
    pub id: u16,
    /// Configured intervention status.
    pub status: u16,
}

/// Immutable collection of rules loaded from SecLang text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleSet { rules: Vec<Rule> }

/// Failure to parse or validate a supported ruleset.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadError { message: String }

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.message) }
}
impl std::error::Error for LoadError {}

lalrpop_util::lalrpop_mod!(grammar);

impl RuleSet {
    /// Parse the supported SecLang subset. Unsupported syntax is rejected.
    pub fn parse(source: &str) -> Result<Self, LoadError> {
        grammar::RulesetParser::new().parse(source).map_err(|e| LoadError { message: format!("invalid or unsupported ruleset: {e}") })
    }

    /// Return the configured rules.
    pub fn rules(&self) -> &[Rule] { &self.rules }
}

#[cfg(test)]
mod tests {
    use super::RuleSet;

    #[test]
    fn loads_section_13_ruleset_through_generated_parser() {
        let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"";
        let rules = RuleSet::parse(source).expect("sample ruleset should parse");
        assert_eq!(rules.rules().len(), 1);
        assert_eq!(rules.rules()[0].method, "POST");
        assert_eq!(rules.rules()[0].id, 1001);
        assert_eq!(rules.rules()[0].status, 403);
    }

    #[test]
    fn rejects_unsupported_rule_forms() {
        assert!(RuleSet::parse("SecRuleEngine On\nSecRule REQUEST_URI \"@streq POST\" \"id:1001,phase:1,deny,status:403\"").is_err());
        assert!(RuleSet::parse("SecRuleEngine On\nSecRule REQUEST_METHOD \"@contains POST\" \"id:1001,phase:1,deny,status:403\"").is_err());
    }
}
