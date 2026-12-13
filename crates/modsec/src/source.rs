//! Source bytes and byte-oriented locations for diagnostics.
//!

use std::{fmt, path::PathBuf, sync::Arc};

/// Stable identifier of a source retained in a [`SourceMap`].
///
/// [`SourceId`] identifies source bytes without imposing UTF-8 requirements.
pub type SourceId = u32;

/// Half-open byte range within one source.
///
/// The range is `[start, end)` and both offsets are byte offsets.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Span {
    /// Source containing this range.
    pub source: SourceId,
    /// Inclusive starting byte offset.
    pub start: usize,
    /// Exclusive ending byte offset.
    pub end: usize,
}

impl Span {
    /// Creates a span. Bounds are validated when queried against a source map.
    #[must_use]
    pub const fn new(source: SourceId, start: usize, end: usize) -> Self {
        Self { source, start, end }
    }

    /// Returns the length in bytes.
    #[must_use]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns whether this range is empty.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }
}

/// A source file's display name and immutable original bytes.
#[derive(Clone, Debug)]
pub struct Source {
    name: PathBuf,
    bytes: Arc<[u8]>,
}

/// Contract alias emphasizing that source data is immutable text input bytes.
pub type SourceText = Source;

impl Source {
    /// Creates a source from a display name and byte content.
    #[must_use]
    pub fn new(name: impl Into<PathBuf>, bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            name: name.into(),
            bytes: bytes.into(),
        }
    }

    /// Returns the source display name.
    #[must_use]
    pub fn name(&self) -> &std::path::Path {
        &self.name
    }

    /// Returns the original source bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// One-based byte line and column. Columns count bytes, not Unicode scalars.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LineColumn {
    /// One-based line number.
    pub line: usize,
    /// One-based byte column.
    pub column: usize,
}

/// Invalid source identifier or out-of-bounds source range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceLookupError;

impl fmt::Display for SourceLookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("source identifier or span is out of bounds")
    }
}

impl std::error::Error for SourceLookupError {}

/// Retains source bytes so diagnostics remain inspectable after loading fails.
#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    sources: Vec<Source>,
}

impl SourceMap {
    /// Adds a source and returns its stable identifier.
    pub fn add(&mut self, source: Source) -> Result<SourceId, SourceLookupError> {
        let raw = u32::try_from(self.sources.len()).map_err(|_| SourceLookupError)?;
        self.sources.push(source);
        Ok(raw)
    }

    /// Gets source by identifier.
    #[must_use]
    pub fn get(&self, id: SourceId) -> Option<&Source> {
        self.sources.get(id as usize)
    }

    /// Returns bytes selected by a validated span.
    pub fn slice(&self, span: Span) -> Result<&[u8], SourceLookupError> {
        let bytes = self.get(span.source).ok_or(SourceLookupError)?.bytes();
        bytes.get(span.start..span.end).ok_or(SourceLookupError)
    }

    /// Maps a byte offset to a one-based line and byte column.
    pub fn line_column(
        &self,
        source: SourceId,
        offset: usize,
    ) -> Result<LineColumn, SourceLookupError> {
        let bytes = self.get(source).ok_or(SourceLookupError)?.bytes();
        if offset > bytes.len() {
            return Err(SourceLookupError);
        }
        let prefix = &bytes[..offset];
        let line = prefix.iter().filter(|&&byte| byte == b'\n').count() + 1;
        let column = prefix
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(offset + 1, |index| offset - index);
        Ok(LineColumn { line, column })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_multiline_non_utf8_bytes_and_boundaries() {
        let mut map = SourceMap::default();
        let id = map
            .add(Source::new("bytes.conf", [0xff, b'a', b'\n', 0x80, b'\n']))
            .unwrap();
        assert_eq!(
            map.line_column(id, 0),
            Ok(LineColumn { line: 1, column: 1 })
        );
        assert_eq!(
            map.line_column(id, 3),
            Ok(LineColumn { line: 2, column: 1 })
        );
        assert_eq!(
            map.line_column(id, 5),
            Ok(LineColumn { line: 3, column: 1 })
        );
        assert_eq!(map.slice(Span::new(id, 0, 2)), Ok(&[0xff, b'a'][..]));
        assert_eq!(map.slice(Span::new(id, 4, 3)), Err(SourceLookupError));
        assert_eq!(map.line_column(id, 6), Err(SourceLookupError));
        assert!(map.get(u32::MAX).is_none());
    }

    #[test]
    fn empty_span_at_eof_is_valid() {
        let mut map = SourceMap::default();
        let id = map.add(Source::new("empty.conf", b"".as_slice())).unwrap();
        assert_eq!(map.slice(Span::new(id, 0, 0)), Ok(&[][..]));
        assert_eq!(
            map.line_column(id, 0),
            Ok(LineColumn { line: 1, column: 1 })
        );
    }
}
