//! Semantic lowering for `SecDefaultAction` and phase-scoped action inheritance.
//!
//! The parser preserves action order; this module lowers the supported core
//! action vocabulary while retaining transformations in source order.

use crate::action_list;
use std::fmt;

/// ModSecurity processing phases supported by this engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Connection processing, before request headers.
    Connection = 0,
    /// Request headers.
    RequestHeaders = 1,
    /// Request body.
    RequestBody = 2,
    /// Response headers.
    ResponseHeaders = 3,
    /// Response body.
    ResponseBody = 4,
    /// Logging.
    Logging = 5,
}
impl Phase {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        if value == "1" {
            Some(Self::RequestHeaders)
        } else if value.eq_ignore_ascii_case("REQUEST") || value == "2" {
            Some(Self::RequestBody)
        } else if value == "3" {
            Some(Self::ResponseHeaders)
        } else if value.eq_ignore_ascii_case("RESPONSE") || value == "4" {
            Some(Self::ResponseBody)
        } else if value.eq_ignore_ascii_case("LOGGING") || value == "5" {
            Some(Self::Logging)
        } else {
            None
        }
    }
}

/// Disruptive action inherited by a rule unless that rule supplies one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisruptiveAction {
    /// Continue processing.
    Pass,
    /// Deny the transaction.
    Deny,
}
/// Lowered defaults for one phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultAction {
    /// Processing phase.
    pub phase: Phase,
    /// Ordered transformation names.
    pub transformations: Vec<String>,
    /// Disruptive default.
    pub disruptive: DisruptiveAction,
    /// Whether logging is enabled.
    pub log: bool,
    /// Whether audit logging is enabled.
    pub audit_log: bool,
    /// Whether `auditlog` or `noauditlog` was explicitly specified.
    pub audit_log_explicit: bool,
    /// HTTP status inherited by a disruptive action, defaulting to 403.
    pub status: u16,
}
/// Literal message metadata retained separately from the backwards-compatible
/// public `DefaultAction` value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Metadata {
    /// Explicit runtime status, distinct from the implicit deny fallback.
    pub(crate) status: Option<u16>,
    pub(crate) message: Option<String>,
    pub(crate) logdata: Option<String>,
    pub(crate) tags: Vec<String>,
    pub(crate) setvars: Vec<Vec<u8>>,
    /// Severity supplied by the phase default, kept separate from RULE metadata.
    pub(crate) severity: Option<crate::Severity>,
}
/// Invalid or unsupported default-action declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// Byte offset within directive body.
    pub offset: usize,
    /// Explanation.
    pub message: String,
    /// Whether lowering rejected a recognized but unsupported action.
    pub unsupported: bool,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}
impl std::error::Error for Error {}

/// Lower one unmodified directive body, e.g. `"phase:1,log,pass"`.
/// The optional second quoted argument contains transformation actions.
pub fn lower(body: &str) -> Result<DefaultAction, Error> {
    lower_with_metadata(body).map(|(action, _)| action)
}

pub(crate) fn lower_with_metadata(body: &str) -> Result<(DefaultAction, Metadata), Error> {
    let (leading_phase, args) = quoted_args(body)?;
    if args.is_empty() || args.len() > 2 {
        return Err(err(
            0,
            "expected one action list and optional transformation list",
        ));
    }
    // The native directive form also accepts a distinct leading phase token.
    // Fold it into the same generated action-list grammar, preserving order.
    let combined;
    let action_source = if let Some(phase) = leading_phase {
        combined = format!("phase:{phase},{}", args[0]);
        combined.as_str()
    } else {
        args[0]
    };
    let mut actions =
        action_list::parse(action_source).map_err(|e| err(e.offset, "malformed action list"))?;
    if args.len() == 2 {
        actions.extend(
            action_list::parse(args[1])
                .map_err(|e| err(e.offset, "malformed transformation list"))?,
        );
    }
    let mut phase = None;
    let mut disruptive = None;
    let mut transformations = Vec::new();
    let mut log = true;
    let mut audit_log = false;
    let mut audit_log_explicit = false;
    let mut status = None;
    let mut metadata = Metadata::default();
    for a in actions {
        match (a.name, a.argument) {
            (name, Some(v)) if name.eq_ignore_ascii_case("phase") => {
                // ModSecurity 3.0.17 applies phase actions in order; the
                // final valid phase selects the default-action slot.
                phase = Some(Phase::parse(v).ok_or_else(|| {
                    err(a.span.start, "phase must be an integer from 1 through 5")
                })?);
            }
            ("pass", None) => disruptive = Some(DisruptiveAction::Pass),
            ("deny", None) => disruptive = Some(DisruptiveAction::Deny),
            // Native block is a runtime marker, not itself a disruptive
            // default. A separate pass/deny remains required below.
            ("block", None) => {}
            (name, None) if name.eq_ignore_ascii_case("log") => log = true,
            (name, None) if name.eq_ignore_ascii_case("nolog") => log = false,
            (name, Some(_)) if name.eq_ignore_ascii_case("log") => {
                return Err(err(a.span.start, "log takes no argument"));
            }
            (name, Some(_)) if name.eq_ignore_ascii_case("nolog") => {
                return Err(err(a.span.start, "nolog takes no argument"));
            }
            ("auditlog", None) => {
                audit_log = true;
                audit_log_explicit = true;
                log = true;
            }
            ("noauditlog", None) => {
                audit_log = false;
                audit_log_explicit = true;
                log = false;
            }
            ("status", Some(v)) => {
                status = Some(
                    v.parse::<u16>()
                        .map_err(|_| err(a.span.start, "invalid status"))?,
                )
            }
            ("msg", Some(v)) => {
                let value = unquote(v);
                if value.is_empty() {
                    return Err(err(a.span.start, "msg requires a non-empty value"));
                }
                metadata.message = Some(value.to_owned());
            }
            ("logdata", Some(v)) => metadata.logdata = Some(unquote(v).to_owned()),
            ("tag", Some(v)) => metadata.tags.push(unquote(v).to_owned()),
            ("severity", Some(v)) => {
                let value = unquote(v);
                metadata.severity = Some(match value.to_ascii_lowercase().as_str() {
                    "emergency" => crate::Severity::Emergency,
                    "alert" => crate::Severity::Alert,
                    "critical" => crate::Severity::Critical,
                    "error" => crate::Severity::Error,
                    "warning" => crate::Severity::Warning,
                    "notice" => crate::Severity::Notice,
                    "info" => crate::Severity::Info,
                    "debug" => crate::Severity::Debug,
                    _ => {
                        let numeric = value
                            .parse::<i32>()
                            .map_err(|_| err(a.span.start, "invalid severity"))?;
                        if numeric < 0 {
                            return Err(err(a.span.start, "invalid severity"));
                        }
                        crate::Severity::Numeric(numeric)
                    }
                });
            }
            ("setvar", Some(v)) => {
                let expression = unquote(v);
                let target = expression.strip_prefix('!').unwrap_or(expression);
                if !target
                    .get(..3)
                    .is_some_and(|p| p.eq_ignore_ascii_case("TX."))
                {
                    return Err(unsupported_err(
                        a.span.start,
                        "only transaction-local TX setvar is supported in SecDefaultAction",
                    ));
                }
                if !expression.contains('=') && !expression.starts_with('!') {
                    return Err(err(a.span.start, "invalid default setvar"));
                }
                metadata
                    .setvars
                    .push(format!("setvar:{expression}").into_bytes());
            }
            ("t", Some(v)) => {
                let name = unquote(v);
                if name.eq_ignore_ascii_case("none") {
                    return Err(unsupported_err(
                        a.span.start,
                        "`t:none` is not valid in SecDefaultAction",
                    ));
                }
                transformations.push(name.to_owned());
            }
            ("chain", None) | ("skip", Some(_)) | ("skipAfter", Some(_)) => {
                return Err(unsupported_err(
                    a.span.start,
                    "action is not valid in SecDefaultAction",
                ));
            }
            _ => return Err(unsupported_err(a.span.start, "unsupported default action")),
        }
    }
    // Native SecDefaultAction defaults to request-header phase when omitted.
    let phase = phase.unwrap_or(Phase::RequestHeaders);
    let disruptive = disruptive.ok_or_else(|| {
        err(
            0,
            "missing disruptive action (block alone is not disruptive)",
        )
    })?;
    metadata.status = status;
    Ok((
        DefaultAction {
            phase,
            transformations,
            disruptive,
            log,
            audit_log,
            audit_log_explicit,
            status: status.unwrap_or(403),
        },
        metadata,
    ))
}
/// Apply rule-level overrides in source order. `t:none` clears transformations
/// accumulated so far, including inherited defaults.
pub fn inherit(default: &DefaultAction, rule_actions: &str) -> Result<DefaultAction, Error> {
    // An omitted action list is valid on a chained SecRule continuation. It
    // means that the continuation adds no overrides to the phase defaults.
    if rule_actions.trim().is_empty() {
        return Ok(default.clone());
    }
    let parsed = action_list::parse(rule_actions)
        .map_err(|e| err(e.offset, "malformed rule action list"))?;
    let mut result = default.clone();
    for a in parsed {
        match (a.name, a.argument) {
            ("t", Some(v)) => {
                let name = unquote(v);
                if name.eq_ignore_ascii_case("none") {
                    result.transformations.clear();
                } else {
                    result.transformations.push(name.to_owned());
                }
            }
            ("pass", None) => result.disruptive = DisruptiveAction::Pass,
            ("deny", None) => result.disruptive = DisruptiveAction::Deny,
            // ModSecurity's block action evaluates the phase default's
            // disruptive action; it does not replace that action.
            ("block", None) => {}
            (name, None) if name.eq_ignore_ascii_case("log") => result.log = true,
            (name, None) if name.eq_ignore_ascii_case("nolog") => result.log = false,
            ("auditlog", None) => {
                result.audit_log = true;
                result.audit_log_explicit = true;
                result.log = true;
            }
            ("noauditlog", None) => {
                result.audit_log = false;
                result.audit_log_explicit = true;
                result.log = false;
            }
            ("status", Some(v)) => {
                result.status = v.parse().map_err(|_| err(a.span.start, "invalid status"))?
            }
            _ => {}
        }
    }
    Ok(result)
}
fn unquote(s: &str) -> &str {
    s.strip_prefix('\'')
        .and_then(|x| x.strip_suffix('\''))
        .or_else(|| s.strip_prefix('"').and_then(|x| x.strip_suffix('"')))
        .unwrap_or(s)
}
fn err(offset: usize, message: &str) -> Error {
    Error {
        offset,
        message: message.into(),
        unsupported: false,
    }
}
fn unsupported_err(offset: usize, message: &str) -> Error {
    Error {
        offset,
        message: message.into(),
        unsupported: true,
    }
}
fn quoted_args(s: &str) -> Result<(Option<&str>, Vec<&str>), Error> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    let mut leading_phase = None;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    if !s[i..].starts_with('"') {
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() {
            i += 1;
        }
        let token = &s[start..i];
        if let Some(phase) = token.strip_prefix("phase:") {
            leading_phase = Some(phase);
        } else {
            return Err(err(
                start,
                "expected quoted argument or leading phase selector",
            ));
        }
    }
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i == b.len() {
            break;
        }
        if b[i] != b'"' {
            return Err(err(i, "expected quoted argument"));
        }
        let start = i + 1;
        i += 1;
        while i < b.len() && b[i] != b'"' {
            i += 1;
        }
        if i == b.len() {
            return Err(err(start - 1, "unterminated argument"));
        }
        out.push(&s[start..i]);
        i += 1;
    }
    Ok((leading_phase, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn omitted_continuation_actions_preserve_defaults_and_malformed_controls_reject() {
        let default = lower(r#""phase:1,deny,t:lowercase""#).unwrap();
        assert_eq!(inherit(&default, "").unwrap(), default);
        assert_eq!(inherit(&default, " \t ").unwrap(), default);
        assert!(inherit(&default, "id:1,").is_err());
    }
    #[test]
    fn lowers_pinned_crs_default_lines() {
        for line in [
            r#""phase:1,log,auditlog,pass""#,
            r#""phase:2,log,auditlog,pass""#,
            r#""phase:3,log,auditlog,pass""#,
            r#""phase:4,log,auditlog,pass""#,
            r#""phase:5,log,auditlog,pass""#,
        ] {
            let d = lower(line).unwrap();
            assert!(d.log && d.audit_log);
            assert_eq!(d.disruptive, DisruptiveAction::Pass);
        }
    }
    #[test]
    fn lowers_separate_leading_phase_operand_without_relaxing_neighbors() {
        let d = lower(r#"phase:1 "pass,log,t:lowercase""#).unwrap();
        assert_eq!(d.phase, Phase::RequestHeaders);
        assert_eq!(d.disruptive, DisruptiveAction::Pass);
        assert!(d.log);
        assert_eq!(d.transformations, ["lowercase"]);
        assert_eq!(lower(r#""phase:1,pass,log,t:lowercase""#).unwrap(), d);
        for invalid in [
            r#"phase:1 "pass,not-a-real-action""#,
            r#"phase:6 "pass,log""#,
            r#"phase:1 pass,log"#,
            r#"other:1 "pass,log""#,
            r#"phase:1 "pass,log" "t:none" trailing"#,
        ] {
            assert!(lower(invalid).is_err(), "{invalid}");
        }
    }
    #[test]
    fn rule_override_is_ordered_and_phase_local_value_is_retained() {
        let d = lower(r#""phase:1,log,pass,t:lowercase""#).unwrap();
        let r = inherit(&d, "t:urlDecodeUni,deny,nolog").unwrap();
        assert_eq!(r.transformations, ["lowercase", "urlDecodeUni"]);
        assert_eq!(r.disruptive, DisruptiveAction::Deny);
        assert!(!r.log);
    }
    #[test]
    fn rejects_malformed_and_unsupported() {
        for s in [
            "phase:1,pass",
            r#""phase:6,pass""#,
            r#""phase:6,phase:1,pass""#,
            r#""phase:1,chain,pass""#,
            r#""phase:1,pass"" "t:none" trailing"#,
        ] {
            assert!(lower(s).is_err(), "{s}");
        }
    }
    #[test]
    fn severity_accepts_native_names_and_numeric_literals_but_rejects_non_values() {
        for (input, expected) in [
            ("severity:CRITICAL", crate::Severity::Critical),
            ("severity:warning", crate::Severity::Warning),
            ("severity:'4'", crate::Severity::Numeric(4)),
            ("severity:8", crate::Severity::Numeric(8)),
        ] {
            let body = format!("\"phase:1,pass,{input}\"");
            assert_eq!(
                lower_with_metadata(&body).unwrap().1.severity,
                Some(expected)
            );
        }
        for bad in ["severity:-1", "severity:4.0", "severity:apple", "severity:"] {
            assert!(
                lower_with_metadata(&format!("\"phase:1,pass,{bad}\"")).is_err(),
                "{bad}"
            );
        }
    }
    #[test]
    fn default_phase_is_one_and_last_phase_action_wins() {
        assert_eq!(lower(r#""deny""#).unwrap().phase, Phase::RequestHeaders);
        assert_eq!(
            lower(r#""phase:1,phase:2,deny""#).unwrap().phase,
            Phase::RequestBody
        );
    }

    #[test]
    fn native_named_phase_spellings_and_numeric_phases_are_distinct() {
        for (name, number, expected) in [
            ("REQUEST", "2", Phase::RequestBody),
            ("RESPONSE", "4", Phase::ResponseBody),
            ("LOGGING", "5", Phase::Logging),
        ] {
            assert_eq!(Phase::parse(name), Some(expected));
            assert_eq!(Phase::parse(&name.to_ascii_lowercase()), Some(expected));
            assert_eq!(Phase::parse(number), Some(expected));
        }
        assert_eq!(Phase::parse("1"), Some(Phase::RequestHeaders));
        assert_eq!(Phase::parse("2"), Some(Phase::RequestBody));
        assert_eq!(
            lower(r#""phase:REQUEST,pass""#).unwrap().phase,
            Phase::RequestBody
        );
        assert_eq!(Phase::parse("3"), Some(Phase::ResponseHeaders));
        assert_eq!(Phase::parse("4"), Some(Phase::ResponseBody));
        for unsupported in [
            "REQUEST_BODY",
            "request_body",
            "RESPONSE_BODY",
            "response_body",
        ] {
            assert_eq!(Phase::parse(unsupported), None, "{unsupported}");
        }
        for invalid in ["0", "6", "1tail", "unknown", "REQUESTBODY"] {
            assert_eq!(Phase::parse(invalid), None, "{invalid}");
        }
    }
    #[test]
    fn rule_none_resets_inherited_transforms_at_its_position() {
        let d = lower(r#""phase:1,t:lowercase,t:trim,pass""#).unwrap();
        assert_eq!(d.transformations, ["lowercase", "trim"]);
        assert!(
            inherit(&d, "t:removeWhitespace,t:none")
                .unwrap()
                .transformations
                .is_empty()
        );
        assert_eq!(
            inherit(&d, "t:none,t:lowercase").unwrap().transformations,
            ["lowercase"]
        );
        assert!(lower(r#""phase:1,t:lowercase,t:none,t:trim,pass""#).is_err());
    }
    #[test]
    fn rejects_default_none_and_resolves_repeated_phase_actions_in_order() {
        // Native v3.0.17 rejects `t:none` specifically in SecDefaultAction.
        assert!(lower(r#""phase:1,t:lowercase,t:none,pass""#).is_err());
        assert_eq!(
            lower(r#""phase:1,phase:2,pass""#).unwrap().phase,
            Phase::RequestBody
        );
    }
}
