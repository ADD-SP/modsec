//! Generated SecLang lexer. Quoted strings are kept as single tokens so the
//! parser can reason about their contents without parsing quote escapes.

use logos::Logos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Logos)]
#[logos(skip r"[ \t\r]+")]
#[logos(skip r"#[^\n]*")]
pub enum Token {
    #[token("SecRuleEngine")]
    SecRuleEngine,
    #[token("SecRule")]
    SecRule,
    #[regex(r#""([^"\\]|\\.)*""#)]
    Quoted,
    #[regex(r"[A-Za-z_][A-Za-z0-9_./-]*")]
    Word,
    #[regex(r"[0-9]+")]
    Number,
    #[token(":")]
    Colon,
    #[token(",")]
    Comma,
    #[token("\n")]
    Newline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lexeme<'a> {
    pub token: Token,
    pub text: &'a str,
    pub span: std::ops::Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub span: std::ops::Range<usize>,
}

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
    fn lexes_unsupported_syntax_for_parser_rejection() {
        let got = lex("SecAction \"pass\"").unwrap();
        assert_eq!(got[0].token, Token::Word);
    }

    #[test]
    fn malformed_quote_and_unknown_byte_are_errors() {
        assert!(lex("SecRule X \"unterminated").is_err());
        assert!(lex("SecRule §").is_err());
    }
}
