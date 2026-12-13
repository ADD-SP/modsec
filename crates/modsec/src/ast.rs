//! Source-aware syntax tree for SecLang.
use crate::source::Span;

/// Parsed rule file in source order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RuleSetAst {
    pub directives: Vec<Directive>,
}
/// One directive and its exact byte range in the source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Directive {
    pub kind: DirectiveKind,
    pub span: Span,
}
/// SecLang directive categories. Unrecognized directives remain available for extensions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DirectiveKind {
    /// A SecRule rule directive.
    SecRule(Rule),
    /// An unconditional SecAction.
    SecAction(ActionList),
    /// Default actions inherited by later rules.
    SecDefaultAction(ActionList),
    /// Marker label.
    SecMarker(Vec<u8>),
    /// Target update directives.
    SecRuleUpdateTargetById {
        rule_ids: Vec<Vec<u8>>,
        remove: bool,
        targets: Vec<Target>,
    },
    /// Action update directives.
    SecRuleUpdateActionById {
        rule_ids: Vec<Vec<u8>>,
        actions: ActionList,
    },
    /// Extension or otherwise unsupported directive, with lossless fields.
    Generic {
        name: Vec<u8>,
        arguments: Vec<AstArgument>,
    },
}
/// SecRule predicate, target list, actions, and chain flag.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    pub targets: Vec<Target>,
    pub operator: Operator,
    pub actions: ActionList,
    pub chain: bool,
}
/// Variable target with optional selector and target negation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    pub negated: bool,
    pub variable: Vec<u8>,
    pub selector: Option<Vec<u8>>,
    pub span: Span,
}
/// Operator name/argument and operator negation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Operator {
    pub negated: bool,
    pub name: Vec<u8>,
    pub argument: Option<Vec<u8>>,
    pub span: Span,
}
/// Ordered rule actions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionList {
    pub actions: Vec<Action>,
    pub span: Span,
}
/// Action name and optional byte value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Action {
    pub name: Vec<u8>,
    pub value: Option<Vec<u8>>,
    pub span: Span,
}
/// One directive argument in both original and decoded forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AstArgument {
    pub raw: Vec<u8>,
    pub cooked: Vec<u8>,
    pub span: Span,
}
