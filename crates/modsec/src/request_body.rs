//! Borrowed request-body size policy, separate from rule parsing and phases.
//!
//! The policy models the v3.0.17 append-body boundary: the limit is exceeded
//! only when size is strictly greater than a nonzero limit. A decision never
//! copies or mutates the caller's bytes.
//!
//! ```
//! use modsec::request_body::{BodyLimitAction, BodyPolicy, BodyAccess, EngineMode};
//! let policy = BodyPolicy { access: BodyAccess::On, limit: 3, no_files_limit: 0,
//!     action: BodyLimitAction::ProcessPartial, engine: EngineMode::On };
//! let d = policy.inspect(b"abcd");
//! assert_eq!(d.inspected_body(), b"abc");
//! assert!(d.inbound_data_error());
//! ```

/// Whether request-body inspection is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyAccess {
    On,
    Off,
}
/// Action configured for a body larger than its nonzero limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyLimitAction {
    Reject,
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
    /// Maximum inspected bytes for supported non-file bodies. Zero disables this additional cap.
    pub no_files_limit: usize,
    /// Behavior when the byte count exceeds a nonzero limit.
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
            rejected: exceeds
                && self.action == BodyLimitAction::Reject
                && self.engine == EngineMode::On,
            inspection_enabled: enabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn policy(
        access: BodyAccess,
        limit: usize,
        action: BodyLimitAction,
        engine: EngineMode,
    ) -> BodyPolicy {
        BodyPolicy {
            access,
            limit,
            no_files_limit: 0,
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
