//! SecLang frontend using independent Logos scanners and LALRPOP productions.
//! Parsing does not consult a registry, read resources or create executable code.
use crate::ast::{ActionList, AstArgument, Operator, RuleSetAst, Target};
use crate::error::{EngineError, ErrorKind, Result};
use crate::source::{SourceId, Span};
use lalrpop_util::{ParseError, lalrpop_mod};
mod lexer;
lalrpop_mod!(parser, "/seclang/parser.rs");

#[derive(Debug, Clone)]
struct Field {
    raw: Vec<u8>,
    span: Span,
    quoted: bool,
}
#[derive(Debug, Clone)]
enum Token {
    End,
    Rule,
    Action,
    Default,
    Marker,
    ChangeActions,
    ChangeTargets,
    Directive(Vec<u8>),
    Field(Field),
    Pipe,
    Comma,
    Not,
    Count,
    Name(Vec<u8>),
    Value(Vec<u8>),
    Named(Vec<u8>),
    Pattern(Vec<u8>),
}

type Failure = ParseError<usize, Token, EngineError>;

fn diagnostic(source: SourceId, failure: Failure) -> EngineError {
    let (start, end, message) = match failure {
        ParseError::User { error } => return error,
        ParseError::InvalidToken { location } => (location, location, "invalid token".to_owned()),
        ParseError::UnrecognizedEof { location, expected } => (
            location,
            location,
            format!("incomplete input, expected {}", expected.join(" or ")),
        ),
        ParseError::UnrecognizedToken {
            token: (l, _, r),
            expected,
        } => (
            l,
            r,
            format!("unexpected token, expected {}", expected.join(" or ")),
        ),
        ParseError::ExtraToken { token: (l, _, r) } => (l, r, "extra token".to_owned()),
    };
    EngineError::new(ErrorKind::Parse, message).at(Span::new(source, start, end))
}

impl Field {
    fn bytes(&self) -> &[u8] {
        if self.quoted {
            &self.raw[1..self.raw.len() - 1]
        } else {
            &self.raw
        }
    }

    fn cooked(&self) -> Vec<u8> {
        lexer::unquote(self.bytes())
    }

    fn argument(self) -> AstArgument {
        AstArgument {
            cooked: self.cooked(),
            raw: self.raw,
            span: self.span,
        }
    }

    fn actions(&self) -> Result<ActionList> {
        let actions = parser::ActionsParser::new()
            .parse(self.span.source, lexer::actions(self))
            .map_err(|e| diagnostic(self.span.source, e))?;
        Ok(ActionList {
            actions,
            span: self.span,
        })
    }

    fn targets(&self) -> Result<Vec<Target>> {
        parser::TargetsParser::new()
            .parse(self.span.source, lexer::targets(self))
            .map_err(|e| diagnostic(self.span.source, e))
    }

    fn operator(&self) -> Result<Operator> {
        parser::PredicateParser::new()
            .parse(self.span.source, lexer::operator(self))
            .map_err(|e| diagnostic(self.span.source, e))
    }
}

/// Parse one byte source into an ordered syntax tree with half-open byte spans.
/// The supplied identifier associates all diagnostics with the caller's source map.
pub fn parse(source: SourceId, input: &[u8]) -> Result<RuleSetAst> {
    parser::RulesParser::new()
        .parse(source, lexer::lines(source, input))
        .map_err(|e| diagnostic(source, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::DirectiveKind;
    use crate::compile::{
        ir::{Action, Phase, phase_index},
        lower,
    };

    #[test]
    fn chains_and_actions_survive_line_continuation() {
        let source=b"# Example\nSecRuleEngine On\r\nSeCrUlE REQUEST_HEADERS:X|!REQUEST_HEADERS:Y \"!@streq BAD\" \\\r\n \"id:2,phase:1,t:lowercase,\\\n chain,msg:'one, \\\ntwo',deny,status:410\"\nSecRule TX:key \"@contains y\" \"setvar:'tx.note=x,y'\"";
        let ast = parse(3, source).unwrap();
        let DirectiveKind::SecRule(rule) = &ast.directives[1].kind else {
            panic!("expected rule")
        };
        assert!(rule.chain && rule.operator.negated);
        assert_eq!(rule.targets[0].selector.as_deref(), Some(b"X".as_slice()));
        assert!(rule.targets[1].negated);
        let msg = &rule.actions.actions[4];
        assert_eq!(msg.value.as_deref(), Some(b"one, two".as_slice()));
        assert_eq!(msg.span.source, 3);
        assert_eq!(&source[msg.span.start..msg.span.end], b"msg:'one, \\\ntwo'");
        let plan = lower(&ast).unwrap();
        let first = &plan.rules[0];
        assert_eq!(first.next_in_chain, Some(1));
        assert_eq!(first.id.as_deref(), Some(b"2".as_slice()));
        assert_eq!(&*first.transformations[0], b"lowercase");
        assert!(first.actions.contains(&Action::Status(410)));
        assert_eq!(plan.phases[phase_index(Phase::RequestHeaders)], [0]);
    }

    #[test]
    fn nested_separators_and_binary_data() {
        let ast = parse(
            4,
            b"SecRule \"ARGS:'/x|y/'|&TX\" \"!a\\s\xff\" \"id:7,msg:'binary \xff'\"\n",
        )
        .unwrap();
        let DirectiveKind::SecRule(rule) = &ast.directives[0].kind else {
            panic!("expected rule")
        };
        assert_eq!(rule.targets.len(), 2);
        assert_eq!(
            rule.targets[0].selector.as_deref(),
            Some(b"/x|y/".as_slice())
        );
        assert_eq!(rule.targets[1].variable, b"&TX");
        assert_eq!(rule.operator.name, b"rx");
        assert_eq!(
            rule.operator.argument.as_deref(),
            Some(b"a\\s\xff".as_slice())
        );
        assert_eq!(
            rule.actions.actions[1].value.as_deref(),
            Some(b"binary \xff".as_slice())
        );
    }

    #[test]
    fn syntax_errors_are_located() {
        for input in [
            b"SecRule X".as_slice(),
            b"SecAction \"a,,b\"",
            b"SecRule A| \"@eq 3\"",
            b"SecAction \"id:1",
            b"SecRule |a \"x\"",
            b"SecRule A \"@\"",
        ] {
            let err = parse(5, input).unwrap_err();
            assert!(matches!(err.kind, ErrorKind::Lex | ErrorKind::Parse));
            let span = err.span.unwrap();
            assert_eq!(span.source, 5);
            assert!(span.start <= span.end && span.end <= input.len());
        }
    }
}
