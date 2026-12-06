# Local Mermaid Preview

## Purpose

Specify single-view core composition, the checked CLI transport boundary, the shared Mermaid presentation adapter, honest live-preview recovery and viewport behavior, and the reproducible local VS Code preview foundation.

## Requirements

### Requirement: Shared core orchestration and CLI contract
The core SHALL expose `compile_view(&SourceFile, &ViewKey) -> Result<ResolvedView, Vec<Diagnostic>>`, composing parse, resolve, validate and project in order, stopping before later stages when errors occur. The CLI SHALL read `kontur view <file.dsl> --view <key>` and emit one version-1 JSON success or diagnostic document. Success SHALL exit zero; argument, I/O and core failures SHALL exit nonzero without a successful partial view. JSON DTOs and serialization SHALL belong to the CLI boundary, not the model/core modules.

#### Scenario: Successful CLI projection
- **WHEN** the CLI receives the example file and its explicit view key
- **THEN** its output includes the resolved element/boundary/relationship IDs, metadata and source locations with `schemaVersion: 1` and `status: "ok"`

#### Scenario: Failed compilation
- **WHEN** input fails parsing, reference resolution, validation or view lookup
- **THEN** the CLI emits `status: "error"` with typed diagnostics, exits nonzero and does not emit an `ok` view

### Requirement: Single-view core composition
The core SHALL additionally expose `compile_single_view(&SourceFile) -> Result<ResolvedView, Vec<Diagnostic>>`, composing the same parse, resolve, validate and project stages used by `compile_view`. It SHALL select the sole validated view without a caller-supplied key and preserve its actual key, stable identities and source spans. Missing/multiple views and unsupported/invalid source SHALL produce useful existing-category diagnostics with no successful partial view; source rejected by the existing single-view grammar SHALL remain rejected without broadening the DSL. The facade SHALL own orchestration and selection policy, depend only on the existing core modules, and perform no file/process/network, transport serialization or presentation work. The explicit-key facade and CLI SHALL remain compatible.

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
TypeScript SHALL validate legacy schema-1 and composed schema-4 results before rendering, including discriminated success/error shape, IDs, record types, metadata, source locations, parents and relationship endpoints. Composed successes SHALL additionally validate `mainWorkspaceId`, the workspace table, every selected item's declared `workspaceId`, and the ordered direct-import alias records. Each alias record SHALL contain a nonempty alias and a `workspaceId` present in the workspace table; malformed records and unknown workspace ownership SHALL be rejected. Contract fixtures SHALL exercise actual Rust output against TypeScript. The adapter SHALL NOT resolve DSL symbols, recompute membership or repair invalid records. Persisted webview results SHALL pass equivalent checks before restoration; dependency metadata SHALL not itself authorize a navigable source.

#### Scenario: Malformed or incompatible response
- **WHEN** a result is truncated, has an unsupported version or references an absent selected endpoint
- **THEN** a transport diagnostic is reported and no newly accepted diagram renders

#### Scenario: Invalid workspace ownership
- **WHEN** a composed selected item references a workspace absent from the returned table
- **THEN** the consumer rejects it rather than inferring membership from its ID

#### Scenario: Invalid alias provenance
- **WHEN** a composed result contains a malformed alias record or an import record references a workspace absent from the workspace table
- **THEN** the consumer rejects the result rather than guessing or dropping provenance

#### Scenario: Legacy browser and composed VSIX callers
- **WHEN** existing single-text browser/WASM and composed VSIX results reach the shared consumer
- **THEN** legacy schema-1 and composed schema-4 variants render with their supplied identities and source locations preserved

### Requirement: Mermaid is a presentation adapter
The TypeScript adapter SHALL consume checked resolved view data, produce Mermaid flowcharts and preserve supplied nodes, required system boundaries, relationship directions/labels and parallel edges. It SHALL retain database-tag presentation, label escaping, strict Mermaid security and fit/pan/zoom. Presentation SHALL accept checked updates independently of host transport and SHALL NOT fetch DSL, select views, infer membership, use spike fixture types or replace core identities with Mermaid IDs. The extension and browser tests SHALL share this implementation. Composed items outside `mainWorkspaceId` SHALL receive a subtle badge containing only each matching direct import alias, in import declaration order, on externally owned visible elements and their system boundaries. Relationship labels SHALL remain unchanged. Accessible labels SHALL identify the imported alias or aliases. No additional workspace boxes SHALL be drawn and the presentation SHALL NOT imply that an external workspace means an externally operated system. Legacy presentation SHALL remain unchanged.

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

### Requirement: Viewport continuity across live updates
The presenter SHALL retain fit/pan/zoom controls and preserve the current viewport across successful live updates. Equal fitted geometry SHALL preserve the same viewport; changed geometry SHALL preserve relative center and zoom rather than automatically fit. Initial rendering and an explicit Fit action SHALL fit the diagram. This requirement SHALL NOT imply stable Mermaid node positions or preserved diagram state across different document sessions.

#### Scenario: Update after zooming and panning
- **WHEN** the user zooms/pans and a new result renders with unchanged fitted geometry
- **THEN** the viewport remains unchanged instead of resetting to Fit

#### Scenario: Update changes diagram dimensions
- **WHEN** a label or relationship edit changes fitted geometry
- **THEN** the presenter retains relative viewport framing and working pan/zoom controls without promising unchanged node coordinates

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

### Requirement: Reproducible project foundation and test-first delivery
The implementation SHALL retain the two-crate Cargo workspace, locked Rust/npm dependencies, documented and pinned toolchains, real DSL example and supported-subset/API documentation, and add the static preview build and VS Code extension package. CI SHALL cover formatting, linting, core/host/transport tests, browser presentation behavior, package contents and supported-platform installed-extension acceptance, with unavailable desktop checks disclosed. Each new behavior or fix SHALL follow an executed failing test, minimum passing implementation and refactoring; unavailable checks SHALL be disclosed. Spikes SHALL remain comparison material, and generated binaries, dependency trees and caches SHALL NOT be committed. Applicable third-party notices SHALL accompany distributed native and preview assets.

#### Scenario: Fresh setup and verification
- **WHEN** a developer or CI follows the documented locked setup and verification commands
- **THEN** it builds the core/CLI/static preview/VSIX, runs contract and integration checks and documents installation/Open Preview without requiring uncommitted build files or a Vite runtime

#### Scenario: TDD execution is reported honestly
- **WHEN** a behavior is declared implemented
- **THEN** its focused test and integration coverage are available and the handoff records the observed red/green checks or explicitly identifies any unexecuted cycle
