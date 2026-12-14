//! Generated syntax-only parser for SecLang startup statements.
//!
//! The returned fields borrow the logical statement. This layer recognizes
//! statement boundaries only; semantic validation and rule compilation belong
//! to the compiler.

use std::{error::Error, fmt, ops::Range};

/// A syntactically complete `SecRule` statement with byte spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecRule<'a> {
    /// Target-list payload without surrounding whitespace.
    pub targets: &'a str,
    /// Quoted operator spelling, including its quote delimiters.
    pub operator: &'a str,
    /// Quoted action-list spelling, including its quote delimiters.
    pub actions: &'a str,
    /// Byte range of the statement in the logical line.
    pub span: Range<usize>,
}

/// A syntactically complete `SecAction` statement with its quoted actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecAction<'a> {
    /// Quoted action-list spelling, including its quote delimiters.
    pub actions: &'a str,
    /// Byte range of the statement in the logical line.
    pub span: Range<usize>,
}

/// Failure to parse a statement, reported at a byte offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset at which parsing failed.
    pub offset: usize,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid SecRule statement at byte {}", self.offset)
    }
}
impl Error for ParseError {}

peg::parser! {
    grammar statement() for str {
        rule ws() = [' ' | '\t' | '\r' | '\n']+
        rule quoted() = "\"" (!"\"" "\\" [_] / !"\"" [_])* "\""
        pub rule sec_rule() -> (usize, usize, usize, usize, usize, usize) =
            ws0:position!() "SecRule" ws() t0:position!()
            (!ws() [_])+ t1:position!() ws() o0:position!() quoted() o1:position!()
            ws() a0:position!() quoted() a1:position!() ws0:position!() ![_]
            { (t0, t1, o0, o1, a0, a1) }
        pub rule sec_action() -> (usize, usize) =
            ws0() "SecAction" ws() a0:position!() quoted() a1:position!() ws0() ![_]
            { (a0, a1) }
        rule ws0() = [' ' | '\t' | '\r' | '\n']*
    }
}

/// Parse one generated-lexer logical line as a `SecAction` statement.
pub fn parse_action(source: &str) -> Result<SecAction<'_>, ParseError> {
    let (start, end) = statement::sec_action(source).map_err(|e| ParseError {
        offset: source
            .split_inclusive('\n')
            .take(e.location.line.saturating_sub(1))
            .map(str::len)
            .sum::<usize>()
            + e.location.column.saturating_sub(1),
    })?;
    Ok(SecAction {
        actions: &source[start..end],
        span: 0..source.len(),
    })
}

/// Parse one generated-lexer logical line as a `SecRule` statement.
pub fn parse(source: &str) -> Result<SecRule<'_>, ParseError> {
    let (ts, te, os, oe, as_, ae) = statement::sec_rule(source).map_err(|e| ParseError {
        offset: source
            .split_inclusive('\n')
            .take(e.location.line.saturating_sub(1))
            .map(str::len)
            .sum::<usize>()
            + e.location.column.saturating_sub(1),
    })?;
    Ok(SecRule {
        targets: source[ts..te].trim(),
        operator: &source[os..oe],
        actions: &source[as_..ae],
        span: 0..source.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_crs_startup_statement_shapes() {
        for input in [
            r#"SecRule REQUEST_URI "@streq /" "id:900990,phase:1,pass,nolog""#,
            r#"SecRule &TX:blocking_paranoia_level "@eq 1" "id:901120,phase:2,pass,nolog""#,
            r#"SecRule &TX:detection_paranoia_level "@eq 1" "id:901125,phase:2,pass,nolog""#,
        ] {
            let parsed = parse(input).unwrap();
            assert!(input[parsed.span].starts_with("SecRule"));
            assert!(parsed.targets.starts_with('&') || parsed.targets == "REQUEST_URI");
            assert!(parsed.operator.starts_with('"'));
            assert!(parsed.actions.contains("id:"));
        }
    }

    #[test]
    fn parses_unmodified_secaction_startup_form() {
        let input = r#"SecAction "id:900990,phase:1,pass,nolog""#;
        let parsed = parse_action(input).unwrap();
        assert_eq!(parsed.actions, r#""id:900990,phase:1,pass,nolog""#);
        assert_eq!(&input[parsed.span], input);
        assert!(parse(input).is_err());
    }

    #[test]
    fn malformed_and_trailing_syntax_is_rejected() {
        for input in [
            "SecRule",
            "SecRule ARGS @rx x",
            "SecRule ARGS \"@rx x",
            "SecRule ARGS \"@rx x\" \"id:1\" trailing",
        ] {
            let error = parse(input).unwrap_err();
            assert!(error.offset <= input.len());
        }
    }
}
