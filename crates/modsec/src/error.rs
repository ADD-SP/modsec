//! Structured engine errors with optional source locations and causal chains.
//!

use std::{error::Error as StdError, fmt};

use crate::source::{SourceMap, Span};

/// Broad, matchable category of engine failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// Reading or resolving source bytes failed.
    Source,
    /// Lexical analysis failed.
    Lex,
    /// Syntax analysis failed.
    Parse,
    /// A directive or its arguments are invalid.
    Directive,
    /// Compilation or semantic validation failed.
    Compile,
    /// A resource could not be used.
    Resource,
    /// A required capability is unavailable.
    Capability,
    /// Transaction lifecycle call is invalid.
    Lifecycle,
    /// A configured processing limit was reached.
    Limit,
    /// A body or input processor failed.
    Processor,
    /// Collection or state storage failed.
    Storage,
    /// An extension failed.
    Extension,
    /// An observer failed.
    Observer,
    /// An internal invariant failed.
    Internal,
}

/// Engine error result.
pub type Result<T> = std::result::Result<T, EngineError>;

/// Structured diagnostic, preserving location and underlying cause.
#[derive(Debug)]
pub struct EngineError {
    /// Machine-readable category.
    pub kind: ErrorKind,
    /// Optional half-open byte range in retained source.
    pub span: Option<Span>,
    /// Human-readable context frames, outermost first.
    pub context: Vec<String>,
    source: Option<Box<dyn StdError + Send + Sync + 'static>>,
}

impl EngineError {
    /// Creates an error with a category and a descriptive context frame.
    #[must_use]
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            span: None,
            context: vec![message.into()],
            source: None,
        }
    }

    /// Attaches a source span.
    #[must_use]
    pub fn at(mut self, span: Span) -> Self {
        self.span = Some(span);
        self
    }

    /// Adds an outer context frame.
    #[must_use]
    pub fn context(mut self, message: impl Into<String>) -> Self {
        self.context.insert(0, message.into());
        self
    }

    /// Preserves an underlying thread-safe error as the causal source.
    #[must_use]
    pub fn with_source<E>(mut self, source: E) -> Self
    where
        E: StdError + Send + Sync + 'static,
    {
        self.source = Some(Box::new(source));
        self
    }

    /// Resolves this error's location to a file name and byte line/column.
    pub fn location<'a>(
        &self,
        sources: &'a SourceMap,
    ) -> Option<(&'a std::path::Path, usize, usize)> {
        let span = self.span?;
        let source = sources.get(span.source)?;
        let position = sources.line_column(span.source, span.start).ok()?;
        Some((source.name(), position.line, position.column))
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.kind)?;
        for frame in &self.context {
            write!(f, ": {frame}")?;
        }
        if let Some(span) = self.span {
            write!(
                f,
                " (source {}, bytes {}..{})",
                span.source, span.start, span.end
            )?;
        }
        Ok(())
    }
}

impl StdError for EngineError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source
            .as_deref()
            .map(|error| error as &(dyn StdError + 'static))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Source;

    #[test]
    fn preserves_typed_kind_context_cause_and_location() {
        let mut sources = SourceMap::default();
        let id = sources
            .add(Source::new("rules.conf", b"abc\n\xffx".as_slice()))
            .unwrap();
        let cause = std::io::Error::other("disk unavailable");
        let error = EngineError::new(ErrorKind::Source, "loading include")
            .context("root rules")
            .at(Span::new(id, 5, 6))
            .with_source(cause);
        assert_eq!(error.kind, ErrorKind::Source);
        assert_eq!(
            error.location(&sources),
            Some((std::path::Path::new("rules.conf"), 2, 2))
        );
        assert!(
            error
                .source()
                .is_some_and(|source| source.source().is_none())
        );
        assert!(error.source().is_some());
        assert!(error.to_string().contains("root rules: loading include"));
    }

    #[test]
    fn unavailable_position_is_not_fabricated() {
        let error = EngineError::new(ErrorKind::Parse, "bad syntax");
        assert_eq!(error.location(&SourceMap::default()), None);
    }
}
