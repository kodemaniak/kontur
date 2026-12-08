# Local Mermaid Preview

## Purpose

Specify Rust-backed architecture view orchestration, the checked CLI/service transport boundary, shared Mermaid presentation, honest live-preview recovery and viewport continuity for local VS Code modeling.

## Requirements

### Requirement: Shared core orchestration and CLI contract
The core SHALL retain explicit-key compilation using shared parse, resolve, validate and project operations, extended with correlation/reconciliation for supported compositions. Each stage SHALL stop on failure without successful partial output. The CLI SHALL retain `kontur view <file.dsl> --view <key>`, zero exit on success, nonzero on argument/I/O/core failure, and JSON DTO ownership outside core. Existing explicit container views without correlation SHALL retain legacy schema-1 or composed schema-4 output as applicable; expanded views/correlations SHALL emit schema 5 with typed projection/claim metadata and selected view/parameters. Legacy architecture IDs and source coordinates SHALL remain unchanged. Core SHALL not depend on transport or rendering.

#### Scenario: Successful CLI projection
- **WHEN** the CLI receives the example file and its explicit view key
- **THEN** its output includes the resolved element/boundary/relationship IDs, metadata and source locations with `schemaVersion: 1` and `status: "ok"`

#### Scenario: Failed compilation
- **WHEN** input fails parsing, reference resolution, validation or view lookup
- **THEN** the CLI emits `status: "error"` with typed diagnostics, exits nonzero and does not emit an `ok` view

### Requirement: Single-view core composition
The core SHALL retain a single-view compilation facade for legacy/single-text callers, composing the same semantic stages and preserving stable IDs/spans. It SHALL accept documented expanded DSL when exactly one supported view is declared. Zero or multiple views SHALL produce existing-category diagnostics, never an arbitrary selection. The VS Code service SHALL use explicit selection/discovery rather than this facade. Filesystem loading SHALL remain outside this single-text facade; unsupported composition forms SHALL still fail explicitly. The facade SHALL perform no I/O, serialization or presentation.

#### Scenario: Example view is selected without configuration
- **WHEN** the example source is compiled through the single-view facade
- **THEN** the result has the same key, membership, identities and source spans as explicit compilation of `orders-payments`

#### Scenario: Missing or multiple views are not guessed
- **WHEN** a snapshot declares zero views or more than one view
- **THEN** compilation reports the single-view/subset failure and returns no arbitrarily selected view

#### Scenario: A normal core failure remains a core failure
- **WHEN** source has invalid syntax, an unsupported directive, an unknown reference or an invalid view scope
- **THEN** the existing stage-specific diagnostics and source locations are returned without bypassing checks to create a preview

### Requirement: Checked transport boundary
TypeScript SHALL validate supported legacy schema-1/schema-4 results and expanded schema-5 records before rendering. It SHALL check exact success/error shapes, IDs/kinds, metadata, source locations, parent/boundary maps, endpoints, selection descriptors/parameters, derived-edge evidence and correlation/claim records. Workspace membership and direct-import alias targets SHALL reference declared workspaces; correlation members and evidence SHALL reference supplied source records, never authorize new file access. Real Rust output SHALL be exercised in TypeScript contract fixtures. Presentation SHALL not resolve symbols, repair data or recompute membership. Persisted state SHALL pass equivalent checks; incompatible versions SHALL be safely discarded and recompiled. New service version 3 SHALL use schema 5 even for a legacy-shaped selected projection.

#### Scenario: Malformed or incompatible response
- **WHEN** a result is truncated, has an unsupported version or references an absent selected endpoint
- **THEN** a transport diagnostic is reported and no newly accepted diagram renders

#### Scenario: Invalid workspace ownership
- **WHEN** a composed selected item references a workspace absent from the returned table
- **THEN** the consumer rejects it rather than inferring membership from its ID

#### Scenario: Invalid alias provenance
- **WHEN** a composed result contains a malformed alias record or an import record references a workspace absent from the workspace table
- **THEN** the consumer rejects the result rather than guessing or dropping provenance

#### Scenario: Legacy results and composed VSIX callers
- **WHEN** legacy single-text schema-1 and composed VSIX results reach the shared consumer
- **THEN** legacy schema-1 and composed schema-4 variants render with their supplied identities and source locations preserved

#### Scenario: Expanded projection and claims
- **WHEN** an expanded schema-5 projection with correlated claim conflicts reaches either shared-preview host
- **THEN** checked identities, all conflicting values and source evidence are preserved without selecting a winner

#### Scenario: Hostile claim text
- **WHEN** claim values or provenance contain Mermaid-like directives or markup
- **THEN** they remain inert display text and cannot inject diagram structure, script execution or external requests

#### Scenario: Main workspace view choices
- **WHEN** the service discovers views across the composed dependency graph
- **THEN** only main-workspace descriptors, defaults and explicit choices are offered in declaration order

### Requirement: Mermaid is a presentation adapter
The TypeScript adapter SHALL render checked typed projections for all eight view kinds, preserving supplied nodes, boundaries, declared/derived relationship distinctions, labels, parallel edges, logical mappings and source evidence. It SHALL retain database-tag presentation, accessibility, strict security, escaping and fit/pan/zoom; fonts/assets SHALL be bundled locally or use system fallbacks. It SHALL not fetch DSL, select semantic membership, infer correlations or use renderer IDs as architecture identities. Extension and browser harness SHALL share this implementation. Composed external items SHALL retain subtle direct-import alias badges in declaration order and accessible provenance labels, without extra workspace boxes or implying external operation. Logical correlated nodes SHALL expose every source member and consumer assertion; relationship labels SHALL not be overwritten with provenance. The former Playground is only a manually reviewed visual starting point; pixel styling/layout parity is not required.

#### Scenario: Compare Orders and Payment with the spike
- **WHEN** the DSL example's complete explicit view is rendered
- **THEN** it displays the same one person, two system boundaries, five containers and eight labeled relationships as the small Mermaid spike, with comparable styling but no promise of identical pixel layout

#### Scenario: Hostile display text
- **WHEN** model labels or import aliases contain quotes, angle brackets, pipes, arrows or Mermaid-like directives
- **THEN** those values remain label text and cannot inject new nodes, links, script execution or external requests

#### Scenario: Different hosts use the same presenter
- **WHEN** the webview and browser harness supply the same checked view
- **THEN** both render through the shared adapter without a product HTTP endpoint or duplicated model rules

#### Scenario: External workspace alias indication
- **WHEN** Company's view selects Bookshop's Orders container through alias `bs`
- **THEN** Orders displays a subtle badge whose visible text is only `bs`, its accessible label identifies the alias, and only existing C4 system boundaries are drawn

#### Scenario: Multiple aliases for one external workspace
- **WHEN** the entry workspace directly imports a target under aliases `bs` and `catalog` and displays an element from that target
- **THEN** the element and its external system boundary display one badge per alias in declaration order, while relationship labels remain unchanged

#### Scenario: Show a claim conflict
- **WHEN** a checked projection contains conflicting claims for a correlated element
- **THEN** every conflicting value and source location is accessible and no value is silently presented as the winner

### Requirement: Viewport continuity across live updates
For source updates within the same selected view key and parameter tuple, the presenter SHALL preserve the current viewport: identical fitted geometry retains it exactly, changed geometry retains relative center and zoom. Initial rendering, explicit Fit, and the first successful render of a different view/parameter tuple SHALL fit. A pending view change SHALL not reset the last-valid stale diagram's viewport. Recreating the same panel SHALL restore its last-rendered selection and viewport rather than fitting again; if a different requested selection later completes, that new selection SHALL fit. Per-view viewport history, stable node coordinates and persistence across document sessions SHALL NOT be required.

#### Scenario: Update after zooming and panning
- **WHEN** the user zooms/pans and a new result renders with unchanged fitted geometry
- **THEN** the viewport remains unchanged instead of resetting to Fit

#### Scenario: Update changes diagram dimensions
- **WHEN** a label or relationship edit changes fitted geometry
- **THEN** the presenter retains relative viewport framing and working pan/zoom controls without promising unchanged node coordinates

#### Scenario: Change selection
- **WHEN** a different view or parameter tuple renders successfully
- **THEN** that new result fits rather than inheriting the old selection's framing

### Requirement: Error and recovery state is honest
Within a preview session, a document edit SHALL immediately mark displayed output as pending/out-of-date. Parse, semantic, transport, process and rendering errors SHALL display useful diagnostics and retain the last successfully rendered diagram visibly marked stale. Only successful rendering of the current revision SHALL replace it and clear stale state; older responses/renders SHALL NOT overwrite newer results, pending state or errors. On initial load with no valid diagram, errors SHALL display without fabricating a preview. Within-session webview restoration SHALL preserve last-valid output as specified by the VS Code host; persistence across closed sessions SHALL NOT be required.

#### Scenario: Invalid then valid unsaved edit
- **WHEN** a valid diagram is followed by an invalid unsaved DSL edit and then a corrected edit
- **THEN** the invalid step retains the old diagram marked stale with a source-located diagnostic and the corrected current revision renders the new view without the stale marker

#### Scenario: First load is invalid
- **WHEN** the preview starts with a file that cannot compile
- **THEN** it shows diagnostics without presenting a partial or empty graph as a successfully resolved view

#### Scenario: Rendering fails after a successful diagram
- **WHEN** the current resolved view cannot be rendered by Mermaid or its returned SVG is unusable
- **THEN** the old SVG remains visible with a rendering error and stale indication, and a later valid render can recover

#### Scenario: Composed stale state and restoration
- **WHEN** a zoomed composed preview becomes invalid and its webview is recreated
- **THEN** workspace hints, last-valid diagram, stale status and viewport are retained, but stale source mappings remain disabled

#### Scenario: Pending view change retains stale framing
- **WHEN** another view or parameter tuple is requested while its render is pending
- **THEN** the last-valid stale diagram keeps its viewport until a successful result for the new selection fits

### Requirement: Reproducible project foundation and test-first delivery
The implementation SHALL retain the two-crate Cargo workspace, locked Rust/npm dependencies, documented and pinned toolchains, executable DSL examples and supported-subset/API documentation, plus the static preview build and VS Code extension package. CI SHALL cover formatting, linting, core/host/transport tests, browser presentation behavior, package contents and supported-platform installed-extension acceptance, with unavailable desktop checks disclosed. Each new behavior or fix SHALL follow an executed failing test, minimum passing implementation and refactoring; unavailable checks SHALL be disclosed. Visualization spikes SHALL remain comparison material, and generated binaries, dependency trees and caches SHALL NOT be committed. Applicable third-party notices SHALL accompany distributed native and preview assets.

#### Scenario: Fresh setup and verification
- **WHEN** a developer or CI follows the documented locked setup and verification commands
- **THEN** it builds the core/CLI/static preview/VSIX, runs contract and integration checks and documents installation/Open Preview without requiring uncommitted build files or a Vite runtime

#### Scenario: TDD execution is reported honestly
- **WHEN** a behavior is declared implemented
- **THEN** its focused test and integration coverage are available and the handoff records the observed red/green checks or explicitly identifies any unexecuted cycle
