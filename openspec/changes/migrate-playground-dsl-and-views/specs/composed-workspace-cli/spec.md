## MODIFIED Requirements

### Requirement: Versioned source-aware composed JSON
Existing explicit container-view CLI selections without correlation SHALL retain schema 4 for namespaced/composed inputs and schema 1 for legacy unnamespaced inputs. Expanded view kinds, automatic selections or correlation-bearing compositions SHALL use schema 5 as specified by the expanded preview contract. Both composed versions SHALL preserve main identity, ordered workspace metadata and direct-import aliases, canonical entry-relative workspace keys, `<workspace-key>#<local-id>` architecture IDs, declaring ownership, canonical absolute source filenames and one-based Unicode-scalar coordinates. Multiple aliases SHALL be retained in declaration order, even for one target; equal namespaces/names across distinct sources SHALL remain distinct. Schema 5 SHALL additionally expose selected view/parameters, typed projection, logical/source boundary mappings and source-attributed claim summaries. Diagnostics SHALL never accompany a fabricated successful partial view. Failures SHALL use schema 5 once expanded mode is known, schema 4 once legacy composed mode is known, otherwise schema 1. Allowed roots alone SHALL NOT change result mode. Serialization/loading SHALL remain host-owned and exit codes SHALL stay 0/1/2 for success/source failures/invalid arguments.

#### Scenario: Failure inside an external source
- **WHEN** a legacy explicit composed container view fails on an external unknown reference after Unicode and CRLF text
- **THEN** schema 4 reports the exact external occurrence and no partial view

#### Scenario: Workspace provenance without boxes
- **WHEN** a legacy schema-4 view selects local and imported nodes
- **THEN** it retains source ownership and only required system boundaries, not workspace boxes

#### Scenario: Duplicate external metadata in CLI output
- **WHEN** distinct files share namespaces, names and local identifiers
- **THEN** source-key-qualified identities distinguish the selected records without renaming declarations

#### Scenario: Direct import aliases preserve declaration order
- **WHEN** several imports include multiple aliases for one target
- **THEN** composed output retains each alias in declaration order with canonical target IDs

#### Scenario: Existing legacy entry
- **WHEN** the original unnamespaced explicit Orders/Payments view compiles without externals or correlation
- **THEN** CLI schema 1 retains its unchanged bare identities and result fields

#### Scenario: Namespace-only composed mode
- **WHEN** a namespaced single file selects a legacy explicit container view without correlation
- **THEN** it uses schema 4 and source-derived identities with an empty import array

#### Scenario: Expanded correlated selection
- **WHEN** a consumer selects a view containing its explicit compatible-system correlation
- **THEN** schema 5 returns all original member identities and claim variants plus its logical identity and selected tuple

### Requirement: Legacy host compatibility
Legacy unnamespaced explicit container CLI and single-text WASM callers SHALL retain their schema-1 result fields, bare identities and original successful behavior. Expanded single-text views SHALL use the documented expanded result contract rather than qualified/new records under an unchanged schema. Single-text WASM SHALL not load dependencies and SHALL continue to reject unsupported namespace/import composition forms with a located unsupported-feature diagnostic. The bundled native stdio service SHALL instead use envelope version 3 and result schema 5 with local composition; old service envelope compatibility SHALL NOT be required. No source text SHALL be rewritten to achieve compatibility.

#### Scenario: Existing Orders and Payments fixture
- **WHEN** the legacy unnamespaced example is compiled through CLI and WASM
- **THEN** its compatible schema-1 outputs retain native/WASM parity while the bundled service returns equivalent projection semantics in its new envelope/result schema

#### Scenario: Import submitted to single-text preview
- **WHEN** the WASM single-text entry receives `!external`
- **THEN** it returns an unsupported-feature diagnostic without filesystem access or a successful incomplete diagram
