//! Generated parsers for action-list payloads and the bounded terminal-message
//! spelling. PEG handles syntax; source framing and physical EOF eligibility
//! remain the responsibility of SourceMap/compiler.
//!
//! This module deliberately parses syntax only: it neither validates action
//! names nor applies their semantics. Spans are UTF-8 byte ranges in `source`.

/// One syntactic action, retaining its original trimmed spelling and span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    /// Action name, or the complete bare action for an action without `:`.
    pub name: &'a str,
    /// Optional argument after the first colon, with surrounding whitespace removed.
    pub argument: Option<&'a str>,
    /// Whether the argument was preceded by whitespace after its separator.
    pub argument_has_leading_whitespace: bool,
    /// Source byte range covering the trimmed entry.
    pub span: std::ops::Range<usize>,
}

/// Syntax error with byte offset in the action-list payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset at which parsing could not continue.
    pub offset: usize,
}
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid action list at byte {}", self.offset)
    }
}
impl std::error::Error for ParseError {}

peg::parser! {
    grammar actions() for str {
        // Match the released native free-text escape alternatives, rather than
        // treating every RHS equals as an action delimiter. A non-backslash
        // prefix belongs to each escape token; macro expansion is a separate
        // token and cannot supply that prefix. Preserve all source bytes.
        rule equals_escape() = !"\\" [_] ("\\\\")* "\\="
        rule assignment_macro() = "%{" (!"}" [_])* "}"
        pub rule assignment_equals() = (assignment_macro() / equals_escape() / !("=" / "%{") [_])* ![_]
        // The same free-text tokens lex the destination before the operation.
        // In `name=\=fruit`, the first equals anchors an escape token and is
        // part of the name, not an assignment operation (native longest match).
        rule assignment_target_token() -> bool = assignment_macro() { true }
            / equals_escape() { false } / !("=" / "%{") [_] { false }
        pub rule assignment_target_ends_in_macro() -> bool =
            tokens:assignment_target_token()* ![_] { tokens.last() == Some(&true) }
        pub rule assignment_separator() -> Option<usize> =
            assignment_target_token()*
            separator:position!() rest:$("=" [_]* / ![_])
            { if rest.is_empty() { None } else { Some(separator) } }
        // The released scanner consumes `}%` together unless the percent
        // starts the next macro. Only template bytes participate; substituted
        // data must never be rescanned or stripped.
        rule destination_macro() -> &'input str =
            token:$(assignment_macro()) ("%" !"{")? { token }
        pub rule destination_template() -> String =
            tokens:(destination_macro() / token:$(!"%{" [_]) { token })* ![_]
            { tokens.concat() }
        rule ws() = quiet!{[' ' | '\t' | '\r' | '\n']*}
        // Escape pairs must be recognized before ordinary characters; otherwise
        // the latter can consume the backslash and expose an escaped delimiter.
        rule quoted() = ("\"" (!("\"" / "\\") [_] / "\\" [_])* "\"") / ("'" (!("'" / "\\") [_] / "\\" [_])* "'")
        rule name() = (!("," / ":" / "\"" / "'") [_])+
        rule bare() = (!("," / "\"" / "'") [_])+
        // The native action scanner admits apostrophes in an unquoted msg
        // value (e.g. the suffix left by a comma-delimited setvar).
        rule message_bare() = !"'" ("\\" [_] / !("," / "\"" / "'") [_])+ "'"?
        rule value() = quoted() / bare()
        rule setvar_name() = ['s' | 'S'] ['e' | 'E'] ['t' | 'T'] ['v' | 'V'] ['a' | 'A'] ['r' | 'R']
        // Once setvar takes its unquoted path, apostrophes (including lone or
        // unbalanced ones) are value bytes in v3.0.17, not quote delimiters.
        // A balanced single-quoted argument is consumed by `quoted()` first.
        rule setvar_bare() = (!("," / "\"") [_])+
        // v3.0.17's action-list scanner treats commas as delimiters even
        // inside a quoted setvar argument. Do not let the generic quoted
        // value rule shield them; a comma terminates this item.
        // A comma ends setvar even when its opening quote has no matching
        // close. Native v3.0.17 treats that leading quote as decoration on
        // the value, then resumes parsing at the next action.
        rule setvar_quoted() = "'" (!("," / "'" / "\\") [_] / "\\" [_])* ("'" / &",") / "\"" (!("," / "\"" / "\\") [_] / "\\" [_])* ("\"" / &",")
        rule setvar_item() -> (usize, usize) = ws() start:position!() setvar_name() ":" (setvar_quoted() / setvar_bare()) end:position!() ws() { (start,end) }
        rule message_item() -> (usize, usize) = ws() start:position!() ['m' | 'M'] ['s' | 'S'] ['g' | 'G'] ":" (quoted() / message_bare()) end:position!() ws() { (start,end) }
        // Native v3.0.17 preserves escaped quotes in unquoted logdata values.
        // Keep this recovery scoped to logdata; ordinary action values retain
        // their existing quoting rules.
        rule logdata_bare() = ("\\" [_] / !("," / "'") [_])+
        rule logdata_item() -> (usize, usize) = ws() start:position!() ['l' | 'L'] ['o' | 'O'] ['g' | 'G'] ['d' | 'D'] ['a' | 'A'] ['t' | 'T'] ['a' | 'A'] ":" (quoted() / logdata_bare()) end:position!() ws() { (start,end) }
        // Unlike generic escaped strings, native Rev's single-quoted token
        // excludes apostrophes outright and retains backslashes literally.
        rule revision_name() = ['r' | 'R'] ['e' | 'E'] ['v' | 'V']
        // Native action spelling permits an xmlns URI in single quotes inside
        // the enclosing double-quoted SecRule action list.
        rule xmlns_item() -> (usize, usize) = ws() start:position!() ['x' | 'X'] ['m' | 'M'] ['l' | 'L'] ['n' | 'N'] ['s' | 'S'] ":" (!("," / "\"") [_])* end:position!() ws() { (start, end) }
        // ctl values are opaque scanner operands; v3 accepts apostrophes in
        // selector names such as ARGS:foo'bar inside the enclosing quotes.
        rule ctl_item() -> (usize, usize) = ws() start:position!() ['c' | 'C'] ['t' | 'T'] ['l' | 'L'] ":" (!("," / "\"") [_])* end:position!() ws() { (start, end) }
        rule revision_item() -> (usize, usize) = ws() start:position!() revision_name() ":" "'" (!"'" [_])* "'" end:position!() ws() { (start, end) }
        pub rule terminal_revision_operand() -> usize =
            (item() ",")* ws() revision_name() ":" !"'" start:position!()
            (!("," / "'") [_])* ![_] { start }
        rule ordinary_item() -> (usize, usize) = revision_item() / message_item() / logdata_item() / xmlns_item() / ctl_item() / (ws() start:position!() name() (":" value())? end:position!() ws() { (start,end) })
        rule initcol_name() = ['i' | 'I'] ['n' | 'N'] ['i' | 'I'] ['t' | 'T'] ['c' | 'C'] ['o' | 'O'] ['l' | 'L']
        rule initcol_item() -> (usize, usize) = ws() start:position!() initcol_name() ":" ("ip=" / "global=" / "resource=") quoted() end:position!() ws() { (start,end) }
        rule item() -> (usize, usize) = setvar_item() / initcol_item() / ordinary_item()
        // At physical EOF the released scanner treats the outer quote after
        // setrsc: as an opening predicate quote. The following physical text
        // supplies the resource label; this is not an empty key.
        pub rule terminal_resource_prefix() -> usize =
            (item() ",")* ws() start:position!()
            ['s' | 'S'] ['e' | 'E'] ['t' | 'T'] ['r' | 'R'] ['s' | 'S'] ['c' | 'C'] ":" ![_]
            { start }

        // Plain terminal text stays in the native double-quoted predicate,
        // including apparent comments and unquoted directive words. Escapes,
        // nested quotes and macro-bearing suffixes need separate lowering.
        pub rule terminal_resource_text() =
            (!['"' | '\'' | '\\' | '%' | '\0'] [_])+ ![_]

        pub rule list() -> Vec<(usize, usize)> = ws() first:item() rest:("," next:item() { next })* ws() ![_] { let mut values = vec![first]; values.extend(rest); values }

        // Released scanner FREE_TEXT_QUOTE excludes apostrophes, not commas
        // or outer double quotes. A bare numeric metadata operand can therefore
        // own the rest of the document. Recognize the apostrophe-free terminal
        // path separately; the loader checks the physical document suffix.
        rule numeric_metadata_name() =
            ['a' | 'A'] ['c' | 'C'] ['c' | 'C'] ['u' | 'U'] ['r' | 'R'] ['a' | 'A'] ['c' | 'C'] ['y' | 'Y'] /
            ['m' | 'M'] ['a' | 'A'] ['t' | 'T'] ['u' | 'U'] ['r' | 'R'] ['i' | 'I'] ['t' | 'T'] ['y' | 'Y']
        rule bare_numeric_start() = ws() numeric_metadata_name() ":" !['\'' | '"']
        pub rule terminal_numeric_end() -> usize =
            (!bare_numeric_start() item() ",")* ws() numeric_metadata_name() ":"
            !['\'' | '"'] (!['\'' | '"' | ','] [_])+ end:position!()
            (!"'" [_])* ![_] { end }

        // The same longest-match token can cross logical lines. Its first
        // unescaped apostrophe is not a new action opening quote: scanning
        // resumes there in the action state and ordinary quoted text rejects.
        // Return the operand start so the loader can inspect the physical
        // document rather than only this logical action list.
        pub rule bare_numeric_operand() -> usize =
            (!bare_numeric_start() item() ",")* ws() numeric_metadata_name() ":"
            !['\'' | '"'] start:position!() [_]* { start }

        rule numeric_free_text() = (!"\\" [_] "\\" "'" / !['\\' | '\''] [_])+
        pub rule numeric_apostrophe_boundary() = numeric_free_text() "'" [_]*

        // Diagnostic-only recovery: consume complete entries, then identify
        // the name before a value separator at the first incomplete entry.
        // This does not admit any additional action syntax.
        pub rule incomplete_action() -> &'input str =
            (item() ",")* ws() name:$(name()) ":" [_]* { name.trim() }

        // Match the bounded, observed unterminated terminal spelling. The
        // repeated prefix is deliberately greedy, so the separator is the
        // final comma exactly as in the former split-at-last-comma recognizer.
        // This is not general message/action syntax.
        pub rule terminal_message() -> (usize, usize, usize) =
            prefix:$((!("," ['m' | 'M'] ['s' | 'S'] ['g' | 'G'] ":") [_])*)
            "," ['m' | 'M'] ['s' | 'S'] ['g' | 'G'] ":" "'"
            label_start:position!()
            label:$( (!['%' | '\'' | ':' | '\\' | ' ' | '\t' | '\r' | '\n' | '\x00'..='\x1f' | '\x7f'] [_])+ )
            ![_]
            { (label_start, label_start + label.len(), prefix.len()) }

        // Complete action entries establish the scanner state before the
        // final bare or single-quoted open message predicate. Unlike a substring search this
        // cannot select text inside an earlier quoted action argument.
        pub rule open_message() -> (usize, usize) =
            (item() ",")* start:position!()
            ['m' | 'M'] ['s' | 'S'] ['g' | 'G'] ":" "'"?
            label:position!()
            (!['%' | '\'' | '"' | '\\' | ',' | ':' | ' ' | '\t' | '\r' | '\n' | '\x00'..='\x1f' | '\x7f'] [_])+
            ![_] { (start, label) }

        // A terminal tag uses the same narrow ordinary-text recovery as the
        // terminal message case. Keep it separate from the general list rule.
        pub rule terminal_tag() -> (usize, usize, usize) =
            prefix:$((!("," ['t' | 'T'] ['a' | 'A'] ['g' | 'G'] ":") [_])*)
            "," ['t' | 'T'] ['a' | 'A'] ['g' | 'G'] ":" "'"
            label_start:position!()
            // The observed native terminal tag-label scanner retains an
            // embedded CR as ordinary label data. Keep all other control
            // bytes excluded; physical line endings are stripped by the
            // caller before this bounded terminal-suffix rule runs.
            label:$( (!['%' | '\'' | '\\' | '\n' | '\x00'..='\x08' | '\x0a'..='\x1f' | '\x7f'] [_])+ )
            ![_]
            { (label_start, label_start + label.len(), prefix.len()) }
    }
}

/// Lower only the released terminal predicate-quote spelling, preserving bytes.
pub(crate) fn recover_terminal_resource(source: &str, ending: &str) -> Option<String> {
    actions::terminal_resource_text(ending).ok()?;
    actions::terminal_resource_prefix(source).ok()?;
    Some(format!("{source}'{ending}'"))
}

/// Restore the bytes owned by a bare Rev scanner token at physical EOF.
/// The caller supplies the closing outer quote, its padding and physical ending.
/// A comma or apostrophe is a scanner boundary, not part of this recovery.
pub(crate) fn recover_terminal_revision(source: &str, ending: &str) -> Option<String> {
    let operand = actions::terminal_revision_operand(source).ok()?;
    if ending.contains([',', '\'']) {
        return None;
    }
    Some(format!(
        "{}'{}{ending}'",
        &source[..operand],
        &source[operand..]
    ))
}

pub(crate) fn incomplete_action(source: &str) -> Option<&str> {
    actions::incomplete_action(source).ok()
}

/// Locate the operation after native free-text destination tokens.
/// An escaped equals can absorb its preceding equals into the destination.
pub(crate) fn assignment_separator(value: &str) -> Result<Option<usize>, ParseError> {
    actions::assignment_separator(value).map_err(|error| ParseError {
        offset: error.location.offset,
    })
}

/// A quoted bare target cannot close immediately after a macro in the native
/// destination scanner: its closing quote is consumed as destination free text.
pub(crate) fn assignment_destination_template(value: &str) -> Result<String, ParseError> {
    actions::destination_template(value).map_err(|error| ParseError {
        offset: error.location.offset,
    })
}

pub(crate) fn assignment_target_ends_in_macro(value: &str) -> bool {
    actions::assignment_target_ends_in_macro(value).unwrap_or(false)
}

/// Whether RHS equals are admitted by native ordinary setvar free-text tokens.
pub(crate) fn assignment_equals_are_escaped(value: &str) -> bool {
    actions::assignment_equals(value).is_ok()
}

/// End of the first bare numeric operand when its remaining action bytes
/// belong to the native apostrophe-free terminal token, not subsequent actions.
pub(crate) fn terminal_numeric_end(source: &str) -> Option<usize> {
    actions::terminal_numeric_end(source).ok()
}

/// Start of the first unquoted numeric operand after complete action entries.
pub(crate) fn bare_numeric_operand(source: &str) -> Option<usize> {
    actions::bare_numeric_operand(source).ok()
}

/// Whether the released free-text token stops at an apostrophe before EOF.
pub(crate) fn numeric_apostrophe_boundary(source: &str) -> bool {
    actions::numeric_apostrophe_boundary(source).is_ok()
}

/// Parse ordered, repeated actions. Commas delimit actions, including in setvar.
pub fn parse(source: &str) -> Result<Vec<Entry<'_>>, ParseError> {
    let spans = actions::list(source).map_err(|e| {
        let offset = e.location.offset.min(source.len());
        ParseError { offset }
    })?;
    spans
        .into_iter()
        .map(|(start, end)| {
            let raw = &source[start..end];
            let trim = raw.trim();
            let lead = raw.len() - raw.trim_start().len();
            let begin = start + lead;
            let finish = begin + trim.len();
            let (name, argument) = match trim.find(':') {
                Some(colon) => (trim[..colon].trim(), Some(trim[colon + 1..].trim())),
                None => (trim, None),
            };
            let argument_has_leading_whitespace = trim.find(':').is_some_and(|colon| {
                trim[colon + 1..]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace)
            });
            let permits_empty_flag_argument = argument.is_some_and(str::is_empty)
                && (name.eq_ignore_ascii_case("log") || name.eq_ignore_ascii_case("nolog"));
            if name.is_empty()
                || (argument.is_some_and(str::is_empty) && !permits_empty_flag_argument)
            {
                return Err(ParseError { offset: begin });
            }
            Ok(Entry {
                name,
                argument,
                argument_has_leading_whitespace,
                span: begin..finish,
            })
        })
        .collect()
}

fn strip_terminal_ending(source: &str) -> &str {
    let end = source
        .as_bytes()
        .iter()
        .rposition(|byte| !matches!(byte, b'\r' | b'\n'))
        .map_or(0, |index| index + 1);
    &source[..end]
}
/// Parse the narrowly observed v3.0.17 terminal `msg:'label` spelling.
/// The caller must establish that the outer action field is closed and ends
/// at the physical end of the complete source document. The native retained
/// message includes that outer double quote, so it is returned separately.
pub(crate) fn parse_terminal_message<'a>(
    source: &'a str,
    physical_ending: &str,
) -> Result<Option<(Vec<Entry<'a>>, String)>, ParseError> {
    if (source.ends_with("\r\n") || source.ends_with('\n')) && physical_ending.is_empty() {
        return Ok(None);
    }
    // The action payload is a logical record and omits the physical record
    // terminator. Preserve it from the original source-line provenance.
    let candidate = source;
    let Ok((label_start, label_end, prefix_len)) = actions::terminal_message(candidate) else {
        return Ok(None);
    };
    let prefix = &candidate[..prefix_len];
    let label = &candidate[label_start..label_end];
    // This conservative subset follows the pristine v3.0.17 scanner's byte
    // classes for the known msg predicate state: ASCII alphanumerics and
    // non-ASCII scalars other than whitespace/control cannot introduce its
    // ASCII delimiters, escapes, macros, or continuations. The measured source
    // path's exclusive [^%'] longest-match branch therefore consumes the
    // suffix as text. This is not a claim about other prefixes or full native
    // label syntax; see FINAL-ACTION-DELIMITER-001.
    // Apply the scanner state's byte class to the source bytes, rather than
    // treating punctuation as a Rust character category. In this measured
    // ordinary-text subset, `%` begins macro syntax and `'` closes the inner
    // predicate; whitespace/control bytes, backslash escapes, and physical
    // line breaks remain outside the recovery subset. A colon is ordinary
    // free text in the native `[^%']` branch, but this narrowly recovered
    // action-list form keeps colon outside the subset because it also serves
    // as the action name/argument boundary in the generated action parser.
    let actions = if prefix.is_empty() {
        Vec::new()
    } else {
        parse(prefix)?
    };
    let mut message = label.to_owned();
    message.push('"');
    message.push_str(physical_ending);
    Ok(Some((actions, message)))
}

/// Recognize an ordinary open message after complete actions. Physical EOF
/// and the available outer quote are resolved by the source loader, not PEG.
pub(crate) fn open_message(source: &str) -> Option<(&str, &str)> {
    let (start, label) = actions::open_message(source).ok()?;
    Some((source[..start].trim_end_matches(','), &source[label..]))
}

/// Parse the narrowly observed ordinary-text terminal `tag:'label` spelling.
/// Physical framing eligibility is enforced by the source/compiler caller.
pub(crate) fn parse_terminal_tag<'a>(
    source: &'a str,
    horizontal_padding: &str,
    physical_ending: &str,
) -> Result<Option<(Vec<Entry<'a>>, String)>, ParseError> {
    if (source.ends_with("\r\n") || source.ends_with('\n')) && physical_ending.is_empty() {
        return Ok(None);
    }
    let candidate = strip_terminal_ending(source);
    // PEG repetition cannot backtrack across an earlier complete tag: its
    // prefix stops at the first `,tag:` even when that candidate is closed.
    // Try each literal tag boundary in source order; only a candidate whose
    // suffix is the terminal ordinary unterminated spelling and whose prefix
    // is a complete ordinary action list is eligible.
    let mut search_from = 0;
    while let Some(relative) = candidate[search_from..].find(',') {
        let start = search_from + relative;
        let tag_end = start + 5;
        let is_tag = candidate
            .get(start + 1..tag_end)
            .is_some_and(|name| name.eq_ignore_ascii_case("tag:"));
        if is_tag && candidate.as_bytes().get(tag_end) == Some(&b'\'') {
            let suffix = &candidate[start..];
            if let Ok((label_start, label_end, prefix_len)) = actions::terminal_tag(suffix) {
                let prefix_end = start + prefix_len;
                let prefix = &candidate[..prefix_end];
                let parsed_prefix = if prefix.is_empty() {
                    Ok(Vec::new())
                } else {
                    parse(prefix)
                };
                if let Ok(actions) = parsed_prefix {
                    let mut tag = suffix[label_start..label_end].to_owned();
                    tag.push('"');
                    tag.push_str(horizontal_padding);
                    tag.push_str(physical_ending);
                    return Ok(Some((actions, tag)));
                }
            }
        }
        search_from = start + 1;
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setvar_quoted_comma_remains_an_action_delimiter() {
        let input = r#"id:900990, phase:2, setvar:'tx.foo=one,two', msg:'a:b "quoted" value', log, id:901120"#;
        assert!(parse(input).is_err());
    }

    #[test]
    fn malformed_lists_have_error_offsets() {
        for input in [",id:1", "id:1,", "id:1,,phase:2", "name:", "id:'broken"] {
            let error = parse(input).unwrap_err();
            assert!(error.offset <= input.len(), "{input}: {error:?}");
        }
        assert_eq!(parse("").unwrap_err().offset, 0);
    }

    #[test]
    fn setvar_accepts_unquoted_inner_apostrophes_without_weakening_other_actions() {
        for literal in ["''", "can't", "pear's skin"] {
            let source = format!("id:1,phase:1,setvar:GLOBAL.label={literal},pass");
            let parsed = parse(&source).unwrap();
            assert_eq!(parsed[2].name, "setvar");
            assert_eq!(
                parsed[2].argument,
                Some(format!("GLOBAL.label={literal}").as_str())
            );
        }
        for literal in ["setvar:TX.label=unfinished'", "setvar:TX.label='unfinished"] {
            assert!(parse(literal).is_ok(), "rejected literal bytes {literal:?}");
        }
        assert!(parse("setvar:TX.label=unfinished\"").is_err());
        assert!(parse("msg:can't").is_err());
        assert!(parse("msg:'ordinary label'").is_ok());
        assert!(parse("setvar:'TX.label=pear'").is_ok());
    }

    #[test]
    fn accepts_escaped_apostrophes_but_rejects_dangling_escapes_and_controls() {
        let input = r#"msg:'lama\'s\'hell', logdata:'prefix \'UP\' suffix'"#;
        let parsed = parse(input).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].argument, Some(r#"'lama\'s\'hell'"#));
        for malformed in [
            "msg:'unfinished\\'",
            "msg:'unterminated",
            "msg:'x' trailing garbage",
        ] {
            assert!(
                parse(malformed).is_err(),
                "accepted malformed input: {malformed}"
            );
        }
    }

    #[test]
    fn handles_action_boundaries_and_multiline_whitespace() {
        let parsed = parse("\n id:901125,\n phase:2 \n").unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "id");
        assert_eq!(parsed[1].argument, Some("2"));
    }

    #[test]
    fn syntax_error_offsets_are_utf8_bytes_and_multiline_aware() {
        let source = "msg:'piña";
        assert_eq!(parse("msg:'piña").unwrap_err().offset, source.len());
        assert_eq!(parse("msg:'pear").unwrap_err().offset, "msg:'pear".len());
        let source = "
msg:'piña";
        assert_eq!(parse(source).unwrap_err().offset, source.len());
    }

    #[test]
    fn terminal_message_recovery_accepts_the_source_justified_unicode_subset() {
        for label in [
            "AbC7",
            "Z9x2",
            "17",
            "204",
            "梨",
            "桃",
            "манго",
            "банан",
            "🍐",
            "🍒",
            "A🍐",
            "桃🍒",
            "梨、桃",
            "梨！桃",
            "梨★桃",
            "piña",
            "梨‍桃",
        ] {
            let source = format!("id:98641,phase:1,pass,log,msg:'{label}");
            let parsed = parse_terminal_message(&source, "").unwrap();
            assert!(parsed.is_some(), "measured plain token {label:?}");
        }
        let parsed = parse_terminal_message("id:98641,phase:1,pass,log,msg:'🥝李", "").unwrap();
        let (actions, message) = parsed.expect("terminal metadata form");
        assert_eq!(
            actions.iter().map(|entry| entry.name).collect::<Vec<_>>(),
            ["id", "phase", "pass", "log"]
        );
        assert_eq!(message, "🥝李\"");
        for label in ["pear!", "pear?", "pear;", "pear-"] {
            assert!(
                parse_terminal_message(&format!("id:1,phase:1,pass,msg:'{label}"), "\n",)
                    .unwrap()
                    .is_some()
            );
        }
        for other in [
            "id:1,phase:1,pass,msg:'ordinary label",
            "id:1,phase:1,pass,msg:'label%",
            "id:1,phase:1,pass,msg:'label ",
            "id:1,phase:1,pass,msg:'label:tag",
            "id:1,phase:1,pass,msg:'label',logdata:'trailing",
            "id:1,phase:1,pass,msg:'label,tag:'fruit",
            "id:1,phase:1,pass,msg:'label\\",
            "id:1,phase:1,pass,msg:'label\n",
        ] {
            assert!(
                parse_terminal_message(other, "").unwrap().is_none(),
                "{other:?}"
            );
        }
    }
}

#[cfg(test)]
mod terminal_numeric_tests {
    use super::terminal_numeric_end;

    #[test]
    fn terminal_numeric_path_retains_prefix_but_not_suffix_entries() {
        for source in [
            "id:3,accuracy:4,nolog",
            "id:3,msg:'apple',mAtUrItY:6,accuracy:4",
            "id:3,accuracy:'4',maturity:6,nolog",
        ] {
            let end = terminal_numeric_end(source).unwrap();
            assert!(!source[..end].ends_with("nolog"));
            assert!(source[end..].starts_with(','));
        }
    }

    #[test]
    fn quoted_and_apostrophe_boundaries_do_not_take_terminal_path() {
        for source in [
            "id:3,accuracy:'4',nolog",
            "id:3,maturity:'6'",
            "id:3,accuracy:4,maturity:'6'",
            "id:3,msg:'accuracy:4',nolog",
        ] {
            assert_eq!(terminal_numeric_end(source), None, "{source}");
        }
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::{bare_numeric_operand, numeric_apostrophe_boundary};

    #[test]
    fn generated_prefix_selects_first_bare_operand_not_quoted_labels() {
        for source in [
            "id:2,accuracy:7",
            "id:2,msg:'apple',maturity:3",
            "id:2,accuracy:'7',maturity:3",
        ] {
            let start = bare_numeric_operand(source).unwrap();
            assert!(matches!(&source[start..], "7" | "3"));
        }
        for source in [
            "id:2,accuracy:'7'",
            "id:2,msg:'accuracy:7'",
            "id:2,maturity:'3',accuracy:'7'",
        ] {
            assert_eq!(bare_numeric_operand(source), None);
        }
    }

    #[test]
    fn numeric_boundary_is_the_physical_apostrophe_not_double_quote_or_comma() {
        assert!(numeric_apostrophe_boundary(
            "7\"\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:3,msg:'peach'\"\n"
        ));
        assert!(numeric_apostrophe_boundary("3,msg:'green pear'"));
        assert!(!numeric_apostrophe_boundary("7,nolog\"\n"));
    }
}

#[cfg(test)]
mod assignment_destination_tests {
    use super::{assignment_separator, assignment_target_ends_in_macro};

    #[test]
    fn operation_follows_longest_destination_free_text() {
        for (source, expected) in [
            ("TX.trace=lychee", Some(8)),
            (r"TX.trace=\=lychee", None),
            (r"TX.trace=\\\=lychee", None),
            (r"TX.trace=\=lychee=pear", Some(17)),
            (r"TX.trace=\=%{TX.seed}", None),
            (r"TX.trace=%{TX.seed}\=pear", Some(8)),
            ("TX.fruit", None),
        ] {
            assert_eq!(assignment_separator(source).unwrap(), expected, "{source}");
        }
        assert!(assignment_separator("TX.%{unfinished").is_err());
    }

    #[test]
    fn terminal_macro_boundary_requires_a_macro_token_not_a_literal_brace() {
        assert!(assignment_target_ends_in_macro(r"TX.trace=\=%{TX.seed}"));
        assert!(!assignment_target_ends_in_macro(r"TX.trace=\=%{TX.seed}x}"));
        assert!(!assignment_target_ends_in_macro("TX.trace=lychee"));
    }
}

#[cfg(test)]
mod destination_template_tests {
    #[test]
    fn macro_close_percent_is_syntax_but_adjacent_macro_start_is_preserved() {
        for (source, expected) in [
            ("TX.pre%{TX.label}%", "TX.pre%{TX.label}"),
            ("TX.pre%{TX.label}%tail", "TX.pre%{TX.label}tail"),
            ("TX.%{TX.first}%{TX.second}", "TX.%{TX.first}%{TX.second}"),
            ("TX.pre%fix%{TX.label}", "TX.pre%fix%{TX.label}"),
        ] {
            assert_eq!(
                super::assignment_destination_template(source).unwrap(),
                expected
            );
        }
        assert!(super::assignment_destination_template("TX.%{unfinished").is_err());
    }
}
