//! YAJL-backed JSON request-body argument extraction.
//!
//! Build requirements: YAJL 2.1-compatible shared library (`libyajl`) and its
//! development linker name must be installed. This adapter does not depend on
//! libmodsecurity.

use std::ffi::{c_char, c_int, c_void};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

// Native APIs may require a non-null address even when length is zero.
static EMPTY_INPUT: u8 = 0;

/// One ordered argument emitted by the ModSecurity JSON path convention.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonArgument {
    /// Byte-preserving argument name (object keys are UTF-8-validated by YAJL).
    pub name: Vec<u8>,
    /// Scalar value; JSON null is the empty byte string.
    pub value: Vec<u8>,
}

/// Failure category for parsing or feeding JSON.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JsonErrorKind {
    InvalidInput,
    DepthLimit,
    CallbackFailure,
    NativeFailure,
    AlreadyFinished,
}

/// Structured JSON processing error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonError {
    /// Error category.
    pub kind: JsonErrorKind,
    /// YAJL diagnostic, when available.
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}
impl std::error::Error for JsonError {}

#[repr(C)]
struct Callbacks {
    null_value: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    boolean: Option<unsafe extern "C" fn(*mut c_void, c_int) -> c_int>,
    integer: Option<unsafe extern "C" fn(*mut c_void, i64) -> c_int>,
    double: Option<unsafe extern "C" fn(*mut c_void, f64) -> c_int>,
    number: Option<unsafe extern "C" fn(*mut c_void, *const c_char, usize) -> c_int>,
    string: Option<unsafe extern "C" fn(*mut c_void, *const u8, usize) -> c_int>,
    start_map: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    map_key: Option<unsafe extern "C" fn(*mut c_void, *const u8, usize) -> c_int>,
    end_map: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    start_array: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    end_array: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
}

#[repr(C)]
struct AllocFuncs {
    malloc: Option<unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void>,
    realloc: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void>,
    free: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    ctx: *mut c_void,
}

#[link(name = "c")]
unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

/// YAJL 2.1 assumes successful allocations throughout the parser. Use
/// matching system heap operations because the realloc callback provides
/// no old layout. A genuine allocation failure aborts rather than returning
/// null. The context is ignored by all three callbacks.
///
/// # Safety
/// The caller takes sole ownership of uninitialized storage. It must
/// initialize bytes before reading, stay within the requested size, and
/// release the allocation only via the matching realloc/free callbacks.
unsafe extern "C" fn alloc_malloc(_ctx: *mut c_void, size: usize) -> *mut c_void {
    // SAFETY: malloc accepts every size; size zero is normalized for portability.
    let ptr = unsafe { malloc(size.max(1)) };
    if ptr.is_null() {
        std::process::abort()
    }
    ptr
}

/// # Safety
/// The pointer must be null or the base of a live allocation from these
/// callbacks. Transfer exclusive ownership, discarding the old pointer.
/// The returned allocation follows the malloc contract; a nonzero resize
/// preserves the first min(old size, new size) bytes, including their
/// initialization state. Zero size permits no data access.
unsafe extern "C" fn alloc_realloc(
    _ctx: *mut c_void,
    ptr: *mut c_void,
    size: usize,
) -> *mut c_void {
    // Avoid libc's implementation-defined realloc(ptr, 0) freeing-and-returning-NULL
    // behavior, which is incompatible with YAJL's unchecked non-null assumption.
    if size == 0 {
        return if ptr.is_null() {
            // SAFETY: allocator callback contract; normalized zero allocation.
            unsafe { alloc_malloc(std::ptr::null_mut(), 0) }
        } else {
            ptr
        };
    }
    // SAFETY: ptr is null or an allocation previously returned by the libc callbacks.
    let result = unsafe { realloc(ptr, size) };
    if result.is_null() {
        std::process::abort()
    }
    result
}

/// # Safety
/// Pass null or transfer exclusive ownership of a live base pointer from
/// these callbacks. No access to the allocation is permitted afterwards.
unsafe extern "C" fn alloc_free(_ctx: *mut c_void, ptr: *mut c_void) {
    // SAFETY: YAJL passes null or a pointer originating from these matching callbacks.
    unsafe { free(ptr) }
}

static CALLBACKS: Callbacks = Callbacks {
    null_value: Some(on_null),
    boolean: Some(on_bool),
    integer: None,
    double: None,
    number: Some(on_number),
    string: Some(on_string),
    start_map: Some(on_start_map),
    map_key: Some(on_key),
    end_map: Some(on_end),
    start_array: Some(on_start_array),
    end_array: Some(on_end),
};

#[link(name = "yajl")]
unsafe extern "C" {
    fn yajl_alloc(cb: *const Callbacks, alloc: *mut AllocFuncs, ctx: *mut c_void) -> *mut c_void;
    fn yajl_config(handle: *mut c_void, option: c_int, ...) -> c_int;
    fn yajl_free(handle: *mut c_void);
    fn yajl_parse(handle: *mut c_void, data: *const u8, len: usize) -> c_int;
    fn yajl_complete_parse(handle: *mut c_void) -> c_int;
    fn yajl_get_error(handle: *mut c_void, verbose: c_int, data: *const u8, len: usize) -> *mut u8;
    fn yajl_free_error(handle: *mut c_void, error: *mut u8);
}

#[derive(Debug)]
enum Container {
    Map { name: Vec<u8>, key: Vec<u8> },
    Array { name: Vec<u8>, next: usize },
}
#[derive(Debug)]
struct State {
    stack: Vec<Container>,
    args: Vec<JsonArgument>,
    depth_limit: usize,
    depth_exceeded: bool,
    callback_failed: bool,
}

impl State {
    fn name(&self) -> Vec<u8> {
        match self.stack.last() {
            Some(Container::Map { name, key }) => {
                let mut out = name.clone();
                if !out.is_empty() {
                    out.push(b'.');
                }
                out.extend_from_slice(key);
                out
            }
            Some(Container::Array { name, next }) => {
                let mut out = name.clone();
                if !out.is_empty() {
                    out.push(b'.');
                }
                out.extend_from_slice(b"array_");
                out.extend_from_slice(next.to_string().as_bytes());
                out
            }
            None => Vec::new(),
        }
    }
    fn emit(&mut self, value: &[u8]) {
        let name = self.name();
        self.args.push(JsonArgument {
            name,
            value: value.to_vec(),
        });
        if let Some(Container::Array { next, .. }) = self.stack.last_mut() {
            *next = next.saturating_add(1);
        }
    }
}

fn with_state(ctx: *mut c_void, f: impl FnOnce(&mut State) -> c_int) -> c_int {
    if ctx.is_null() {
        return 0;
    }
    // SAFETY: YAJL receives a pointer to the live State owned by JsonBody; callbacks run synchronously during its methods.
    let state = unsafe { &mut *(ctx.cast::<State>()) };
    catch_unwind(AssertUnwindSafe(|| f(state))).unwrap_or_else(|_| {
        state.callback_failed = true;
        0
    })
}
/// # Safety
/// YAJL must pass the live context supplied to `yajl_alloc`.
unsafe extern "C" fn on_null(ctx: *mut c_void) -> c_int {
    with_state(ctx, |s| {
        s.emit(b"");
        1
    })
}
/// # Safety
/// YAJL must pass the live context supplied to `yajl_alloc`.
unsafe extern "C" fn on_bool(ctx: *mut c_void, v: c_int) -> c_int {
    with_state(ctx, |s| {
        s.emit(if v == 0 { b"false" } else { b"true" });
        1
    })
}
/// # Safety
/// YAJL must pass the live context and a readable number buffer for this callback.
unsafe extern "C" fn on_number(ctx: *mut c_void, p: *const c_char, n: usize) -> c_int {
    with_state(ctx, |s| {
        if n > isize::MAX as usize || (p.is_null() && n != 0) {
            return 0;
        }
        let bytes = if n == 0 {
            &[]
        } else {
            // SAFETY: YAJL guarantees the number slice is valid for this callback duration.
            unsafe { std::slice::from_raw_parts(p.cast::<u8>(), n) }
        };
        s.emit(bytes);
        1
    })
}
/// # Safety
/// YAJL must pass the live context and a readable string buffer for this callback.
unsafe extern "C" fn on_string(ctx: *mut c_void, p: *const u8, n: usize) -> c_int {
    with_state(ctx, |s| {
        if n > isize::MAX as usize || (p.is_null() && n != 0) {
            return 0;
        }
        let bytes = if n == 0 {
            &[]
        } else {
            // SAFETY: YAJL guarantees this callback slice remains readable for its duration.
            unsafe { std::slice::from_raw_parts(p, n) }
        };
        s.emit(bytes);
        1
    })
}
/// # Safety
/// YAJL must pass the live context and a readable key buffer for this callback.
unsafe extern "C" fn on_key(ctx: *mut c_void, p: *const u8, n: usize) -> c_int {
    with_state(ctx, |s| {
        if n > isize::MAX as usize || (p.is_null() && n != 0) {
            return 0;
        }
        if let Some(Container::Map { key, .. }) = s.stack.last_mut() {
            // SAFETY: YAJL guarantees key bytes are valid during this callback.
            *key = if n == 0 {
                Vec::new()
            } else {
                // SAFETY: YAJL guarantees key bytes are valid during this callback.
                unsafe { std::slice::from_raw_parts(p, n) }.to_vec()
            };
            1
        } else {
            0
        }
    })
}
/// # Safety
/// YAJL must pass the live context supplied to `yajl_alloc`.
unsafe extern "C" fn on_start_map(ctx: *mut c_void) -> c_int {
    with_state(ctx, |s| {
        let name = s.name();
        s.stack.push(Container::Map {
            name,
            key: Vec::new(),
        });
        if s.stack.len() > s.depth_limit {
            s.depth_exceeded = true;
            0
        } else {
            1
        }
    })
}
/// # Safety
/// YAJL must pass the live context supplied to `yajl_alloc`.
unsafe extern "C" fn on_start_array(ctx: *mut c_void) -> c_int {
    with_state(ctx, |s| {
        let name = s.name();
        s.stack.push(Container::Array { name, next: 0 });
        if s.stack.len() > s.depth_limit {
            s.depth_exceeded = true;
            0
        } else {
            1
        }
    })
}
/// # Safety
/// YAJL must pass the live context supplied to `yajl_alloc`.
unsafe extern "C" fn on_end(ctx: *mut c_void) -> c_int {
    with_state(ctx, |s| {
        if s.stack.pop().is_some() {
            if let Some(Container::Array { next, .. }) = s.stack.last_mut() {
                *next = next.saturating_add(1);
            }
            1
        } else {
            0
        }
    })
}

/// Stateful, chunk-oriented YAJL parser. Arguments emitted before an error remain available.
pub struct JsonBody {
    handle: *mut c_void,
    state: *mut State,
    finished: bool,
}

impl JsonBody {
    /// Create a parser; depth limit follows ModSecurity's container-counting convention.
    pub fn new(depth_limit: usize) -> Result<Self, JsonError> {
        let state = Box::new(State {
            stack: Vec::new(),
            args: Vec::new(),
            depth_limit,
            depth_exceeded: false,
            callback_failed: false,
        });
        // YAJL retains this address until yajl_free. The allocation itself is never moved.
        let state = Box::into_raw(state);
        let mut alloc_funcs = AllocFuncs {
            malloc: Some(alloc_malloc),
            realloc: Some(alloc_realloc),
            free: Some(alloc_free),
            ctx: ptr::null_mut(),
        };
        // SAFETY: the static callback table and Box::into_raw state remain
        // live until handle teardown. YAJL 2.1 yajl_alloc (src/yajl.c)
        // copies the complete yajl_alloc_funcs table into the handle, never
        // retaining its stack address. The allocator context is unused.
        let handle = unsafe { yajl_alloc(&CALLBACKS, &mut alloc_funcs, state.cast()) };
        if handle.is_null() {
            // SAFETY: Box::into_raw above transfers unique ownership; YAJL did not receive a handle.
            unsafe { drop(Box::from_raw(state)) };
            return Err(JsonError {
                kind: JsonErrorKind::NativeFailure,
                message: "YAJL allocation failed".into(),
            });
        }
        // SAFETY: handle was returned by yajl_alloc; option and integer vararg match yajl_config ABI.
        let configured = unsafe { yajl_config(handle, 0x10, 0) };
        if configured == 0 {
            // SAFETY: handle is a valid allocated parser.
            unsafe { yajl_free(handle) };
            // SAFETY: the parser is freed, so no callback can use this uniquely owned allocation.
            unsafe { drop(Box::from_raw(state)) };
            return Err(JsonError {
                kind: JsonErrorKind::NativeFailure,
                message: "YAJL configuration failed".into(),
            });
        }
        Ok(Self {
            handle,
            state,
            finished: false,
        })
    }
    /// Feed an arbitrary byte chunk. Previously emitted arguments survive errors.
    pub fn process_chunk(&mut self, bytes: &[u8]) -> Result<(), JsonError> {
        if self.finished {
            return Err(self.err(JsonErrorKind::AlreadyFinished, "parser already completed"));
        }
        let input = if bytes.is_empty() {
            &EMPTY_INPUT as *const u8
        } else {
            bytes.as_ptr()
        };
        // SAFETY: handle and input slice are valid for this call; YAJL does not retain the input pointer.
        let status = unsafe { yajl_parse(self.handle, input, bytes.len()) };
        if status != 0 {
            return Err(self.native_error(bytes));
        }
        Ok(())
    }
    /// Finish the document and reject truncated or trailing invalid data.
    pub fn complete(&mut self) -> Result<(), JsonError> {
        if self.finished {
            return Err(self.err(JsonErrorKind::AlreadyFinished, "parser already completed"));
        }
        self.finished = true;
        // SAFETY: handle remains live and completion takes no external pointers.
        let status = unsafe { yajl_complete_parse(self.handle) };
        if status != 0 {
            return Err(self.native_error(&[]));
        }
        Ok(())
    }
    /// Borrow arguments in callback order, including duplicate object keys.
    pub fn arguments(&self) -> &[JsonArgument] {
        // SAFETY: self owns this live allocation. A shared borrow of self prevents mutable
        // parser methods, and YAJL callbacks only run synchronously inside those methods.
        unsafe { &(*self.state).args }
    }
    fn err(&self, kind: JsonErrorKind, message: &str) -> JsonError {
        JsonError {
            kind,
            message: message.into(),
        }
    }
    fn native_error(&self, input: &[u8]) -> JsonError {
        // SAFETY: self owns the context until after its YAJL handle has been freed.
        let state = unsafe { &*self.state };
        let kind = if state.depth_exceeded {
            JsonErrorKind::DepthLimit
        } else if state.callback_failed {
            JsonErrorKind::CallbackFailure
        } else {
            JsonErrorKind::InvalidInput
        };
        let input_ptr = if input.is_empty() {
            &EMPTY_INPUT
        } else {
            input.as_ptr()
        };
        // SAFETY: handle is valid; YAJL returns an owned NUL-terminated error buffer freed below.
        let p = unsafe { yajl_get_error(self.handle, 0, input_ptr, input.len()) };
        let message = if p.is_null() {
            "YAJL parse failure".to_owned()
        } else {
            // SAFETY: YAJL documents its error result as NUL-terminated and valid until yajl_free_error.
            let value = unsafe { std::ffi::CStr::from_ptr(p.cast()) }
                .to_string_lossy()
                .into_owned();
            // SAFETY: p was returned by yajl_get_error for this handle.
            unsafe { yajl_free_error(self.handle, p) };
            value
        };
        JsonError { kind, message }
    }
}
impl Drop for JsonBody {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: handle is uniquely owned and freed exactly once.
            unsafe { yajl_free(self.handle) };
            self.handle = ptr::null_mut();
        }
        if !self.state.is_null() {
            // SAFETY: this pointer came from Box::into_raw exactly once. The YAJL handle is
            // already freed above, so no retained callback context can access it afterward.
            unsafe { drop(Box::from_raw(self.state)) };
            self.state = ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_callbacks_preserve_live_prefix_and_handle_zero() {
        let ctx = ptr::null_mut();
        // SAFETY: all pointers are null or the sole live allocation returned
        // by the same callbacks. Only initialized bytes inside both the old
        // and new sizes are read. No old pointer is reused after reallocation.
        unsafe {
            alloc_free(ctx, ptr::null_mut());
            let zero = alloc_malloc(ctx, 0);
            assert!(!zero.is_null());
            alloc_free(ctx, zero);
            let zero = alloc_realloc(ctx, ptr::null_mut(), 0);
            assert!(!zero.is_null());
            alloc_free(ctx, zero);
            let data = alloc_realloc(ctx, ptr::null_mut(), 16);
            data.cast::<u8>().write_bytes(42, 16);
            let big = alloc_realloc(ctx, data, 8192);
            assert_eq!(big.cast::<u8>().add(15).read(), 42);
            let small = alloc_realloc(ctx, big, 1);
            assert_eq!(small.cast::<u8>().read(), 42);
            let zero = alloc_realloc(ctx, small, 0);
            assert!(!zero.is_null());
            alloc_free(ctx, zero);
        }
    }

    #[test]
    fn concurrent_growth_and_teardown_are_parser_local() {
        std::thread::scope(|scope| {
            for byte in b'a'..=b'd' {
                scope.spawn(move || {
                    let value = vec![byte; 32768];
                    let mut parser = JsonBody::new(512).unwrap();
                    parser.process_chunk(&[b'['; 256]).unwrap();
                    parser.process_chunk(b"\"").unwrap();
                    for chunk in value.chunks(101) {
                        parser.process_chunk(chunk).unwrap();
                    }
                    parser.process_chunk(b"\"").unwrap();
                    parser.process_chunk(&[b']'; 256]).unwrap();
                    parser.complete().unwrap();
                    assert_eq!(parser.arguments().len(), 1);
                    assert_eq!(parser.arguments()[0].value, value);
                    drop(parser);
                    let mut truncated = JsonBody::new(512).unwrap();
                    truncated.process_chunk(b"[null,\"").unwrap();
                    truncated.process_chunk(&value).unwrap();
                    assert_eq!(
                        truncated.complete().unwrap_err().kind,
                        JsonErrorKind::InvalidInput
                    );
                    assert_eq!(truncated.arguments().len(), 1);
                });
            }
        });
    }

    #[test]
    fn ordered_nested_duplicate_keys_and_scalars() {
        let mut p = JsonBody::new(100).unwrap();
        let part = br#"{"x":1,"x":[true,{"z":"v"}],"n":null}"#;
        p.process_chunk(part).unwrap();
        p.complete().unwrap();
        let got: Vec<_> = p
            .arguments()
            .iter()
            .map(|a| (a.name.as_slice(), a.value.as_slice()))
            .collect();
        assert_eq!(
            got,
            [
                (b"x".as_slice(), b"1".as_slice()),
                (b"x.array_0".as_slice(), b"true".as_slice()),
                (b"x.array_1.z".as_slice(), b"v".as_slice()),
                (b"n".as_slice(), b"".as_slice())
            ]
        );
    }
    #[test]
    fn chunks_partial_errors_and_depth() {
        let mut p = JsonBody::new(8).unwrap();
        p.process_chunk(b"{\"a\":").unwrap();
        p.process_chunk(b"2}").unwrap();
        p.complete().unwrap();
        assert_eq!(p.arguments()[0].value, b"2");
        let mut bad = JsonBody::new(10).unwrap();
        bad.process_chunk(b"{\"a\":1,!").unwrap_err();
        assert_eq!(bad.arguments()[0].name, b"a");
        let mut deep = JsonBody::new(1).unwrap();
        let e = deep.process_chunk(b"[[0]]").unwrap_err();
        assert_eq!(e.kind, JsonErrorKind::DepthLimit);
    }

    #[test]
    fn empty_chunks_keep_native_calls_safe_across_parser_lifetime() {
        let mut p = JsonBody::new(10).unwrap();
        p.process_chunk(b"").unwrap();
        p.process_chunk(b"{\"a\":").unwrap();
        p.process_chunk(&[]).unwrap();
        p.process_chunk(b"1}").unwrap();
        p.process_chunk(&[]).unwrap();
        p.complete().unwrap();
        assert_eq!(p.arguments()[0].value, b"1");
        assert_eq!(
            p.process_chunk(&[]).unwrap_err().kind,
            JsonErrorKind::AlreadyFinished
        );
        drop(p);

        let mut invalid = JsonBody::new(10).unwrap();
        invalid.process_chunk(b"{").unwrap();
        let first = invalid.complete().unwrap_err();
        assert_eq!(first.kind, JsonErrorKind::InvalidInput);
        // Error diagnostics and repeated completion/error paths remain valid.
        assert_eq!(
            invalid.complete().unwrap_err().kind,
            JsonErrorKind::AlreadyFinished
        );
        drop(invalid);

        let mut invalid = JsonBody::new(10).unwrap();
        invalid.process_chunk(b"{").unwrap();
        invalid.process_chunk(b"!").unwrap_err();
        invalid.process_chunk(&[]).unwrap_err();
        drop(invalid);
    }
    #[test]
    fn reusable_independent_parsers() {
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..20 {
                        let mut p = JsonBody::new(10).unwrap();
                        p.process_chunk(b"[1,2]").unwrap();
                        p.complete().unwrap();
                        assert_eq!(p.arguments().len(), 2);
                    }
                });
            }
        });
    }

    #[test]
    fn stable_context_survives_move_and_split_callback_feeds() {
        let parser = JsonBody::new(16).unwrap();
        // Moving the owning value after YAJL captures the context must not move State.
        let parser = Box::new(parser);
        let moved = *parser;
        let mut parser = moved;
        parser.process_chunk(&[]).unwrap();
        parser
            .process_chunk(br#"{"first":"one","nested":["two",{"x":3"#)
            .unwrap();
        parser.process_chunk(br#", "y":true}]}"#).unwrap();
        parser.process_chunk(&[]).unwrap();
        parser.complete().unwrap();
        assert_eq!(
            parser
                .arguments()
                .iter()
                .map(|a| (a.name.as_slice(), a.value.as_slice()))
                .collect::<Vec<_>>(),
            [
                (b"first".as_slice(), b"one".as_slice()),
                (b"nested.array_0".as_slice(), b"two".as_slice()),
                (b"nested.array_1.x".as_slice(), b"3".as_slice()),
                (b"nested.array_1.y".as_slice(), b"true".as_slice()),
            ]
        );
    }
}
