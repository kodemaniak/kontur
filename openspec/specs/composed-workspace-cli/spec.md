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
Existing explicit container-view CLI selections without correlation SHALL retain schema 4 for namespaced/composed inputs and schema 1 for legacy unnamespaced inputs. Expanded view kinds, automatic selections or correlation-bearing compositions SHALL use schema 5 as specified by the expanded preview contract. Both composed versions SHALL preserve main identity, ordered workspace metadata and direct-import aliases, canonical entry-relative workspace keys, `<workspace-key>#<local-id>` architecture IDs, declaring ownership, canonical absolute source filenames and one-based Unicode-scalar coordinates. Multiple aliases SHALL be retained in declaration order, even for one target; equal namespaces/names across distinct sources SHALL remain distinct. Schema 5 SHALL additionally expose selected view/parameters, typed projection, logical/source boundary mappings and source-attributed claim summaries. Diagnostics SHALL never accompany a fabricated successful partial view. Failures SHALL use schema 5 once expanded mode is known, schema 4 once legacy composed mode is known, otherwise schema 1. Allowed roots alone SHALL NOT change result mode. Serialization/loading SHALL remain host-owned and exit codes SHALL stay 0/1/2 for success/source failures/invalid arguments.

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

#### Scenario: Expanded correlated selection
- **WHEN** a consumer selects a view containing its explicit compatible-system correlation
- **THEN** schema 5 returns all original member identities and claim variants plus its logical identity and selected tuple

### Requirement: Legacy host compatibility
Legacy unnamespaced explicit container CLI and single-text WASM callers SHALL retain their schema-1 result fields, bare identities and original successful behavior. Expanded single-text views SHALL use the documented expanded result contract rather than qualified/new records under an unchanged schema. Single-text WASM SHALL not load dependencies and SHALL continue to reject unsupported namespace/import composition forms with a located unsupported-feature diagnostic. The bundled native stdio service SHALL instead use envelope version 3 and result schema 5 with local composition; old service envelope compatibility SHALL NOT be required. No source text SHALL be rewritten to achieve compatibility.

#### Scenario: Existing Orders and Payments fixture
- **WHEN** the existing unnamespaced example is compiled through CLI, stdio and WASM
- **THEN** existing successful schema-1 contracts and native/WASM parity remain unchanged

#### Scenario: Import submitted to single-text preview
- **WHEN** the schema-1 preview service or WASM entry point receives a workspace containing `!external`
- **THEN** it returns an unsupported-feature result in its existing envelope without filesystem access or a successful incomplete diagram

#### Scenario: Expanded single-text and packaged service behavior
- **WHEN** the legacy unnamespaced example is compiled through CLI and WASM, while the bundled service compiles the corresponding selected projection
- **THEN** schema-1 native/WASM outputs retain parity and the service returns equivalent projection semantics in its new envelope/result schema
