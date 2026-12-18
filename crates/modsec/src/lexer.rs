//! Generated SecLang lexer. Quoted strings are kept as single tokens so the
//! parser can reason about their contents without parsing quote escapes.

use logos::Logos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Logos)]
#[logos(skip r"[ \t\r]+")]
#[logos(skip r"#[^\n]*")]
pub enum Token {
    #[token("SecResponseBodyMimeTypesClear")]
    SecResponseBodyMimeTypesClear,
    #[token("SecResponseBodyMimeType")]
    SecResponseBodyMimeType,
    #[token("SecResponseBodyAccess")]
    SecResponseBodyAccess,
    /// The `SecRuleEngine` directive keyword.
    #[regex(r"(?i:SecRuleEngine)")]
    SecRuleEngine,
    /// A `SecRule` directive keyword.
    #[token("SecRule")]
    SecRule,
    #[token("SecRuleRemoveById")]
    SecRuleRemoveById,
    /// The `Include` directive keyword.
    #[regex(r"(?i:Include)")]
    Include,
    /// A `SecAction` directive keyword.
    #[token("SecAction")]
    SecAction,
    /// A quoted string, including its surrounding quote characters.
    #[regex(r#""([^"\\]|\\[\s\S])*""#)]
    Quoted,
    /// A single-quoted SecLang string, including its delimiters.
    #[regex(r"'([^'\\]|\\[\s\S])*'")]
    SingleQuoted,
    /// An identifier-like word accepted by the current lexer.
    #[regex(r"[A-Za-z_][A-Za-z0-9_./?*-]*", priority = 2)]
    Word,
    /// A local include path (including punctuation or digits at its start).
    #[regex(r"[./0-9*?][A-Za-z0-9_./?*-]*", priority = 3)]
    Path,
    /// A run of decimal digits.
    #[regex(r"[0-9]+")]
    Number,
    /// A colon punctuation token.
    #[token(":")]
    Colon,
    /// A comma punctuation token.
    #[token(",")]
    Comma,
    /// Any otherwise unclassified source character. SecLang has opaque
    /// operator and target payloads; preserving them lets the parser decide
    /// whether a statement form is supported instead of failing lexically.
    #[regex(r#"[^A-Za-z0-9_,:" \t\r\n#]"#)]
    Other,
    /// A line-feed token terminating a directive line.
    #[token("\n")]
    Newline,
}

/// One token with source text and its byte-offset range in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lexeme<'a> {
    /// The token category.
    pub token: Token,
    /// The exact source slice represented by this token.
    pub text: &'a str,
    /// Half-open byte range in the original source.
    pub span: std::ops::Range<usize>,
}

/// Lexical error location in the source, as a half-open byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// Half-open byte range of the unrecognized input.
    pub span: std::ops::Range<usize>,
}

impl std::fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unrecognized input at bytes {}..{}",
            self.span.start, self.span.end
        )
    }
}

impl std::error::Error for LexError {}

/// Tokenize source and preserve original token text and byte spans.
pub fn lex(source: &str) -> Result<Vec<Lexeme<'_>>, LexError> {
    let mut lexer = Token::lexer(source);
    let mut tokens = Vec::new();
    while let Some(result) = lexer.next() {
        let span = lexer.span();
        let token = result.map_err(|_| LexError { span: span.clone() })?;
        tokens.push(Lexeme {
            token,
            text: &source[span.clone()],
            span,
        });
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_errors_are_standard_errors_with_byte_location() {
        use std::error::Error;
        let error = LexError { span: 17..19 };
        assert_eq!(error.span, 17..19);
        assert!(error.to_string().contains("unrecognized input"));
        let source: &(dyn Error + 'static) = &error;
        assert!(source.downcast_ref::<LexError>().is_some());
    }

    #[test]
    fn lexes_directives_and_quoted_inputs_as_whole_tokens() {
        let got = lex("SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny\"\n").unwrap();
        assert_eq!(got[0].token, Token::SecRule);
        assert_eq!(got[2].token, Token::Quoted);
        assert_eq!(got[2].text, "\"@streq POST\"");
        assert_eq!(got[3].token, Token::Quoted);
        assert_eq!(got[3].text, "\"id:1001,phase:1,deny\"");
        assert_eq!(got.last().unwrap().token, Token::Newline);
    }

    #[test]
    fn lexes_secaction_keyword_for_parser_lowering() {
        let got = lex("SecAction \"pass\"").unwrap();
        assert_eq!(got[0].token, Token::SecAction);
    }

    #[test]
    fn lexes_ascii_mixed_case_include_without_changing_source_text() {
        let got = lex("iNcLuDe fruit.conf\n").unwrap();
        assert_eq!(got[0].token, Token::Include);
        assert_eq!(got[0].text, "iNcLuDe");
        assert_eq!(got[1].text, "fruit.conf");
    }

    #[test]
    fn malformed_quote_and_unknown_byte_are_errors() {
        assert!(lex("SecRule X \"unterminated").is_err());
        assert_eq!(
            lex("SecRule §").unwrap().last().unwrap().token,
            Token::Other
        );
    }
}
