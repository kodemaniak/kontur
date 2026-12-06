## MODIFIED Requirements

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
