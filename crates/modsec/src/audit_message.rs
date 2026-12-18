//! Section H rendering from the actual native-retained occurrence stream.
use crate::{
    AuditTextError, MatchReason, RuleEngineMode, RuleMessageOrigin, Severity, Transaction,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RetainedFacts {
    pub origin: Option<RuleMessageOrigin>,
    pub phase: u8,
    pub disruptive: bool,
    pub unconditional: bool,
    pub text: Option<Vec<u8>>,
    pub tags: Option<Vec<Vec<u8>>>,
    pub reason: Option<MatchReason>,
}

fn hex(bytes: &[u8], special: bool) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for &b in bytes {
        if !(32..=126).contains(&b) || (special && matches!(b, b'"' | b'\\')) {
            let _ = write!(out, "\\x{b:02x}");
        } else {
            out.push(char::from(b));
        }
    }
    out
}
fn limited(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() <= 200 {
        return bytes.to_vec();
    }
    let mut out = bytes[..200].to_vec();
    out.extend_from_slice(format!(" ({} characters omitted)", bytes.len() - 200).as_bytes());
    out
}
fn severity(s: Severity) -> i32 {
    match s {
        Severity::Emergency => 0,
        Severity::Alert => 1,
        Severity::Critical => 2,
        Severity::Error => 3,
        Severity::Warning => 4,
        Severity::Notice => 5,
        Severity::Info => 6,
        Severity::Debug => 7,
        Severity::Numeric(n) => n,
    }
}
fn quote(out: &mut String, bytes: &[u8]) -> Result<(), AuditTextError> {
    use std::fmt::Write;
    let value = std::str::from_utf8(bytes).map_err(|_| AuditTextError::InvalidContext)?;
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    Ok(())
}
fn explanation(reason: Option<&MatchReason>) -> (String, String) {
    fn matched(operator: &str, operand: &[u8], name: &[u8], value: &[u8]) -> String {
        format!(
            "Matched \"Operator `{operator}' with parameter `{}' against variable `{}' (Value: `{}' )",
            hex(operand, false),
            hex(name, false),
            hex(value, false)
        )
    }
    match reason {
        Some(MatchReason::RequestMethodUnconditional { method }) => (
            matched("UnconditionalMatch", b"", b"REQUEST_METHOD", method),
            format!("v0,{}", method.len()),
        ),
        Some(MatchReason::RequestMethodEquals { method, expected }) => (
            matched("StrEq", expected, b"REQUEST_METHOD", method),
            format!("v0,{}", method.len()),
        ),
        Some(MatchReason::RequestMethodMatch {
            subject_name,
            original,
            transformed,
            operator,
            operand,
        }) => (
            matched(
                if operator == "@contains" {
                    "Contains"
                } else {
                    "StrEq"
                },
                operand,
                subject_name.as_bytes(),
                transformed,
            ),
            format!("v0,{}", original.len()),
        ),
        Some(MatchReason::RequestHeaderEquals {
            matched_name,
            matched: value,
            expected,
        }) => (
            matched("StrEq", expected, matched_name, value),
            String::new(),
        ),
        Some(MatchReason::ArgumentSubstring(facts)) => (
            matched(
                "Contains",
                &facts.subject[facts.match_offset..facts.match_offset + facts.match_length],
                &facts.matched_name,
                &facts.subject,
            ),
            facts.reference(),
        ),
        // More complex match explanations are not reconstructed from declarations.
        // The retained message/metadata is still emitted; no offsets are invented.
        _ => (String::new(), String::new()),
    }
}
impl Transaction<'_, '_> {
    pub(crate) fn audit_h_text(&self, identity: &str) -> Vec<u8> {
        self.retained_log_text(identity, false)
    }

    fn retained_log_text(&self, identity: &str, server: bool) -> Vec<u8> {
        use std::fmt::Write;
        let mut out = String::new();
        for (i, message) in self.retained_messages().iter().enumerate() {
            if server
                && !self
                    .state
                    .ordinary_server_log
                    .get(i)
                    .copied()
                    .unwrap_or(false)
            {
                continue;
            }
            let record_start = out.len();
            let facts = self.state.audit_message_facts.get(i);
            let (matched, reference) = explanation(facts.and_then(|f| f.reason.as_ref()));
            if facts.is_some_and(|f| f.disruptive) {
                let _ = write!(
                    out,
                    "ModSecurity: Access denied with code {} (phase {}). ",
                    self.response_status().unwrap_or(200),
                    facts.map_or(0, |f| f.phase)
                );
            } else {
                out.push_str("ModSecurity: Warning. ");
            }
            out.push_str(&matched);
            let origin = facts.and_then(|f| f.origin.as_ref());
            let text = facts
                .and_then(|f| f.text.as_deref())
                .unwrap_or_else(|| message.message.as_deref().unwrap_or("").as_bytes());
            let data = self
                .state
                .ordinary_logdata
                .get(i)
                .and_then(Option::as_deref)
                .unwrap_or_else(|| message.logdata.as_deref().unwrap_or("").as_bytes());
            let fields = [
                (
                    "file",
                    origin.map_or_else(String::new, |o| o.path.to_string_lossy().into_owned()),
                ),
                ("line", origin.map_or(0, |o| o.line).to_string()),
                ("id", message.rule_id.to_string()),
                (
                    "rev",
                    hex(message.revision.as_deref().unwrap_or("").as_bytes(), true),
                ),
                ("msg", hex(text, false)),
                ("data", hex(&limited(data), true)),
                ("severity", severity(message.message_severity()).to_string()),
                (
                    "ver",
                    hex(message.version.as_deref().unwrap_or("").as_bytes(), true),
                ),
                ("maturity", message.maturity.unwrap_or(0).to_string()),
                ("accuracy", message.accuracy.unwrap_or(0).to_string()),
            ];
            for (key, value) in fields {
                let _ = write!(out, " [{key} \"{value}\"]");
            }
            if let Some(tags) = facts.and_then(|f| f.tags.as_deref()) {
                for tag in tags {
                    let _ = write!(out, " [tag \"{}\"]", hex(tag, true));
                }
            } else {
                for tag in &message.tags {
                    let _ = write!(out, " [tag \"{}\"]", hex(tag.as_bytes(), true));
                }
            }
            // Native H uses request hostname (connection address unless explicitly
            // supplied), not the Host header, and the decoded path without query.
            let path = self
                .request_uri()
                .split(|b| matches!(*b, b'?' | b'#'))
                .next()
                .unwrap_or_default();
            let path = crate::variables::decode_uri(path);
            for (key, value) in [
                (
                    "hostname",
                    hex(self.server_addr().unwrap_or_default(), false),
                ),
                ("uri", hex(&limited(&path), false)),
                ("unique_id", identity.to_owned()),
                ("ref", hex(&limited(reference.as_bytes()), false)),
            ] {
                let _ = write!(out, " [{key} \"{value}\"]");
            }
            if server {
                let rendered = hex(&out.as_bytes()[record_start..], false);
                out.truncate(record_start);
                out.push_str(&rendered);
            }
            out.push('\n');
        }
        out.into_bytes()
    }

    /// Render ordinary text callback records from actual retained match facts.
    ///
    /// This is the v3.0.17 text callback format (without client/error-tail flags),
    /// newline-delimited. The unique ID is this transaction's observer identity.
    /// Unlike audit section H, only records actually delivered to the ordinary
    /// server channel are included. No declaration is re-evaluated to fill gaps.
    /// Unsupported provenance or disruptive records reject the entire projection;
    /// callers must not treat an error as an empty log or a complete error stream.
    /// Runtime diagnostics and intervention logs are not part of this projection.
    /// Supported explanations are untransformed positive method `streq` and
    /// `unconditionalMatch`, and the query substring forms documented by
    /// [`crate::ArgumentSubstringMatch`]. Standalone `SecAction` has a genuinely
    /// empty match explanation; other absent explanations are errors.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load_with_source("SecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,log,msg:'pear'\"", "fruit.conf")?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers()?;
    /// let bytes = tx.ordinary_server_log_text()?;
    /// assert!(String::from_utf8(bytes)?.contains("[msg \"pear\"]"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn ordinary_server_log_text(&self) -> Result<Vec<u8>, crate::ServerLogTextError> {
        use crate::ServerLogTextError;
        for (index, _) in self.retained_messages().iter().enumerate() {
            let facts = self
                .state
                .audit_message_facts
                .get(index)
                .ok_or(ServerLogTextError::MissingFacts { occurrence: index })?;
            if facts.disruptive {
                return Err(ServerLogTextError::Disruptive { occurrence: index });
            }
            let delivered = self
                .state
                .ordinary_server_log
                .get(index)
                .copied()
                .ok_or(ServerLogTextError::MissingFacts { occurrence: index })?;
            if !delivered {
                continue;
            }
            if facts.origin.is_none() {
                return Err(ServerLogTextError::MissingFacts { occurrence: index });
            }
            if !facts.unconditional
                && !matches!(
                    facts.reason,
                    Some(
                        MatchReason::RequestMethodEquals { .. }
                            | MatchReason::RequestMethodUnconditional { .. }
                            | MatchReason::ArgumentSubstring(_)
                    )
                )
            {
                return Err(ServerLogTextError::UnsupportedMatch { occurrence: index });
            }
        }
        Ok(self.retained_log_text(&self.observer_transaction_id().to_string(), true))
    }

    pub(crate) fn append_audit_json_h(&self, out: &mut String) -> Result<(), AuditTextError> {
        out.push_str(",\"producer\":{\"modsecurity\":");
        quote(
            out,
            concat!("modsec-rust/", env!("CARGO_PKG_VERSION")).as_bytes(),
        )?;
        out.push_str(",\"connector\":\"\",\"secrules_engine\":");
        quote(
            out,
            match self.mode {
                RuleEngineMode::On => b"Enabled",
                RuleEngineMode::Off => b"Disabled",
                RuleEngineMode::DetectionOnly => b"DetectionOnly",
            },
        )?;
        out.push_str(",\"components\":[");
        for (i, component) in self.ruleset.component_signatures.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            quote(out, component.as_bytes())?;
        }
        out.push_str("]},\"messages\":[");
        for (i, message) in self.retained_messages().iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let facts = self.state.audit_message_facts.get(i);
            let origin = facts.and_then(|f| f.origin.as_ref());
            let text = facts
                .and_then(|f| f.text.as_deref())
                .unwrap_or_else(|| message.message.as_deref().unwrap_or("").as_bytes());
            let data = self
                .state
                .ordinary_logdata
                .get(i)
                .and_then(Option::as_deref)
                .unwrap_or_else(|| message.logdata.as_deref().unwrap_or("").as_bytes());
            let (matched, reference) = explanation(facts.and_then(|f| f.reason.as_ref()));
            out.push_str("{\"message\":");
            quote(out, text)?;
            out.push_str(",\"details\":{");
            for (j, (key, value)) in [
                ("match", matched),
                ("reference", reference),
                ("ruleId", message.rule_id.to_string()),
                (
                    "file",
                    origin.map_or_else(String::new, |o| o.path.to_string_lossy().into_owned()),
                ),
                ("lineNumber", origin.map_or(0, |o| o.line).to_string()),
                ("data", hex(data, false)),
                ("severity", severity(message.message_severity()).to_string()),
                ("ver", message.version.clone().unwrap_or_default()),
                ("rev", message.revision.clone().unwrap_or_default()),
            ]
            .iter()
            .enumerate()
            {
                if j > 0 {
                    out.push(',');
                }
                quote(out, key.as_bytes())?;
                out.push(':');
                quote(out, value.as_bytes())?;
            }
            out.push_str(",\"tags\":[");
            if let Some(tags) = facts.and_then(|f| f.tags.as_deref()) {
                for (j, tag) in tags.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    quote(out, tag)?;
                }
            } else {
                for (j, tag) in message.tags.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    quote(out, tag.as_bytes())?;
                }
            }
            out.push_str("],\"maturity\":");
            quote(out, message.maturity.unwrap_or(0).to_string().as_bytes())?;
            out.push_str(",\"accuracy\":");
            quote(out, message.accuracy.unwrap_or(0).to_string().as_bytes())?;
            out.push_str("}}");
        }
        out.push(']');
        Ok(())
    }
}
