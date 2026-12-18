//! Scoped, synchronous host append policy with caller-owned coalescing storage.
use crate::{
    HostStateChange, RequestBodyBuffer, RequestBodySubmission, RuleEngineMode, Transaction,
    TransactionError, request_body::BodyLimitAction,
};

/// Exclusive host-input session opened by [`Transaction::begin_request_body_append`].
///
/// Each [`append`](Self::append) applies the ordinary body limit immediately without
/// running rules or processors. [`finish`](Self::finish), or dropping the session,
/// attaches the retained bytes. Until then use [`body`](Self::body) for readback;
/// the transaction is exclusively borrowed. A session with no append leaves the
/// body absent. Even an empty append creates a present body.
///
/// The first nonempty retained slice stays borrowed. A second nonempty slice is
/// coalesced into caller-owned storage; only retained bytes are copied. Both input
/// slices and storage must outlive the transaction. This is not streaming parsing.
///
/// Safe code cannot mutate caller storage while the transaction borrows it:
/// ```compile_fail
/// use modsec::{Engine, Request, RequestBodyBuffer};
/// let rules = Engine.load("SecRuleEngine On").unwrap();
/// let mut storage = RequestBodyBuffer::new();
/// let mut tx = rules.transaction(Request::new("POST"));
/// tx.process_request_headers().unwrap();
/// let mut input = tx.begin_request_body_append(&mut storage).unwrap();
/// input.append(b"ba").unwrap();
/// input.append(b"nana").unwrap();
/// input.finish();
/// storage.clear();
/// tx.process_request_body().unwrap();
/// ```
/// Input slices cannot expire before the session and transaction:
/// ```compile_fail
/// use modsec::{Engine, Request, RequestBodyBuffer};
/// let rules = Engine.load("SecRuleEngine On").unwrap();
/// let mut storage = RequestBodyBuffer::new();
/// let mut tx = rules.transaction(Request::new("POST"));
/// tx.process_request_headers().unwrap();
/// {
///     let bytes = String::from("banana");
///     let mut input = tx.begin_request_body_append(&mut storage).unwrap();
///     input.append(bytes.as_bytes()).unwrap();
/// }
/// tx.process_request_body().unwrap();
/// ```
#[must_use = "append chunks and finish the session before processing phase two"]
pub struct RequestBodyAppend<'t, 's, 'r> {
    pub(crate) tx: &'t mut Transaction<'s, 'r>,
    pub(crate) storage: Option<&'r mut RequestBodyBuffer>,
    pub(crate) first: Option<&'r [u8]>,
    pub(crate) coalesced: bool,
}

impl<'r> RequestBodyAppend<'_, '_, 'r> {
    /// Apply append-time retention policy to one borrowed byte chunk.
    ///
    /// Reject (and an omitted action) discards a crossing chunk, preserving prior
    /// bytes. ProcessPartial keeps only the remaining prefix and returns
    /// `append_succeeded: false`. `retained_len` is the cumulative retained length.
    /// The host must honor each intervention; continuing is an explicit host choice.
    /// An overflow latches INBOUND_DATA_ERROR even if later appends fit.
    ///
    /// # Errors
    /// Checked length overflow or allocation failure returns
    /// [`TransactionError::RequestBodyBuffer`], leaving retained bytes and
    /// transaction state unchanged. Earlier successful appends remain committed.
    pub fn append(&mut self, chunk: &'r [u8]) -> Result<RequestBodySubmission, TransactionError> {
        let current = self.body().map_or(0, <[u8]>::len);
        let total = current
            .checked_add(chunk.len())
            .ok_or(TransactionError::RequestBodyBuffer(
                crate::RequestBodyBufferError::LengthOverflow,
            ))?;
        let policy = self.tx.ruleset.request_body_policy;
        let exceeds = policy.limit > 0 && total > policy.limit;
        let partial = policy.action == BodyLimitAction::ProcessPartial;
        let keep = if exceeds {
            if partial { policy.limit - current } else { 0 }
        } else {
            chunk.len()
        };
        let bytes = &chunk[..keep];
        if self.coalesced {
            // Storage is taken only during Drop, which cannot call append.
            self.storage
                .as_deref_mut()
                .expect("live session retains storage")
                .append(bytes)
                .map_err(TransactionError::RequestBodyBuffer)?;
        } else if let Some(first) = self.first.filter(|first| !first.is_empty()) {
            if !bytes.is_empty() {
                // Storage is taken only during Drop, which cannot call append.
                self.storage
                    .as_deref_mut()
                    .expect("live session retains storage")
                    .replace_pair(first, bytes)
                    .map_err(TransactionError::RequestBodyBuffer)?;
                self.coalesced = true;
            }
        } else {
            self.first = Some(bytes);
        }
        self.tx.request_body_submission_error |= exceeds;
        self.tx
            .state
            .set_inbound_data_error(self.tx.request_body_submission_error);
        let retained_len = current + keep;
        self.tx.observe_host_state(HostStateChange::RequestBody {
            present: true,
            byte_len: retained_len,
        });
        Ok(RequestBodySubmission {
            append_succeeded: !exceeds || !partial,
            intervention_status: (exceeds
                && policy.action == BodyLimitAction::Reject
                && self.tx.mode == RuleEngineMode::On)
                .then_some(403),
            retained_len,
        })
    }

    /// Read the cumulative retained bytes without copying. `None` means no append.
    pub fn body(&self) -> Option<&[u8]> {
        if self.coalesced {
            self.storage.as_deref().map(RequestBodyBuffer::as_slice)
        } else {
            self.first
        }
    }

    /// End host input and attach retained bytes. Equivalent to dropping the session.
    /// No rules or processors execute, and no additional allocation occurs.
    pub fn finish(self) {}
}

impl Drop for RequestBodyAppend<'_, '_, '_> {
    fn drop(&mut self) {
        let body = if self.coalesced {
            self.storage.take().map(|storage| storage.as_slice())
        } else {
            self.first
        };
        if let Some(body) = body {
            self.tx.request = self.tx.request.with_request_body(body);
            self.tx.request_body_submitted = true;
        }
    }
}
