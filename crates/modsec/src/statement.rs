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
    /// Action-list spelling, including available quote delimiters.
    pub actions: &'a str,
    /// Whether the action field ended with its outer quote delimiter.
    pub actions_closed: bool,
    /// Exact source extent of the action field in the logical statement.
    pub actions_span: Range<usize>,
    /// Exact horizontal framing bytes after the action field.
    pub actions_padding: Range<usize>,
    /// Byte range of the statement in the logical line.
    pub span: Range<usize>,
}

/// A `SecAction` statement with a closed or recognized terminal action envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecAction<'a> {
    /// Action-list spelling, including available quote delimiters.
    pub actions: &'a str,
    /// Exact source extent of the action field in the logical statement.
    pub actions_span: Range<usize>,
    /// Byte range of the statement in the logical line.
    pub span: Range<usize>,
}

/// A directive with its keyword and borrowed remainder, parsed without semantic lowering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directive<'a> {
    /// Directive keyword, such as `SecDefaultAction` or `SecMarker`.
    pub name: &'a str,
    /// Exact remainder after the keyword and separating whitespace.
    pub body: &'a str,
    /// Exact whitespace separating the directive keyword and its body.
    pub separator: &'a str,
    /// Byte range of the complete directive in the logical line.
    pub span: Range<usize>,
}

/// A syntactically valid, typed rule-target update directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleTargetUpdate<'a> {
    /// Rule identifier selected by the directive.
    pub rule_id: crate::RuleId,
    /// Quoted target expression, including delimiters.
    pub targets: &'a str,
}

/// A syntactically valid update to a rule's metadata actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleTagTargetUpdate<'a> {
    /// Static tag literal selecting rules.
    pub tag: &'a str,
    /// One ordinary target expression, including quotes.
    pub target: &'a str,
}

/// A target addition selected by an exact literal rule message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMsgTargetUpdate<'a> {
    /// Exact message literal.
    pub message: &'a str,
    /// Quoted target expression.
    pub target: &'a str,
}

/// A syntactically valid update to a rule's metadata actions.
pub struct RuleActionUpdate<'a> {
    /// Rule identifier selected by the directive.
    pub rule_id: crate::RuleId,
    /// Quoted action-list spelling, including delimiters.
    pub actions: &'a str,
}

/// One active, syntactically recognized statement in a configuration file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// A `SecRule` statement, retained verbatim for later semantic processing.
    Rule(String),
    /// A non-rule directive, retained without assigning it execution semantics.
    Directive { name: String, body: String },
}

/// Failure to parse a statement, reported at a byte offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset at which parsing failed.
    pub offset: usize,
}

// Peggy's generated parser reports a character column. Public diagnostics and
// source maps use UTF-8 byte offsets, so convert at the parser boundary.
fn parser_byte_offset(source: &str, column: usize) -> usize {
    source
        .char_indices()
        .nth(column.saturating_sub(1))
        .map_or(source.len(), |(offset, _)| offset)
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
        // SecLang permits a physical backslash continuation between the
        // operator and quoted action field. Keep it explicit (rather than
        // treating arbitrary backslashes/newlines as whitespace) so spans
        // still cover the actual logical source bytes.
        // v3.0.17 also accepts adjacent quoted operator and action arguments
        // (for example `"@gt 0""id:1,..."`). A zero-width separator is safe
        // here: action_field must still begin with a complete quoted envelope,
        // while the operator has already been parsed as a complete operand.
        rule action_separator() = ws0() ("\\" ("\r\n" / "\n") [' ' | '\t']* ws0())?
        rule quoted() = "\"" (!"\"" "\\" [_] / !"\"" [_])* "\""
        // Metadata action values are sometimes emitted without the inner
        // single quotes (for example `msg:fruit`). Keep this admission within
        // the outer action-list field; semantic support is checked later.
        rule bare_metadata_action() =
            ("msg:" / "MSG:" / "Msg:" / "tag:" / "TAG:" / "Tag:")
            (!['#'] [_])*
        rule action_field() = quoted() / bare_metadata_action()
        // Single-quoted message metadata retains literal double quotes inside
        // the outer action envelope. Other nested double quotes still require
        // the existing logdata-specific form or escaping.
        rule action_payload_unit() =
            (("logdata:" / "LOGDATA:" / "Logdata:"
                / "msg:" / "MSG:" / "Msg:" / "tag:" / "TAG:" / "Tag:")
                "'" (!"'" [_])* "'")
            / (("logdata:" / "LOGDATA:" / "Logdata:")
                "\"" (!"\"" "\\" [_] / !"\"" [_])* "\"")
            / (!"\"" "\\" [_] / !"\"" [_])
        rule rule_action_payload() = action_payload_unit()*
        // A target field may be a single double-quoted list. Its own
        // delimiters belong to this envelope; separators are parsed later.
        rule target_field() = quoted() / (!ws() [_])+
        rule quoted_or_single() = quoted() / "\'" (!"\'" [_])* "\'"
        // Generated boundary recognition for SecWebAppId. Hashes and
        // backslashes remain ordinary label bytes; semantic compatibility
        // handling is intentionally performed by the loader.
        pub rule web_app_id_double_quoted_end() -> usize =
            "\"" (!"\"" [_])* "\"" end:position!() [_]* { end - 1 }
        rule legacy_operand() = quoted() / (![' ' | '\t' | '\r' | '\n' | '"' | '#'] [_])+
        rule bare_streq() = "@streq" ws() (![' ' | '\t' | '\r' | '\n' | '"' | '#'] [_])+
        pub rule legacy_operands() =
            ws0() legacy_operand() (ws() legacy_operand())* ws0() ("#" (!['\n'] [_])*)? ws0() ![_]
        rule terminal_tag_suffix() =
            (!['%' | '\'' | '\\' | '"' | '\n' | '\x00'..='\x08' | '\x0a'..='\x0c' | '\x0e'..='\x1f' | '\x7f'] [_])*
            (("\r\n" / "\r" / "\n") [' ' | '\t']* "#" (!['%' | '\'' | '\\' | '"' | '\r' | '\n' | '\x00'..='\x08' | '\x0a'..='\x1f' | '\x7f'] [_])*)*
            // A final ordinary word on the next physical line is literal
            // metadata only at document EOF; declaration arguments cannot fit.
            (("\r\n" / "\n") [' ' | '\t']*
                // This supported declaration has no operand, unlike the
                // ordinary multiword declarations excluded by the word rule.
                !("SecResponseBodyMimeTypesClear" ![_])
                !recommended_directive()
                // Ordinary multiword text after the open terminal tag remains
                // inert label data. Restrict each word to ASCII alphanumerics
                // and require EOF after physical line endings, so declarations
                // and punctuation-bearing syntax do not become fallback text.
                ['a'..='z' | 'A'..='Z' | '0'..='9']+
                ([' ' | '\t']+ ['a'..='z' | 'A'..='Z' | '0'..='9']+
                    ("\r" ['a'..='z' | 'A'..='Z' | '0'..='9']+)*)*
                ("\r" ['a'..='z' | 'A'..='Z' | '0'..='9']+)*
                // Horizontal whitespace at the end of this ordinary
                // next-line label is part of the retained literal too.
                [' ' | '\t']*
                ['\r' | '\n']*)?
            ['\r' | '\n']*
        pub rule sec_rule() -> (usize, usize, usize, usize, usize, usize, bool, usize, usize) =
            start:position!() ws0() "SecRule" ws() t0:position!()
            target_field() t1:position!() ws() o0:position!() (quoted() / bare_streq()) o1:position!()
            // The native v3.0.17 SecRule grammar accepts an unterminated
            // final action string at EOF (unlike operator strings). Keep this
            // recovery local to this final field; it must not consume a later
            // statement or relax other quoted operands.
            actions:(action_separator() a0:position!() field:(payload:$("\"" rule_action_payload() "\"") { (payload, true) } / payload:$("\"" [_]*) { (payload, false) }) a1:position!() { (a0, a1, field) })?
            padding_start:position!() tail:$terminal_tag_suffix() padding_end:position!() ![_]
            {? let (a0, a1, (payload, closed)) = actions.unwrap_or((start, start, ("", false)));
               let ordinary_padding = tail.bytes().all(|b| matches!(b, b' ' | b'\t'));
               let open_tag = closed && crate::action_list::parse_terminal_tag(
                   &payload[1..payload.len()-1], "", ""
               ).is_ok_and(|tag| tag.is_some());
               if ordinary_padding || open_tag {
                   Ok((t0, t1, o0, o1, a0, a1, closed, padding_start, padding_end))
               } else { Err("terminal open tag suffix") }
            }
        pub rule sec_action() -> (usize, usize) =
            ws0() "SecAction" ws() a0:position!()
            (quoted() / "\"" payload:$([_]*) {?
                // Numeric free text and an ordinary terminal message can own
                // an open envelope. Recognize their actual action grammar,
                // then let the loader enforce the original physical boundary.
                // This does not admit arbitrary incomplete action lists.
                if crate::action_list::terminal_numeric_end(payload).is_some()
                    || crate::action_list::open_message(payload).is_some()
                    || crate::action_list::recover_terminal_revision(payload, "").is_some()
                {
                    Ok(())
                } else { Err("terminal action operand") }
            }) a1:position!() ws0() ![_]
            { (a0, a1) }
        rule recommended_directive() =
            // PEG ordered choice commits to the first successful literal. Put
            // longer keywords first so a shared prefix cannot steal a token.
            "SecAuditLogStorageDir" / "SecAuditLogFileMode" / "SecAuditLogDirMode" / "SecAuditLogPrefix" / "SecAuditLog2" / "SecAuditLogRelevantStatus" / "SecDebugLogLevel" / "SecDebugLog" / "SecUploadFileMode" / "SecRequestBodyJsonDepthLimit" /
            "SecRuleUpdateTargetByTag" / "SecRuleUpdateTargetById" / "SecRuleUpdateTargetByMsg" /
            "SecRuleRemoveByTag" / "SecRuleRemoveByMsg" /
            "SecRuleRemoveById" /
            "SecRuleUpdateActionById" /
            "SecRequestBodyNoFilesLimit" / "SecPcreMatchLimitRecursion" /
            sec_disable_backend_compression_keyword() /
            "SecResponseBodyLimitAction" / "SecRequestBodyLimitAction" /
            "SecResponseBodyMimeType" / component_signature_keyword() /
            "SecArgumentSeparator" / "SecAuditLogParts" / "SecAuditLogType" / audit_log_format_keyword() /
            "SecTmpSaveUploadedFiles" / "SecUploadKeepFiles" / "SecUploadDir" / sec_xml_external_entity_keyword() / "SecParseXmlIntoArgs" / "SecRequestBodyAccess" / "SecResponseBodyAccess" /
            "SecArgumentsLimit" / "SecResponseBodyLimit" /
            pcre_match_limit_keyword() / "SecRequestBodyLimit" / "SecAuditEngine" /
            "SecCookieFormat" / "SecDefaultAction" / "SecRuleEngine" /
            "SecStatusEngine" / "SecWebAppId" / "SecUnicodeMapFile" / "SecAuditLog" /
            "SecGeoLookupDb" / "SecDataDir" / "SecTmpDir" / "SecMarker" / "SecRule"
        rule pcre_match_limit_keyword() =
            ['S' | 's'] ['E' | 'e'] ['C' | 'c'] ['P' | 'p'] ['C' | 'c'] ['R' | 'r'] ['E' | 'e']
            ['M' | 'm'] ['A' | 'a'] ['T' | 't'] ['C' | 'c'] ['H' | 'h']
            ['L' | 'l'] ['I' | 'i'] ['M' | 'm'] ['I' | 'i'] ['T' | 't']
        rule sec_xml_external_entity_keyword() =
            ['S' | 's'] ['E' | 'e'] ['C' | 'c'] ['X' | 'x'] ['M' | 'm']
            ['L' | 'l'] ['E' | 'e'] ['X' | 'x'] ['T' | 't'] ['E' | 'e']
            ['R' | 'r'] ['N' | 'n'] ['A' | 'a'] ['L' | 'l'] ['E' | 'e']
            ['N' | 'n'] ['T' | 't'] ['I' | 'i'] ['T' | 't'] ['Y' | 'y']
        rule sec_disable_backend_compression_keyword() =
            ['S' | 's'] ['E' | 'e'] ['C' | 'c'] ['D' | 'd'] ['I' | 'i']
            ['S' | 's'] ['A' | 'a'] ['B' | 'b'] ['L' | 'l'] ['E' | 'e']
            ['B' | 'b'] ['A' | 'a'] ['C' | 'c'] ['K' | 'k'] ['E' | 'e']
            ['N' | 'n'] ['D' | 'd'] ['C' | 'c'] ['O' | 'o'] ['M' | 'm']
            ['P' | 'p'] ['R' | 'r'] ['E' | 'e'] ['S' | 's'] ['S' | 's']
            ['I' | 'i'] ['O' | 'o'] ['N' | 'n']
        rule audit_log_format_keyword() =
            ("S" / "s") ("e" / "E") ("c" / "C")
            ("A" / "a") ("u" / "U") ("d" / "D") ("i" / "I") ("t" / "T")
            ("L" / "l") ("o" / "O") ("g" / "G") ("F" / "f") ("o" / "O")
            ("r" / "R") ("m" / "M") ("a" / "A") ("t" / "T")
        pub rule declaration() -> (usize, usize, usize, usize) =

            s:position!() ws0() name:$recommended_directive()
            !(['A'..='Z' | 'a'..='z' | '0'..='9' | '_'])
            keyword_end:position!() ws() body_start:position!() body:$((!['\n'] [_])+) e:position!() ws0() ![_]
            { let _ = body; (s, keyword_end, body_start, e) }

        // The native v3.0.17 directive lexer treats a double-quoted
        // SecArgumentSeparator value as a complete operand, while its
        // single-quoted form follows the legacy token path. Keep this
        // quote-specific trailing-token distinction in generated syntax.
        pub rule double_quoted_argument_separator() =
            ws0() ("S" / "s") ("E" / "e") ("C" / "c") ("A" / "a") ("R" / "r") ("G" / "g") ("U" / "u") ("M" / "m") ("E" / "e") ("N" / "n") ("T" / "t") ("S" / "s") ("E" / "e") ("P" / "p") ("A" / "a") ("R" / "r") ("A" / "a") ("T" / "t") ("O" / "o") ("R" / "r") ws()
            "\"" (!"\"" [_])* "\"" ws0()
            ("#" (!['\n'] [_])*)? ws0() ![_]

        rule component_signature_keyword() =
            ("S" / "s") ("e" / "E") ("c" / "C") ("C" / "c")
            ("o" / "O") ("m" / "M") ("p" / "P") ("o" / "O")
            ("n" / "N") ("e" / "E") ("n" / "N") ("t" / "T")
            ("S" / "s") ("i" / "I") ("g" / "G") ("n" / "N")
            ("a" / "A") ("t" / "T") ("u" / "U") ("r" / "R") ("e" / "E")
        pub rule component_signature() -> (usize, usize) =
            ws0() component_signature_keyword() ws()
            "\"" value_start:position!() (!"\"" "\\" [_] / !"\"" [_])* value_end:position!() "\""
            ws0() ("#" (!['\n'] [_])*)? ws0() ![_] { (value_start, value_end) }
        rule ws0() = [' ' | '\t' | '\r' | '\n']*
        pub rule rule_engine_value() =
            ws0() ("On" / "on" / "ON" / "Off" / "off" / "OFF" / "DetectionOnly" / "detectiononly" / "DETECTIONONLY") ws0() ![_]
        pub rule target_update() -> (usize, usize, usize, usize) =
            ws0() "SecRuleUpdateTargetById" ws() id_start:position!()
            digits:$(['0'..='9']+) id_end:position!() ws()
            target_start:position!() (quoted() / (![' ' | '\t' | '\r' | '\n' | '"' | '#' | '\\'] [_])+) target_end:position!() ws0() ![_]
            { let _ = digits; (id_start, id_end, target_start, target_end) }
        pub rule tag_target_update() -> (usize, usize, usize, usize) =
            ws0() "SecRuleUpdateTargetByTag" ws()
            tag_start:position!() (quoted_or_single() / (![' ' | '\t' | '\r' | '\n' | '#'] [_])+) tag_end:position!() ws()
            // Native accepts both quoted target lists and the ordinary
            // whitespace-delimited form used by SecRuleUpdateTargetByTag.
            // A bare list may itself contain single quotes (regex selectors),
            // so only whitespace/comment boundaries terminate that token.
            target_start:position!() (quoted_or_single() / (![' ' | '\t' | '\r' | '\n' | '#'] [_])+) target_end:position!() ws0() ![_]
            { (tag_start, tag_end, target_start, target_end) }
        pub rule msg_target_update() -> (usize, usize, usize, usize) =
            ws0() msg_target_update_keyword() ws()
            msg_start:position!() msg_operand() msg_end:position!() ws()
            target_start:position!() (quoted() / (![' ' | '\t' | '\r' | '\n' | '"' | '\'' | '#' | '\\'] [_])+ ) target_end:position!() ws0() ![_]
            { (msg_start, msg_end, target_start, target_end) }
        rule msg_target_update_keyword() =
            ("S" / "s") ("e" / "E") ("c" / "C") ("R" / "r") ("u" / "U")
            ("l" / "L") ("e" / "E") ("U" / "u") ("p" / "P") ("d" / "D")
            ("a" / "A") ("t" / "T") ("e" / "E") ("T" / "t") ("a" / "A")
            ("r" / "R") ("g" / "G") ("e" / "E") ("t" / "T") ("B" / "b")
            ("y" / "Y") ("M" / "m") ("s" / "S") ("g" / "G")
        // The native ByMsg grammar permits single-quoted selectors only as a
        // single token (the empty token is accepted too); double quotes are
        // required for selectors containing whitespace.
        rule msg_operand() = quoted() / "'" (![' ' | '\t' | '\r' | '\n' | '\''] [_])* "'" / (![' ' | '\t' | '\r' | '\n' | '"' | '\'' | '#'] [_])+
        // Native RulesExceptions::load separates static selectors on ASCII
        // spaces. Keep comma compatibility in the compiler; this generated
        // grammar recognizes each comma-delimited group's borrowed operands.
        pub rule static_id_operands() -> Vec<&'input str> =
            values:($((![' '] [_])+) ++ ([' ']+)) ![_] { values }
        // Release ASCII-space groups use the first decimal before a tab tail,
        // not every tab-delimited decimal as a separate selection. Keep this
        // deliberately narrower than general std::stoi prefix acceptance.
        pub rule static_id_tab_decimal() -> &'input str =
            ['\t']* first:$(['0'..='9']+) (['\t']+ ['0'..='9']+)* ['\t']* ![_] { first }
        pub rule rule_remove_by_id() = ws0() "SecRuleRemoveById" ws() legacy_operands() ws0() ![_]
        pub rule remove_by_msg_selector() -> (usize, usize) =
            ws0() "SecRuleRemoveByMsg" ws()
            start:position!() value:(quoted_value() / legacy_value()) end:position!()
            ws0() ("#" (!['\n'] [_])*)? ws0() ![_]
            { let _ = (start, end); value }
        rule quoted_value() -> (usize, usize) = "\"" start:position!() (!"\"" "\\" [_] / !"\"" [_])* end:position!() "\"" { (start, end) }
        rule legacy_value() -> (usize, usize) = start:position!() (![' ' | '\t' | '\r' | '\n' | '"' | '#'] [_])+ end:position!() { (start, end) }
        pub rule action_update() -> (usize, usize, usize, usize) =
            ws0() "SecRuleUpdateActionById" ws() id_start:position!()
            digits:$(['0'..='9']+) id_end:position!() ws()
            action_start:position!() action_field() action_end:position!() ws0() ![_]
            { let _ = digits; (id_start, id_end, action_start, action_end) }
    }
}

/// Return the closing quote byte offset of a quoted SecWebAppId operand.
pub(crate) fn web_app_id_double_quoted_end(input: &str) -> Option<usize> {
    statement::web_app_id_double_quoted_end(input).ok()
}

/// Parse a complete directive shape while leaving directive-specific meaning to later layers.
///
/// This broad syntax entry point is useful for declarations not represented by
/// `SecRule`/`SecAction`; it does not assert that a directive is semantically supported.
pub fn parse_directive(source: &str) -> Result<Directive<'_>, ParseError> {
    let (start, keyword_end, body, end) =
        statement::declaration(source).map_err(|e| ParseError {
            offset: e.location.offset.min(source.len()),
        })?;
    let head = source[start..body].trim();
    let name = head.split_whitespace().next().unwrap_or("");
    if name.eq_ignore_ascii_case("SecArgumentSeparator")
        && source[body..end].trim_start().starts_with('"')
        && statement::double_quoted_argument_separator(source).is_err()
    {
        return Err(ParseError { offset: body });
    }
    if name.eq_ignore_ascii_case("SecRuleEngine")
        && statement::rule_engine_value(source[body..end].split('#').next().unwrap_or("")).is_err()
    {
        return Err(ParseError { offset: body });
    }
    if name.eq_ignore_ascii_case("SecTmpDir")
        || name.eq_ignore_ascii_case("SecDataDir")
        || name.eq_ignore_ascii_case("SecStatusEngine")
    {
        // v3.0.17's generated parser only requires content after these
        // recognized directive keywords; it does not interpret these options.
        // Preserve that load acceptance without using any configured value.
        let value = &source[body..end];
        if statement::legacy_operands(value).is_err() {
            return Err(ParseError { offset: body });
        }
    }
    Ok(Directive {
        name,
        body: &source[body..end],
        separator: &source[keyword_end..body],
        span: 0..source.len(),
    })
}

/// Parse active statements in a configuration using the generated statement grammar.
///
/// Comments and blank lines are ignored. Backslash-newline continuations are
/// joined with a space while preserving slices into the original source for
/// single-line statements. Continued statements are returned as a directive
/// view over their first physical line; their syntax is still checked as a
/// complete nonempty directive rather than silently discarded.
pub fn parse_config(source: &str) -> Result<Vec<Statement>, ParseError> {
    let mut parsed = Vec::new();
    let mut offset = 0;
    let mut pending_start = None;
    let mut pending = String::new();
    for physical in source.split_inclusive('\n') {
        let trimmed = physical.trim();
        let continuation = trimmed.ends_with('\\');
        let active = trimmed.trim_end_matches('\\').trim();
        let start = offset;
        offset += physical.len();
        if active.is_empty() || active.starts_with('#') {
            continue;
        }
        let _logical_start = *pending_start.get_or_insert(start);
        pending.push_str(active);
        if continuation {
            pending.push(' ');
            continue;
        }
        let text = pending.trim();
        let normalized;
        let (keyword, _) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let canonical = canonical_directive(keyword);
        let text = if let Some(canonical) = canonical {
            // Canonical declaration keywords and their ASCII case variants
            // have equal byte lengths. Preserve all following source bytes.
            normalized = format!("{canonical}{}", &text[keyword.len()..]);
            normalized.as_str()
        } else {
            text
        };
        let value = if text.starts_with("SecRule ") {
            if parse(text).is_err() {
                // Real startup rules can use target expressions containing spaces;
                // the complete generated declaration rule validates their shape.
                parse_directive(text)?;
            }
            Statement::Rule(text.to_owned())
        } else {
            let directive = parse_directive(text)?;
            Statement::Directive {
                name: directive.name.to_owned(),
                body: directive.body.to_owned(),
            }
        };
        parsed.push(value);
        pending.clear();
        pending_start = None;
    }
    if !pending.trim().is_empty() {
        return Err(ParseError {
            offset: source.len(),
        });
    }
    Ok(parsed)
}

pub(crate) fn canonical_directive(keyword: &str) -> Option<&'static str> {
    const NAMES: &[&str] = &[
        "SecRule",
        "SecAction",
        "SecMarker",
        "SecDefaultAction",
        "SecRuleEngine",
        "SecDebugLogLevel",
        "SecDebugLog",
        "SecWebAppId",
        "SecGeoLookupDb",
        "SecAuditLogStorageDir",
        "SecAuditLogFileMode",
        "SecAuditLogDirMode",
        "SecAuditLog2",
        "SecTmpSaveUploadedFiles",
        "SecUploadKeepFiles",
        "SecUploadFileMode",
        "SecUploadDir",
        "SecXMLExternalEntity",
        "SecRequestBodyAccess",
        "SecRequestBodyLimit",
        "SecRequestBodyNoFilesLimit",
        "SecRequestBodyLimitAction",
        "SecResponseBodyAccess",
        "SecResponseBodyLimit",
        "SecResponseBodyLimitAction",
        "SecRuleRemoveByTag",
        "SecRuleRemoveByMsg",
    ];
    NAMES
        .iter()
        .copied()
        .find(|name| keyword.eq_ignore_ascii_case(name))
}

/// Recognize a nonempty ASCII-space-separated static identifier group.
/// Numeric and range validation remains in the compiler.
pub(crate) fn parse_static_id_operands(source: &str) -> Result<Vec<&str>, ParseError> {
    statement::static_id_operands(source).map_err(|e| ParseError {
        offset: parser_byte_offset(source, e.location.column),
    })
}

/// Recognize the ordinary decimal prefix of a static endpoint with tab tails.
/// Other numeric-prefix forms are deliberately not generalized here.
pub(crate) fn parse_static_id_tab_decimal(source: &str) -> Result<&str, ParseError> {
    statement::static_id_tab_decimal(source).map_err(|e| ParseError {
        offset: parser_byte_offset(source, e.location.column),
    })
}

/// Parse the generated syntax for one quoted component signature.
pub fn parse_component_signature(source: &str) -> Result<&str, ParseError> {
    let (start, end) = statement::component_signature(source).map_err(|e| ParseError {
        offset: parser_byte_offset(source, e.location.column),
    })?;
    Ok(&source[start..end])
}

/// Parse a generated-grammar `SecRuleUpdateTargetById` statement.
pub fn parse_target_update(source: &str) -> Result<RuleTargetUpdate<'_>, ParseError> {
    let (id_start, id_end, target_start, target_end) =
        statement::target_update(source).map_err(|e| ParseError {
            offset: parser_byte_offset(source, e.location.column),
        })?;
    let rule_id = source[id_start..id_end]
        .parse()
        .map_err(|_| ParseError { offset: id_start })?;
    let targets = &source[target_start..target_end];
    Ok(RuleTargetUpdate { rule_id, targets })
}

/// Parse generated syntax for one static-tag target update.
pub fn parse_tag_target_update(source: &str) -> Result<RuleTagTargetUpdate<'_>, ParseError> {
    let (tag_start, tag_end, target_start, target_end) = statement::tag_target_update(source)
        .map_err(|e| ParseError {
            offset: e.location.column.saturating_sub(1),
        })?;
    let raw_tag = &source[tag_start..tag_end];
    let tag = if (raw_tag.starts_with('"') && raw_tag.ends_with('"'))
        || (raw_tag.starts_with('\'') && raw_tag.ends_with('\''))
    {
        &raw_tag[1..raw_tag.len() - 1]
    } else {
        raw_tag
    };
    if tag.is_empty() {
        return Err(ParseError { offset: tag_start });
    }
    Ok(RuleTagTargetUpdate {
        tag,
        target: &source[target_start..target_end],
    })
}

/// Parse one static-message target update.
pub fn parse_msg_target_update(source: &str) -> Result<RuleMsgTargetUpdate<'_>, ParseError> {
    let (ms, me, ts, te) = statement::msg_target_update(source).map_err(|e| ParseError {
        offset: e.location.column.saturating_sub(1),
    })?;
    let operand = &source[ms..me];
    // Native accepts the empty legacy single-quoted selector, but not the
    // distinct empty double-quoted form.
    if operand == "\"\"" {
        return Err(ParseError { offset: ms });
    }
    let message = if (operand.starts_with('"') && operand.ends_with('"'))
        || (operand.starts_with('\'') && operand.ends_with('\''))
    {
        &operand[1..operand.len() - 1]
    } else {
        operand
    };
    Ok(RuleMsgTargetUpdate {
        message,
        target: &source[ts..te],
    })
}

/// Parse a generated-grammar `SecRuleUpdateActionById` statement.
pub fn parse_action_update(source: &str) -> Result<RuleActionUpdate<'_>, ParseError> {
    parse_action_update_with_boundary(source, true)
}

pub(crate) fn parse_action_update_with_boundary(
    source: &str,
    at_physical_eof: bool,
) -> Result<RuleActionUpdate<'_>, ParseError> {
    // Give the generated parser the physical record terminator when this is
    // the final record. Bare metadata values in the native grammar consume
    // that terminator as part of their operand; it must remain distinct from
    // a logical statement boundary (where a following declaration exists).
    let terminated;
    let input = if at_physical_eof {
        terminated = format!("{source}\n");
        terminated.as_str()
    } else {
        source
    };
    let (id_start, id_end, action_start, action_end) =
        statement::action_update(input).map_err(|e| ParseError {
            offset: parser_byte_offset(input, e.location.column).min(source.len()),
        })?;
    let action = &source[action_start..action_end.min(source.len())];
    if !at_physical_eof && !action.starts_with('"') {
        return Err(ParseError { offset: action_end });
    }
    let rule_id = source[id_start..id_end]
        .parse()
        .map_err(|_| ParseError { offset: id_start })?;
    Ok(RuleActionUpdate {
        rule_id,
        actions: action,
    })
}

/// Parse the generated syntax for a startup message-removal selector.
pub(crate) fn parse_remove_by_msg_selector(source: &str) -> Result<&str, ParseError> {
    let (start, end) = statement::remove_by_msg_selector(source).map_err(|e| ParseError {
        offset: e.location.column.saturating_sub(1),
    })?;
    Ok(&source[start..end])
}

/// Parse one generated-lexer logical line as a `SecAction` statement.
pub fn parse_action(source: &str) -> Result<SecAction<'_>, ParseError> {
    let (start, end) = statement::sec_action(source).map_err(|e| ParseError {
        offset: e.location.offset.min(source.len()),
    })?;
    Ok(SecAction {
        actions: &source[start..end],
        actions_span: start..end,
        span: 0..source.len(),
    })
}

/// Parse one generated-lexer logical line as a `SecRule` statement.
pub fn parse(source: &str) -> Result<SecRule<'_>, ParseError> {
    let (ts, te, os, oe, as_, ae, actions_closed, padding_start, padding_end) =
        statement::sec_rule(source).map_err(|e| ParseError {
            offset: e.location.offset.min(source.len()),
        })?;
    Ok(SecRule {
        targets: source[ts..te].trim().trim_matches('"'),
        operator: &source[os..oe],
        actions: &source[as_..ae],
        actions_closed,
        actions_span: as_..ae,
        actions_padding: padding_start..padding_end,
        span: 0..source.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sec_rule_logdata_quotes_are_nested_without_relaxing_other_actions() {
        let source = "SecRule REQUEST_METHOD \"@unconditionalMatch\" \"id:8,phase:1,pass,logdata:\\\"fruit label\\\"\"";
        assert!(parse(source).is_ok());
        let unrelated = "SecRule REQUEST_METHOD \"@unconditionalMatch\" \"id:8,phase:1,pass,msg:\"fruit label\"\"";
        assert!(parse(unrelated).is_err());
    }

    #[test]
    fn nested_logdata_quote_retains_payload_and_malformed_other_quote_still_rejects() {
        let source =
            r#"SecRule REQUEST_METHOD "@streq GET" "id:8,phase:1,pass,logdata:\"fruit label\"""#;
        let parsed = parse(source).unwrap();
        assert_eq!(
            parsed.actions,
            r#""id:8,phase:1,pass,logdata:\"fruit label\"""#
        );
        assert!(
            parse(r#"SecRule REQUEST_METHOD "@streq GET" "id:8,phase:1,pass,msg:"fruit label"""#)
                .is_err()
        );
    }

    #[test]
    fn single_quoted_message_metadata_retains_nested_quotes_and_commas() {
        for action in [
            r#"msg:'quince "red, note"'"#,
            r#"tag:'pear "red, stamp"'"#,
            r#"logdata:'plum "red, crate"'"#,
        ] {
            let source =
                format!("SecRule REQUEST_METHOD \"@streq PATCH\" \"id:8,phase:1,pass,{action}\"");
            let parsed = parse(&source).unwrap();
            assert!(parsed.actions_closed);
            assert_eq!(parsed.actions, format!("\"id:8,phase:1,pass,{action}\""));
        }
    }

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
    fn parses_outer_quoted_targets_without_claiming_operator_envelopes() {
        for (source, expected) in [
            (
                r#"SecRule "REQUEST_METHOD, REQUEST_URI" "@streq GET" "id:990001,phase:1,pass,log""#,
                "REQUEST_METHOD, REQUEST_URI",
            ),
            (
                r#"SecRule "REQUEST_METHOD|REQUEST_URI" "@streq GET" "id:990002,phase:1,pass,log""#,
                "REQUEST_METHOD|REQUEST_URI",
            ),
        ] {
            let parsed = parse(source).unwrap();
            assert_eq!(parsed.targets, expected);
            assert_eq!(parsed.operator, r#""@streq GET""#);
            assert!(parsed.actions.contains("pass,log"));
        }
        for source in [
            r#"SecRule "REQUEST_METHOD,,REQUEST_URI" "@streq GET" "id:990003,phase:1,pass,log""#,
            r#"SecRule "REQUEST_METHOD|" "@streq GET" "id:990004,phase:1,pass,log""#,
        ] {
            let parsed = parse(source).unwrap();
            assert!(
                crate::target_list::parse(parsed.targets).is_err(),
                "{source}"
            );
        }
    }

    #[test]
    fn parses_action_update_ids_and_rejects_malformed_syntax() {
        let update =
            parse_action_update(r#"SecRuleUpdateActionById 123 "msg:'fruit label'""#).unwrap();
        assert_eq!(update.rule_id, 123);
        assert_eq!(
            parse_action_update(r#"SecRuleUpdateActionById 7730636769 "msg:x""#)
                .unwrap()
                .rule_id,
            7_730_636_769
        );
        assert_eq!(update.actions, r#""msg:'fruit label'""#);
        for input in [
            r#"SecRuleUpdateActionById nope "msg:x""#,
            r#"SecRuleUpdateActionById 1"#,
            r#"SecRuleUpdateActionById 1 "msg:x" trailing"#,
            r#"SecRuleUpdateActionById 18446744073709551616 "msg:x""#,
        ] {
            assert!(parse_action_update(input).is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn dispatches_other_declarations_without_semantic_lowering() {
        for (line, name, body) in [
            (
                r#"SecComponentSignature "OWASP_CRS/4.31.0""#,
                "SecComponentSignature",
                r#""OWASP_CRS/4.31.0""#,
            ),
            (
                r#"SecDefaultAction "phase:1,pass""#,
                "SecDefaultAction",
                r#""phase:1,pass""#,
            ),
            ("SecMarker END-SAMPLING", "SecMarker", "END-SAMPLING"),
        ] {
            let parsed = parse_directive(line).unwrap();
            assert_eq!(parsed.name, name);
            assert_eq!(parsed.body, body);
            assert_eq!(&line[parsed.span], line);
        }
        assert!(parse_directive("SecMarker").is_err());
        assert!(parse_directive("# comment").is_err());
    }

    #[test]
    fn declaration_grammar_rejects_unknown_or_missing_parameters() {
        for input in ["SecUnknown x", "SecMarker", "SecRuleEngine", "SecAuditLog"] {
            assert!(parse_directive(input).is_err(), "accepted {input:?}");
        }
        assert_eq!(
            parse_directive("SecRuleEngine On").unwrap().name,
            "SecRuleEngine"
        );
        for input in [
            "SecRuleEngine Invalid",
            "SecRuleEngine On Off",
            "SecRuleEngine",
        ] {
            assert!(parse_directive(input).is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn mixed_case_declaration_keeps_original_separator_bytes() {
        for separator in ["\t", "  "] {
            let input = format!("SeCwEbApPiD{separator}");
            let error = parse_config(&input).unwrap_err();
            // The parser's failure location is measured in the original line;
            // canonicalization must not collapse the source separator.
            assert_eq!(error.offset, input.trim_end().len());
        }
    }

    #[test]
    fn legacy_directives_require_nonempty_operands() {
        for input in [
            "SecTmpDir /tmp/",
            r#"SecTmpDir "/tmp/a b""#,
            "SecDataDir ./data",
            "SecTmpDir /tmp/a /tmp/b",
            "SecStatusEngine Detailed",
        ] {
            assert!(parse_directive(input).is_ok(), "rejected {input:?}");
        }
        for input in ["SecTmpDir", "SecDataDir", "SecStatusEngine"] {
            assert!(parse_directive(input).is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn directive_keyword_prefixes_are_disambiguated() {
        // Keep the overlap checks meaningful without relying on a generic
        // operand that is invalid for value-constrained directives.
        for (keyword, operand) in [
            ("SecAuditLog", "/var/log/modsec_audit.log"),
            ("SecAuditLogParts", "ABIJDEFHZ"),
            ("SecAuditLogRelevantStatus", r#""^(?:5|4(?!04))""#),
            ("SecAuditLogType", "Serial"),
            ("SecPcreMatchLimit", "1000"),
            ("SecPcreMatchLimitRecursion", "1000"),
            ("SecRequestBodyLimit", "13107200"),
            ("SecRequestBodyLimitAction", "Reject"),
            ("SecRequestBodyNoFilesLimit", "131072"),
            ("SecResponseBodyLimit", "524288"),
            ("SecResponseBodyLimitAction", "ProcessPartial"),
            ("SecRule", r#"REQUEST_METHOD "@streq GET""#),
            ("SecRuleEngine", "On"),
        ] {
            let input = format!("{keyword} {operand}");
            assert_eq!(parse_directive(&input).unwrap().name, keyword);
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
    fn parses_chained_rule_continuation_without_actions() {
        let input = r#"SecRule TX:EARLY_BLOCKING "@eq 1""#;
        let parsed = parse(input).unwrap();
        assert_eq!(parsed.targets, "TX:EARLY_BLOCKING");
        assert_eq!(parsed.operator, r#""@eq 1""#);
        assert_eq!(parsed.actions, "");
    }

    #[test]
    fn accepts_native_final_unterminated_action_only_at_eof() {
        for newline in ["", "\n"] {
            let input = format!(
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:76124,phase:1,pass,nolog{newline}"
            );
            let parsed = parse(&input).unwrap();
            assert!(parsed.actions.starts_with('"'));
            assert!(!parsed.actions_closed);
            assert_eq!(&input[parsed.actions_span.clone()], parsed.actions);
        }
        let complete =
            parse(r#"SecRule REQUEST_METHOD "@streq POST" "id:1,phase:1,pass""#).unwrap();
        assert!(complete.actions_closed);
        assert_eq!(
            &r#"SecRule REQUEST_METHOD "@streq POST" "id:1,phase:1,pass""#[complete.actions_span],
            complete.actions
        );
        assert!(
            parse("SecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,pass\"\nSecRule").is_err()
        );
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

    #[test]
    fn sec_rule_errors_keep_peg_byte_offsets_after_utf8_and_line_endings() {
        // The former line/column reconstruction counted Unicode scalar values
        // in the column, shifting these offsets left of PEG's byte location.
        // Keep ASCII and UTF-8 examples paired so this guards the regression,
        // rather than merely checking that an offset happens to be in bounds.
        for (target, newline) in [
            ("REQUEST_METHOD", "\n"),
            ("\"apple\"", "\n"),
            ("\"🍎\"", "\n"),
            ("\"🍐\"", "\r\n"),
        ] {
            let input = format!("SecRule {target}{newline}\"@streq GET");
            let error = parse(&input).expect_err("unterminated final action must fail");
            assert_eq!(error.offset, input.len(), "input={input:?}");
            assert!(input.is_char_boundary(error.offset));
        }

        let input = "SecRule \"🍎\" \"@streq GET\" \"id:1,phase:1,pass\" trailing";
        let error = parse(input).expect_err("trailing token must fail");
        assert!(error.offset > input.find("🍎").unwrap() + "🍎".len());
        assert!(error.offset <= input.len());
        assert!(input.is_char_boundary(error.offset));
        let peg_error = statement::sec_rule(input).unwrap_err();
        let reconstructed = input
            .split_inclusive('\n')
            .take(peg_error.location.line.saturating_sub(1))
            .map(str::len)
            .sum::<usize>()
            + peg_error.location.column.saturating_sub(1);
        assert!(
            reconstructed < error.offset,
            "old character-column mapping {reconstructed} should precede PEG byte offset {}",
            error.offset
        );
    }

    #[test]
    fn parses_static_tag_target_update_and_rejects_invalid_forms() {
        for input in [
            r#" SecRuleUpdateTargetByTag   "fruit-tag"   "ARGS:fruit" "#,
            "\tSecRuleUpdateTargetByTag\t'fruit-tag'\t'ARGS:fruit'",
        ] {
            let parsed = parse_tag_target_update(input).unwrap();
            assert_eq!(parsed.tag, "fruit-tag");
            assert!(parsed.target.contains("ARGS:fruit"));
        }
        for (line, target) in [
            ("SecRuleUpdateTargetByTag test !ARGS", "!ARGS"),
            (
                "SecRuleUpdateTargetByTag test !ARGS:'/.*y$/'",
                "!ARGS:'/.*y$/'",
            ),
            ("SecRuleUpdateTargetByTag test !ARGS:/ke/", "!ARGS:/ke/"),
            ("SecRuleUpdateTargetByTag test !ARGS:ref", "!ARGS:ref"),
        ] {
            assert_eq!(parse_tag_target_update(line).unwrap().target, target);
        }
        for input in [
            r#"SecRuleUpdateTargetByTag "fruit-tag""#,
            r#"SecRuleUpdateTargetByTag "fruit-tag" "ARGS:fruit" trailing"#,
            r#"SecRuleUpdateTargetByTag "" "ARGS:fruit""#,
        ] {
            assert!(
                parse_tag_target_update(input).is_err(),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn parses_typed_target_update_and_rejects_malformed_forms() {
        let parsed =
            parse_target_update(r#"SecRuleUpdateTargetById 942100 "ARGS:password""#).unwrap();
        assert_eq!(parsed.rule_id, 942100);
        assert_eq!(parsed.targets, r#""ARGS:password""#);
        for input in [
            "SecRuleUpdateTargetById x \"ARGS\"",
            "SecRuleUpdateTargetById 0",
            "SecRuleUpdateTargetById 4 \"unterminated",
            "SecRuleUpdateTargetById 4 \"ARGS\" trailing",
        ] {
            assert!(parse_target_update(input).is_err(), "accepted {input:?}");
        }
    }
}
