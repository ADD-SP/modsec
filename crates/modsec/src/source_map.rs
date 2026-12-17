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

// Syntax recognition stays with the existing generated PEG parsers. This
// predicate does not compile actions or bypass later typed semantic errors.
fn closed_tag_statement(source: &str) -> bool {
    crate::statement::parse(source).is_ok_and(|parsed| {
        parsed.actions_closed
            && parsed
                .actions
                .strip_prefix('"')
                .and_then(|actions| actions.strip_suffix('"'))
                .and_then(|actions| crate::action_list::parse(actions).ok())
                .is_some_and(|entries| {
                    entries
                        .last()
                        .is_some_and(|entry| entry.name.eq_ignore_ascii_case("tag"))
                })
    })
}

// Split only a generated, complete closed-tag statement at a physical CR.
// The original offsets are retained; CR does not increment native source lines.
fn closed_tag_physical_parts(source: &str) -> Vec<(usize, &str)> {
    let mut parts = Vec::new();
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        let mut rest = line;
        while let Some(cr) = rest.find('\r') {
            let candidate = &rest[..cr];
            let complete = closed_tag_statement(candidate);
            if !complete {
                break;
            }
            let mut end = cr;
            while rest.as_bytes().get(end) == Some(&b'\r') {
                end += 1;
            }
            // Include an adjacent LF in the physical ending, not as input text.
            if rest.as_bytes().get(end) == Some(&b'\n') {
                end += 1;
            }
            parts.push((offset, &rest[..end]));
            offset += end;
            rest = &rest[end..];
        }
        if !rest.is_empty() {
            parts.push((offset, rest));
            offset += rest.len();
        }
    }
    parts
}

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
        for (start, part) in closed_tag_physical_parts(self.source) {
            let physical = part
                .strip_suffix('\n')
                .unwrap_or(part)
                .strip_suffix('\r')
                .unwrap_or_else(|| part.strip_suffix('\n').unwrap_or(part));
            // A terminal open tag can retain a finite run of physical CR/LF
            // bytes. Ordinary line framing removes only one CR; additional CR
            // bytes otherwise prevent the generated statement envelope parsing.
            // Reframe only this existing recovery production, and only when
            // every remaining physical byte is CR/LF. Complete closed-tag
            // records can instead end at any eligible CR boundary above;
            // unrelated directives retain their previous framing.
            let candidate = physical.trim_end_matches('\r');
            let closed_tag = candidate.len() < physical.len() && closed_tag_statement(candidate);
            let physical = if closed_tag
                || (candidate.len() < physical.len()
                    && self.source[start + candidate.len()..]
                        .bytes()
                        .all(|byte| matches!(byte, b'\r' | b'\n'))
                    && crate::statement::parse(candidate).is_ok_and(|parsed| {
                        parsed.actions_closed
                            && parsed
                                .actions
                                .strip_prefix('"')
                                .and_then(|actions| actions.strip_suffix('"'))
                                .is_some_and(|actions| {
                                    crate::action_list::parse_terminal_tag(
                                        actions,
                                        &candidate[parsed.actions_padding],
                                        "",
                                    )
                                    .is_ok_and(|recovered| recovered.is_some())
                                })
                    })) {
                candidate
            } else {
                physical
            };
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
                    record_end: start + part.len(),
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
                record_end: eof,
                start: if continuing { first } else { eof },
            });
        }
        result
    }

    /// Frame quoted `SecComponentSignature` records across raw physical lines.
    /// Other directives retain ordinary logical-line framing.
    pub(crate) fn component_signature_lines(&self) -> Vec<LogicalLine> {
        let lines = self.logical_lines();
        let mut out: Vec<LogicalLine> = Vec::with_capacity(lines.len());
        let mut pending: Option<LogicalLine> = None;
        for line in lines {
            if let Some(mut record) = pending.take() {
                let offset = record.text.len();
                // Preserve the actual physical line break, including CRLF.
                let prior_end = record.origins.last().map_or(record.start, |v| v + 1);
                let next_start = line.start;
                record.text.push_str(&self.source[prior_end..next_start]);
                record.origins.extend(prior_end..next_start);
                record.text.push_str(&line.text);
                record.origins.extend(line.origins);
                record.eof_origin = line.eof_origin;
                let _ = offset;
                if signature_quote_open(&record.text) {
                    pending = Some(record);
                } else {
                    out.push(record);
                }
                continue;
            }
            let is_signature = line
                .text
                .split_once(char::is_whitespace)
                .is_some_and(|(name, _)| name.eq_ignore_ascii_case("SecComponentSignature"));
            if is_signature && signature_quote_open(&line.text) {
                pending = Some(line);
            } else {
                out.push(line);
            }
        }
        if let Some(record) = pending {
            out.push(record);
        }
        // Native v3.0.17's bare metadata operand is a single free-text field:
        // when another bare action-update directive immediately follows, its
        // physical bytes are part of that operand, not another directive.
        // Keep this narrowly within the generated statement stream; quoted
        // operands and other declaration kinds retain their normal boundaries.
        let mut merged: Vec<LogicalLine> = Vec::with_capacity(out.len());
        for line in out {
            let joins_update = merged.last().is_some_and(|previous| {
                bare_action_update(previous.text()) && bare_action_update(line.text())
            });
            if joins_update {
                let previous = merged.last_mut().expect("checked above");
                let gap_start = previous.origins.last().map_or(previous.start, |v| v + 1);
                previous.text.push_str(&self.source[gap_start..line.start]);
                previous.origins.extend(gap_start..line.start);
                previous.text.push_str(&line.text);
                previous.origins.extend(line.origins);
                previous.eof_origin = line.eof_origin;
                previous.record_end = line.record_end;
            } else {
                merged.push(line);
            }
        }
        // Retain only a generated, terminal open-tag record plus its bounded
        // ordinary suffix/comment tail. A following declaration is not
        // swallowed: the generated SecRule envelope rejects it.
        for index in 0..merged.len() {
            let start = merged[index].start;
            let open_tag = crate::statement::parse(merged[index].text()).is_ok_and(|parsed| {
                parsed.actions_closed
                    && crate::action_list::parse_terminal_tag(
                        &parsed.actions[1..parsed.actions.len() - 1],
                        "",
                        "",
                    )
                    .is_ok_and(|tag| tag.is_some())
            });
            if !open_tag {
                continue;
            }
            // Validate the actual document tail before removing physical
            // terminators. In particular a word-at-EOF production must not
            // become eligible by discarding a real final newline.
            let raw_tail = &self.source[start..];
            if crate::statement::parse(raw_tail).is_err() {
                continue;
            }
            let tail = raw_tail.trim_end_matches(['\r', '\n']);
            let suffix_is_significant = crate::statement::parse(tail).is_ok_and(|parsed| {
                !tail[parsed.actions_padding]
                    .bytes()
                    .all(|byte| matches!(byte, b' ' | b'\t'))
            });
            if suffix_is_significant {
                let end = start + tail.len();
                merged.truncate(index);
                merged.push(LogicalLine {
                    text: tail.to_owned(),
                    origins: (start..end).collect(),
                    eof_origin: end,
                    record_end: self.source.len(),
                    start,
                });
                break;
            }
        }
        merged
    }
}

fn bare_action_update(text: &str) -> bool {
    let Some((name, rest)) = text.split_once(char::is_whitespace) else {
        return false;
    };
    if !name.eq_ignore_ascii_case("SecRuleUpdateActionById") {
        return false;
    }
    let mut fields = rest.split_whitespace();
    let _id = fields.next();
    fields.next().is_some_and(|action| {
        ["msg:", "tag:"].iter().any(|prefix| {
            action
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        })
    })
}

fn signature_quote_open(text: &str) -> bool {
    let Some((_, body)) = text.split_once(char::is_whitespace) else {
        return false;
    };
    let Some(start) = body.find('"') else {
        return false;
    };
    let mut escaped = false;
    for ch in body[start + 1..].chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return false;
        }
    }
    true
}

/// Logical text plus byte origins for every UTF-8 byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalLine {
    text: String,
    origins: Vec<usize>,
    eof_origin: usize,
    record_end: usize,
    start: usize,
}
impl LogicalLine {
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn start_byte(&self) -> usize {
        self.start
    }
    /// Whether represented source bytes end at the actual document boundary.
    pub fn ends_at_source_eof(&self, source_len: usize) -> bool {
        self.eof_origin == source_len
    }
    /// Whether this logical record reaches the end of its physical source.
    pub(crate) fn reaches_source_eof(&self, source: &str) -> bool {
        self.record_end == source.len()
    }
    /// Return the physical record terminator when this logical record ends at
    /// its physical boundary (including a final LF or CRLF).
    pub(crate) fn terminal_ending<'s>(&self, source: &'s str) -> &'s str {
        let content_end = self.origins.last().map_or(self.start, |offset| offset + 1);
        source.get(content_end..self.record_end).unwrap_or("")
    }
    /// Byte offset immediately after this logical line's source content.
    pub fn content_end_byte(&self) -> usize {
        self.eof_origin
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

#[cfg(test)]
mod tests {
    use super::SourceMap;

    #[test]
    fn terminal_open_tag_word_record_preserves_physical_spans() {
        for ending in ["\n", "\r\n"] {
            let declaration = "SecRule REQUEST_METHOD \"@streq HEAD\" \"id:61722,phase:1,pass,log,tag:'nectarine\"";
            let prefix = format!("SecRuleEngine On{ending}");
            let source = format!("{prefix}{declaration}{ending}plum");
            let map = SourceMap::new(&source);
            let lines = map.component_signature_lines();
            assert_eq!(lines.len(), 2);
            let line = &lines[1];
            assert_eq!(line.text(), &source[prefix.len()..]);
            assert_eq!(line.start_byte(), prefix.len());
            assert_eq!(line.content_end_byte(), source.len());
            assert!(line.reaches_source_eof(&source));
            let span = line.map_span(0..line.text().len(), &map).unwrap();
            assert_eq!(
                (span.start.byte, span.start.line, span.start.column),
                (prefix.len(), 2, 1)
            );
            assert_eq!(
                (span.end.byte, span.end.line, span.end.column),
                (source.len(), 3, 5)
            );
            let at = line.text().len() - 4;
            let word = line.map_span(at..at + 4, &map).unwrap();
            assert_eq!(
                (word.start.byte, word.start.line, word.start.column),
                (source.len() - 4, 3, 1)
            );
            assert_eq!(word.end, span.end);
            // Actual declarations remain distinct source records.
            for next in [
                "SecMarker peach",
                "SecRuleEngine On",
                "SecResponseBodyMimeTypesClear",
            ] {
                let source = format!("{prefix}{declaration}{ending}{next}");
                let lines = SourceMap::new(&source).component_signature_lines();
                assert_eq!(lines.len(), 3, "{next}");
                assert_eq!(lines[2].text(), next);
            }
        }
    }

    #[test]
    fn following_embedded_cr_word_preserves_physical_spans() {
        for separator in ["\n", "\r\n"] {
            for ending in ["", separator] {
                let prefix = format!("SecRuleEngine On{separator}");
                let source = format!(
                    "{prefix}SecRule REQUEST_URI \"@streq /guava\" \"id:926402,phase:1,pass,log,msg:'lychee',tag:'apricot\"{separator}clem\rentine{ending}"
                );
                let map = SourceMap::new(&source);
                let lines = map.component_signature_lines();
                assert_eq!(lines.len(), 2);
                let line = &lines[1];
                assert!(line.reaches_source_eof(&source));
                let start = line.text().find("clem\rentine").unwrap();
                let span = line
                    .map_span(start..start + "clem\rentine".len(), &map)
                    .unwrap();
                assert_eq!(
                    (span.start.byte, span.start.line, span.start.column),
                    (source.find("clem\rentine").unwrap(), 3, 1)
                );
                assert_eq!((span.end.line, span.end.column), (3, 12));
                assert_eq!(&source[span.start.byte..span.end.byte], "clem\rentine");
            }
        }
    }

    #[test]
    fn component_signature_framing_preserves_raw_newline_and_other_lines() {
        let src = "SecComponentSignature \"Apple\nPear/1\"\nSecRuleEngine On\r\n";
        let map = SourceMap::new(src);
        let lines = map.component_signature_lines();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text(), "SecComponentSignature \"Apple\nPear/1\"");
        assert_eq!(lines[1].text(), "SecRuleEngine On");
        let at = lines[0].text().find("Pear").unwrap();
        let range = lines[0].map_span(at..at + 4, &map).unwrap();
        assert_eq!((range.start.line, range.start.column), (2, 1));

        let crlf = "SecComponentSignature \"Apple\r\nPear/1\"\n";
        let lines = SourceMap::new(crlf).component_signature_lines();
        assert!(lines[0].text().contains("Apple\r\nPear"));
        assert_eq!(
            lines[0]
                .map_span(0..lines[0].text().len(), &SourceMap::new(crlf))
                .unwrap()
                .end
                .line,
            2
        );

        let ordinary = SourceMap::new(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \\
  \"@streq GET\"\n",
        )
        .logical_lines();
        assert_eq!(ordinary.len(), 2);
        assert_eq!(ordinary[1].text(), "SecRule REQUEST_METHOD \"@streq GET\"");
    }
}
