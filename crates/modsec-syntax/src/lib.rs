//! Byte-oriented lexical primitives for ModSecurity SecLang.
//!
//! This lexer preserves source bytes (including invalid UTF-8) and reports
//! half-open byte spans. It implements the common rule-line scanner forms;
//! configuration directives and the complete flex start-condition grammar
//! remain future work.

#![deny(missing_docs)]
//!
//! ```
//! use modsec_syntax::{Lexer, TokenKind};
//! let tokens: Vec<_> = Lexer::new(b"SecRule ARGS \"@rx foo\" \"id:1,deny\"")
//!     .collect::<Result<_, _>>()?;
//! assert_eq!(tokens[0].kind, TokenKind::Directive);
//! assert_eq!(&b"SecRule ARGS \"@rx foo\" \"id:1,deny\""[tokens[0].span.start..tokens[0].span.end], b"SecRule");
//! # Ok::<(), modsec_syntax::LexError>(())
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
        let source = b"SecRule x \"a\\\"b\" \\\nSecRule y z";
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
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::Continuation && token.bytes == b"\\\n")
        );
        let continued_name = tokens
            .iter()
            .find(|token| token.bytes == b"SecRule" && token.span.start > 0)
            .unwrap();
        assert_eq!(continued_name.kind, TokenKind::Word);
        assert_eq!(continued_name.context, LexContext::Arguments);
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
}
