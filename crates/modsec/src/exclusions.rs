//! Typed rule exclusion and update directives.
//!
//! This module applies already parsed directives to rule metadata and targets. It deliberately
//! does not implement SecLang lexing; regex matching is supplied by the caller.
use crate::{ast::Target as AstTarget, compile::ir};
use std::ops::RangeInclusive;

/// Selector used to find rules for an exception directive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Selector {
    /// Match configured numeric rule identifiers.
    Id(Vec<RangeInclusive<u32>>),
    /// Match a tag using caller-supplied ModSecurity-compatible regex semantics.
    Tag(Vec<u8>),
    /// Match a message using caller-supplied ModSecurity-compatible regex semantics.
    Message(Vec<u8>),
}

/// Parsed, typed exception or update directive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Directive {
    /// Remove matching rules from the active ruleset.
    Remove(Selector),
    /// Append targets or subtract targets on matching rules.
    UpdateTargets {
        selector: Selector,
        remove: bool,
        targets: Vec<TargetSpec>,
    },
    /// Replace matching actions with this ordered action sequence.
    UpdateActions {
        selector: Selector,
        actions: Vec<crate::ast::Action>,
    },
}

/// Target modification in source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetSpec {
    pub variable: Vec<u8>,
    pub key: Option<Vec<u8>>,
    pub excluded: bool,
}

/// Error parsing an exclusion directive's argument bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError(pub String);
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ParseError {}

/// Parse space/comma-separated IDs and inclusive ranges. IDs are non-negative decimal u32s.
pub fn parse_ids(input: &[u8]) -> Result<Vec<RangeInclusive<u32>>, ParseError> {
    let text =
        std::str::from_utf8(input).map_err(|_| ParseError("rule IDs must be ASCII".into()))?;
    let mut out = Vec::new();
    for item in text
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty())
    {
        let mut pieces = item.split('-');
        let first = pieces
            .next()
            .unwrap_or_default()
            .parse::<u32>()
            .map_err(|_| ParseError(format!("invalid rule ID or range: {item}")))?;
        let range = if let Some(last) = pieces.next() {
            let last = last
                .parse::<u32>()
                .map_err(|_| ParseError(format!("invalid rule ID range: {item}")))?;
            if pieces.next().is_some() || first > last {
                return Err(ParseError(format!("invalid rule ID range: {item}")));
            }
            first..=last
        } else {
            first..=first
        };
        out.push(range);
    }
    if out.is_empty() {
        return Err(ParseError("at least one rule ID is required".into()));
    }
    Ok(out)
}

/// Parse target bytes in the grammar's existing AST representation (`!VARIABLE:selector`).
pub fn targets_from_ast(targets: &[AstTarget]) -> Vec<TargetSpec> {
    targets
        .iter()
        .map(|t| TargetSpec {
            variable: t.variable.clone(),
            key: t.selector.clone(),
            excluded: t.negated,
        })
        .collect()
}

/// Return whether rule metadata satisfies a selector. `regex_match` handles tag/message syntax.
pub fn matches(
    selector: &Selector,
    id: Option<u32>,
    tags: &[Vec<u8>],
    message: Option<&[u8]>,
    regex_match: &impl Fn(&[u8], &[u8]) -> bool,
) -> bool {
    match selector {
        Selector::Id(ranges) => id.is_some_and(|n| ranges.iter().any(|range| range.contains(&n))),
        Selector::Tag(pattern) => tags.iter().any(|tag| regex_match(pattern, tag)),
        Selector::Message(pattern) => message.is_some_and(|msg| regex_match(pattern, msg)),
    }
}

/// Apply target updates in directive order to a compiled rule's ordered targets.
pub fn apply_targets(
    rule: &mut ir::Rule,
    selector_matches: bool,
    remove: bool,
    specs: &[TargetSpec],
) {
    if !selector_matches {
        return;
    }
    for spec in specs {
        if remove {
            rule.targets.retain(|t| {
                !(t.variable.as_ref() == spec.variable && t.key.as_deref() == spec.key.as_deref())
            });
        } else {
            rule.targets.push(ir::Target {
                variable: spec.variable.clone().into(),
                key: spec.key.clone().map(Into::into),
                excluded: spec.excluded,
            });
        }
    }
}

/// Apply a transaction-scoped `ctl:ruleRemoveById` selector; only matching rule IDs are removed.
#[must_use]
pub fn transaction_removes(selectors: &[Vec<RangeInclusive<u32>>], id: Option<u32>) -> bool {
    id.is_some_and(|n| selectors.iter().flatten().any(|range| range.contains(&n)))
}

/// Apply ordered action replacement to the parsed rule AST for a matching static ID.
pub fn apply_actions(
    rule: &mut crate::ast::Rule,
    selector_matches: bool,
    actions: &[crate::ast::Action],
) {
    if selector_matches {
        rule.actions.actions = actions.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_ids_ranges_and_rejects_bad_boundaries() {
        assert_eq!(parse_ids(b"1, 4-8").unwrap(), vec![1..=1, 4..=8]);
        assert!(parse_ids(b"8-4").is_err());
        assert!(parse_ids(b"4294967296").is_err());
        assert!(parse_ids(b" ").is_err());
    }
    #[test]
    fn selectors_and_transaction_control_match_ranges() {
        let s = Selector::Id(parse_ids(b"10-12").unwrap());
        assert!(matches(&s, Some(11), &[], None, &|_, _| false));
        assert!(!matches(&s, Some(13), &[], None, &|_, _| false));
        assert!(transaction_removes(&[parse_ids(b"7-9").unwrap()], Some(8)));
        assert!(!transaction_removes(&[parse_ids(b"7-9").unwrap()], None));
    }
    #[test]
    fn regex_delegation_and_negative_target_are_preserved() {
        let s = Selector::Tag(b"tag.*".to_vec());
        assert!(matches(&s, None, &[b"tag-x".to_vec()], None, &|p, v| p
            == b"tag.*"
            && v == b"tag-x"));
        let t = TargetSpec {
            variable: b"ARGS".to_vec(),
            key: Some(b"foo".to_vec()),
            excluded: true,
        };
        let mut rule = ir::Rule {
            ordinal: 0,
            id: None,
            phase: ir::Phase::Uri,
            targets: vec![],
            operator: ir::OperatorCall {
                name: vec![].into(),
                argument: vec![].into(),
                negated: false,
            },
            transformations: vec![],
            actions: vec![],
            next_in_chain: None,
        };
        apply_targets(&mut rule, true, false, &[t]);
        assert!(rule.targets[0].excluded);
        apply_targets(
            &mut rule,
            true,
            true,
            &[TargetSpec {
                variable: b"ARGS".to_vec(),
                key: Some(b"foo".to_vec()),
                excluded: false,
            }],
        );
        assert!(rule.targets.is_empty());
    }
}
