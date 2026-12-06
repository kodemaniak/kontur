## MODIFIED Requirements

### Requirement: Checked transport boundary
TypeScript SHALL validate legacy schema-1 and composed schema-3 results before rendering, including discriminated success/error shape, IDs, record types, metadata, source locations, parents and relationship endpoints. Composed successes SHALL additionally validate `mainWorkspaceId`, the workspace table and every selected item's declared `workspaceId`. Unknown workspace ownership SHALL be rejected. Contract fixtures SHALL exercise actual Rust output against TypeScript. The adapter SHALL NOT resolve DSL symbols, recompute membership or repair invalid records. Persisted webview results SHALL pass equivalent checks before restoration; dependency metadata SHALL not itself authorize a navigable source.

#### Scenario: Malformed or incompatible response
- **WHEN** a result is truncated, has an unsupported version or references an absent selected endpoint
- **THEN** a transport diagnostic is reported and no newly accepted diagram renders

#### Scenario: Invalid workspace ownership
- **WHEN** a composed selected item references a workspace absent from the returned table
- **THEN** the consumer rejects it rather than inferring membership from its ID

#### Scenario: Legacy browser and composed VSIX callers
- **WHEN** existing single-text browser/WASM and composed VSIX results reach the shared consumer
- **THEN** both validated variants render with their supplied identities and source locations preserved

### Requirement: Mermaid is a presentation adapter
The TypeScript adapter SHALL consume checked resolved view data, produce Mermaid flowcharts and preserve supplied nodes, required system boundaries, relationship directions/labels and parallel edges. It SHALL retain database-tag presentation, label escaping, strict Mermaid security and fit/pan/zoom. Presentation SHALL accept checked updates independently of host transport and SHALL NOT fetch DSL, select views, infer membership, use spike fixture types or replace core identities with Mermaid IDs. The extension and browser tests SHALL share this implementation. Composed items outside `mainWorkspaceId` SHALL receive a subtle badge/hint with accessible text naming the declaring workspace, without additional workspace boxes or an implication that external workspace means externally operated system. Legacy presentation SHALL remain unchanged.

#### Scenario: Compare Orders and Payment with the spike
- **WHEN** the existing example's complete explicit view is rendered
- **THEN** it retains its current people, system boundaries, containers and labeled relationships with comparable styling and no pixel-layout promise

#### Scenario: Hostile display text
- **WHEN** model or workspace labels contain quotes, angle brackets, pipes, arrows or script-like text
- **THEN** they remain inert labels and cannot inject graph structure, execution or network requests

#### Scenario: Different hosts use the same presenter
- **WHEN** the webview and browser harness supply the same checked view
- **THEN** both use the shared adapter without a product HTTP endpoint or duplicated model rules

#### Scenario: External workspace indication
- **WHEN** Company's view selects Bookshop's Orders container
- **THEN** Orders has a subtle accessible Bookshop provenance hint and only existing C4 system boundaries are drawn

#### Scenario: Composed stale state and restoration
- **WHEN** a zoomed composed preview becomes invalid and its webview is recreated
- **THEN** workspace hints, last-valid diagram, stale status and viewport are retained, but stale source mappings remain disabled
