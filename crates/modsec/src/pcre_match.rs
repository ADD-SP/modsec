//! Small PCRE2 byte matcher with explicit per-call match-context limits.
//!
//! This FFI-backed component is intentionally independent of rule integration.
//! It links to PCRE2 10.x through `pcre2-sys` 0.2.10. Compiled code is
//! immutable; match data and contexts are local to each call.
//!
//! # FFI ownership and unsafe inventory
//!
//! `Matcher::new` calls `pcre2_compile_8` with a live slice and explicit byte
//! length, then uniquely owns the returned code pointer; its `Drop` calls
//! `pcre2_code_free_8` exactly once. `Matcher::captures` creates a fresh
//! `pcre2_match_context_8`, sets both limits while exclusively owned, creates
//! pattern-sized match data, and synchronously calls `pcre2_match_8` with a
//! live subject slice. RAII frees each allocation on every return path. Only a
//! positive match result permits `pcre2_get_ovector_pointer_8`; the result is
//! bounded by PCRE2's match-data capacity and only `rc` pairs are read. PCRE2
//! `PCRE2_UNSET` is translated to `None`. The three private Drop impls free
//! only non-null pointers returned by their corresponding allocator APIs.
//! There are no unsafe public functions. The `Send` and `Sync` unsafe impls
//! for `Matcher` are justified next to each impl: the code pointer is immutable,
//! and every concurrent call owns distinct match data and context.

use std::{fmt, ops::Range, ptr::NonNull};

/// PCRE2 execution outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchError {
    /// PCRE2 reported its match or depth resource limit.
    LimitExceeded,
    /// Invalid pattern, with PCRE2 error code and byte offset.
    Compile { code: i32, offset: usize },
    /// PCRE2 allocation failed.
    Allocation,
    /// Other PCRE2 execution/configuration error code.
    Pcre(i32),
}

impl fmt::Display for MatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded => f.write_str("PCRE2 match limit exceeded"),
            Self::Compile { code, offset } => {
                write!(f, "PCRE2 compile error {code} at byte {offset}")
            }
            Self::Allocation => f.write_str("PCRE2 allocation failed"),
            Self::Pcre(code) => write!(f, "PCRE2 error {code}"),
        }
    }
}
impl std::error::Error for MatchError {}

/// Immutable compiled byte pattern. Each invocation uses an isolated context.
#[derive(Debug)]
pub struct Matcher(NonNull<pcre2_sys::pcre2_code_8>);

// SAFETY: PCRE2 compiled code is immutable after compilation. PCRE2 permits
// concurrent matching against one code object provided each call has distinct
// match data and match context; `captures` allocates both locally and never
// mutates or frees the code. Ownership is transferred only as a pointer to
// this immutable object; Drop runs once after the final Rust owner is gone.
unsafe impl Send for Matcher {}
// SAFETY: shared references only expose `captures`, which has the per-call
// isolation described for Send above. No mutable PCRE2 state is shared.
unsafe impl Sync for Matcher {}

impl Matcher {
    /// Compile a pattern and set PCRE2 match and depth limits for every match.
    pub fn new(pattern: &[u8]) -> Result<Self, MatchError> {
        let mut code = 0;
        let mut offset = 0;
        // SAFETY: pattern points to `pattern.len()` readable bytes for the call;
        // PCRE2 accepts explicit-length patterns, including embedded NULs.
        let ptr = unsafe {
            pcre2_sys::pcre2_compile_8(
                pattern.as_ptr(),
                pattern.len(),
                0,
                &mut code,
                &mut offset,
                std::ptr::null_mut(),
            )
        };
        NonNull::new(ptr)
            .map(Self)
            .ok_or_else(|| compile_error(code, offset))
    }

    /// Match a byte subject and return capture ranges, or `None` when unmatched.
    ///
    /// Limits are passed literally to PCRE2: zero is not a request for PCRE2's
    /// defaults (and can therefore cause immediate limit failure). All ranges
    /// are byte offsets into `subject`, not character indices. Vector index 0
    /// is the whole match; index N is capture group N. Unset groups represented
    /// before the final participating group are `None`; trailing unmatched
    /// groups are omitted, matching PCRE2's return-count convention. Invalid
    /// patterns and allocation failures are distinct errors.
    pub fn captures(
        &self,
        subject: &[u8],
        match_limit: u32,
        depth_limit: u32,
    ) -> Result<Option<Vec<Option<Range<usize>>>>, MatchError> {
        self.captures_from(subject, 0, match_limit, depth_limit)
    }

    /// Match starting at a byte offset while retaining the original subject.
    ///
    /// `start_offset` is a byte index (not a character index). Offsets greater
    /// than `subject.len()` return `Ok(None)` without calling PCRE2; the end
    /// offset is valid and can match an empty expression. Returned ranges
    /// always index the original `subject`.
    pub fn captures_from(
        &self,
        subject: &[u8],
        start_offset: usize,
        match_limit: u32,
        depth_limit: u32,
    ) -> Result<Option<Vec<Option<Range<usize>>>>, MatchError> {
        self.captures_from_with_options(subject, start_offset, match_limit, depth_limit, 0)
    }

    /// Match at an offset with PCRE2 execution options used by global retry.
    pub(crate) fn captures_from_with_options(
        &self,
        subject: &[u8],
        start_offset: usize,
        match_limit: u32,
        depth_limit: u32,
        options: u32,
    ) -> Result<Option<Vec<Option<Range<usize>>>>, MatchError> {
        if start_offset > subject.len() {
            return Ok(None);
        }
        // SAFETY: null requests PCRE2's default general allocator.
        let context =
            NonNull::new(unsafe { pcre2_sys::pcre2_match_context_create_8(std::ptr::null_mut()) })
                .ok_or(MatchError::Allocation)?;
        let _context = MatchContext(context);
        // SAFETY: context is live and exclusively owned by this call.
        let rc1 = unsafe { pcre2_sys::pcre2_set_match_limit_8(context.as_ptr(), match_limit) };
        // SAFETY: same live, exclusive context.
        let rc2 = unsafe { pcre2_sys::pcre2_set_depth_limit_8(context.as_ptr(), depth_limit) };
        if rc1 != 0 {
            return Err(MatchError::Pcre(rc1));
        }
        if rc2 != 0 {
            return Err(MatchError::Pcre(rc2));
        }
        // SAFETY: compiled code is live; create-from-pattern allocates sufficient
        // ovector storage; allocator is default; returned data is freed below.
        let data = NonNull::new(unsafe {
            pcre2_sys::pcre2_match_data_create_from_pattern_8(self.0.as_ptr(), std::ptr::null_mut())
        })
        .ok_or(MatchError::Allocation)?;
        let _data = MatchData(data);
        // SAFETY: all pointers refer to live objects, subject is readable for its
        // explicit length, and PCRE2 does not retain it beyond this call.
        let rc = unsafe {
            pcre2_sys::pcre2_match_8(
                self.0.as_ptr(),
                subject.as_ptr(),
                subject.len(),
                start_offset,
                options,
                data.as_ptr(),
                context.as_ptr(),
            )
        };
        if rc == pcre2_sys::PCRE2_ERROR_NOMATCH {
            return Ok(None);
        }
        if rc == pcre2_sys::PCRE2_ERROR_MATCHLIMIT || rc == pcre2_sys::PCRE2_ERROR_DEPTHLIMIT {
            return Err(MatchError::LimitExceeded);
        }
        if rc < 0 {
            return Err(MatchError::Pcre(rc));
        }
        // SAFETY: successful match data has `rc` populated offset pairs.
        let offsets = unsafe { pcre2_sys::pcre2_get_ovector_pointer_8(data.as_ptr()) };
        let ranges = (0..rc as usize)
            .map(|i| {
                // SAFETY: i < rc, and PCRE2 guarantees an ovector with rc pairs.
                let (start, end) = unsafe { (*offsets.add(i * 2), *offsets.add(i * 2 + 1)) };
                (start != pcre2_sys::PCRE2_UNSET).then_some(start..end)
            })
            .collect();
        Ok(Some(ranges))
    }
}

fn compile_error(code: i32, offset: usize) -> MatchError {
    // Compile's public API reports failures through its positive compile-error
    // namespace. In upstream 10.46, ERR21 (COMPILE_ERROR_BASE + 21 = 121,
    // PCRE2_ERROR_HEAP_FAILED) is used for failed compiler allocations. The
    // negative NOMEMORY code belongs to other APIs (including match-time
    // allocation); it is retained for bindings/versions that report it here.
    if code == pcre2_sys::PCRE2_ERROR_NOMEMORY || code == pcre2_sys::PCRE2_ERROR_HEAP_FAILED as i32
    {
        MatchError::Allocation
    } else {
        MatchError::Compile { code, offset }
    }
}

impl Drop for Matcher {
    fn drop(&mut self) {
        // SAFETY: this pointer is uniquely owned and originates from compile_8.
        unsafe { pcre2_sys::pcre2_code_free_8(self.0.as_ptr()) }
    }
}
struct MatchContext(NonNull<pcre2_sys::pcre2_match_context_8>);
impl Drop for MatchContext {
    fn drop(&mut self) {
        // SAFETY: uniquely owned context from create_8.
        unsafe { pcre2_sys::pcre2_match_context_free_8(self.0.as_ptr()) }
    }
}
struct MatchData(NonNull<pcre2_sys::pcre2_match_data_8>);
impl Drop for MatchData {
    fn drop(&mut self) {
        // SAFETY: uniquely owned data from create_from_pattern_8.
        unsafe { pcre2_sys::pcre2_match_data_free_8(self.0.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_oom_is_classified_as_allocation_failure() {
        assert_eq!(
            compile_error(pcre2_sys::PCRE2_ERROR_NOMEMORY, 0),
            MatchError::Allocation
        );
        assert_eq!(
            compile_error(pcre2_sys::PCRE2_ERROR_HEAP_FAILED as i32, 0),
            MatchError::Allocation
        );
        assert_eq!(
            compile_error(-123, 7),
            MatchError::Compile {
                code: -123,
                offset: 7
            }
        );
    }
    #[test]
    fn captures_and_nonmatch() {
        let m = Matcher::new(b"(rust)(x)?").unwrap();
        assert_eq!(
            m.captures(b"rust", 100_000, 1000).unwrap(),
            Some(vec![Some(0..4), Some(0..4)])
        );
        assert_eq!(m.captures(b"no", 100_000, 1000).unwrap(), None);
    }
    #[test]
    fn execution_limit_is_reported() {
        let m = Matcher::new(b"(a|aa)+$").unwrap();
        assert_eq!(
            m.captures(&[b'a'; 80], 1, 1000),
            Err(MatchError::LimitExceeded)
        );
    }

    #[test]
    fn each_global_capture_operation_can_enforce_its_own_budget() {
        let matcher = Matcher::new(b"(?:a|(a|aa)+$)").unwrap();
        let subject = format!("{}c", "a".repeat(80));
        assert!(
            matcher
                .captures_from(subject.as_bytes(), 0, 10_000, 1_000)
                .unwrap()
                .is_some()
        );
        assert!(
            matcher
                .captures_from(subject.as_bytes(), 1, 10, 1_000)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn malformed_pattern_reports_byte_offset() {
        assert!(matches!(
            Matcher::new(b"("),
            Err(MatchError::Compile { offset: 1, .. })
        ));
    }

    #[test]
    fn captures_preserve_byte_offsets_and_unset_groups() {
        let m = Matcher::new(b"(\xff)(a)?(z)?").unwrap();
        // Group 2 is unset, while final group 3 is also unset and therefore
        // absent from PCRE2's return vector.
        assert_eq!(
            m.captures(b"\xff", 10_000, 1_000).unwrap(),
            Some(vec![Some(0..1), Some(0..1)])
        );
        let m = Matcher::new(b"(a)?(b)(c)?").unwrap();
        assert_eq!(
            m.captures(b"b", 10_000, 1_000).unwrap(),
            Some(vec![Some(0..1), None, Some(0..1)])
        );
    }

    #[test]
    fn anchored_notempty_retry_finds_nonempty_match_at_empty_match_offset() {
        let matcher = Matcher::new(b"(?:|a)").unwrap();
        let empty = matcher.captures(b"a", 10_000, 1_000).unwrap().unwrap();
        assert_eq!(empty[0], Some(0..0));
        let retry = matcher
            .captures_from_with_options(
                b"a",
                0,
                10_000,
                1_000,
                pcre2_sys::PCRE2_ANCHORED | pcre2_sys::PCRE2_NOTEMPTY_ATSTART,
            )
            .unwrap();
        assert_eq!(retry.unwrap()[0], Some(0..1));
    }

    #[test]
    fn zero_limits_are_literal_and_depth_limit_is_distinctly_triggered() {
        let m = Matcher::new(b"abc").unwrap();
        assert_eq!(m.captures(b"abc", 0, 1_000), Err(MatchError::LimitExceeded));
        let nested = Matcher::new(b"((((a))))").unwrap();
        assert_eq!(
            nested.captures(b"a", 10_000, 1),
            Err(MatchError::LimitExceeded)
        );
        assert_eq!(
            nested.captures(b"a", 10_000, 100),
            Ok(Some(vec![
                Some(0..1),
                Some(0..1),
                Some(0..1),
                Some(0..1),
                Some(0..1)
            ]))
        );
    }

    #[test]
    fn shared_matcher_supports_concurrent_captures() {
        let matcher = std::sync::Arc::new(Matcher::new(b"(a+)(b)?").unwrap());
        let workers: Vec<_> = (0..8)
            .map(|i| {
                let matcher = std::sync::Arc::clone(&matcher);
                std::thread::spawn(move || {
                    let subject: &[u8] = if i % 2 == 0 { b"aaab" } else { b"aaa" };
                    matcher.captures(subject, 10_000, 1_000).unwrap()
                })
            })
            .collect();
        for (i, worker) in workers.into_iter().enumerate() {
            let expected = if i % 2 == 0 {
                Some(vec![Some(0..4), Some(0..3), Some(3..4)])
            } else {
                Some(vec![Some(0..3), Some(0..3)])
            };
            assert_eq!(worker.join().unwrap(), expected);
        }
    }

    #[test]
    fn independent_matchers_are_safe_on_concurrent_threads() {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    Matcher::new(b"(x+)")
                        .unwrap()
                        .captures(b"xxx", 10_000, 1_000)
                        .unwrap()
                })
            })
            .collect();
        for worker in workers {
            assert_eq!(worker.join().unwrap(), Some(vec![Some(0..3), Some(0..3)]));
        }
    }
}
