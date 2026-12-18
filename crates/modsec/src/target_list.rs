//! Generated syntax-only parser for SecRule target lists.
//!
//! Targets retain byte spans and can be compiled into a reusable selector over
//! borrowed request headers and arguments. This is standalone, not evaluator wiring.

/// One parsed target in its original source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target<'a> {
    /// Variable name, such as `ARGS` or `REQUEST_HEADERS`.
    pub variable: &'a str,
    /// Optional collection key or selector following `:` (or `.` for TX exclusions).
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
        rule word() = (!("|" / "," / ":" / "!" / " " / "\t" / "\r" / "\n" / "\"" / "'") [_])+
        // A slash-delimited name regex owns its interior, including target
        // separators such as `|`; escaped slashes do not terminate it.
        rule regex_selector() = !("/*" / "//") "/" (("\\" [_]) / (!"/" [_]))+ "/" &("|" / "," / " " / "\t" / "\r" / "\n" / ![_])
        // XML selectors are XPath-like paths; embedded colons denote
        // namespace-qualified element names, not another target separator.
        rule xpath_selector() = !regex_selector() "/" (! ("|" / "," / " " / "\t" / "\r" / "\n") [_])+
        rule selector() = xpath_selector() / regex_selector() / ("'" (!"'" [_])* "'") / ("\"" (!"\"" [_])* "\"") / (!("'" / "\"") !("|" / "," / " " / "\t" / "\r" / "\n") [_])+
        rule target() -> (usize, usize) = ws() start:position!() "!"? word() (":" selector())? end:position!() ws() { (start, end) }
        pub rule list() -> Vec<(usize, usize)> = ws() first:target() rest:( ("|" next:target() { next }) / ("," ![' ' | '\t' | '\r' | '\n'] next:target() { next }) )* ws() ![_] { let mut v = vec![first]; v.extend(rest); v }
    }
}

/// Parse pipe- or comma-separated targets, preserving order, exclusions, selectors, and spans.
pub fn parse(source: &str) -> Result<Vec<Target<'_>>, ParseError> {
    let ranges = targets::list(source).map_err(|e| {
        let offset = e.location.offset.min(source.len());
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
                // The generated grammar already admits a dotted bare word.
                // Interpret only TX exclusions here; other families and positive
                // targets retain their existing parsing/lowering boundaries.
                .or_else(|| {
                    excluded
                        .then(|| body.split_once('.'))
                        .flatten()
                        .filter(|(family, _)| family.eq_ignore_ascii_case("TX"))
                })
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

use crate::Request;

/// A selected borrowed request member. No name or value bytes are copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate<'a> {
    /// Original member name bytes.
    pub name: &'a [u8],
    /// Original member value bytes.
    pub value: &'a [u8],
    /// Source position of the matching positive selector.
    pub position: usize,
}

/// Failure while compiling or applying a target list.
#[derive(Debug)]
pub enum SelectionError {
    /// Invalid target-list syntax.
    Parse(ParseError),
    /// Unsupported candidate family.
    UnsupportedFamily(String),
    /// Invalid PCRE2 name expression.
    Regex(crate::regex::RegexError),
}
impl std::fmt::Display for SelectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(e) => e.fmt(f),
            Self::UnsupportedFamily(name) => write!(f, "unsupported target family {name}"),
            Self::Regex(e) => write!(f, "invalid target name regex: {e}"),
        }
    }
}
impl std::error::Error for SelectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(e) => Some(e),
            Self::Regex(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum NameMatch {
    Any,
    Exact(Vec<u8>),
    Regex(crate::regex::Regex),
}
impl NameMatch {
    pub(crate) fn compile(
        value: Option<&str>,
        caseless_pattern: bool,
        request_header_name: bool,
        excluded: bool,
    ) -> Result<Self, SelectionError> {
        let Some(s) = value else { return Ok(Self::Any) };
        let s = s.trim_matches(['\'', '"']);
        if s.starts_with('/') && s.ends_with('/') && s.len() >= 2 {
            // Response header and ordinary query argument name regexes are caseless by default;
            // PCRE inline modifiers such as (?-i) retain their normal override.
            let pattern = &s[1..s.len() - 1];
            let pattern = if caseless_pattern {
                format!("(?i){pattern}")
            } else {
                pattern.to_owned()
            };
            return match crate::regex::Regex::new(&pattern) {
                Ok(regex) => Ok(Self::Regex(regex)),
                // Older request-name collection handling treated malformed
                // slash-delimited selectors as literal keys. Keep that
                // established no-match behavior while valid patterns gain
                // regex matching.
                Err(_) if request_header_name && !excluded => {
                    Ok(Self::Exact(s.as_bytes().to_vec()))
                }
                Err(error) => Err(SelectionError::Regex(error)),
            };
        }
        Ok(Self::Exact(s.as_bytes().to_vec()))
    }
    pub(crate) fn matches(&self, bytes: &[u8]) -> Result<bool, SelectionError> {
        match self {
            Self::Any => Ok(true),
            Self::Exact(name) => Ok(name.eq_ignore_ascii_case(bytes)),
            Self::Regex(re) => re.is_match(bytes).map_err(SelectionError::Regex),
        }
    }
}
#[derive(Debug, Clone)]
struct Rule {
    position: usize,
    family: String,
    name: NameMatch,
    excluded: bool,
}

/// Compiled positive and negative selectors. Exclusions are applied to the
/// union of positive selectors regardless of their textual position.
#[derive(Debug, Clone)]
pub struct Compiled {
    rules: Vec<Rule>,
    /// Source-ordered target descriptors, including non-collection scalars.
    targets: Vec<TargetDescriptor>,
    // Native load-time regex exceptions compare candidate keys without
    // constraining their collection. Ordinary rule exclusions remain local.
    update_regex_exclusions: Vec<NameMatch>,
}
#[derive(Debug, Clone)]
pub struct TargetDescriptor {
    /// Original index in the pipe-separated target list.
    pub position: usize,
    /// Whether this is one of the compiled collection families.
    pub collection: bool,
}
impl Compiled {
    pub(crate) fn empty() -> Self {
        Self {
            rules: Vec::new(),
            targets: Vec::new(),
            update_regex_exclusions: Vec::new(),
        }
    }

    /// Append compiled collection selectors while preserving their final rule-target positions.
    pub(crate) fn append_positioned(
        &mut self,
        source: &str,
        positions: &[usize],
    ) -> Result<(), SelectionError> {
        let appended = Self::new_positioned(source, positions)?;
        self.rules.extend(appended.rules);
        self.targets.extend(appended.targets);
        Ok(())
    }

    /// Record load-time regex exclusions separately from ordinary family-local
    /// exclusions. Native exception matching uses a caseless key expression
    /// across collection families, including value/name projections.
    pub(crate) fn record_update_regex_exclusions(
        &mut self,
        source: &str,
    ) -> Result<(), SelectionError> {
        for target in parse(source).map_err(SelectionError::Parse)? {
            if target.excluded
                && target.selector.is_some_and(|selector| {
                    let selector = selector.trim_matches(['\'', '"']);
                    selector.starts_with('/') && selector.ends_with('/')
                })
            {
                self.update_regex_exclusions.push(NameMatch::compile(
                    target.selector,
                    true,
                    false,
                    true,
                )?);
            }
        }
        Ok(())
    }

    /// Compile a parsed target-list source once for repeated requests.
    /// Candidate families are `REQUEST_HEADERS`, `REQUEST_COOKIES`, and `ARGS`.
    pub fn new(source: &str) -> Result<Self, SelectionError> {
        let parsed = parse(source).map_err(SelectionError::Parse)?;
        Self::from_parsed(parsed, None)
    }

    /// Compile a filtered target list while retaining original source positions.
    pub fn new_positioned(source: &str, positions: &[usize]) -> Result<Self, SelectionError> {
        let parsed = parse(source).map_err(SelectionError::Parse)?;
        if parsed.len() != positions.len() {
            return Err(SelectionError::UnsupportedFamily(
                "position count mismatch".into(),
            ));
        }
        Self::from_parsed(parsed, Some(positions))
    }

    fn from_parsed(
        parsed: Vec<Target<'_>>,
        positions: Option<&[usize]>,
    ) -> Result<Self, SelectionError> {
        let rules = parsed
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, target)| {
                let position = positions.map_or(index, |positions| positions[index]);
                let family = target.variable.to_ascii_uppercase();
                if family != "REQUEST_HEADERS"
                    && family != "RESPONSE_HEADERS"
                    && family != "REQUEST_HEADERS_NAMES"
                    && family != "RESPONSE_HEADERS_NAMES"
                    && family != "ARGS"
                    && family != "ARGS_GET"
                    && family != "ARGS_POST"
                    && family != "ARGS_NAMES"
                    && family != "ARGS_GET_NAMES"
                    && family != "ARGS_POST_NAMES"
                    && family != "REQUEST_COOKIES"
                {
                    return Err(SelectionError::UnsupportedFamily(family));
                }
                let response_header_name =
                    family == "RESPONSE_HEADERS_NAMES" || family == "RESPONSE_HEADERS";
                let request_header_name =
                    family == "REQUEST_HEADERS_NAMES" || family == "REQUEST_HEADERS";
                // Ordinary query member and argument-name collection patterns
                // are caseless in v3.0.17. Literal matching and inline PCRE
                // case overrides remain independent.
                let caseless_argument_name = matches!(
                    family.as_str(),
                    "ARGS"
                        | "ARGS_GET"
                        | "ARGS_POST"
                        | "ARGS_GET_NAMES"
                        | "ARGS_NAMES"
                        | "ARGS_POST_NAMES"
                );
                Ok(Rule {
                    position,
                    family,
                    name: NameMatch::compile(
                        target.selector,
                        response_header_name || request_header_name || caseless_argument_name,
                        request_header_name,
                        target.excluded,
                    )?,
                    excluded: target.excluded,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let targets = parsed
            .iter()
            .enumerate()
            .map(|(index, target)| TargetDescriptor {
                position: positions.map_or(index, |positions| positions[index]),
                collection: matches!(
                    target.variable.to_ascii_uppercase().as_str(),
                    "REQUEST_HEADERS"
                        | "RESPONSE_HEADERS"
                        | "REQUEST_HEADERS_NAMES"
                        | "RESPONSE_HEADERS_NAMES"
                        | "ARGS"
                        | "ARGS_GET"
                        | "ARGS_POST"
                        | "ARGS_NAMES"
                        | "ARGS_GET_NAMES"
                        | "ARGS_POST_NAMES"
                        | "REQUEST_COOKIES"
                ),
            })
            .collect();
        Ok(Self {
            rules,
            targets,
            update_regex_exclusions: Vec::new(),
        })
    }

    /// Target positions retained by compilation, including scalar targets.
    pub fn targets(&self) -> &[TargetDescriptor] {
        &self.targets
    }

    /// Select candidates from the public borrowed request inputs, preserving
    /// original order, duplicate members, names, values and arbitrary bytes.
    pub fn select<'a>(
        &self,
        request: &'a Request<'_>,
    ) -> Result<Vec<Candidate<'a>>, SelectionError> {
        self.select_with_appended(request, &[])
    }

    // Explicit unions keep their existing first-selector ownership. Target updates
    // are independent evaluations: an occurrence also selected by an earlier
    // target must still be delivered at each appended position.
    pub(crate) fn select_with_appended<'a>(
        &self,
        request: &'a Request<'_>,
        appended: &[usize],
    ) -> Result<Vec<Candidate<'a>>, SelectionError> {
        let mut out = Vec::new();
        for (family, items) in [
            (
                "REQUEST_HEADERS",
                request
                    .headers()
                    .iter()
                    .map(|h| Candidate {
                        name: h.name,
                        value: h.value,
                        position: 0,
                    })
                    .collect::<Vec<_>>(),
            ),
            (
                "REQUEST_HEADERS_NAMES",
                request
                    .headers()
                    .iter()
                    .map(|h| Candidate {
                        name: h.name,
                        value: h.name,
                        position: 0,
                    })
                    .collect(),
            ),
            (
                "RESPONSE_HEADERS",
                request
                    .response_headers()
                    .unwrap_or(&[])
                    .iter()
                    .map(|h| Candidate {
                        name: h.name,
                        value: h.value,
                        position: 0,
                    })
                    .collect(),
            ),
            (
                "RESPONSE_HEADERS_NAMES",
                request
                    .response_headers()
                    .unwrap_or(&[])
                    .iter()
                    .map(|h| Candidate {
                        name: h.name,
                        value: h.name,
                        position: 0,
                    })
                    .collect(),
            ),
            ("ARGS", combined_argument_candidates(request)),
            (
                "ARGS_GET",
                request.query_arguments().map_or_else(Vec::new, |args| {
                    args.iter()
                        .map(|a| Candidate {
                            name: a.name,
                            value: a.value,
                            position: 0,
                        })
                        .collect()
                }),
            ),
            (
                "ARGS_POST",
                request.form_arguments().map_or_else(Vec::new, |args| {
                    args.iter()
                        .map(|a| Candidate {
                            name: a.name,
                            value: a.value,
                            position: 0,
                        })
                        .collect()
                }),
            ),
            ("ARGS_NAMES", combined_argument_name_candidates(request)),
            (
                "ARGS_GET_NAMES",
                request
                    .query_arguments()
                    .unwrap_or(&[])
                    .iter()
                    .map(|a| Candidate {
                        name: a.name,
                        value: a.name,
                        position: 0,
                    })
                    .collect(),
            ),
            (
                "ARGS_POST_NAMES",
                request
                    .form_arguments()
                    .unwrap_or(&[])
                    .iter()
                    .map(|a| Candidate {
                        name: a.name,
                        value: a.name,
                        position: 0,
                    })
                    .collect(),
            ),
            (
                "REQUEST_COOKIES",
                crate::variables::cookie_candidates(request)
                    .into_iter()
                    .map(|(name, value)| Candidate {
                        name,
                        value,
                        position: 0,
                    })
                    .collect(),
            ),
        ] {
            for item in items {
                let mut included_at = None;
                let mut appended_at = Vec::new();
                let mut excluded = false;
                for rule in self
                    .rules
                    .iter()
                    .filter(|r| r.family == family)
                    .collect::<Vec<_>>()
                {
                    let _position = rule.position;
                    if rule.name.matches(item.name)? {
                        if rule.excluded {
                            excluded = true;
                        } else if appended.contains(&rule.position) {
                            appended_at.push(rule.position);
                        } else {
                            included_at = Some(
                                included_at.map_or(rule.position, |p: usize| p.min(rule.position)),
                            );
                        }
                    }
                }
                if !excluded && (included_at.is_some() || !appended_at.is_empty()) {
                    let mut update_excluded = false;
                    for exclusion in &self.update_regex_exclusions {
                        if exclusion.matches(item.name)? {
                            update_excluded = true;
                            break;
                        }
                    }
                    if update_excluded {
                        continue;
                    }
                    for position in included_at.into_iter().chain(appended_at) {
                        out.push(Candidate { position, ..item });
                    }
                }
            }
        }
        Ok(out)
    }
}

fn combined_argument_candidates<'a>(request: &'a crate::Request<'_>) -> Vec<Candidate<'a>> {
    request
        .combined_argument_slices()
        .into_iter()
        .flat_map(|args| {
            args.iter().map(|a| Candidate {
                name: a.name,
                value: a.value,
                position: 0,
            })
        })
        .collect()
}

fn combined_argument_name_candidates<'a>(request: &'a crate::Request<'_>) -> Vec<Candidate<'a>> {
    combined_argument_candidates(request)
        .into_iter()
        .map(|arg| Candidate {
            value: arg.name,
            ..arg
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Argument;

    #[test]
    fn appended_positions_repeat_occurrences_without_changing_explicit_union() {
        let arguments = [Argument {
            name: b"BaSkEt",
            value: b"plain",
        }];
        let request = Request::new("GET").with_argument_sources(Some(&arguments), None);
        let targets = Compiled::new("ARGS|ARGS:/^basket/").unwrap();
        assert_eq!(targets.select(&request).unwrap().len(), 1);
        let repeated = targets.select_with_appended(&request, &[1]).unwrap();
        assert_eq!(
            repeated
                .iter()
                .map(|value| value.position)
                .collect::<Vec<_>>(),
            [0, 1]
        );
        assert!(repeated.iter().all(|value| value.name == b"BaSkEt"));
        let excluded = Compiled::new("ARGS|ARGS:/^basket/|!ARGS:basket").unwrap();
        assert!(
            excluded
                .select_with_appended(&request, &[1])
                .unwrap()
                .is_empty()
        );
        let sensitive = Compiled::new("ARGS:/(?-i)^basket/").unwrap();
        assert!(sensitive.select(&request).unwrap().is_empty());
    }

    #[test]
    fn update_regex_exclusion_filters_original_and_appended_positions() {
        let arguments = [
            Argument {
                name: b"Basket",
                value: b"plain",
            },
            Argument {
                name: b"parcel",
                value: b"plain",
            },
        ];
        let request = Request::new("GET").with_argument_sources(Some(&arguments), None);
        let mut targets = Compiled::new("ARGS|ARGS:/^basket/|ARGS:/^parcel/").unwrap();
        // ById regex exceptions apply across collection families, after the
        // positive union, and must remove every appended occurrence as well.
        targets
            .record_update_regex_exclusions("!REQUEST_HEADERS:/^basket$/")
            .unwrap();
        let retained = targets.select_with_appended(&request, &[1, 2]).unwrap();
        assert_eq!(
            retained
                .iter()
                .map(|item| (item.position, item.name))
                .collect::<Vec<_>>(),
            [(0, b"parcel".as_slice()), (2, b"parcel".as_slice())]
        );
        // Exercise an appended-only selection with no original positive match.
        let mut appended_only = Compiled::new("ARGS:absent|ARGS:/^basket/").unwrap();
        appended_only
            .record_update_regex_exclusions("!REQUEST_HEADERS:/^basket$/")
            .unwrap();
        assert!(
            appended_only
                .select_with_appended(&request, &[1])
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn response_header_value_and_name_regex_selectors_match() {
        let headers = [
            crate::Header {
                name: b"X-Note",
                value: b"pear",
            },
            crate::Header {
                name: b"X-Other",
                value: b"plum",
            },
            crate::Header {
                name: b"X-Note-Extra",
                value: b"apple",
            },
        ];
        let request = Request::new("GET").with_response_headers(&headers);
        let values = Compiled::new("RESPONSE_HEADERS:/^X-Note$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            values.iter().map(|c| c.value).collect::<Vec<_>>(),
            [b"pear".as_slice()]
        );
        let names = Compiled::new("RESPONSE_HEADERS_NAMES:/^X-Note$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            names.iter().map(|c| c.value).collect::<Vec<_>>(),
            [b"X-Note".as_slice()]
        );
        assert!(Compiled::new("RESPONSE_HEADERS:/[/").is_err());
    }

    #[test]
    fn response_value_regex_is_caseless_by_default_with_inline_override() {
        let headers = [
            crate::Header {
                name: b"X-Basket",
                value: b"apple",
            },
            crate::Header {
                name: b"x-basket",
                value: b"pear",
            },
            crate::Header {
                name: b"X-Basket-Extra",
                value: b"plum",
            },
        ];
        let request = Request::new("GET").with_response_headers(&headers);
        let selected = Compiled::new("RESPONSE_HEADERS:/^x-basket$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            selected.iter().map(|v| v.value).collect::<Vec<_>>(),
            [b"apple".as_slice(), b"pear"]
        );
        let sensitive = Compiled::new("RESPONSE_HEADERS:/(?-i)^x-basket$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            sensitive.iter().map(|v| v.value).collect::<Vec<_>>(),
            [b"pear".as_slice()]
        );
    }

    #[test]
    fn query_argument_name_regex_is_caseless_and_preserves_original_candidate() {
        let query = [
            Argument {
                name: b"Crate_64",
                value: b"pear",
            },
            Argument {
                name: b"crate_64",
                value: b"plum",
            },
            Argument {
                name: b"noise",
                value: b"apple",
            },
        ];
        let request = Request::new("GET").with_argument_sources(Some(&query), None);
        let selected = Compiled::new("ARGS_GET:/^crate_64$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            selected
                .iter()
                .map(|v| (v.name, v.value))
                .collect::<Vec<_>>(),
            [
                (b"Crate_64".as_slice(), b"pear".as_slice()),
                (b"crate_64".as_slice(), b"plum".as_slice()),
            ]
        );
        let sensitive = Compiled::new("ARGS_GET:/(?-i)^crate_64$/")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            sensitive.iter().map(|v| v.name).collect::<Vec<_>>(),
            [b"crate_64".as_slice()]
        );
    }

    #[test]
    fn combined_selection_includes_generated_json_members_without_query_label() {
        let query = [Argument {
            name: b"noise",
            value: b"query",
        }];
        let json = [Argument {
            name: b"fruit",
            value: b"pear",
        }];
        let request = Request::new("POST")
            .with_argument_sources(Some(&query), None)
            .with_json_arguments(&json);
        let selected = Compiled::new("ARGS:fruit")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            selected,
            [Candidate {
                name: b"fruit",
                value: b"pear",
                position: 0
            }]
        );
        let all = Compiled::new("ARGS").unwrap().select(&request).unwrap();
        assert_eq!(
            all.iter().map(|c| c.name).collect::<Vec<_>>(),
            [b"noise".as_slice(), b"fruit"]
        );
        let names = Compiled::new("ARGS_NAMES:fruit")
            .unwrap()
            .select(&request)
            .unwrap();
        assert_eq!(
            names.iter().map(|c| c.value).collect::<Vec<_>>(),
            [b"fruit".as_slice()]
        );
        assert!(
            Compiled::new("ARGS_GET:fruit")
                .unwrap()
                .select(&request)
                .unwrap()
                .is_empty()
        );
    }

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

    #[test]
    fn regex_alternation_is_not_a_target_separator_and_lists_still_split() {
        let parsed =
            parse(r#"ARGS:/^(alpha|beta)$/|REQUEST_HEADERS:'X|Quoted'|ARGS:gamma"#).unwrap();
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].selector, Some("/^(alpha|beta)$/"));
        assert_eq!(parsed[1].selector, Some("'X|Quoted'"));
        assert_eq!(parsed[2].selector, Some("gamma"));
    }

    #[test]
    fn comma_separates_targets_but_not_selector_or_regex_contents() {
        let input = r#"REQUEST_METHOD,ARGS:'fruit,ripe',ARGS:/^(apple|pear)$/|REQUEST_URI"#;
        let parsed = parse(input).unwrap();
        assert_eq!(parsed.len(), 4);
        assert_eq!(parsed[1].selector, Some("'fruit,ripe'"));
        assert_eq!(parsed[2].selector, Some("/^(apple|pear)$/"));
        assert_eq!(&input[parsed[2].span.clone()], "ARGS:/^(apple|pear)$/");
        for malformed in ["REQUEST_METHOD,", ",ARGS", "ARGS,,TX"] {
            assert!(parse(malformed).is_err(), "accepted {malformed:?}");
        }
    }

    #[test]
    fn syntax_error_offsets_are_utf8_bytes_and_multiline_aware() {
        assert_eq!(parse("ARGS:'piña").unwrap_err().offset, "ARGS:'piña".len());
        assert_eq!(parse("msg:'pear").unwrap_err().offset, "msg:'pear".len());
        let source = "
msg:'piña";
        assert_eq!(parse(source).unwrap_err().offset, source.len());
    }
}
