//! Process-current-directory tests share a binary and serialize their mutations.
use std::sync::{Mutex, MutexGuard};

static CWD_LOCK: Mutex<()> = Mutex::new(());

fn cwd_lock() -> MutexGuard<'static, ()> {
    CWD_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[path = "cwd_isolation/debug_log_relative_path.rs"]
mod debug_log_relative_path;
#[path = "cwd_isolation/memory_source_cwd.rs"]
mod memory_source_cwd;
