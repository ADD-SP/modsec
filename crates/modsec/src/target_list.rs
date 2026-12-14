//! Generated syntax-only parser for SecRule target lists.
//!
//! Targets remain borrowed source slices and retain byte spans. This module
//! does not resolve variables, apply exclusions, or lower rules for execution.

/// One parsed target in its original source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target<'a> {
    /// Variable name, such as `ARGS` or `REQUEST_HEADERS`.
    pub variable: &'a str,
    /// Optional collection key or selector following `:`.
    pub selector: Option<&'a str>,
    /// Whether this target is excluded with a leading `!`.
    pub excluded: bool,
    /// Original byte range in the target-list source.
    pub span: std::ops::Range<usize>,
}

/// Syntax error with a byte offset in the target-list source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset at which parsing could not continue.
    pub offset: usize,
}
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid target list at byte {}", self.offset)
    }
}
impl std::error::Error for ParseError {}

peg::parser! {
    grammar targets() for str {
        rule ws() = [' ' | '\t' | '\r' | '\n']*
        rule word() = (!("|" / ":" / "!" / "," / " " / "\t" / "\r" / "\n" / "\"" / "'") [_])+
        rule selector() = ("'" (!"'" [_])* "'") / ("\"" (!"\"" [_])* "\"") / (!("'" / "\"") !("|" / "," / " " / "\t" / "\r" / "\n") [_])+
        rule target() -> (usize, usize) = ws() start:position!() "!"? word() (":" selector())? end:position!() ws() { (start, end) }
        pub rule list() -> Vec<(usize, usize)> = ws() first:target() rest:("|" next:target() { next })* ws() ![_] { let mut v = vec![first]; v.extend(rest); v }
    }
}

/// Parse pipe-separated targets, preserving order, exclusions, selectors, and spans.
pub fn parse(source: &str) -> Result<Vec<Target<'_>>, ParseError> {
    let ranges = targets::list(source).map_err(|e| {
        let offset = source
            .split_inclusive('\n')
            .take(e.location.line.saturating_sub(1))
            .map(str::len)
            .sum::<usize>()
            + e.location.column.saturating_sub(1);
        ParseError { offset }
    })?;
    ranges
        .into_iter()
        .map(|(start, end)| {
            let raw = &source[start..end];
            let text = raw.trim();
            let leading = raw.len() - raw.trim_start().len();
            let offset = start + leading;
            let (excluded, body) = text.strip_prefix('!').map_or((false, text), |s| (true, s));
            let (variable, selector) = body
                .split_once(':')
                .map_or((body, None), |(a, b)| (a, Some(b)));
            if variable.is_empty() || selector.is_some_and(str::is_empty) {
                return Err(ParseError { offset });
            }
            Ok(Target {
                variable,
                selector,
                excluded,
                span: offset..offset + text.len(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_crs_target_list_with_order_exclusion_and_selectors() {
        let input = "REQUEST_FILENAME|REQUEST_COOKIES|!REQUEST_COOKIES:session|ARGS_NAMES|ARGS|XML:/*|XML://@*";
        let parsed = parse(input).unwrap();
        assert_eq!(parsed.len(), 7);
        assert_eq!(parsed[2].variable, "REQUEST_COOKIES");
        assert!(parsed[2].excluded);
        assert_eq!(parsed[2].selector, Some("session"));
        assert_eq!(parsed[5].selector, Some("/*"));
        assert_eq!(&input[parsed[6].span.clone()], "XML://@*");
    }

    #[test]
    fn actual_crs_901120_and_901125_operands_are_single_collection_targets() {
        let a = parse("&TX:blocking_paranoia_level").unwrap();
        let b = parse("&TX:detection_paranoia_level").unwrap();
        assert_eq!(
            (a[0].variable, a[0].selector),
            ("&TX", Some("blocking_paranoia_level"))
        );
        assert_eq!(
            (b[0].variable, b[0].selector),
            ("&TX", Some("detection_paranoia_level"))
        );
    }

    #[test]
    fn accepts_quoted_key_and_rejects_malformed_lists() {
        let parsed = parse("ARGS:'user name'|!REQUEST_HEADERS:\"X-Token\"").unwrap();
        assert_eq!(parsed[0].selector, Some("'user name'"));
        assert_eq!(parsed[1].selector, Some("\"X-Token\""));
        for bad in [
            "",
            "|ARGS",
            "ARGS|",
            "ARGS||TX",
            "!",
            "ARGS:",
            "ARGS:'broken",
        ] {
            assert!(parse(bad).is_err(), "accepted {bad:?}");
        }
    }
}
