//! Byte-accurate source locations and logical-line mapping.
//!
//! Offsets and columns are UTF-8 byte based. Lines and columns are one-based;
//! ranges are half-open. This module does not tokenize or parse SecLang.

use std::{error::Error, fmt, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub byte: usize,
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRange {
    pub start: Position,
    pub end: Position,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapError {
    InvalidRange {
        start: usize,
        end: usize,
        len: usize,
    },
    NotCharBoundary {
        offset: usize,
    },
}
impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl Error for MapError {}

/// Physical source text and its line-start index.
#[derive(Debug, Clone)]
pub struct SourceMap<'a> {
    source: &'a str,
    starts: Vec<usize>,
}
impl<'a> SourceMap<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut starts = vec![0];
        for (i, b) in source.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        Self { source, starts }
    }
    pub fn source(&self) -> &'a str {
        self.source
    }
    pub fn position(&self, byte: usize) -> Result<Position, MapError> {
        if byte > self.source.len() {
            return Err(MapError::InvalidRange {
                start: byte,
                end: byte,
                len: self.source.len(),
            });
        }
        if !self.source.is_char_boundary(byte) {
            return Err(MapError::NotCharBoundary { offset: byte });
        }
        let idx = self.starts.partition_point(|&start| start <= byte) - 1;
        let line_start = self.starts[idx];
        let col_end = if self.source.as_bytes().get(byte.wrapping_sub(1)) == Some(&b'\n') {
            byte - 1
        } else {
            byte
        };
        let col = byte.min(col_end).saturating_sub(line_start) + 1;
        Ok(Position {
            byte,
            line: idx + 1,
            column: col,
        })
    }
    pub fn range(&self, span: Range<usize>) -> Result<SourceRange, MapError> {
        if span.start > span.end || span.end > self.source.len() {
            return Err(MapError::InvalidRange {
                start: span.start,
                end: span.end,
                len: self.source.len(),
            });
        }
        Ok(SourceRange {
            start: self.position(span.start)?,
            end: self.position(span.end)?,
        })
    }
    /// Produce logical lines, joining lines whose final non-whitespace byte is `\\`.
    /// The continuation marker, newline and indentation on the next line are omitted.
    pub fn logical_lines(&self) -> Vec<LogicalLine> {
        let mut result = Vec::new();
        let mut text = String::new();
        let mut origins = Vec::new();
        let mut first = 0;
        let mut continuing = false;
        for (n, part) in self.source.split_inclusive('\n').enumerate() {
            let start = self.starts[n];
            let physical = part
                .strip_suffix('\n')
                .unwrap_or(part)
                .strip_suffix('\r')
                .unwrap_or_else(|| part.strip_suffix('\n').unwrap_or(part));
            let left = if continuing {
                physical.len() - physical.trim_start().len()
            } else {
                0
            };
            let trimmed = physical.trim_end_matches(char::is_whitespace);
            let has_cont = trimmed.ends_with('\\');
            let end = if has_cont {
                trimmed.len() - 1
            } else {
                physical.len()
            };
            if !continuing {
                first = start + left;
            }
            for (off, ch) in physical[left..end].char_indices() {
                text.push(ch);
                for k in 0..ch.len_utf8() {
                    origins.push(start + left + off + k);
                }
            }
            if !has_cont {
                let eof_origin = origins.last().map_or(start + physical.len(), |v| v + 1);
                result.push(LogicalLine {
                    text: std::mem::take(&mut text),
                    origins: std::mem::take(&mut origins),
                    eof_origin,
                    start: first,
                });
                continuing = false;
            } else {
                continuing = true;
            }
        }
        if continuing || (self.source.is_empty()) {
            let eof = self.source.len();
            result.push(LogicalLine {
                text,
                origins,
                eof_origin: eof,
                start: if continuing { first } else { eof },
            });
        }
        result
    }
}

/// Logical text plus byte origins for every UTF-8 byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalLine {
    text: String,
    origins: Vec<usize>,
    eof_origin: usize,
    start: usize,
}
impl LogicalLine {
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn start_byte(&self) -> usize {
        self.start
    }
    /// Whether this logical line was assembled across physical lines.
    pub fn is_continued(&self) -> bool {
        self.origins.windows(2).any(|pair| pair[1] > pair[0] + 1)
    }
    /// Whether a physical continuation falls before `end` in logical bytes.
    pub fn has_continuation_before(&self, end: usize) -> bool {
        self.origins
            .windows(2)
            .enumerate()
            .any(|(index, pair)| pair[1] > pair[0] + 1 && index < end)
    }
    pub fn map_span(
        &self,
        span: Range<usize>,
        source: &SourceMap<'_>,
    ) -> Result<SourceRange, MapError> {
        if span.start > span.end || span.end > self.text.len() {
            return Err(MapError::InvalidRange {
                start: span.start,
                end: span.end,
                len: self.text.len(),
            });
        }
        if !self.text.is_char_boundary(span.start) {
            return Err(MapError::NotCharBoundary { offset: span.start });
        }
        if !self.text.is_char_boundary(span.end) {
            return Err(MapError::NotCharBoundary { offset: span.end });
        }
        let start = self
            .origins
            .get(span.start)
            .copied()
            .unwrap_or(self.eof_origin);
        let end = if span.start == span.end {
            start
        } else {
            self.origins
                .get(span.end - 1)
                .copied()
                .unwrap_or(self.eof_origin - 1)
                + 1
        };
        source.range(start..end)
    }
}
