use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceId(pub String);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceFile {
    pub id: SourceId,
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SourceSpan {
    pub source_id: SourceId,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceError {
    Reversed,
    OutOfBounds,
    NotCharacterBoundary,
    WrongSource,
    UnknownSource,
    ConflictingSource,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceCollection {
    sources: BTreeMap<SourceId, SourceFile>,
}

impl SourceCollection {
    pub fn insert(&mut self, source: SourceFile) -> Result<(), SourceError> {
        if let Some(previous) = self.sources.get(&source.id) {
            return if previous == &source {
                Ok(())
            } else {
                Err(SourceError::ConflictingSource)
            };
        }
        self.sources.insert(source.id.clone(), source);
        Ok(())
    }

    pub fn get(&self, id: &SourceId) -> Option<&SourceFile> {
        self.sources.get(id)
    }

    pub fn location(
        &self,
        span: &SourceSpan,
    ) -> Result<(SourceLocation, SourceLocation), SourceError> {
        let source = self
            .get(&span.source_id)
            .ok_or(SourceError::UnknownSource)?;
        Ok((source.location(span.start)?, source.location(span.end)?))
    }

    pub fn iter(&self) -> impl Iterator<Item = &SourceFile> {
        self.sources.values()
    }
}

impl SourceFile {
    pub fn new(id: impl Into<String>, name: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: SourceId(id.into()),
            name: name.into(),
            text: text.into(),
        }
    }

    pub fn span(&self, start: usize, end: usize) -> Result<SourceSpan, SourceError> {
        self.check_range(start, end)?;
        Ok(SourceSpan {
            source_id: self.id.clone(),
            start,
            end,
        })
    }

    pub fn slice(&self, span: &SourceSpan) -> Result<&str, SourceError> {
        if span.source_id != self.id {
            return Err(SourceError::WrongSource);
        }
        self.check_range(span.start, span.end)?;
        Ok(&self.text[span.start..span.end])
    }

    pub fn location(&self, offset: usize) -> Result<SourceLocation, SourceError> {
        if offset > self.text.len() {
            return Err(SourceError::OutOfBounds);
        }
        if !self.text.is_char_boundary(offset) {
            return Err(SourceError::NotCharacterBoundary);
        }

        let mut location = SourceLocation { line: 1, column: 1 };
        let mut chars = self.text[..offset].char_indices().peekable();
        while let Some((_, ch)) = chars.next() {
            match ch {
                '\n' => {
                    location.line += 1;
                    location.column = 1;
                }
                '\r' if chars.peek().is_some_and(|(_, next)| *next == '\n') => {}
                '\r' => {
                    location.line += 1;
                    location.column = 1;
                }
                _ => location.column += 1,
            }
        }
        Ok(location)
    }

    fn check_range(&self, start: usize, end: usize) -> Result<(), SourceError> {
        if start > end {
            return Err(SourceError::Reversed);
        }
        if end > self.text.len() {
            return Err(SourceError::OutOfBounds);
        }
        if !self.text.is_char_boundary(start) || !self.text.is_char_boundary(end) {
            return Err(SourceError::NotCharacterBoundary);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_count_unicode_scalars_and_crlf_lines() {
        let source = SourceFile::new("test", "test.dsl", "øx\r\ny");
        let y = source.text.find('y').unwrap();
        assert_eq!(
            source.location(y).unwrap(),
            SourceLocation { line: 2, column: 1 }
        );
    }

    #[test]
    fn spans_reject_wrong_ranges_and_wrong_sources() {
        let source = SourceFile::new("test", "test.dsl", "éx");
        assert_eq!(source.span(2, 1), Err(SourceError::Reversed));
        assert_eq!(source.span(0, 4), Err(SourceError::OutOfBounds));
        assert_eq!(source.span(1, 2), Err(SourceError::NotCharacterBoundary));
        assert_eq!(
            source.slice(&SourceSpan {
                source_id: SourceId("other".into()),
                start: 0,
                end: 1
            }),
            Err(SourceError::WrongSource)
        );
    }

    #[test]
    fn eof_and_line_end_offsets_are_valid() {
        let source = SourceFile::new("test", "test.dsl", "a\r\nb");
        assert_eq!(
            source.location(source.text.len()).unwrap(),
            SourceLocation { line: 2, column: 2 }
        );
        assert!(source.span(source.text.len(), source.text.len()).is_ok());
    }

    #[test]
    fn source_collection_resolves_spans_by_source_and_rejects_conflicting_snapshots() {
        let first = SourceFile::new("first", "first.dsl", "ø\r\ntext");
        let second = SourceFile::new("second", "second.dsl", "another");
        let mut sources = SourceCollection::default();
        sources.insert(first.clone()).unwrap();
        sources.insert(second.clone()).unwrap();
        sources.insert(first.clone()).unwrap();

        let span = second.span(0, 7).unwrap();
        assert_eq!(sources.get(&second.id), Some(&second));
        assert_eq!(
            sources.location(&span).unwrap(),
            (
                SourceLocation { line: 1, column: 1 },
                SourceLocation { line: 1, column: 8 }
            )
        );
        assert_eq!(
            sources.insert(SourceFile::new("first", "first.dsl", "changed")),
            Err(SourceError::ConflictingSource)
        );
        assert_eq!(
            sources.location(&SourceSpan {
                source_id: SourceId("missing".into()),
                start: 0,
                end: 0,
            }),
            Err(SourceError::UnknownSource)
        );
    }
}
