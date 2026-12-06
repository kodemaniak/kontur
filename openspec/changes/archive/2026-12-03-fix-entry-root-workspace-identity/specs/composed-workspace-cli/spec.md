## MODIFIED Requirements

### Requirement: Versioned source-aware composed JSON
For a successfully parsed entry with a namespace or external directives, native view results SHALL use schema version 3, superseding schema 2's namespace-derived identity contract. Successful output SHALL contain `status`, `schemaVersion`, `mainWorkspaceId`, an ordered `workspaces` array of `{id,name}` records and `view`. Workspace IDs SHALL be encoded canonical entry-relative source keys; element/relationship IDs SHALL be `<workspace-key>#<local-id>`. View fields SHALL preserve explicit selection, metadata, scope and parent semantics, retain the main-local `key`, and expose source-derived `workspaceId` on each element, software-system boundary and relationship. Scope, parent and endpoint IDs SHALL use the same identity scheme. Workspace metadata SHALL describe every loaded constituent in deterministic graph order, including different sources with equal names/namespaces. Source locations SHALL use canonical absolute filenames and existing 1-based Unicode-scalar coordinates. Error output SHALL contain diagnostics and no view or successful partial model, resolving primary/related spans through the loaded source collection. Errors before entry mode is known SHALL retain the existing schema-1 error envelope; consumers SHALL inspect the version. An allowed-root option alone SHALL NOT select schema 3. Argument parsing, loading and DTO conversion SHALL remain host-owned and outside the semantic model; exit codes SHALL remain 0/1/2 for success/source failures/invalid arguments.

#### Scenario: Failure inside an external source
- **WHEN** a successfully parsed composed entry loads an external workspace containing an unknown reference after Unicode text and CRLF line endings
- **THEN** schema-3 failure identifies the external source's original occurrence with correct coordinates and no partial view

#### Scenario: Workspace provenance without boxes
- **WHEN** a schema-3 view contains a local person and an imported container
- **THEN** each record exposes its source-derived workspace ID and the only boundary is the required software-system boundary, not an added workspace box

#### Scenario: Duplicate external metadata in CLI output
- **WHEN** Company explicitly aliases two distinct files with the same workspace name, namespace and local IDs and selects one container from each
- **THEN** schema-3 output distinguishes both sources and their selected records without renaming external declarations

#### Scenario: Existing legacy entry
- **WHEN** the existing unnamespaced Orders/Payments fixture is compiled with no externals
- **THEN** the CLI still emits schema 1 with unchanged bare IDs and result fields, and stdio/WASM behavior remains unchanged

#### Scenario: Namespace-only composed mode
- **WHEN** one valid file declares a namespace but no externals
- **THEN** native output uses schema 3 and source-derived IDs, not the namespace as an identity
