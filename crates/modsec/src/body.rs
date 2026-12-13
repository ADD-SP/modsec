//! Incremental request and response body policy and byte storage.
//!
//! This module provides incremental storage and limit policies for request and response bodies.

use std::borrow::Cow;

use crate::input::{Bytes, TransactionInput};

/// Engine mode governing whether a body-limit rejection is disruptive.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EngineMode {
    /// Rules execute and disruptive interventions are applied.
    #[default]
    On,
    /// Rules execute, but disruptive interventions are suppressed.
    DetectionOnly,
    /// Rule execution is disabled.
    Off,
}

/// Action taken when a stream exceeds its configured byte limit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LimitAction {
    /// Store and process only the prefix up to the limit.
    #[default]
    ProcessPartial,
    /// Reject under [`EngineMode::On`], otherwise record the limit event.
    Reject,
}

/// Which body stream is being appended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BodyStream {
    /// Incoming request entity.
    Request,
    /// Outgoing response entity.
    Response,
}

/// Limit outcome, distinct from storage errors and transaction interventions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BodyOutcome {
    /// The entire chunk was retained.
    Accepted,
    /// A prefix was retained, and processing should continue on that prefix.
    Partial { retained: usize },
    /// The chunk exceeded the limit and was not retained.
    Rejected,
    /// Body access or MIME policy disabled storage for this stream.
    Skipped,
}

/// Typed details of a body-limit event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BodyLimitEvent {
    /// Affected stream.
    pub stream: BodyStream,
    /// Configured maximum in bytes.
    pub limit: usize,
    /// Bytes stored before the attempted append.
    pub stored: usize,
    /// Bytes in the incoming chunk.
    pub incoming: usize,
    /// Whether engine mode permits a disruptive rejection.
    pub disruptive: bool,
}

/// Explicit policy for one body stream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BodyConfig {
    /// Whether the stream is available to body processors.
    pub access: bool,
    /// Maximum retained bytes; zero means unlimited.
    pub limit: usize,
    /// Behavior upon exceeding a nonzero limit.
    pub limit_action: LimitAction,
    /// Optional case-insensitive MIME allow-list; an empty list allows all.
    pub inspected_mime_types: Vec<String>,
}

impl Default for BodyConfig {
    fn default() -> Self {
        Self {
            access: true,
            limit: 0,
            limit_action: LimitAction::ProcessPartial,
            inspected_mime_types: Vec::new(),
        }
    }
}

impl BodyConfig {
    /// Returns whether a content type is selected for inspection.
    pub fn inspects_content_type(&self, content_type: &[u8]) -> bool {
        if self.inspected_mime_types.is_empty() {
            return true;
        }
        let mime = content_type
            .split(|b| *b == b';')
            .next()
            .unwrap_or_default();
        self.inspected_mime_types
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(String::from_utf8_lossy(mime).trim()))
    }
}

/// Per-request and per-response body policy.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BodyPolicy {
    /// Incoming request policy.
    pub request: BodyConfig,
    /// Outgoing response policy.
    pub response: BodyConfig,
    /// Engine rule mode.
    pub mode: EngineMode,
}

/// Lifecycle and byte counts for one body stream.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BodyState {
    /// Whether any body bytes have been retained.
    pub stored: bool,
    /// Whether processing has been marked complete.
    pub processed: bool,
    /// Total retained bytes.
    pub retained: usize,
    /// Whether a configured limit was exceeded.
    pub limit_exceeded: bool,
}

impl<'a> TransactionInput<'a> {
    /// Append a request-body chunk under the supplied policy.
    pub fn append_request_body(
        &mut self,
        chunk: &'a [u8],
        config: &BodyConfig,
        mode: EngineMode,
        mime: &[u8],
        state: &mut BodyState,
    ) -> (BodyOutcome, Option<BodyLimitEvent>) {
        append(
            &mut self.request.body,
            chunk,
            config,
            mode,
            BodyStream::Request,
            mime,
            state,
        )
    }

    /// Append a response-body chunk under the supplied policy.
    pub fn append_response_body(
        &mut self,
        chunk: &'a [u8],
        config: &BodyConfig,
        mode: EngineMode,
        mime: &[u8],
        state: &mut BodyState,
    ) -> (BodyOutcome, Option<BodyLimitEvent>) {
        append(
            &mut self.response.body,
            chunk,
            config,
            mode,
            BodyStream::Response,
            mime,
            state,
        )
    }
}

fn append<'a>(
    body: &mut Bytes<'a>,
    chunk: &'a [u8],
    config: &BodyConfig,
    mode: EngineMode,
    stream: BodyStream,
    mime: &[u8],
    state: &mut BodyState,
) -> (BodyOutcome, Option<BodyLimitEvent>) {
    if !config.access || !config.inspects_content_type(mime) {
        return (BodyOutcome::Skipped, None);
    }
    let current = body.len();
    let overflow = config.limit > 0 && chunk.len() > config.limit.saturating_sub(current);
    if overflow {
        state.limit_exceeded = true;
        let event = BodyLimitEvent {
            stream,
            limit: config.limit,
            stored: current,
            incoming: chunk.len(),
            disruptive: mode == EngineMode::On && config.limit_action == LimitAction::Reject,
        };
        if config.limit_action == LimitAction::Reject {
            return (BodyOutcome::Rejected, Some(event));
        }
        let retained = config.limit.saturating_sub(current);
        append_bytes(body, &chunk[..retained]);
        state.stored |= retained > 0;
        state.retained = body.len();
        return (BodyOutcome::Partial { retained }, Some(event));
    }
    append_bytes(body, chunk);
    state.stored |= !chunk.is_empty();
    state.retained = body.len();
    (BodyOutcome::Accepted, None)
}

fn append_bytes<'a>(body: &mut Cow<'a, [u8]>, chunk: &'a [u8]) {
    if chunk.is_empty() {
        return;
    }
    match body {
        Cow::Borrowed([]) => *body = Cow::Borrowed(chunk),
        Cow::Borrowed(existing) => {
            let mut owned = existing.to_vec();
            owned.extend_from_slice(chunk);
            *body = Cow::Owned(owned);
        }
        Cow::Owned(existing) if existing.is_empty() => *body = Cow::Borrowed(chunk),
        Cow::Owned(existing) => existing.extend_from_slice(chunk),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_chunks_borrow_until_append_requires_combining() {
        let first = b"abc";
        let second = b"de";
        let mut input = TransactionInput::default();
        let mut state = BodyState::default();
        assert_eq!(
            input
                .append_request_body(
                    first,
                    &BodyConfig::default(),
                    EngineMode::On,
                    b"text/plain",
                    &mut state
                )
                .0,
            BodyOutcome::Accepted
        );
        assert!(matches!(input.request.body, Cow::Borrowed(_)));
        input.append_request_body(
            second,
            &BodyConfig::default(),
            EngineMode::On,
            b"text/plain",
            &mut state,
        );
        assert_eq!(input.request.body.as_ref(), b"abcde");
        assert_eq!(state.retained, 5);
    }

    #[test]
    fn partial_limit_and_reject_have_distinct_outcomes() {
        let mut input = TransactionInput::default();
        let mut state = BodyState::default();
        let partial = BodyConfig {
            limit: 3,
            ..BodyConfig::default()
        };
        let result = input.append_request_body(b"hello", &partial, EngineMode::On, b"", &mut state);
        assert_eq!(result.0, BodyOutcome::Partial { retained: 3 });
        assert_eq!(input.request.body.as_ref(), b"hel");
        let reject = BodyConfig {
            limit: 1,
            limit_action: LimitAction::Reject,
            ..BodyConfig::default()
        };
        let result =
            input.append_response_body(b"xx", &reject, EngineMode::DetectionOnly, b"", &mut state);
        assert_eq!(result.0, BodyOutcome::Rejected);
        assert!(!result.1.unwrap().disruptive);
        assert_eq!(input.response.body.len(), 0);
    }

    #[test]
    fn disabled_access_and_mime_filter_skip_without_mutation() {
        let mut input = TransactionInput::default();
        let mut state = BodyState::default();
        let config = BodyConfig {
            access: false,
            ..BodyConfig::default()
        };
        assert_eq!(
            input
                .append_request_body(b"x", &config, EngineMode::On, b"text/plain", &mut state)
                .0,
            BodyOutcome::Skipped
        );
        let config = BodyConfig {
            inspected_mime_types: vec!["application/json".into()],
            ..BodyConfig::default()
        };
        assert_eq!(
            input
                .append_response_body(
                    b"x",
                    &config,
                    EngineMode::On,
                    b"text/plain; charset=utf-8",
                    &mut state
                )
                .0,
            BodyOutcome::Skipped
        );
        assert_eq!(input.response.body.len(), 0);
    }
}
