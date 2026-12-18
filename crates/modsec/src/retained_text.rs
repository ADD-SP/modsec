//! Native runtime-string token boundaries for retained action labels.
//! Keep literal bytes intact: escaping changes tokenization, not the text.

pub(crate) enum Part<'a> {
    Literal(&'a [u8]),
    Macro(&'a [u8]),
}

pub(crate) struct Parts<'a> {
    input: &'a [u8],
    offset: usize,
    text_start: usize,
    literal_percent: bool,
}

pub(crate) fn parts(input: &[u8]) -> Parts<'_> {
    parts_with_percent(input, false)
}

pub(crate) fn assignment_parts(input: &[u8]) -> Parts<'_> {
    parts_with_percent(input, true)
}

fn parts_with_percent(input: &[u8], literal_percent: bool) -> Parts<'_> {
    Parts {
        input,
        offset: 0,
        text_start: 0,
        literal_percent,
    }
}

impl<'a> Iterator for Parts<'a> {
    type Item = Result<Part<'a>, &'static str>;

    fn next(&mut self) -> Option<Self::Item> {
        let start = self.offset;
        let mut cursor = start;
        while cursor < self.input.len() {
            if self.input[cursor] != b'%' {
                cursor += 1;
                continue;
            }
            let slashes = self.input[self.text_start..cursor]
                .iter()
                .rev()
                .take_while(|byte| **byte == b'\\')
                .count();
            // The native free-text escape token includes a preceding
            // non-backslash byte; a leading backslash alone is literal text.
            let escaped = slashes % 2 == 1 && cursor - self.text_start > slashes;
            if escaped && self.input.get(cursor + 1) == Some(&b'{') {
                cursor += 2;
                continue;
            }
            if cursor > start {
                self.offset = cursor;
                return Some(Ok(Part::Literal(&self.input[start..cursor])));
            }
            if self.input.get(cursor + 1) != Some(&b'{') {
                if self.literal_percent {
                    cursor += 1;
                    continue;
                }
                self.offset = self.input.len();
                return Some(Err("literal percent is not a runtime-string token"));
            }
            let Some(close) = self.input[cursor + 2..]
                .iter()
                .position(|byte| *byte == b'}')
            else {
                self.offset = self.input.len();
                return Some(Err("unterminated retained-text macro"));
            };
            let end = cursor + 2 + close + 1;
            self.offset = end;
            // The native variable state consumes `}%`, except that `}%{`
            // leaves the percent for the next adjacent macro.
            if self.input.get(end) == Some(&b'%') && self.input.get(end + 1) != Some(&b'{') {
                self.offset += 1;
            }
            self.text_start = self.offset;
            return Some(Ok(Part::Macro(&self.input[cursor..end])));
        }
        self.offset = cursor;
        (cursor > start).then(|| Ok(Part::Literal(&self.input[start..cursor])))
    }
}

pub(crate) fn expand(
    input: &[u8],
    mut expand_macro: impl FnMut(&[u8]) -> Result<Vec<u8>, crate::state::StateError>,
) -> Result<Vec<u8>, crate::state::StateError> {
    let mut output = Vec::with_capacity(input.len());
    for part in parts(input) {
        match part.map_err(|message| crate::state::StateError::InvalidMacro(message.to_owned()))? {
            Part::Literal(bytes) => output.extend_from_slice(bytes),
            Part::Macro(bytes) => output.extend(expand_macro(bytes)?),
        }
    }
    Ok(output)
}

pub(crate) fn expand_assignment(
    input: &[u8],
    mut expand_macro: impl FnMut(&[u8]) -> Result<Vec<u8>, crate::state::StateError>,
) -> Result<Vec<u8>, crate::state::StateError> {
    let mut output = Vec::with_capacity(input.len());
    for part in assignment_parts(input) {
        match part.map_err(|message| crate::state::StateError::InvalidMacro(message.to_owned()))? {
            Part::Literal(bytes) => output.extend_from_slice(bytes),
            Part::Macro(bytes) => output.extend(expand_macro(bytes)?),
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignment_expansion_preserves_literal_percent_bytes() {
        let expanded = expand_assignment(b"100% literal", |_| unreachable!())
            .expect("ordinary assignment text is not a macro");
        assert_eq!(expanded, b"100% literal");
    }
}
