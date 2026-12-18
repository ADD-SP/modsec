//! Local MaxMind database ownership and numeric-address-only lookup.
use std::{
    collections::BTreeMap,
    ffi::{CString, c_char, c_int, c_void},
    fmt,
    ptr::NonNull,
};

/// A local MaxMind database could not be opened or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoError {
    /// The configured path contains a NUL byte.
    InvalidPath,
    /// A native field exceeds the maximum Rust slice size.
    InvalidRecordSize,
    /// libmaxminddb rejected a database or encountered invalid record data.
    Backend(i32),
}
impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "local MaxMind database error: {self:?}")
    }
}
impl std::error::Error for GeoError {}

#[repr(C)]
#[derive(Clone, Copy)]
struct Field {
    data: *const u8,
    len: usize,
}
#[repr(C)]
struct ResultData {
    text: [Field; 5],
    coordinates: [f64; 2],
    coordinate_mask: u32,
}
unsafe extern "C" {
    /// # Safety
    /// path must be a live NUL-terminated string; status must be writable.
    /// A non-null result transfers sole ownership to the caller.
    fn modsec_geo_open(path: *const c_char, status: *mut c_int) -> *mut c_void;
    /// # Safety
    /// handle must be an unclosed successful-open result, exclusively owned;
    /// no lookup or borrowed record bytes may remain in use.
    fn modsec_geo_close(handle: *mut c_void);
    /// # Safety
    /// handle must remain live and immutable; address must be NUL-terminated;
    /// out must be writable ResultData. Returned bytes borrow the live handle.
    fn modsec_geo_lookup(
        handle: *const c_void,
        address: *const c_char,
        out: *mut ResultData,
    ) -> c_int;
}

/// Immutable local MaxMind database shared by compiled rules and transactions.
///
/// Lookup accepts numeric IPv4/IPv6 only, never names and never invokes a
/// resolver. Strings are copied from native storage before returning. The
/// database is snapshotted at open, so later source-file changes do not affect it.
#[derive(Debug, PartialEq, Eq)]
pub struct GeoDatabase(NonNull<c_void>);
// SAFETY: the handle is uniquely owned and may be closed on any thread;
// libmaxminddb has no thread-local ownership requirement.
unsafe impl Send for GeoDatabase {}
// SAFETY: all lookup APIs use const MMDB_s, independent stack results and no
// mutable caches. The mapping is immutable and Drop requires exclusive ownership.
unsafe impl Sync for GeoDatabase {}

impl GeoDatabase {
    /// Open a local MaxMind-format file. Other formats return a backend error.
    pub fn open(path: &std::path::Path) -> Result<Self, GeoError> {
        use std::os::unix::ffi::OsStrExt;
        let path = CString::new(path.as_os_str().as_bytes()).map_err(|_| GeoError::InvalidPath)?;
        let mut status = 0;
        // SAFETY: path is terminated and live throughout the call; status is writable.
        let handle = unsafe { modsec_geo_open(path.as_ptr(), &mut status) };
        NonNull::new(handle)
            .map(Self)
            .ok_or(GeoError::Backend(status))
    }

    /// Lookup a numeric IP address. Invalid bytes, names and unmapped addresses
    /// are ordinary misses. Successful results contain only fields present in
    /// the database, using native GEO field names and six decimal coordinates.
    pub fn lookup(&self, input: &[u8]) -> Result<Option<BTreeMap<String, Vec<u8>>>, GeoError> {
        let Some(address) = std::str::from_utf8(input)
            .ok()
            .and_then(|s| s.parse::<std::net::IpAddr>().ok())
        else {
            return Ok(None);
        };
        let address = CString::new(address.to_string()).map_err(|_| GeoError::InvalidPath)?;
        let mut result = ResultData {
            text: [Field {
                data: std::ptr::null(),
                len: 0,
            }; 5],
            coordinates: [0.0; 2],
            coordinate_mask: 0,
        };
        // SAFETY: live immutable handle, terminated numeric address and correctly
        // laid out writable result. Native code retains none of these pointers.
        let status = unsafe { modsec_geo_lookup(self.0.as_ptr(), address.as_ptr(), &mut result) };
        if status < 0 {
            return Err(GeoError::Backend(-status));
        }
        if status == 0 {
            return Ok(None);
        }
        let mut fields = BTreeMap::new();
        for (name, field) in [
            "COUNTRY_CODE",
            "COUNTRY_NAME",
            "COUNTRY_CONTINENT",
            "CITY",
            "POSTAL_CODE",
        ]
        .into_iter()
        .zip(result.text)
        {
            if !field.data.is_null() {
                if field.len > isize::MAX as usize {
                    return Err(GeoError::InvalidRecordSize);
                }
                // SAFETY: shim returns libmaxminddb UTF8_STRING bytes and exact
                // size into the live mapping; copied before the handle can drop.
                let bytes = unsafe { std::slice::from_raw_parts(field.data, field.len) };
                fields.insert(name.to_owned(), bytes.to_vec());
            }
        }
        for (i, name) in ["LATITUDE", "LONGITUDE"].into_iter().enumerate() {
            if result.coordinate_mask & (1 << i) != 0 {
                fields.insert(
                    name.to_owned(),
                    format!("{:.6}", result.coordinates[i]).into_bytes(),
                );
            }
        }
        Ok(Some(fields))
    }
}
impl Drop for GeoDatabase {
    fn drop(&mut self) {
        // SAFETY: the successful open returned sole ownership; no lookup can
        // outlive &self and no other owner closes this handle.
        unsafe { modsec_geo_close(self.0.as_ptr()) };
    }
}
