//! Incremental host-driven transaction lifecycle.
//!
//! The host advances the lifecycle by phase while input bytes remain valid for the transaction.

use std::borrow::Cow;

use crate::{
    Engine, bindings,
    body::{self, BodyConfig, BodyOutcome, BodyState, EngineMode},
    compile::ir::Phase,
    error::Result,
    input::{Header, TransactionInput},
    runtime::{Intervention, State},
};

/// Owns an incremental input while borrowing its byte sources and engine.
pub struct StreamingTransaction<'engine, 'data> {
    engine: &'engine Engine,
    input: TransactionInput<'data>,
    state: State,
    observers: bindings::Observers,
    client: Cow<'data, [u8]>,
    server: Cow<'data, [u8]>,
    request_body: BodyState,
    response_body: BodyState,
    mode: EngineMode,
}

impl Engine {
    /// Begins a transaction whose incrementally supplied slices live for `'data`.
    pub fn begin<'engine, 'data>(&'engine self) -> StreamingTransaction<'engine, 'data> {
        StreamingTransaction {
            engine: self,
            input: TransactionInput::default(),
            state: State::default(),
            observers: bindings::Observers::start(&self.registry),
            client: Cow::Borrowed(&[]),
            server: Cow::Borrowed(&[]),
            request_body: BodyState::default(),
            response_body: BodyState::default(),
            mode: EngineMode::On,
        }
    }
}

impl<'engine, 'data> StreamingTransaction<'engine, 'data> {
    /// Sets host-supplied client and server connection labels.
    pub fn set_connection(&mut self, client: &'data [u8], server: &'data [u8]) {
        self.client = Cow::Borrowed(client);
        self.server = Cow::Borrowed(server);
    }

    /// Returns the host-supplied connection labels.
    #[must_use]
    pub fn connection(&self) -> (&[u8], &[u8]) {
        (&self.client, &self.server)
    }

    /// Sets request method, target and protocol without copying their bytes.
    pub fn set_request(&mut self, method: &'data [u8], uri: &'data [u8], protocol: &'data [u8]) {
        self.input.request.method = Cow::Borrowed(method);
        self.input.request.uri = Cow::Borrowed(uri);
        self.input.request.protocol = Cow::Borrowed(protocol);
    }

    /// Appends an ordered request header.
    pub fn add_request_header(&mut self, name: &'data [u8], value: &'data [u8]) {
        self.input
            .request
            .headers
            .push(Header::borrowed(name, value));
    }

    /// Sets response status and protocol.
    pub fn set_response(&mut self, status: u16, protocol: &'data [u8]) {
        self.input.response.status = Some(status);
        self.input.response.protocol = Cow::Borrowed(protocol);
    }

    /// Appends an ordered response header.
    pub fn add_response_header(&mut self, name: &'data [u8], value: &'data [u8]) {
        self.input
            .response
            .headers
            .push(Header::borrowed(name, value));
    }

    /// Evaluates one phase. A pending intervention is retained as state, not an error.
    pub fn process_phase(&mut self, phase: Phase) -> Result<()> {
        self.state.process_bound(
            phase,
            &self.input,
            &self.engine.ruleset,
            &self.engine.bindings,
            &mut self.observers,
        )
    }

    /// Appends one request chunk subject to the explicitly supplied body policy.
    pub fn append_request_body(
        &mut self,
        chunk: &'data [u8],
        config: &BodyConfig,
        mime: &[u8],
    ) -> (BodyOutcome, Option<body::BodyLimitEvent>) {
        self.input
            .append_request_body(chunk, config, self.mode, mime, &mut self.request_body)
    }

    /// Appends one response chunk subject to the explicitly supplied body policy.
    pub fn append_response_body(
        &mut self,
        chunk: &'data [u8],
        config: &BodyConfig,
        mime: &[u8],
    ) -> (BodyOutcome, Option<body::BodyLimitEvent>) {
        self.input
            .append_response_body(chunk, config, self.mode, mime, &mut self.response_body)
    }

    /// Marks request body processing complete.
    pub fn finish_request_body(&mut self) {
        self.request_body.processed = true;
    }

    /// Marks response body processing complete.
    pub fn finish_response_body(&mut self) {
        self.response_body.processed = true;
    }

    /// Returns retained request and response metadata and bytes.
    #[must_use]
    pub fn input(&self) -> &TransactionInput<'_> {
        &self.input
    }

    /// Returns transaction state, including logs and proposed status.
    #[must_use]
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Returns and clears the pending intervention, so it is delivered at most once.
    pub fn take_intervention(&mut self) -> Option<Intervention> {
        self.state.pending.take()
    }

    /// Returns request body lifecycle counters.
    #[must_use]
    pub fn request_body_state(&self) -> BodyState {
        self.request_body
    }

    /// Returns response body lifecycle counters.
    #[must_use]
    pub fn response_body_state(&self) -> BodyState {
        self.response_body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_phase_emits_and_takes_intervention_once() {
        let engine = Engine::compile_source(
            1,
            b"SecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:403,msg:'blocked'\"\n",
        )
        .unwrap();
        let method = b"POST";
        let uri = b"/";
        let protocol = b"HTTP/1.1";
        let mut transaction = engine.begin();
        transaction.set_request(method, uri, protocol);
        transaction.process_phase(Phase::RequestHeaders).unwrap();
        assert_eq!(transaction.state().status, Some(403));
        assert_eq!(
            transaction.take_intervention(),
            Some(Intervention::Deny(None))
        );
        assert_eq!(transaction.take_intervention(), None);
    }

    #[test]
    fn transaction_can_move_between_threads_with_borrowed_data_alive() {
        let engine = Engine::compile_source(1, b"").unwrap();
        let method = b"GET";
        let uri = b"/thread";
        let mut transaction = engine.begin();
        transaction.set_request(method, uri, b"HTTP/1.1");
        std::thread::scope(|scope| {
            scope.spawn(move || {
                assert_eq!(transaction.input().request.method.as_ref(), b"GET");
                assert_eq!(transaction.input().request.uri.as_ref(), b"/thread");
            });
        });
    }
}
