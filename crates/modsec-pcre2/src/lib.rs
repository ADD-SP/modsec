//! Byte-oriented PCRE2 execution with explicit capture and resource-limit semantics.
//!
//! Patterns and subjects remain byte strings; no UTF-8 conversion is performed.
//! `CompiledRegex` is immutable and shareable, while each invocation owns its
//! match data and context.

use pcre2_sys as p;
use std::{fmt, ops::Range, ptr, sync::Arc};

/// Compile-time behavior flags.
#[derive(Clone, Copy, Debug, Default)]
pub struct CompileOptions {
    /// Enable case-insensitive matching.
    pub caseless: bool,
}
/// Execution options matching ModSecurity's per-call limit convention.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchOptions {
    /// Zero leaves the PCRE2 default; nonzero installs this per-call limit.
    pub match_limit: u32,
    /// Retry after empty matches using anchored, non-empty matching and advance by byte.
    pub global: bool,
}
/// A participating capture's zero-based group index and byte range.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Capture {
    /// PCRE capture group number.
    pub group: usize,
    /// Half-open byte range in the original subject.
    pub range: Range<usize>,
}
/// Typed compile or execution failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    /// Invalid pattern or native allocation failure.
    Compile(i32),
    /// PCRE2 resource match limit was reached.
    MatchLimit,
    /// Other negative PCRE2 execution error.
    Match(i32),
    /// PCRE2 returned an invalid range or arithmetic overflow.
    InvalidRange,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PCRE2 error: {self:?}")
    }
}
impl std::error::Error for Error {}

struct Code(*mut p::pcre2_code_8);
// SAFETY: `Code` is only constructed from successful immutable compilation, and all executions
// use independent match data/context; PCRE2 permits concurrent matching against immutable code.
unsafe impl Send for Code {}
// SAFETY: shared references expose no mutation and native match state is never stored in Code.
unsafe impl Sync for Code {}
impl Drop for Code {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: unique owned code pointer returned by compile, freed exactly once.
            unsafe { p::pcre2_code_free_8(self.0) }
        }
    }
}

struct MatchData(*mut p::pcre2_match_data_8);
impl Drop for MatchData {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: MatchData uniquely owns the allocation returned by PCRE2.
            unsafe { p::pcre2_match_data_free_8(self.0) }
        }
    }
}

struct MatchContext(*mut p::pcre2_match_context_8);
impl Drop for MatchContext {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: MatchContext uniquely owns the allocation returned by PCRE2.
            unsafe { p::pcre2_match_context_free_8(self.0) }
        }
    }
}

/// An immutable compiled PCRE2 pattern, safe for concurrent execution.
#[derive(Clone)]
pub struct CompiledRegex(Arc<Code>);
impl CompiledRegex {
    /// Compile raw pattern bytes. Embedded NUL bytes are accepted as pattern data.
    pub fn compile(pattern: &[u8], options: CompileOptions) -> Result<Self, Error> {
        let mut err = 0;
        let mut offset = 0;
        let flags = p::PCRE2_DOTALL
            | p::PCRE2_MULTILINE
            | if options.caseless {
                p::PCRE2_CASELESS
            } else {
                0
            };
        // SAFETY: pattern pointer/length describe a live readable byte slice for this call;
        // output locations are valid, and no NUL termination is required by PCRE2.
        let code = unsafe {
            p::pcre2_compile_8(
                pattern.as_ptr(),
                pattern.len(),
                flags,
                &mut err,
                &mut offset,
                ptr::null_mut(),
            )
        };
        let _ = offset;
        if code.is_null() {
            Err(Error::Compile(err))
        } else {
            Ok(Self(Arc::new(Code(code))))
        }
    }

    /// Find captures in the byte subject. Unset optional groups are omitted.
    /// Global mode preserves empty matches and retries non-empty at the same offset.
    pub fn captures(&self, subject: &[u8], options: MatchOptions) -> Result<Vec<Capture>, Error> {
        self.captures_from(subject, 0, options)
    }

    /// Find captures beginning at an explicit byte offset in the original subject.
    /// The returned ranges remain absolute offsets into `subject`.
    /// An offset beyond the subject length is rejected rather than silently clamped.
    pub fn captures_from(
        &self,
        subject: &[u8],
        start_offset: usize,
        options: MatchOptions,
    ) -> Result<Vec<Capture>, Error> {
        if start_offset > subject.len() {
            return Err(Error::InvalidRange);
        }
        // SAFETY: immutable compiled code is live and allocator argument selects PCRE2 default.
        let md = MatchData(unsafe {
            p::pcre2_match_data_create_from_pattern_8(self.0.0, ptr::null_mut())
        });
        if md.0.is_null() {
            return Err(Error::Match(-1));
        }
        // SAFETY: null allocator selects PCRE2's default allocator.
        let ctx = MatchContext(unsafe { p::pcre2_match_context_create_8(ptr::null_mut()) });
        if ctx.0.is_null() {
            return Err(Error::Match(-1));
        }
        if options.match_limit > 0 {
            // SAFETY: context is a live uniquely-owned PCRE2 match context.
            let rc = unsafe { p::pcre2_set_match_limit_8(ctx.0, options.match_limit) };
            if rc != 0 {
                return Err(Error::Match(rc));
            }
        }
        let mut out = Vec::new();
        let mut start = start_offset;
        let mut retry = false;
        loop {
            let flags = if retry {
                p::PCRE2_NOTEMPTY_ATSTART | p::PCRE2_ANCHORED
            } else {
                0
            };
            // SAFETY: code remains alive; subject and match data/context are valid for this call;
            // start is bounded by subject length and options contain only documented flags.
            let rc = unsafe {
                p::pcre2_match_8(
                    self.0.0,
                    subject.as_ptr(),
                    subject.len(),
                    start,
                    flags,
                    md.0,
                    ctx.0,
                )
            };
            if rc == p::PCRE2_ERROR_NOMATCH {
                if retry {
                    retry = false;
                    if start == subject.len() {
                        break;
                    }
                    start += 1;
                    continue;
                }
                break;
            }
            if rc == p::PCRE2_ERROR_MATCHLIMIT {
                return Err(Error::MatchLimit);
            }
            if rc < 0 {
                return Err(Error::Match(rc));
            }
            // SAFETY: successful match populated this match-data object's ovector.
            let ov = unsafe { p::pcre2_get_ovector_pointer_8(md.0) };
            if ov.is_null() {
                return Err(Error::InvalidRange);
            }
            for i in 0..rc as usize {
                let Some(pair) = i.checked_mul(2) else {
                    return Err(Error::InvalidRange);
                };
                // SAFETY: rc is PCRE2's reported capture count and the matching ovector
                // contains at least rc pairs; checked multiplication prevents index overflow.
                let a = unsafe { *ov.add(pair) };
                // SAFETY: pair is in the validated ovector and pair+1 is its second element.
                let b = unsafe { *ov.add(pair + 1) };
                if a == p::PCRE2_UNSET || b == p::PCRE2_UNSET {
                    continue;
                }
                let (a, b) = (a, b);
                if a > b || b > subject.len() {
                    return Err(Error::InvalidRange);
                }
                out.push(Capture {
                    group: i,
                    range: a..b,
                });
            }
            if !options.global {
                break;
            }
            // SAFETY: successful match has populated capture zero's two offsets.
            let whole = unsafe { *ov };
            // SAFETY: second offset belongs to capture zero's ovector pair.
            let end = unsafe { *ov.add(1) };
            if end < whole || end > subject.len() {
                return Err(Error::InvalidRange);
            }
            start = end as usize;
            retry = end == whole;
            if start > subject.len() {
                break;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bytes_unset_groups_and_global_empty_retry() {
        let r = CompiledRegex::compile(b"(a)?(b)", CompileOptions::default()).unwrap();
        let c = r.captures(b"b\0", MatchOptions::default()).unwrap();
        assert_eq!(
            c,
            vec![
                Capture {
                    group: 0,
                    range: 0..1
                },
                Capture {
                    group: 2,
                    range: 0..1
                }
            ]
        );
        let r = CompiledRegex::compile(b"(?:|a)", CompileOptions::default()).unwrap();
        let c = r
            .captures(
                b"a",
                MatchOptions {
                    global: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            c.iter().map(|x| x.range.clone()).collect::<Vec<_>>(),
            vec![0..0, 0..1, 1..1]
        );
    }
    #[test]
    fn invalid_pattern_and_parallel_calls() {
        assert!(CompiledRegex::compile(b"(", Default::default()).is_err());
        let r = CompiledRegex::compile(b"x+", Default::default()).unwrap();
        std::thread::scope(|s| {
            for _ in 0..8 {
                let r = r.clone();
                s.spawn(move || {
                    assert_eq!(
                        r.captures(b"xxx", Default::default()).unwrap()[0].range,
                        0..3
                    )
                });
            }
        });
    }

    #[test]
    fn explicit_offsets_are_absolute_and_checked() {
        let r = CompiledRegex::compile(b"a", Default::default()).unwrap();
        assert_eq!(
            r.captures_from(b"a-a", 2, Default::default()).unwrap()[0].range,
            2..3
        );
        assert_eq!(
            r.captures_from(b"a", 2, Default::default()),
            Err(Error::InvalidRange)
        );
        assert!(
            r.captures_from(b"a", 1, Default::default())
                .unwrap()
                .is_empty()
        );
        assert!(
            r.captures_from(b"", 0, Default::default())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn match_limit_is_reported() {
        let r = CompiledRegex::compile(b"(a+)+$", Default::default()).unwrap();
        let subject = vec![b'a'; 128].into_iter().chain(*b"!").collect::<Vec<_>>();
        let result = r.captures(
            &subject,
            MatchOptions {
                match_limit: 1,
                global: false,
            },
        );
        assert_eq!(result, Err(Error::MatchLimit));
    }
}
