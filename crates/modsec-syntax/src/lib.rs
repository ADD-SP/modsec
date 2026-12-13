//! Byte-oriented lexical primitives for ModSecurity SecLang.
//!
//! This lexer preserves source bytes (including invalid UTF-8) and reports
//! half-open byte spans. It implements the common rule-line scanner forms;
//! The parser currently provides a structural, byte-preserving subset: one
//! directive name followed by whitespace-separated words or quoted arguments
//! per logical line. It does not interpret SecLang argument semantics.

#![deny(missing_docs)]
//!
//! ```
//! use modsec_syntax::{Lexer, TokenKind};
//! let tokens: Vec<_> = Lexer::new(b"SecRule ARGS \"@rx foo\" \"id:1,deny\"")
//!     .collect::<Result<_, _>>()?;
//! assert_eq!(tokens[0].kind, TokenKind::Directive);
//! assert_eq!(&b"SecRule ARGS \"@rx foo\" \"id:1,deny\""[tokens[0].span.start..tokens[0].span.end], b"SecRule");
//! let rules = modsec_syntax::parse(b"SecRule ARGS \"@rx foo\"\n")?;
//! assert_eq!(rules[0].arguments[1].bytes, b"\"@rx foo\"");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;

/// Half-open byte offsets into the original input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Inclusive start offset.
    pub start: usize,
    /// Exclusive end offset.
    pub end: usize,
}

/// Coarse scanner token classes; token values borrow the original input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// First non-trivia atom on a logical line, treated as the directive name.
    Directive,
    /// Unquoted atom following the directive name.
    Word,
    /// A complete double-quoted atom, including its quote delimiters.
    Quoted,
    /// One or more ASCII spaces or tabs.
    Whitespace,
    /// A physical LF, CR, or CRLF line ending.
    Newline,
    /// Backslash followed by LF or CRLF; unlike `Newline`, this does not end a logical line.
    Continuation,
    /// Comment text beginning with `#`, excluding its line ending.
    Comment,
}

/// Logical scanner context associated with a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexContext {
    /// The next atom, if any, is a directive name.
    Directive,
    /// The directive name has been consumed; subsequent atoms are arguments.
    Arguments,
}

/// One borrowed token and its exact byte span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'a> {
    /// Semantic scanner category.
    pub kind: TokenKind,
    /// Borrowed source bytes; this is exactly `input[span.start..span.end]`.
    pub bytes: &'a [u8],
    /// Half-open byte range of `bytes` in the original source.
    pub span: Span,
    /// Logical context at the start of this token, including trivia.
    pub context: LexContext,
}

/// Structured lexical error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexErrorKind {
    /// A quoted atom ended at a line ending or end of input without a closing quote.
    UnterminatedQuote,
}

/// Error with source location; input is never decoded as UTF-8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LexError {
    /// Classification of the lexical failure.
    pub kind: LexErrorKind,
    /// Half-open source range consumed before the failure was detected.
    pub span: Span,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at bytes {}..{}",
            self.kind, self.span.start, self.span.end
        )
    }
}
impl std::error::Error for LexError {}

/// A parsed directive with borrowed name and argument slices.
///
/// Spans refer to the original source. Quotes are retained in `arguments`;
/// this structural parser intentionally does not unescape or interpret them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive<'a> {
    /// Directive name bytes, borrowed from the source.
    pub name: &'a [u8],
    /// Half-open span of the directive name.
    pub name_span: Span,
    /// Arguments in source order, excluding whitespace and comments.
    pub arguments: Vec<Argument<'a>>,
    /// Span from the directive name through its final argument (or name alone).
    pub span: Span,
}

/// A borrowed directive argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Argument<'a> {
    /// Exact source bytes, including quote delimiters when quoted.
    pub bytes: &'a [u8],
    /// Half-open byte span in the original input.
    pub span: Span,
    /// Whether this argument was enclosed in double quotes.
    pub quoted: bool,
}

/// Parser error retaining structured lexical failures or malformed structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// A lexical error, including its original byte location.
    Lex(LexError),
    /// A non-argument token appeared where a directive name was expected.
    MissingDirective {
        /// Byte span of the unexpected token.
        span: Span,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lex(error) => write!(f, "{error}"),
            Self::MissingDirective { span } => {
                write!(f, "missing directive at bytes {}..{}", span.start, span.end)
            }
        }
    }
}
impl std::error::Error for ParseError {}

/// Parses SecLang structural directives from bytes without UTF-8 conversion.
///
/// The supported subset is one directive token followed by zero or more
/// whitespace-separated word/quoted tokens. Blank lines and comments are
/// ignored; backslash-newline continuations join logical lines. This does not
/// validate directive names, argument counts, chains, or action syntax.
/// Returned names and arguments borrow `source`.
pub fn parse(source: &[u8]) -> Result<Vec<Directive<'_>>, ParseError> {
    let mut result = Vec::new();
    let mut current: Option<Directive<'_>> = None;
    for item in Lexer::new(source) {
        let token = item.map_err(ParseError::Lex)?;
        match token.kind {
            TokenKind::Whitespace | TokenKind::Continuation | TokenKind::Comment => continue,
            TokenKind::Newline => {
                if let Some(directive) = current.take() {
                    result.push(directive);
                }
            }
            TokenKind::Directive => {
                if let Some(directive) = current.take() {
                    result.push(directive);
                }
                current = Some(Directive {
                    name: token.bytes,
                    name_span: token.span,
                    span: token.span,
                    arguments: Vec::new(),
                });
            }
            TokenKind::Word | TokenKind::Quoted => {
                let Some(directive) = current.as_mut() else {
                    return Err(ParseError::MissingDirective { span: token.span });
                };
                directive.span.end = token.span.end;
                directive.arguments.push(Argument {
                    bytes: token.bytes,
                    span: token.span,
                    quoted: token.kind == TokenKind::Quoted,
                });
            }
        }
    }
    if let Some(directive) = current {
        result.push(directive);
    }
    Ok(result)
}

/// Stateful iterator over SecLang source bytes.
pub struct Lexer<'a> {
    input: &'a [u8],
    cursor: usize,
    first_word: bool,
    context: LexContext,
}

impl<'a> Lexer<'a> {
    /// Creates a lexer over borrowed source bytes.
    pub fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            cursor: 0,
            first_word: true,
            context: LexContext::Directive,
        }
    }
    fn token(&self, start: usize, end: usize, kind: TokenKind) -> Token<'a> {
        Token {
            kind,
            bytes: &self.input[start..end],
            span: Span { start, end },
            context: self.context,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token<'a>, LexError>;
    fn next(&mut self) -> Option<Self::Item> {
        let start = self.cursor;
        let b = *self.input.get(start)?;
        if b == b'\r' || b == b'\n' {
            self.cursor += 1;
            if b == b'\r' && self.input.get(self.cursor) == Some(&b'\n') {
                self.cursor += 1;
            }
            self.first_word = true;
            self.context = LexContext::Directive;
            return Some(Ok(self.token(start, self.cursor, TokenKind::Newline)));
        }
        if b == b'\\' && matches!(self.input.get(start + 1), Some(b'\n')) {
            self.cursor += 2;
            return Some(Ok(self.token(start, self.cursor, TokenKind::Continuation)));
        }
        if b == b'\\' && self.input.get(start + 1..start + 3) == Some(b"\r\n") {
            self.cursor += 3;
            return Some(Ok(self.token(start, self.cursor, TokenKind::Continuation)));
        }
        if b == b' ' || b == b'\t' {
            while matches!(self.input.get(self.cursor), Some(b' ' | b'\t')) {
                self.cursor += 1;
            }
            return Some(Ok(self.token(start, self.cursor, TokenKind::Whitespace)));
        }
        if b == b'#' {
            while !matches!(self.input.get(self.cursor), None | Some(b'\r' | b'\n')) {
                self.cursor += 1;
            }
            return Some(Ok(self.token(start, self.cursor, TokenKind::Comment)));
        }
        if b == b'"' {
            self.cursor += 1;
            while let Some(&c) = self.input.get(self.cursor) {
                if c == b'\r' || c == b'\n' {
                    return Some(Err(LexError {
                        kind: LexErrorKind::UnterminatedQuote,
                        span: Span {
                            start,
                            end: self.cursor,
                        },
                    }));
                }
                if c == b'"' {
                    let mut slashes = 0;
                    let mut at = self.cursor;
                    while at > start && self.input[at - 1] == b'\\' {
                        slashes += 1;
                        at -= 1;
                    }
                    if slashes % 2 == 0 {
                        self.cursor += 1;
                        return Some(Ok(self.token(start, self.cursor, TokenKind::Quoted)));
                    }
                }
                self.cursor += 1;
            }
            return Some(Err(LexError {
                kind: LexErrorKind::UnterminatedQuote,
                span: Span {
                    start,
                    end: self.cursor,
                },
            }));
        }
        while let Some(&c) = self.input.get(self.cursor) {
            if matches!(c, b' ' | b'\t' | b'\r' | b'\n' | b'"' | b'#') {
                break;
            }
            self.cursor += 1;
        }
        // Every non-special byte advances, including arbitrary binary bytes.
        if self.cursor == start {
            self.cursor += 1;
        }
        let kind = if self.first_word {
            self.first_word = false;
            TokenKind::Directive
        } else {
            TokenKind::Word
        };
        let token = self.token(start, self.cursor, kind);
        if kind == TokenKind::Directive {
            self.context = LexContext::Arguments;
        }
        Some(Ok(token))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borrowed_tokens_and_offsets() {
        let source = b"SecRule\tARGS \"x\"\r\n# end";
        let got: Vec<_> = Lexer::new(source).collect::<Result<_, _>>().unwrap();
        assert_eq!(got[0].kind, TokenKind::Directive);
        assert_eq!(got[0].span, Span { start: 0, end: 7 });
        assert_eq!(got[0].bytes.as_ptr(), source.as_ptr());
        assert_eq!(got[5].kind, TokenKind::Newline);
        assert_eq!(got[6].kind, TokenKind::Comment);
    }
    #[test]
    fn binary_input_and_quote_error() {
        let tokens: Vec<_> = Lexer::new(b"\xff x").collect::<Result<_, _>>().unwrap();
        assert_eq!(tokens[0].bytes, b"\xff");
        let err = Lexer::new(b"\"open").next().unwrap().unwrap_err();
        assert_eq!(err.kind, LexErrorKind::UnterminatedQuote);
        assert_eq!(err.span, Span { start: 0, end: 5 });
    }

    #[test]
    fn quote_error_stops_at_physical_line_and_recovers() {
        let source = b"SecRule ARGS \"open\nSecRule ARGS2 x";
        let mut lexer = Lexer::new(source);
        let mut error = None;
        for item in lexer.by_ref() {
            if let Err(err) = item {
                error = Some(err);
                break;
            }
        }
        let err = error.unwrap();
        assert_eq!(err.kind, LexErrorKind::UnterminatedQuote);
        assert_eq!(err.span, Span { start: 13, end: 18 });
        assert_eq!(lexer.next().unwrap().unwrap().kind, TokenKind::Newline);
        assert_eq!(lexer.next().unwrap().unwrap().kind, TokenKind::Directive);
    }

    #[test]
    fn only_escaped_quote_is_kept_inside_quote_and_continuation_preserves_line() {
        let source = b"SecRule x \"a\\\"b\" \\\n+SecRule y z";
        let tokens: Vec<_> = Lexer::new(source).collect::<Result<_, _>>().unwrap();
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::Quoted && token.bytes == b"\"a\\\"b\"")
        );
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Directive)
                .count(),
            1
        );
        let even_slashes = Lexer::new(b"\"a\\\\\"")
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(even_slashes[0].bytes, b"\"a\\\\\"");
    }

    #[test]
    fn continuation_and_physical_newline_have_distinct_context_transitions() {
        let tokens: Vec<_> = Lexer::new(b"SecRule  \\\r\nARGS x\nSecAction")
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Directive);
        assert_eq!(tokens[0].context, LexContext::Directive);
        assert_eq!(tokens[1].context, LexContext::Arguments);
        assert_eq!(tokens[2].kind, TokenKind::Continuation);
        assert_eq!(tokens[2].bytes, b"\\\r\n");
        assert_eq!(tokens[2].context, LexContext::Arguments);
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Newline));
        let next = tokens
            .iter()
            .find(|token| token.bytes == b"SecAction")
            .unwrap();
        assert_eq!(next.kind, TokenKind::Directive);
        assert_eq!(next.context, LexContext::Directive);
    }

    #[test]
    fn parser_splits_directives_only_at_logical_boundaries() {
        let source = b"SecRule ARGS x\nSecAction \"id:1\"";
        let parsed = parse(source).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, b"SecRule");
        assert_eq!(parsed[0].arguments.len(), 2);
        assert_eq!(parsed[1].name, b"SecAction");
        assert_eq!(parsed[1].arguments[0].bytes, b"\"id:1\"");
    }

    #[test]
    fn parser_continuation_joins_physical_lines() {
        let parsed = parse(b"SecRule ARGS \\\n@contains x\nSecAction").unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].arguments.len(), 3);
        assert_eq!(parsed[0].arguments[1].bytes, b"@contains");
    }

    #[test]
    fn parser_ignores_comments_and_blank_lines() {
        let parsed = parse(b"# leading\n\n SecRule ARGS x # trailing\n# done").unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, b"SecRule");
        assert_eq!(parsed[0].arguments.len(), 2);
    }

    #[test]
    fn parser_name_and_arguments_borrow_exact_source_spans() {
        let source = b"SecRule ARGS \"a b\"";
        let parsed = parse(source).unwrap();
        let directive = &parsed[0];
        assert_eq!(
            directive.name,
            &source[directive.name_span.start..directive.name_span.end]
        );
        assert_eq!(directive.name.as_ptr(), source.as_ptr());
        let argument = directive.arguments[1];
        assert_eq!(
            argument.bytes,
            &source[argument.span.start..argument.span.end]
        );
        assert_eq!(
            argument.bytes.as_ptr(),
            source[argument.span.start..].as_ptr()
        );
        assert!(argument.quoted);
    }

    #[test]
    fn parser_rejects_quoted_directive_name() {
        let error = parse(b"\"SecRule\" ARGS x").unwrap_err();
        assert_eq!(
            error,
            ParseError::MissingDirective {
                span: Span { start: 0, end: 9 }
            }
        );
    }

    #[test]
    fn parser_preserves_lexer_errors() {
        let error = parse(b"SecRule ARGS \"unterminated").unwrap_err();
        assert_eq!(
            error,
            ParseError::Lex(LexError {
                kind: LexErrorKind::UnterminatedQuote,
                span: Span { start: 13, end: 26 },
            })
        );
    }
}
