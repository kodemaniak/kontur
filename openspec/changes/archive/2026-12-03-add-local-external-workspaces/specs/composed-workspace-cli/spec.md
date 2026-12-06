## ADDED Requirements

### Requirement: Offline composed view command
The native CLI SHALL support `kontur view <entry> --view <key>` with optional repeatable `--allow-root <directory>` arguments. The command SHALL load relative workspace dependencies through the local loader, resolve and validate the full composition, and select only the main workspace's local view key. It SHALL write exactly one JSON document to stdout; success SHALL exit 0, source/load/semantic failures SHALL exit 1 and invalid arguments SHALL exit 2. CLI argument parsing, filesystem policy and serialization SHALL remain outside the semantic core.

#### Scenario: Company and Bookshop acceptance
- **WHEN** Company imports the permitted sibling Bookshop workspace as `bs`, declares a customer and named customer-to-`bs.orders` relationship, and selects the customer and Orders in a container view scoped to `bs.shop`
- **THEN** the offline CLI returns those two nodes, Bookshop's original system boundary and the relationship, with correct declaring-workspace IDs and per-file declaration locations

#### Scenario: External view cannot replace main view
- **WHEN** the requested key exists only in an imported workspace
- **THEN** the command returns view-not-found rather than silently selecting the external view

### Requirement: Versioned source-aware composed JSON
For a successfully parsed entry with a namespace or external directives, native view results SHALL use schema version 2. Successful output SHALL contain `status`, `schemaVersion`, `mainWorkspaceId`, an ordered `workspaces` array of `{id,name}` records and `view`. View fields SHALL preserve existing selection/metadata semantics, use qualified architectural IDs, retain the main-local `key`, and add `workspaceId` to each element, software-system boundary and relationship. Workspace metadata SHALL describe every loaded constituent in deterministic graph order. Source locations SHALL use canonical source filenames and existing 1-based Unicode-scalar coordinates. Error output SHALL contain diagnostics and no view or successful partial model, resolving primary/related spans through the loaded source collection. Errors before entry mode is known SHALL retain the existing schema-1 error envelope; consumers SHALL inspect the version. An allowed-root option alone SHALL NOT select schema 2.

#### Scenario: Failure inside an external source
- **WHEN** a successfully parsed namespaced entry loads an external workspace containing an unknown reference after Unicode text and CRLF line endings
- **THEN** schema-2 failure identifies the external source's original occurrence with correct coordinates and no partial view

#### Scenario: Workspace provenance without boxes
- **WHEN** a schema-2 view contains a local person and an imported container
- **THEN** each record exposes its workspace ID and the only boundary is the required software-system boundary, not an added workspace box

### Requirement: Legacy host compatibility
Unnamespaced single-file CLI input SHALL retain schema-1 result fields, bare identity values and existing behavior. Existing schema-1 stdio requests/responses and the WASM single-text entry point SHALL remain unchanged and SHALL NOT read source dependencies. Their preview facade SHALL return a source-located unsupported-feature diagnostic for namespace/import forms until those hosts support composed inputs; it SHALL NOT ignore directives, return qualified IDs under an unchanged schema or pass schema-2 output to the strict preview DTO validator.

#### Scenario: Existing Orders and Payments fixture
- **WHEN** the existing unnamespaced example is compiled through CLI, stdio and WASM
- **THEN** existing successful schema-1 contracts and native/WASM parity remain unchanged

#### Scenario: Import submitted to single-text preview
- **WHEN** the schema-1 preview service or WASM entry point receives a workspace containing `!external`
- **THEN** it returns an unsupported-feature result in its existing envelope without filesystem access or a successful incomplete diagram
