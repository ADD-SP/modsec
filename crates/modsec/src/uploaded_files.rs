//! Transaction-owned multipart temporary files; no client-controlled path components.
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Filesystem operation that failed while managing a multipart upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadFileOperation {
    /// Exclusive creation of a private temporary file.
    Create,
    /// Writing the complete raw multipart payload.
    Write,
    /// Removing an owned temporary file.
    Remove,
    /// Retrying a transaction whose extraction already failed.
    PreviousFailure,
}

/// Typed upload failure with destination and original operating-system cause.
#[derive(Debug)]
pub struct UploadFileError {
    /// Operation that failed.
    pub operation: UploadFileOperation,
    /// Destination involved, never a client-provided filename.
    pub path: PathBuf,
    /// Original filesystem error.
    pub source: std::io::Error,
}
impl fmt::Display for UploadFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "upload {:?} failed at {}: {}",
            self.operation,
            self.path.display(),
            self.source
        )
    }
}
impl std::error::Error for UploadFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug, Default)]
pub(crate) struct UploadedFiles {
    paths: Vec<PathBuf>,
    failed: bool,
    keep: bool,
}
impl UploadedFiles {
    pub(crate) fn new(keep: bool) -> Self {
        Self {
            paths: Vec::new(),
            failed: false,
            keep,
        }
    }
    pub(crate) fn paths(&self) -> impl Iterator<Item = &Path> {
        self.paths.iter().map(PathBuf::as_path)
    }
    pub(crate) fn save(
        &mut self,
        directory: &Path,
        payloads: &[&[u8]],
        mode: u32,
    ) -> Result<(), UploadFileError> {
        if self.failed {
            return Err(UploadFileError {
                operation: UploadFileOperation::PreviousFailure,
                path: directory.into(),
                source: std::io::Error::other("earlier upload extraction failed"),
            });
        }
        let result = self.save_inner(directory, payloads, mode);
        self.failed = result.is_err();
        result
    }
    fn save_inner(
        &mut self,
        directory: &Path,
        payloads: &[&[u8]],
        mode: u32,
    ) -> Result<(), UploadFileError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for payload in payloads {
            let mut attempts = 0;
            let (path, mut file) = loop {
                let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
                let path =
                    directory.join(format!("modsec-{}-{sequence}.upload", std::process::id()));
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                // Exclusive creation never follows a preexisting final symlink,
                // and restrictive permissions apply from the moment of creation.
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                match options.open(&path) {
                    Ok(file) => break (path, file),
                    Err(error)
                        if error.kind() == std::io::ErrorKind::AlreadyExists && attempts < 128 =>
                    {
                        attempts += 1;
                    }
                    Err(source) => {
                        return Err(UploadFileError {
                            operation: UploadFileOperation::Create,
                            path,
                            source,
                        });
                    }
                }
            };
            // Register ownership before the first fallible write, so even a
            // partial write is cleaned on explicit cleanup or transaction drop.
            self.paths.push(path.clone());
            // ModSecurity parses this operand as decimal and passes the resulting
            // integer directly to fchmod; zero deliberately leaves mkstemp's 0600.
            if mode != 0 {
                #[cfg(unix)]
                let permission = std::os::unix::fs::PermissionsExt::from_mode(mode);
                #[cfg(not(unix))]
                let permission = file
                    .metadata()
                    .map_err(|source| UploadFileError {
                        operation: UploadFileOperation::Write,
                        path: path.clone(),
                        source,
                    })?
                    .permissions();
                #[cfg(not(unix))]
                let mut permission = permission;
                #[cfg(not(unix))]
                permission.set_readonly(mode & 0o222 == 0);
                if let Err(source) = file.set_permissions(permission) {
                    return Err(UploadFileError {
                        operation: UploadFileOperation::Write,
                        path,
                        source,
                    });
                }
            }
            if let Err(source) = file.write_all(payload) {
                return Err(UploadFileError {
                    operation: UploadFileOperation::Write,
                    path,
                    source,
                });
            }
            // File is unbuffered and closes here; no descriptor crosses a phase.
        }
        Ok(())
    }
    pub(crate) fn cleanup(&mut self) -> Result<(), UploadFileError> {
        let mut first_error = None;
        self.paths.retain(|path| match std::fs::remove_file(path) {
            Ok(()) => false,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(source) => {
                if first_error.is_none() {
                    first_error = Some(UploadFileError {
                        operation: UploadFileOperation::Remove,
                        path: path.clone(),
                        source,
                    });
                }
                true
            }
        });
        first_error.map_or(Ok(()), Err)
    }
}
impl Drop for UploadedFiles {
    fn drop(&mut self) {
        if !self.keep {
            let _ = self.cleanup();
        }
    }
}
