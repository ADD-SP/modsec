//! Small PCRE2 byte matcher with explicit per-call match-context limits.
//!
//! This FFI-backed component is intentionally independent of rule integration.
//! Compiled code is immutable and shared; match data and contexts are local to
//! each call, so concurrent matching needs no global synchronization.

use std::{fmt, ops::Range, ptr::NonNull};

/// PCRE2 execution outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchError {
    /// PCRE2 reported its match or depth resource limit.
    LimitExceeded,
    /// Compilation or other PCRE2 execution error code.
    Pcre(i32),
}

impl fmt::Display for MatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded => f.write_str("PCRE2 match limit exceeded"),
            Self::Pcre(code) => write!(f, "PCRE2 error {code}"),
        }
    }
}
impl std::error::Error for MatchError {}

/// Immutable compiled byte pattern. Each invocation uses an isolated context.
pub struct Matcher(NonNull<pcre2_sys::pcre2_code_8>);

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
        NonNull::new(ptr).map(Self).ok_or(MatchError::Pcre(code))
    }

    /// Match a byte subject and return capture ranges, or `None` when unmatched.
    pub fn captures(
        &self,
        subject: &[u8],
        match_limit: u32,
        depth_limit: u32,
    ) -> Result<Option<Vec<Option<Range<usize>>>>, MatchError> {
        // SAFETY: null requests PCRE2's default general allocator.
        let context =
            NonNull::new(unsafe { pcre2_sys::pcre2_match_context_create_8(std::ptr::null_mut()) })
                .ok_or(MatchError::Pcre(-48))?;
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
        .ok_or(MatchError::Pcre(-48))?;
        let _data = MatchData(data);
        // SAFETY: all pointers refer to live objects, subject is readable for its
        // explicit length, and PCRE2 does not retain it beyond this call.
        let rc = unsafe {
            pcre2_sys::pcre2_match_8(
                self.0.as_ptr(),
                subject.as_ptr(),
                subject.len(),
                0,
                0,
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
}
