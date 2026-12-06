# Composed Workspace CLI

## Purpose

Specify the native offline CLI for loading, validating and returning a view from a composed local workspace.

## Requirements

### Requirement: Offline composed view command
The native CLI SHALL support `kontur view <entry> --view <key>` with optional repeatable `--allow-root <directory>` arguments. The command SHALL load relative workspace dependencies through the local loader, resolve and validate the full composition, and select only the main workspace's local view key. It SHALL write exactly one JSON document to stdout; success SHALL exit 0, source/load/semantic failures SHALL exit 1 and invalid arguments SHALL exit 2. CLI argument parsing, filesystem policy and serialization SHALL remain outside the semantic core.

#### Scenario: Company and Bookshop acceptance
- **WHEN** Company imports the permitted sibling Bookshop workspace as `bs`, declares a customer and named customer-to-`bs.orders` relationship, and selects the customer and Orders in a container view scoped to `bs.shop`
- **THEN** the offline CLI returns those two nodes, Bookshop's original system boundary and the relationship, with correct declaring-workspace IDs and per-file declaration locations

#### Scenario: External view cannot replace main view
- **WHEN** the requested key exists only in an imported workspace
- **THEN** the command returns view-not-found rather than silently selecting the external view

### Requirement: Versioned source-aware composed JSON
For a successfully parsed entry with a namespace or external directives, native view results SHALL use schema version 4, superseding schema 3 because composed output now carries direct-import aliases. Successful output SHALL contain `status`, `schemaVersion`, `mainWorkspaceId`, an ordered `workspaces` array of `{id,name}` records, an ordered `imports` array of `{workspaceId,alias}` records for the entry workspace's direct imports, and `view`. Import records SHALL preserve DSL declaration order, map each alias to its canonical entry-relative target workspace ID, and include multiple aliases that target the same workspace. Workspace IDs SHALL be encoded canonical entry-relative source keys; element/relationship IDs SHALL be `<workspace-key>#<local-id>`. View fields SHALL preserve explicit selection, metadata, scope and parent semantics, retain the main-local `key`, and expose source-derived `workspaceId` on each element, software-system boundary and relationship. Scope, parent and endpoint IDs SHALL use the same identity scheme. Workspace metadata SHALL describe every loaded constituent in deterministic graph order, including different sources with equal names/namespaces. Source locations SHALL use canonical absolute filenames and existing 1-based Unicode-scalar coordinates. Error output SHALL contain diagnostics only, use schema 4 once composed mode is known, and never contain a partial view. Errors before entry mode is known SHALL retain the existing schema-1 error envelope; consumers SHALL inspect the version. An allowed-root option alone SHALL NOT select schema 4. Argument parsing, loading and DTO conversion SHALL remain host-owned and outside the semantic model; exit codes SHALL remain 0/1/2 for success/source failures/invalid arguments.

#### Scenario: Failure inside an external source
- **WHEN** a successfully parsed composed entry loads an external workspace containing an unknown reference after Unicode text and CRLF line endings
- **THEN** schema-4 failure identifies the external source's original occurrence with correct coordinates and no partial view

#### Scenario: Workspace provenance without boxes
- **WHEN** a schema-4 view contains a local person and an imported container
- **THEN** each record exposes its source-derived workspace ID and the only boundary is the required software-system boundary, not an added workspace box

#### Scenario: Duplicate external metadata in CLI output
- **WHEN** Company explicitly aliases two distinct files with the same workspace name, namespace and local IDs and selects one container from each
- **THEN** schema-4 output distinguishes both sources and their selected records without renaming external declarations

#### Scenario: Direct import aliases preserve declaration order
- **WHEN** the entry imports a target under multiple aliases and imports another workspace
- **THEN** schema-4 output includes each direct import exactly once in DSL declaration order, with canonical target IDs and repeated target IDs where appropriate

#### Scenario: Existing legacy entry
- **WHEN** the existing unnamespaced Orders/Payments fixture is compiled with no externals
- **THEN** the CLI still emits schema 1 with unchanged bare IDs and result fields, and stdio/WASM behavior remains unchanged

#### Scenario: Namespace-only composed mode
- **WHEN** one valid file declares a namespace but no externals
- **THEN** native output uses schema 4 and source-derived IDs, not the namespace as an identity, with an empty direct-import array

### Requirement: Legacy host compatibility
Unnamespaced single-file CLI input SHALL retain schema-1 result fields, bare identity values and existing behavior. Existing schema-1 stdio requests/responses and the WASM single-text entry point SHALL remain unchanged and SHALL NOT read source dependencies. Their preview facade SHALL return a source-located unsupported-feature diagnostic for namespace/import forms until those hosts support composed inputs; it SHALL NOT ignore directives, return qualified IDs under an unchanged schema or pass schema-2 output to the strict preview DTO validator.

#### Scenario: Existing Orders and Payments fixture
- **WHEN** the existing unnamespaced example is compiled through CLI, stdio and WASM
- **THEN** existing successful schema-1 contracts and native/WASM parity remain unchanged

#### Scenario: Import submitted to single-text preview
- **WHEN** the schema-1 preview service or WASM entry point receives a workspace containing `!external`
- **THEN** it returns an unsupported-feature result in its existing envelope without filesystem access or a successful incomplete diagram
