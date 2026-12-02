# Playground Draft Persistence

## Purpose

Specify best-effort browser draft persistence, accessible storage-failure warnings and preservation of source content and workspace metadata.

## Requirements

### Requirement: Storage failures do not interrupt local editing

The Playground browser host SHALL treat draft storage as best-effort persistence of its in-memory workspace. Failures accessing, reading or writing browser storage, including legacy keys, SHALL NOT prevent initialization, editing, source selection, diagnostics, preview compilation or DSL download. The host SHALL NOT delete stored drafts or overwrite an unreadable stored workspace to recover from a storage failure. Persistence handling SHALL remain outside the architecture model and compiler contracts.

#### Scenario: Storage access is blocked at startup
- **WHEN** browser storage access or reads throw while the Lab starts
- **THEN** the Lab initializes an editable in-memory workspace and reports that persistence is unavailable
- **AND** it does not overwrite an unknown existing stored workspace

#### Scenario: Saving fails after an edit
- **GIVEN** a workspace is open and browser storage writes fail with a quota error
- **WHEN** the user changes its DSL text
- **THEN** the latest text remains in the editor and compilation continues
- **AND** invalid DSL still produces current diagnostics and corrected DSL recovers the preview
- **AND** no storage exception escapes the editor event handler

### Requirement: Unpersisted drafts have a persistent accessible warning

The Lab SHALL show a visible, accessible warning when storage operations fail. The warning SHALL explain that changes are not saved and may be lost on refresh, and identify DSL download as a recovery action. It SHALL remain visible across editing, compilation and mode/source changes until a successful workspace save confirms persistence. Storage failure SHALL NOT be represented as a DSL syntax or semantic error.

#### Scenario: Failed saving is not hidden by successful compilation
- **WHEN** the current DSL compiles successfully after its save fails
- **THEN** the preview updates but the unsaved warning remains visible and available to assistive technology
- **AND** switching between editor and visualization does not hide the warning

#### Scenario: A later save succeeds
- **GIVEN** a write failure has left an unsaved warning
- **WHEN** a later normal workspace save succeeds
- **THEN** the latest complete workspace is persisted and the warning is cleared

### Requirement: Persistence recovery preserves source content and metadata

Successful draft restoration and saving SHALL preserve the existing workspace format, including source DSL text, repository/revision/file metadata, enabled sources, active source and selected view. DSL download SHALL export the current active source text even when persistence fails. The fix SHALL NOT write to user source files or change compiler identities or source locations.

#### Scenario: Export a draft that could not be saved
- **GIVEN** the user edits a source containing Unicode text and browser saving fails
- **WHEN** the user downloads the DSL
- **THEN** the download contains the exact current editor text rather than the previous saved text

#### Scenario: Existing workspace still restores normally
- **WHEN** the Lab reloads with a valid workspace in available browser storage
- **THEN** source content, metadata and selections restore without a persistence warning
