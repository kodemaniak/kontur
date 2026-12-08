## ADDED Requirements

### Requirement: Render expanded typed projections with conflict provenance
The shared preview presenter SHALL render checked results for all eight supported view kinds and their supported parameters without reimplementing DSL parsing, view membership, identity correlation or claim reconciliation. Where correlated claims conflict, the user-facing preview SHALL expose every conflicting value and its source provenance without implying that one value is authoritative. Mermaid labels and source content SHALL remain inert text under the existing restrictive security policy. The Playground SHALL serve as initial visual direction, reviewed manually rather than through a hard styling-parity gate. Source navigation, accessible interaction, readable focus/selection/conflict/stale states, fit/pan/zoom and offline resource loading SHALL remain mandatory.

#### Scenario: Render each view in both shared-preview hosts
- **WHEN** the same checked projection for any supported view is supplied to the browser harness and VS Code webview
- **THEN** both use the shared renderer and display the same semantic nodes, relationships and styling

#### Scenario: Show a claim conflict
- **WHEN** a checked projection contains conflicting claims for a correlated element
- **THEN** all values and source locations are accessible to the user and no value is silently presented as the winner

#### Scenario: Hostile claim text
- **WHEN** claim values or provenance contain Mermaid-like directives or markup
- **THEN** they remain inert display text and cannot inject diagram structure, script execution or external requests

## MODIFIED Requirements

### Requirement: Shared core orchestration and CLI contract
The core SHALL retain explicit-key compilation using shared parse, resolve, validate and project operations, extended with correlation/reconciliation for supported compositions. Each stage SHALL stop on failure without successful partial output. The CLI SHALL retain `kontur view <file.dsl> --view <key>`, zero exit on success, nonzero on argument/I/O/core failure, and JSON DTO ownership outside core. Existing explicit container views without correlation SHALL retain legacy schema-1 or composed schema-4 output as applicable; expanded views/correlations SHALL emit schema 5 with typed projection/claim metadata and the selected view/parameters. Legacy architecture IDs and source coordinates SHALL remain unchanged. Core SHALL not depend on transport or rendering.

#### Scenario: Successful CLI projection
- **WHEN** an existing explicit container-view example is compiled by key
- **THEN** its compatible legacy result retains IDs, boundaries, relationships and source locations

#### Scenario: Failed compilation
- **WHEN** parsing, resolution, validation, correlation compatibility or selection fails
- **THEN** the CLI emits typed diagnostics, exits nonzero and returns no successful partial view

#### Scenario: Expanded projection
- **WHEN** an expanded view or correlation-bearing composition compiles
- **THEN** schema 5 carries its selected view, projection and all claim evidence without embedding DTOs in the core

### Requirement: Single-view core composition
The core SHALL retain a sole-view compilation facade for legacy/single-text callers, composing the same stages as explicit-key compilation and preserving stable IDs/spans. It SHALL accept the documented expanded DSL when exactly one supported view is declared. Zero or multiple views SHALL produce existing-category diagnostics, never an arbitrary selection. The VS Code service SHALL use explicit selection/discovery rather than the sole-view facade. Filesystem loading SHALL remain outside this single-text facade; unsupported composition forms SHALL still fail explicitly. The facade SHALL perform no I/O, serialization or presentation.

#### Scenario: Example view is selected without configuration
- **WHEN** a single supported view is compiled through the sole-view facade
- **THEN** it matches explicit-key compilation in key, membership, identities and spans

#### Scenario: Missing or multiple views are not guessed
- **WHEN** a sole-view caller supplies zero or multiple views
- **THEN** compilation returns diagnostics without arbitrarily selecting one

#### Scenario: A normal core failure remains a core failure
- **WHEN** syntax, unsupported forms, unknown references or invalid scope occur
- **THEN** the facade returns stage-specific diagnostics rather than bypassing validation

### Requirement: Checked transport boundary
TypeScript SHALL validate supported legacy schema-1/schema-4 results and expanded schema-5 records before rendering. Exact discriminated success/error shape, IDs/kinds, metadata, sources, parent/boundary maps, endpoints, selection descriptors/parameters, derived-edge evidence and correlation/claim records SHALL be checked. Workspace membership and direct-import alias targets SHALL reference declared workspaces; correlation members and evidence SHALL reference supplied source records, never authorize new file access. Real Rust output SHALL be exercised in TypeScript contract fixtures. Presentation SHALL not resolve symbols, repair data or recompute membership. Persisted state SHALL pass equivalent checks; incompatible versions SHALL be safely discarded and recompiled. New service version 3 SHALL use schema 5 even for a legacy-shaped selected projection.

#### Scenario: Malformed or incompatible response
- **WHEN** output is truncated, unsupported or contains an absent selected endpoint
- **THEN** the consumer reports a transport error without accepting a new diagram

#### Scenario: Invalid workspace ownership
- **WHEN** a selected item references an absent workspace
- **THEN** the consumer rejects it without inferring ownership from its ID

#### Scenario: Invalid alias provenance
- **WHEN** an alias record is malformed or references an absent target workspace
- **THEN** it is rejected, not dropped or guessed

#### Scenario: Legacy browser and composed VSIX callers
- **WHEN** supported legacy schema-1/schema-4 fixtures or new service schema-5 projections reach the shared consumer
- **THEN** checked identities and source locations are preserved across the supported variants

### Requirement: Mermaid is a presentation adapter
The TypeScript adapter SHALL render checked typed projections for all eight view kinds, preserving supplied nodes, boundaries, declared and derived relationship distinctions, labels, parallel edges, logical mappings and source evidence. It SHALL take Playground styling as a manually reviewed starting point, without requiring fixed colors, identical layouts or automated visual baselines. Database-tag presentation, accessibility, strict security, escaping and fit/pan/zoom SHALL remain required; fonts/assets SHALL be bundled locally or use system fallbacks. It SHALL not fetch DSL, select semantic membership, infer correlations or use renderer IDs as architecture identities. Extension and browser harness SHALL share this implementation. Composed external items SHALL retain subtle direct-import alias badges in declaration order and accessible provenance labels, without additional workspace boxes or implying external operation. Logical correlated nodes SHALL expose every source member and consumer assertion; relationship labels SHALL not be overwritten with provenance. Exact styling SHALL be allowed to evolve without becoming a migration/removal acceptance failure.

#### Scenario: Compare Orders and Payment with the spike
- **WHEN** the legacy example's complete explicit view is rendered
- **THEN** its same semantic nodes, system boundaries and labeled edges remain, using adopted styling without a promise of pixel-identical layout

#### Scenario: Hostile display text
- **WHEN** model labels, claim text or aliases contain markup or Mermaid-like directives
- **THEN** they remain inert text and cannot inject structure, scripts or external requests

#### Scenario: Different hosts use the same presenter
- **WHEN** browser harness and VS Code supply the same checked view
- **THEN** both render through the shared adapter without a product HTTP endpoint or duplicated model rules

#### Scenario: External workspace alias indication
- **WHEN** Company selects Bookshop's Orders through `bs`
- **THEN** source-owned items retain the subtle `bs` badge and accessible provenance without extra workspace boxes

#### Scenario: Multiple aliases for one external workspace
- **WHEN** aliases `bs` and `catalog` identify the same imported workspace
- **THEN** its visible source-owned elements/boundaries retain both badges in declaration order without changing relationship labels

### Requirement: Viewport continuity across live updates
For source updates within the same selected view key and parameter tuple, the presenter SHALL preserve the current viewport: identical fitted geometry retains it exactly, changed geometry retains relative center and zoom. Initial rendering, explicit Fit, and the first successful render of a different view/parameter tuple SHALL fit. A pending view change SHALL not reset the last-valid stale diagram's viewport. Recreating the same panel SHALL restore its last-rendered selection and viewport rather than fitting again; if a different requested selection later completes, that new selection SHALL fit. Per-view viewport history, stable node coordinates and persistence across document sessions SHALL NOT be required.

#### Scenario: Update after zooming and panning
- **WHEN** source edits update the same view/parameters with unchanged fitted geometry
- **THEN** the viewport stays unchanged

#### Scenario: Update changes diagram dimensions
- **WHEN** source edits change fitted geometry within the same selection
- **THEN** relative center and zoom are preserved without promising stable node positions

#### Scenario: Change selection
- **WHEN** a different view or parameter tuple renders successfully
- **THEN** that new result fits rather than inheriting the old selection's framing

#### Scenario: Recreate the webview
- **WHEN** the current panel is recreated without a new successful selection
- **THEN** its last-rendered diagram restores its viewport and selection, including stale indication when applicable
