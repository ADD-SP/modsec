//! Byte-safe audit record views and renderers for ModSecurity-compatible audit formats.
//!
//! ModSecurity audit output is assembled per transaction. This module keeps that state
//! explicit: callers supply identifiers, timestamps, section content, and any generated
//! server identifier rather than relying on process-global settings.

use std::io::Write as _;

/// ModSecurity audit sections selected for one record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts(u16);

impl Parts {
    /// Returns an empty selection.
    pub const fn empty() -> Self {
        Self(0)
    }
    /// Returns the conventional default selection (`ABFHZ`).
    pub const fn default_parts() -> Self {
        Self((1 << 0) | (1 << 1) | (1 << 5) | (1 << 7) | (1 << 11))
    }
    /// Selects a section, accepting only its canonical letter.
    pub fn insert(&mut self, section: Section) {
        self.0 |= section.bit();
    }
    /// Removes a section.
    pub fn remove(&mut self, section: Section) {
        self.0 &= !section.bit();
    }
    /// Tests whether a section is selected.
    pub const fn contains(self, section: Section) -> bool {
        self.0 & section.bit() != 0
    }
    /// Parses section letters like ModSecurity `SecAuditLogParts`; unknown bytes are ignored.
    pub fn parse(value: &[u8]) -> Self {
        let mut out = Self::empty();
        for byte in value {
            if let Some(section) = Section::from_byte(*byte) {
                out.insert(section);
            }
        }
        out
    }
    /// Applies ModSecurity's `+`/`-` per-transaction part modifiers.
    pub fn apply_modifiers(mut self, modifiers: &[PartModifier]) -> Self {
        for modifier in modifiers {
            match modifier {
                PartModifier::Add(part) => self.insert(*part),
                PartModifier::Remove(part) => self.remove(*part),
            }
        }
        self
    }
}

/// Native/JSON section letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Section {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    Z,
}
impl Section {
    const fn bit(self) -> u16 {
        1 << self as u8
    }
    const fn letter(self) -> u8 {
        self as u8 + b'A'
    }
    fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte.to_ascii_uppercase() {
            b'A' => Self::A,
            b'B' => Self::B,
            b'C' => Self::C,
            b'D' => Self::D,
            b'E' => Self::E,
            b'F' => Self::F,
            b'G' => Self::G,
            b'H' => Self::H,
            b'I' => Self::I,
            b'J' => Self::J,
            b'K' => Self::K,
            b'Z' => Self::Z,
            _ => return None,
        })
    }
}
/// A transaction-specific section change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartModifier {
    Add(Section),
    Remove(Section),
}

/// Ordered HTTP header represented without UTF-8 assumptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header<'a> {
    /// Header name.
    pub name: &'a [u8],
    /// Header value.
    pub value: &'a [u8],
}
/// A matched rule's correlated audit message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleMessage<'a> {
    /// Human-readable rule message bytes.
    pub message: &'a [u8],
    /// Match text.
    pub match_data: &'a [u8],
    /// Reference string.
    pub reference: &'a [u8],
    /// Rule identifier.
    pub rule_id: &'a [u8],
    /// Source file.
    pub file: &'a [u8],
    /// Source line number.
    pub line: u32,
    /// Match data.
    pub data: &'a [u8],
    /// Severity.
    pub severity: i32,
    /// Rule version.
    pub version: &'a [u8],
    /// Rule revision.
    pub revision: &'a [u8],
    /// Tags in source order.
    pub tags: Vec<&'a [u8]>,
    /// HTTP status associated with this message.
    pub status: u16,
}
/// Request audit fields, including the complete body only when selected.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request<'a> {
    /// Method bytes.
    pub method: &'a [u8],
    /// URI bytes.
    pub uri: &'a [u8],
    /// HTTP version bytes.
    pub http_version: &'a [u8],
    /// Host name bytes.
    pub hostname: &'a [u8],
    /// Request headers.
    pub headers: Vec<Header<'a>>,
    /// Request body.
    pub body: &'a [u8],
}
/// Response audit fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Response<'a> {
    /// Status.
    pub status: u16,
    /// Response headers.
    pub headers: Vec<Header<'a>>,
    /// Response body.
    pub body: &'a [u8],
}
/// Explicit identity and timestamps; generated fields are supplied by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity<'a> {
    /// Transaction unique ID.
    pub transaction_id: &'a [u8],
    /// Client address.
    pub client_ip: &'a [u8],
    /// Client port.
    pub client_port: u16,
    /// Server address.
    pub server_ip: &'a [u8],
    /// Server port.
    pub server_port: u16,
    /// Server-generated identifier for JSON records.
    pub server_id: &'a [u8],
    /// Timestamp in ModSecurity native log format, e.g. `[10/Oct/2000:13:55:36 +0000]`.
    pub timestamp_native: &'a [u8],
    /// Timestamp for JSON.
    pub timestamp_json: &'a [u8],
    /// Whether the transaction was interrupted.
    pub interrupted: bool,
}
/// Complete record view. Sections D/G/I/J/K are present as empty extensible byte slots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditRecord<'a> {
    /// Caller-selected parts.
    pub parts: Parts,
    /// Record identity.
    pub identity: Identity<'a>,
    /// Request fields.
    pub request: Request<'a>,
    /// Response fields.
    pub response: Response<'a>,
    /// Engine name for JSON producer.
    pub producer: &'a [u8],
    /// Rule messages, kept correlated in encounter order.
    pub messages: Vec<RuleMessage<'a>>,
    /// Optional native section contents D,G,I,J,K.
    pub extra_sections: Vec<(Section, &'a [u8])>,
    /// Native boundary token.
    pub boundary: &'a [u8],
    /// Prefix placed before native lines.
    pub prefix: &'a [u8],
}
impl AuditRecord<'_> {
    /// Renders the traditional multipart audit record with byte-preserving sections.
    pub fn render_native(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let boundary = if self.boundary.is_empty() {
            b"------------------------".as_slice()
        } else {
            self.boundary
        };
        native_line(&mut out, &[self.prefix, b"--", boundary, b"-A--"].concat());
        let mut a = Vec::new();
        a.extend_from_slice(self.prefix);
        a.extend_from_slice(self.identity.timestamp_native);
        for field in [self.identity.transaction_id, self.identity.client_ip] {
            a.push(b' ');
            a.extend_from_slice(field);
        }
        write!(&mut a, " {} ", self.identity.client_port).ok();
        a.extend_from_slice(self.identity.server_ip);
        write!(&mut a, " {}", self.identity.server_port).ok();
        native_line(&mut out, &a);
        if self.parts.contains(Section::B) {
            section_start(&mut out, self.prefix, boundary, Section::B);
            let mut l = Vec::new();
            l.extend_from_slice(self.prefix);
            l.extend_from_slice(if self.request.method.is_empty() {
                b"-"
            } else {
                self.request.method
            });
            l.push(b' ');
            l.extend_from_slice(self.request.uri);
            l.extend_from_slice(b" HTTP/");
            l.extend_from_slice(self.request.http_version);
            native_line(&mut out, &l);
            for h in &self.request.headers {
                let mut l = self.prefix.to_vec();
                l.extend_from_slice(h.name);
                l.extend_from_slice(b": ");
                l.extend_from_slice(h.value);
                native_line(&mut out, &l);
            }
            native_line(&mut out, self.prefix);
        }
        if self.parts.contains(Section::C) && !self.request.body.is_empty() {
            section_start(&mut out, self.prefix, boundary, Section::C);
            prefixed_body(&mut out, self.prefix, self.request.body);
        }
        for section in [Section::D, Section::G, Section::I, Section::J, Section::K] {
            if self.parts.contains(section) {
                section_start(&mut out, self.prefix, boundary, section);
                if let Some((_, body)) = self.extra_sections.iter().find(|(s, _)| *s == section) {
                    prefixed_body(&mut out, self.prefix, body);
                } else {
                    native_line(&mut out, self.prefix);
                }
            }
        }
        if self.parts.contains(Section::E) && !self.response.body.is_empty() {
            section_start(&mut out, self.prefix, boundary, Section::E);
            prefixed_body(&mut out, self.prefix, self.response.body);
        }
        if self.parts.contains(Section::F) {
            section_start(&mut out, self.prefix, boundary, Section::F);
            let mut l = self.prefix.to_vec();
            l.extend_from_slice(b"HTTP/");
            l.extend_from_slice(self.request.http_version);
            write!(&mut l, " {}", self.response.status).ok();
            native_line(&mut out, &l);
            for h in &self.response.headers {
                let mut l = self.prefix.to_vec();
                l.extend_from_slice(h.name);
                l.extend_from_slice(b": ");
                l.extend_from_slice(h.value);
                native_line(&mut out, &l);
            }
        }
        if self.parts.contains(Section::H) {
            section_start(&mut out, self.prefix, boundary, Section::H);
            for m in &self.messages {
                let mut l = self.prefix.to_vec();
                l.extend_from_slice(m.message);
                l.extend_from_slice(b" [id \"");
                l.extend_from_slice(m.rule_id);
                l.extend_from_slice(b"\"] [status \"");
                write!(&mut l, "{}", m.status).ok();
                l.extend_from_slice(b"\"]");
                native_line(&mut out, &l);
            }
            native_line(&mut out, self.prefix);
        }
        let mut z = Vec::new();
        z.extend_from_slice(self.prefix);
        z.extend_from_slice(b"--");
        z.extend_from_slice(boundary);
        z.extend_from_slice(b"-Z--");
        native_line(&mut out, &z);
        out
    }
    /// Renders JSON audit output, escaping arbitrary bytes safely as JSON string bytes.
    pub fn render_json(&self) -> Vec<u8> {
        let mut o = Vec::new();
        o.extend_from_slice(b"{\"transaction\":{\"client_ip\":");
        json_string(&mut o, self.identity.client_ip);
        o.extend_from_slice(b",\"time_stamp\":");
        json_string(&mut o, self.identity.timestamp_json);
        o.extend_from_slice(b",\"server_id\":");
        json_string(&mut o, self.identity.server_id);
        write!(
            &mut o,
            ",\"client_port\":{},\"host_ip\":",
            self.identity.client_port
        )
        .ok();
        json_string(&mut o, self.identity.server_ip);
        write!(
            &mut o,
            ",\"host_port\":{},\"unique_id\":",
            self.identity.server_port
        )
        .ok();
        json_string(&mut o, self.identity.transaction_id);
        write!(
            &mut o,
            ",\"is_interrupted\":{},\"request\":{{\"method\":",
            self.identity.interrupted
        )
        .ok();
        json_string(
            &mut o,
            if self.request.method.is_empty() {
                b"-"
            } else {
                self.request.method
            },
        );
        o.extend_from_slice(b",\"http_version\":");
        json_string(&mut o, self.request.http_version);
        o.extend_from_slice(b",\"hostname\":");
        json_string(&mut o, self.request.hostname);
        o.extend_from_slice(b",\"uri\":");
        json_string(&mut o, self.request.uri);
        if self.parts.contains(Section::C) {
            o.extend_from_slice(b",\"body\":");
            json_string(&mut o, self.request.body);
        }
        if self.parts.contains(Section::B) {
            o.extend_from_slice(b",\"headers\":");
            json_headers(&mut o, &self.request.headers);
        }
        o.extend_from_slice(b"},\"response\":{");
        if self.parts.contains(Section::E) {
            o.extend_from_slice(b"\"body\":");
            json_string(&mut o, self.response.body);
            o.push(b',');
        }
        write!(&mut o, "\"http_code\":{}", self.response.status).ok();
        if self.parts.contains(Section::F) {
            o.extend_from_slice(b",\"headers\":");
            json_headers(&mut o, &self.response.headers);
        }
        o.push(b'}');
        if self.parts.contains(Section::H) {
            o.extend_from_slice(b",\"producer\":{\"modsecurity\":");
            json_string(&mut o, self.producer);
            o.extend_from_slice(b"},\"messages\":[");
            for (i, m) in self.messages.iter().enumerate() {
                if i > 0 {
                    o.push(b',');
                }
                o.extend_from_slice(b"{\"message\":");
                json_string(&mut o, m.message);
                o.extend_from_slice(b",\"details\":{\"match\":");
                json_string(&mut o, m.match_data);
                o.extend_from_slice(b",\"reference\":");
                json_string(&mut o, m.reference);
                o.extend_from_slice(b",\"ruleId\":");
                json_string(&mut o, m.rule_id);
                o.extend_from_slice(b",\"file\":");
                json_string(&mut o, m.file);
                write!(
                    &mut o,
                    ",\"lineNumber\":{},\"severity\":{},\"status\":{} ,\"data\":",
                    m.line, m.severity, m.status
                )
                .ok();
                json_string(&mut o, m.data);
                o.extend_from_slice(b",\"ver\":");
                json_string(&mut o, m.version);
                o.extend_from_slice(b",\"rev\":");
                json_string(&mut o, m.revision);
                o.extend_from_slice(b",\"tags\":[");
                for (j, t) in m.tags.iter().enumerate() {
                    if j > 0 {
                        o.push(b',');
                    }
                    json_string(&mut o, t);
                }
                o.extend_from_slice(b"]}}");
            }
            o.push(b']');
        }
        o.extend_from_slice(b"}}\n");
        o
    }
}
fn native_line(out: &mut Vec<u8>, line: &[u8]) {
    out.extend_from_slice(line);
    out.extend_from_slice(b"\n");
}
fn section_start(out: &mut Vec<u8>, prefix: &[u8], boundary: &[u8], section: Section) {
    let mut line = prefix.to_vec();
    line.extend_from_slice(b"--");
    line.extend_from_slice(boundary);
    line.push(b'-');
    line.push(section.letter());
    line.extend_from_slice(b"--");
    native_line(out, &line);
}
fn prefixed_body(out: &mut Vec<u8>, prefix: &[u8], body: &[u8]) {
    out.extend_from_slice(prefix);
    out.extend_from_slice(body);
    out.push(b'\n');
    native_line(out, prefix);
}
fn json_string(out: &mut Vec<u8>, s: &[u8]) {
    if std::str::from_utf8(s).is_err() {
        out.extend_from_slice(b"\"0x");
        for b in s {
            write!(out, "{:02x}", b).ok();
        }
        out.push(b'"');
        return;
    }
    out.push(b'"');
    for b in s {
        match b {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            0..=31 => {
                write!(out, "\\u{:04x}", b).ok();
            }
            _ => out.push(*b),
        }
    }
    out.push(b'"');
}
fn json_headers(out: &mut Vec<u8>, hs: &[Header<'_>]) {
    out.push(b'{');
    for (i, h) in hs.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        json_string(out, h.name);
        out.push(b':');
        json_string(out, h.value);
    }
    out.push(b'}');
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parts_parse_and_modifiers() {
        let mut p = Parts::parse(b"abFz?");
        assert!(p.contains(Section::A));
        assert!(p.contains(Section::B));
        assert!(p.contains(Section::F));
        assert!(p.contains(Section::Z));
        p = p.apply_modifiers(&[
            PartModifier::Remove(Section::B),
            PartModifier::Add(Section::K),
        ]);
        assert!(!p.contains(Section::B));
        assert!(p.contains(Section::K));
    }
    #[test]
    fn native_output_has_transaction_and_sections() {
        let r = AuditRecord {
            parts: Parts::parse(b"BFHZ"),
            identity: Identity {
                transaction_id: b"tx",
                client_ip: b"127.0.0.1",
                client_port: 123,
                server_ip: b"::1",
                server_port: 443,
                timestamp_native: b"[time]",
                ..Identity::default()
            },
            request: Request {
                method: b"GET",
                uri: b"/",
                http_version: b"1.1",
                headers: vec![Header {
                    name: b"X",
                    value: b"v",
                }],
                ..Request::default()
            },
            response: Response {
                status: 200,
                ..Response::default()
            },
            boundary: b"abc",
            prefix: b"",
            ..AuditRecord::default()
        };
        let out = r.render_native();
        assert!(out.starts_with(b"--abc-A--\n[time] tx 127.0.0.1 123 ::1 443\n"));
        assert!(out.windows(9).any(|w| w == b"--abc-B--"));
        assert!(out.ends_with(b"--abc-Z--\n"));
    }
    #[test]
    fn json_escapes_controls_and_correlates_rule() {
        let m = RuleMessage {
            message: b"bad\n",
            rule_id: b"42",
            data: b"x\xff",
            match_data: b"",
            reference: b"",
            file: b"",
            line: 0,
            severity: 0,
            version: b"",
            revision: b"",
            tags: vec![],
            status: 403,
        };
        let r = AuditRecord {
            parts: Parts::parse(b"H"),
            messages: vec![m],
            ..AuditRecord::default()
        };
        let out = r.render_json();
        assert!(out.windows(3).any(|w| w == b"bad"));
        assert!(out.windows(6).any(|w| w == b"\\u000a"));
        assert!(out.windows(2).any(|w| w == b"42"));
    }
}
