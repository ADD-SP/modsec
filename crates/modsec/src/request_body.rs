//! Borrowed request-body size policy, separate from rule parsing and phases.
//!
//! The policy models the v3.0.17 append-body boundary: the limit is exceeded
//! only when size is strictly greater than a nonzero limit. A decision never
//! copies or mutates the caller's bytes.
//!
//! ```
//! use modsec::request_body::{BodyLimitAction, BodyPolicy, BodyAccess, EngineMode};
//! let policy = BodyPolicy { access: BodyAccess::On, limit: 3, declared_limit: None,
//!     no_files_limit: 0, declared_no_files_limit: None,
//!     action: BodyLimitAction::ProcessPartial, engine: EngineMode::On };
//! let d = policy.inspect(b"abcd");
//! assert_eq!(d.inspected_body(), b"abc");
//! assert!(d.inbound_data_error());
//! ```

use json_event_parser::{JsonEvent, LowLevelJsonParser};
use std::borrow::Cow;

/// Parse JSON leaves into native request arguments, including scalar roots.
/// Object paths and array indexes are joined with dots.
pub(crate) fn parse_json_arguments(
    body: &[u8],
    max_depth: usize,
) -> Result<Vec<crate::OwnedArgument<'_>>, String> {
    // The parser's stack also tracks lexical/token state; it is not the JSON
    // object nesting depth configured by SecRequestBodyJsonDepthLimit.
    let mut parser = LowLevelJsonParser::new();
    let mut rest = body;
    let mut arguments = Vec::new();
    let mut path: Vec<Cow<'_, str>> = Vec::new();
    let mut root_done = false;
    let mut key: Option<Cow<'_, str>> = None;
    let mut arrays: Vec<usize> = Vec::new();
    loop {
        let result = parser.parse_next(rest, true);
        rest = &rest[result.consumed_bytes..];
        let Some(event) = result.event else { break };
        let event = event.map_err(|e| e.to_string())?;
        let scalar = match &event {
            JsonEvent::String(v) | JsonEvent::Number(v) => Some(v.clone()),
            JsonEvent::Boolean(v) => Some(Cow::Owned(v.to_string())),
            JsonEvent::Null => Some(Cow::Borrowed("")),
            _ => None,
        };
        if let Some(value) = scalar {
            if root_done {
                return Err("trailing JSON value".into());
            }
            push_json_arg(
                &mut arguments,
                &path,
                next_array_key(&mut arrays, key.take()),
                value,
            )?;
            root_done = path.is_empty();
            continue;
        }
        match event {
            JsonEvent::StartObject if !root_done && path.is_empty() && key.is_none() => {
                if max_depth == 0 {
                    return Err("JSON object depth limit exceeded".to_owned());
                }
                path.push(Cow::Borrowed(""));
            }
            JsonEvent::StartObject if !root_done => {
                if path.len() >= max_depth {
                    return Err("JSON object depth limit exceeded".to_owned());
                }
                let child = next_array_key(&mut arrays, key.take())
                    .ok_or_else(|| "JSON object has no key".to_owned())?;
                path.push(child);
            }
            JsonEvent::StartArray if !root_done => {
                if path.len() >= max_depth {
                    return Err("JSON object depth limit exceeded".to_owned());
                }
                if path.is_empty() && key.is_none() {
                    path.push(Cow::Borrowed(""));
                    arrays.push(0);
                    continue;
                }
                path.push(
                    next_array_key(&mut arrays, key.take())
                        .ok_or_else(|| "JSON array has no key".to_owned())?,
                );
                arrays.push(0);
            }
            JsonEvent::EndArray if !arrays.is_empty() => {
                path.pop();
                arrays.pop();
                if path.is_empty() {
                    root_done = true;
                }
            }
            JsonEvent::EndObject if !path.is_empty() => {
                path.pop();
                if path.is_empty() {
                    root_done = true;
                }
            }
            JsonEvent::ObjectKey(k) if !path.is_empty() => key = Some(k),
            _ => return Err("JSON value must be a top-level object".into()),
        }
    }
    if !root_done || !rest.iter().all(u8::is_ascii_whitespace) {
        return Err("incomplete JSON object or trailing data".into());
    }
    Ok(arguments)
}

fn next_array_key<'a>(arrays: &mut [usize], key: Option<Cow<'a, str>>) -> Option<Cow<'a, str>> {
    // Object members retain their names even when the object itself is an
    // element of an enclosing array. Only unnamed array values consume an
    // array index.
    if key.is_some() {
        return key;
    }
    if let Some(index) = arrays.last_mut() {
        let current = *index;
        *index += 1;
        Some(Cow::Owned(format!("array_{current}")))
    } else {
        None
    }
}

fn push_json_arg<'a>(
    out: &mut Vec<crate::OwnedArgument<'a>>,
    parents: &[Cow<'a, str>],
    key: Option<Cow<'a, str>>,
    value: Cow<'a, str>,
) -> Result<(), String> {
    let name = if parents.is_empty() {
        Cow::Borrowed("json")
    } else {
        let key = key.ok_or_else(|| "JSON object value has no key".to_owned())?;
        if parents.len() <= 1 {
            Cow::Owned(format!("json.{key}"))
        } else {
            Cow::Owned(format!(
                "json.{}.{}",
                parents[1..]
                    .iter()
                    .map(Cow::as_ref)
                    .collect::<Vec<_>>()
                    .join("."),
                key
            ))
        }
    };
    out.push(crate::OwnedArgument {
        name: cow_bytes(name),
        value: cow_bytes(value),
    });
    Ok(())
}

fn cow_bytes<'a>(s: Cow<'a, str>) -> crate::ArgumentBytes<'a> {
    match s {
        Cow::Borrowed(s) => crate::ArgumentBytes::Borrowed(s.as_bytes()),
        Cow::Owned(s) => crate::ArgumentBytes::Decoded(s.into_bytes()),
    }
}

/// Whether request-body inspection is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyAccess {
    On,
    Off,
}
/// Action configured for a body larger than its nonzero limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyLimitAction {
    /// No request action was declared. Oversized input is not rejected, but
    /// unlike ProcessPartial it is not exposed as a truncated prefix.
    Unspecified,
    /// Reject oversized input when the engine is enabled.
    Reject,
    /// Retain the prefix that fits the configured limit.
    ProcessPartial,
}
/// Rule engine mode relevant to disruptive body-limit rejection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineMode {
    On,
    DetectionOnly,
    Off,
}
/// Immutable request-body policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyPolicy {
    /// Request body access configuration.
    pub access: BodyAccess,
    /// Maximum inspected bytes; zero means unlimited, like the engine default.
    pub limit: usize,
    /// Configured value, or `None` when omitted. Provenance is not an effective default.
    pub declared_limit: Option<usize>,
    /// Maximum inspected bytes for supported non-file bodies. Zero disables this additional cap.
    pub no_files_limit: usize,
    /// Configured value, or `None` when omitted.
    pub declared_no_files_limit: Option<usize>,
    /// Behavior when the byte count exceeds a nonzero limit.
    /// An omitted request action is [BodyLimitAction::Unspecified], not Reject.
    pub action: BodyLimitAction,
    /// Engine mode; reject intervention only occurs in `On` mode.
    pub engine: EngineMode,
}
/// Observable effects from applying a policy to one complete plain body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyDecision<'a> {
    original: &'a [u8],
    inspected: &'a [u8],
    exceeds_limit: bool,
    inbound_data_error: bool,
    rejected: bool,
    inspection_enabled: bool,
}
impl<'a> BodyDecision<'a> {
    /// Original unmodified caller bytes.
    pub fn original_body(&self) -> &'a [u8] {
        self.original
    }
    /// Bytes available for inspection (empty if access is off).
    pub fn inspected_body(&self) -> &'a [u8] {
        self.inspected
    }
    /// Whether body size was greater than the configured nonzero limit.
    pub fn exceeds_limit(&self) -> bool {
        self.exceeds_limit
    }
    /// v3 `INBOUND_DATA_ERROR` size flag.
    pub fn inbound_data_error(&self) -> bool {
        self.inbound_data_error
    }
    /// Whether the host should reject this request (403 in v3.0.17).
    pub fn rejected(&self) -> bool {
        self.rejected
    }
    /// Whether request body processing was enabled.
    pub fn inspection_enabled(&self) -> bool {
        self.inspection_enabled
    }
}
impl BodyPolicy {
    /// Evaluate a complete plain body without taking ownership or copying.
    pub fn inspect<'a>(&self, body: &'a [u8]) -> BodyDecision<'a> {
        self.inspect_with_no_files_limit(body, true)
    }

    /// Evaluate a body, optionally applying the non-file cap when the caller has
    /// identified a supported non-file processor. The ordinary body limit always applies.
    pub fn inspect_with_no_files_limit<'a>(
        &self,
        body: &'a [u8],
        apply_no_files_limit: bool,
    ) -> BodyDecision<'a> {
        // ModSecurity enforces the configured byte limit even when body
        // inspection is disabled. Access controls visibility to rules, not
        // whether an oversized request is rejected.
        let engine_enabled = self.engine != EngineMode::Off;
        let enabled = self.access == BodyAccess::On && engine_enabled;
        let no_files_limit = if apply_no_files_limit {
            self.no_files_limit
        } else {
            0
        };
        let effective_limit = match (self.limit, no_files_limit) {
            (0, n) => n,
            (n, 0) => n,
            (n, m) => n.min(m),
        };
        let exceeds = engine_enabled && effective_limit > 0 && body.len() > effective_limit;
        let partial = exceeds && self.action == BodyLimitAction::ProcessPartial;
        BodyDecision {
            original: body,
            inspected: if !enabled || (exceeds && !partial) {
                &body[..0]
            } else if partial {
                &body[..effective_limit]
            } else {
                body
            },
            exceeds_limit: exceeds,
            inbound_data_error: exceeds,
            // The ordinary request-body limit causes host rejection. The
            // additional no-files limit marks the body as erroneous and
            // suppresses parsing, but v3 does not itself reject the request.
            rejected: engine_enabled
                && self.limit > 0
                && body.len() > self.limit
                && self.action == BodyLimitAction::Reject
                && self.engine == EngineMode::On,
            inspection_enabled: enabled,
        }
    }
}

/// Whether XML leaf text is projected into request arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XmlArgsMode {
    Off,
    On,
    OnlyArgs,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_arrays_project_container_and_nested_indexes() {
        let args = parse_json_arguments(br#"{"fruit":[{"label":"apple"},[],["pear"],"plum"]}"#, 10)
            .unwrap();
        let pairs = args
            .iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>();
        assert_eq!(
            pairs,
            vec![
                (b"json.fruit.array_0.label".as_slice(), b"apple".as_slice()),
                (b"json.fruit.array_2.array_0", b"pear"),
                (b"json.fruit.array_3", b"plum"),
            ]
        );
    }

    #[test]
    fn json_root_array_projects_indexes_and_continues_after_nested_values() {
        let args = parse_json_arguments(
            br#"[{"label":"apple"},["pear"],"plum",{"label":"lime"}]"#,
            10,
        )
        .unwrap();
        let pairs = args
            .iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>();
        assert_eq!(
            pairs,
            vec![
                (b"json.array_0.label".as_slice(), b"apple".as_slice()),
                (b"json.array_1.array_0", b"pear"),
                (b"json.array_2", b"plum"),
                (b"json.array_3.label", b"lime"),
            ]
        );
        assert!(parse_json_arguments(br#"["apple"] trailing"#, 10).is_err());
    }
    #[test]
    fn json_parser_extracts_flat_object_scalars_and_checks_depth() {
        let args =
            parse_json_arguments(br#"{"fruit":"pear","count":3,"ripe":true,"empty":null}"#, 4)
                .unwrap();
        assert_eq!(args.len(), 4);
        assert_eq!(args[0].name.as_bytes(), b"json.fruit");
        assert_eq!(args[0].value.as_bytes(), b"pear");
        assert_eq!(args[1].value.as_bytes(), b"3");
        assert_eq!(args[2].value.as_bytes(), b"true");
        assert_eq!(args[3].value.as_bytes(), b"");
        assert_eq!(
            parse_json_arguments(br#"{"nested":{"color":"blue"}}"#, 4).unwrap()[0]
                .name
                .as_bytes(),
            b"json.nested.color"
        );
        assert!(parse_json_arguments(br#"{"broken":}"#, 4).is_err());
        let malformed_nested = parse_json_arguments(br#"{"orchard":{"plum":}}"#, 4)
            .expect_err("malformed nested JSON must fail at the parser boundary");
        assert!(!malformed_nested.is_empty());
        let over_depth = parse_json_arguments(br#"{"grove":{"plum":"ripe"}}"#, 1)
            .expect_err("configured JSON object depth must fail at the parser boundary");
        assert!(over_depth.contains("depth limit"));
    }
    fn policy(
        access: BodyAccess,
        limit: usize,
        action: BodyLimitAction,
        engine: EngineMode,
    ) -> BodyPolicy {
        BodyPolicy {
            access,
            limit,
            declared_limit: Some(limit),
            no_files_limit: 0,
            declared_no_files_limit: None,
            action,
            engine,
        }
    }
    #[test]
    fn boundary_and_unlimited_are_exact() {
        for n in [2, 3, 4] {
            let b = [7; 4];
            let d =
                policy(BodyAccess::On, 3, BodyLimitAction::Reject, EngineMode::On).inspect(&b[..n]);
            assert_eq!(d.exceeds_limit(), n > 3);
            assert_eq!(d.inbound_data_error(), n > 3);
            assert_eq!(d.rejected(), n > 3);
            assert_eq!(d.inspected_body(), if n > 3 { &b[..0] } else { &b[..n] });
        }
        assert!(
            !policy(BodyAccess::On, 0, BodyLimitAction::Reject, EngineMode::On)
                .inspect(b"long")
                .exceeds_limit()
        );
    }
    #[test]
    fn access_off_still_enforces_limit_but_engine_off_does_not() {
        let access_off =
            policy(BodyAccess::Off, 1, BodyLimitAction::Reject, EngineMode::On).inspect(b"long");
        assert!(!access_off.inspection_enabled());
        assert!(access_off.exceeds_limit());
        assert!(access_off.inbound_data_error());
        assert!(access_off.rejected());
        assert_eq!(access_off.original_body(), b"long");
        assert!(access_off.inspected_body().is_empty());

        let engine_off =
            policy(BodyAccess::On, 1, BodyLimitAction::Reject, EngineMode::Off).inspect(b"long");
        assert!(!engine_off.inspection_enabled());
        assert!(!engine_off.exceeds_limit());
        assert!(!engine_off.rejected());
        assert_eq!(engine_off.original_body(), b"long");
        assert!(engine_off.inspected_body().is_empty());
    }
    #[test]
    fn reject_and_partial_match_host_effect_and_detection_only() {
        let body = [0, 1, 2, 3];
        let partial = policy(
            BodyAccess::On,
            2,
            BodyLimitAction::ProcessPartial,
            EngineMode::On,
        )
        .inspect(&body);
        assert_eq!(partial.inspected_body(), &[0, 1]);
        assert!(partial.inbound_data_error());
        assert!(!partial.rejected());
        let reject =
            policy(BodyAccess::On, 2, BodyLimitAction::Reject, EngineMode::On).inspect(&body);
        assert!(reject.inspected_body().is_empty());
        assert!(reject.rejected());
        let detect = policy(
            BodyAccess::On,
            2,
            BodyLimitAction::Reject,
            EngineMode::DetectionOnly,
        )
        .inspect(&body);
        assert!(detect.exceeds_limit());
        assert!(detect.inbound_data_error());
        assert!(!detect.rejected());
        assert!(detect.inspected_body().is_empty());
        assert_eq!(detect.original_body().as_ptr(), body.as_ptr());
    }
}
