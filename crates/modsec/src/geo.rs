//! Local MaxMind database ownership and numeric-address-only lookup.
use std::{
    collections::BTreeMap,
    ffi::{CString, c_char, c_int, c_void},
    fmt,
    ptr::NonNull,
    sync::Mutex,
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
    /// The caller must exclude other lookups on this handle until all returned
    /// bytes have been copied or discarded.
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
/// Concurrent lookups on the same database are serialized through a per-instance
/// mutex, including copying native record bytes. Different databases do not share
/// a lock. No concurrent-lookup guarantee from libmaxminddb is required.
#[derive(Debug)]
pub struct GeoDatabase(NonNull<c_void>, Mutex<()>);

// Preserve handle-identity equality; lock state is not part of database identity.
impl PartialEq for GeoDatabase {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for GeoDatabase {}
// SAFETY: the handle is uniquely owned and may be closed on any thread;
// libmaxminddb has no thread-local ownership requirement.
unsafe impl Send for GeoDatabase {}
// SAFETY: every native lookup and all reads of its borrowed record bytes hold
// the per-instance mutex. No two lookups can enter the same handle concurrently.
// No borrowed bytes escape lookup, the snapshot is immutable, and Drop requires
// exclusive ownership. This does not assume libmaxminddb concurrent-call safety.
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
            .map(|handle| Self(handle, Mutex::new(())))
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
        // Keep the guard until all borrowed native bytes have been copied. A
        // panic can only unwind Rust work: the shim has no Rust callbacks and
        // completes synchronously, so poisoning cannot invalidate the handle.
        let _guard = self
            .1
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut result = ResultData {
            text: [Field {
                data: std::ptr::null(),
                len: 0,
            }; 5],
            coordinates: [0.0; 2],
            coordinate_mask: 0,
        };
        // SAFETY: live immutable handle, terminated numeric address and correctly
        // laid out writable result. The mutex excludes other lookups until all
        // returned bytes are copied. Native code retains no Rust-owned pointers.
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
                // size into the live mapping; copied while holding the lookup mutex
                // and before the handle can drop.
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
        #[cfg(test)]
        CLOSES.with(|closes| closes.set(closes.get() + 1));
    }
}

#[cfg(test)]
thread_local! { static CLOSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
mod tests {
    use super::GeoDatabase;
    use std::{path::Path, sync::mpsc, time::Duration};

    fn closes() -> usize {
        super::CLOSES.with(std::cell::Cell::get)
    }

    #[test]
    fn owner_drop_closes_once_and_failed_open_never_closes() {
        let before = closes();
        {
            let db = database();
            drop(db);
        }
        assert_eq!(closes() - before, 1);
        let before = closes();
        assert!(GeoDatabase::open(Path::new("missing-test-geo-db")).is_err());
        assert_eq!(closes(), before);
        let before = closes();
        let db = database();
        let worker_closes = std::thread::spawn(move || {
            let worker_before = closes();
            drop(db);
            closes() - worker_before
        })
        .join()
        .unwrap();
        assert_eq!(closes(), before);
        assert_eq!(worker_closes, 1);
    }

    #[test]
    fn open_errors_and_lookup_statuses_have_expected_results() {
        assert_eq!(
            GeoDatabase::open(Path::new("bad\0path")).unwrap_err(),
            super::super::GeoError::InvalidPath
        );
        assert!(matches!(
            GeoDatabase::open(Path::new("missing-test-geo-db")),
            Err(super::super::GeoError::Backend(_))
        ));
        let db = database();
        let hit = db.lookup(b"200.249.12.31").unwrap().unwrap();
        assert_eq!(hit["CITY"], b"Recife");
        assert!(db.lookup(b"192.0.2.1").unwrap().is_none());
        assert!(db.lookup(b"not an ip").unwrap().is_none());
    }

    fn database() -> GeoDatabase {
        GeoDatabase::open(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geo-city.mmdb"),
        )
        .unwrap()
    }

    #[test]
    fn lookup_waits_for_per_database_guard() {
        let db = database();
        let independent = database();
        let guard = db.1.lock().unwrap();
        std::thread::scope(|scope| {
            let (started_tx, started_rx) = mpsc::channel();
            let (done_tx, done_rx) = mpsc::channel();
            let db = &db;
            scope.spawn(move || {
                started_tx.send(()).unwrap();
                done_tx.send(db.lookup(b"200.249.12.31")).unwrap();
            });
            started_rx.recv().unwrap();
            let before_release = done_rx.recv_timeout(Duration::from_millis(100));
            // Another database remains usable while this instance is locked.
            let other = independent.lookup(b"200.249.12.31");
            // Release before assertions so a failing test cannot strand the worker.
            drop(guard);
            assert!(matches!(
                before_release,
                Err(mpsc::RecvTimeoutError::Timeout)
            ));
            assert_eq!(other.unwrap().unwrap()["CITY"], b"Recife");
            assert_eq!(
                done_rx
                    .recv_timeout(Duration::from_secs(10))
                    .unwrap()
                    .unwrap()
                    .unwrap()["CITY"],
                b"Recife"
            );
        });
    }

    #[test]
    fn poisoned_guard_does_not_invalidate_database() {
        let db = database();
        std::thread::scope(|scope| {
            let db = &db;
            assert!(
                scope
                    .spawn(move || {
                        let _guard = db.1.lock().unwrap();
                        panic!("simulate Rust unwinding while holding the lookup guard");
                    })
                    .join()
                    .is_err()
            );
        });
        assert!(db.1.is_poisoned());
        assert_eq!(
            db.lookup(b"200.249.12.31").unwrap().unwrap()["CITY"],
            b"Recife"
        );
        assert!(db.lookup(b"192.0.2.1").unwrap().is_none());
    }
}
