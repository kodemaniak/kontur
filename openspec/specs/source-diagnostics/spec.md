# Source Diagnostics

## Purpose

Define shared source identity, checked text spans, human-readable locations, and stable structured diagnostics for the Rust core.

## Requirements

### Requirement: Shared source and diagnostic contract
The Rust core SHALL provide source text identified by `SourceId`, checked half-open UTF-8 byte spans, a source collection indexed by unique source identity, and structured diagnostics with category code, severity, message, optional primary span and related spans. Source-collection lookup SHALL reject conflicting entries for one source ID and resolve a span against its owning source rather than an entry file. The source/diagnostic modules SHALL own these types and checked location operations; they SHALL depend on neither the model/parser nor hosts/renderers and SHALL perform no file or output I/O. Source-derived errors SHALL identify the offending range; host failures without source text SHALL remain representable without a span. Multi-source conversion SHALL retain primary and related locations across different files.

#### Scenario: Diagnostic survives a host boundary
- **WHEN** a parser or semantic stage reports an error against a known source span
- **THEN** a caller can inspect its code and original source identity/range without parsing a formatted message or depending on that stage's private types

#### Scenario: Source-free failure
- **WHEN** the CLI cannot read the configured file
- **THEN** it can represent an I/O diagnostic without inventing a source range

#### Scenario: Primary and related locations span files
- **WHEN** a composition diagnostic identifies declarations in two files
- **THEN** source-collection conversion preserves both files' original coordinates rather than dropping the imported location or using entry-file text

#### Scenario: Conflicting source identity
- **WHEN** a source collection receives two different snapshots under the same source ID
- **THEN** it rejects the conflicting insertion instead of silently overwriting text used by existing spans

### Requirement: Correct and checked source locations
Source operations SHALL accept only spans belonging to the source and bounded on UTF-8 character boundaries, returning an explicit error for invalid ranges. Human-facing locations SHALL use 1-based lines and Unicode-scalar columns and SHALL handle LF, CRLF and end-of-file ranges without panic. These location rules SHALL be independent of future LSP UTF-16 conversion.

#### Scenario: Unicode and CRLF input
- **WHEN** an error follows non-ASCII text and CRLF line endings
- **THEN** its byte span selects the original text and its displayed line/column identifies that text according to the documented coordinate rules

#### Scenario: Invalid span
- **WHEN** a caller requests a span outside the text, in reverse order, for another source or through a multi-byte character
- **THEN** the operation returns a checked error rather than slicing or panicking

### Requirement: Distinguishable error categories
Diagnostics SHALL distinguish syntax, unsupported-feature, duplicate-identifier, unknown-reference, semantic/view, composition and host/transport failures with stable codes. Composition graph-integrity failures, cycles and invalid alias bindings SHALL use `composition`; existing declaration duplicates SHALL retain `duplicate-identifier`; unresolved names SHALL retain `unknown-reference`. Filesystem access, allowed-root and resource-limit failures SHALL use `host`; unsupported source schemes SHALL use `unsupported-feature`. Multiple diagnostics SHALL be ordered deterministically by source/range and code rather than unordered collection iteration. Rendering diagnostics SHALL remain host concerns, not dependencies of the Rust source modules.

#### Scenario: Unsupported syntax differs from a typo
- **WHEN** otherwise comparable inputs contain an unsupported `!include` statement and an unknown relationship endpoint respectively
- **THEN** callers receive different category codes with source locations even if the human messages are later reworded

#### Scenario: Composition differs from loading failure
- **WHEN** one input has an import cycle and another has a missing imported file
- **THEN** callers receive `composition` and `host` respectively, both with available import occurrence locations
