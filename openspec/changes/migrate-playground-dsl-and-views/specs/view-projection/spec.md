## ADDED Requirements

### Requirement: Project all supported architecture views from validated semantics
The core SHALL expose a typed projection entry point that accepts a validated workspace/composition and an explicit view selection with its supported parameters, and returns a renderer-independent projection or source-located diagnostics with no partial result. It SHALL support `landscape`, `containers`, `components`, `apis`, `ownership`, `deployment`, `platformCapabilities`, and `technicalDependencies`. Projection SHALL own view membership and semantic edge derivation, preserve stable element/relationship/workspace identities and source provenance, and leave the complete model unchanged. It SHALL NOT emit Mermaid syntax, calculate renderer geometry, infer identity correlations, or resolve claim conflicts.

#### Scenario: Project every declared view kind
- **WHEN** a validated workspace declares each of the eight supported view kinds
- **THEN** each explicit selection returns the corresponding typed projection with expected members and relationships

#### Scenario: Apply deployment environment and stage
- **WHEN** deployment or technical projection is requested with an explicit declared environment or stage
- **THEN** the projection includes only the members and bindings selected by those parameters

#### Scenario: Unknown view or parameter
- **WHEN** a caller requests an absent view or invalid scope/parameter
- **THEN** projection returns a diagnostic and no successful partial projection

#### Scenario: Projection preserves composition sources
- **WHEN** an entry view projects elements and relationships from directly imported workspaces
- **THEN** each projected record retains its original workspace identity and source location without adding workspace boxes

### Requirement: Playground behavior is the initial view baseline
For automatic/wildcard views and generated per-system/API choices, Rust SHALL reproduce the current Playground algorithms in `apps/playground/src/transform.js` and `src/app.js` as captured in retained golden fixtures before removal. All eight views SHALL retain current scope, environment, stage, API participant, topic filtering, derived-edge and deployment-instance behavior. Known component-scope limitations SHALL be documented and retained for this migration; view refinements SHALL be deferred. Existing explicit Rust container include-list behavior SHALL remain available separately. Correlation remapping SHALL use the separately specified consumer-local logical identities rather than implicit Playground namespace merging.

#### Scenario: Compare all eight view types
- **WHEN** Rust projects the retained Playground examples and selections
- **THEN** selected source members, derived edges, grouping, labels and parameter effects match the captured baseline except documented syntax/import/correlation adaptations

#### Scenario: Component scope remains a documented limitation
- **WHEN** the current Playground component projection ignores a scope
- **THEN** migration tests preserve that baseline instead of making an unrelated scope refinement

### Requirement: Correlated projections preserve logical and source identity
A consumer's projection SHALL remap selected correlated systems to their named logical node/boundary, preserve all original member IDs/locations and relationship evidence, and retain child source parentage separately from projected boundary mapping. It SHALL not add unselected children merely because systems are correlated. Logical nodes SHALL expose every member declaration plus the correlation assertion. Distinct parallel source relationships and remapped self-edges SHALL remain represented with their original endpoints. Conflicting singular fields SHALL use an explicit conflict indication rather than an arbitrary preferred value; the group identifier SHALL be the fallback name when no single agreed name exists.

#### Scenario: Render a correlated boundary
- **WHEN** selected containers belong to two systems correlated by the entry consumer
- **THEN** one logical system boundary contains those selected containers while their source IDs, parent IDs, relationships and all declaration locations remain available

## MODIFIED Requirements

### Requirement: Exact explicit selection and parent boundaries
For explicit container include-list views, projection SHALL contain exactly selected people/containers and deduplicated IDs, plus original system boundaries required by selected containers, without unselected siblings. Documented API/actor selections SHALL also retain their owning boundary where required. Automatic/wildcard views SHALL instead use the captured Playground membership rules. Consumer-correlated parent systems SHALL use one logical projected boundary while preserving original source ownership and parent IDs. Importing alone SHALL NOT select elements, infer correlation, add workspace boxes or imply external operation. All modes SHALL preserve view key, scope, layout hints and original source locations without geometry or Mermaid syntax.

#### Scenario: Omit a sibling container
- **WHEN** an explicit view selects one container but not its sibling
- **THEN** only the selected container and required boundary appear while the full model retains both

#### Scenario: Two systems' containers
- **WHEN** an explicit view selects Orders and Payment containers without correlation
- **THEN** both original system boundaries and parent IDs are retained

#### Scenario: External scope and selected node
- **WHEN** a main view scopes Bookshop and explicitly selects a local customer and external Orders container
- **THEN** the selected nodes and Bookshop boundary retain source ownership without extra workspace boxes

### Requirement: Selected relationship closure
Explicit include-list container views SHALL include each declared relationship once exactly when both endpoints are selected, preserving distinct parallel relationship IDs, labels, technology, direction and sources across all workspaces. Automatic/wildcard views SHALL additionally derive/select edges according to the captured Playground algorithms. Derived edges SHALL be distinguished from declared relationships and expose contributing source evidence, never become fabricated model declarations. Correlation remapping SHALL preserve original endpoints and provenance without dropping parallel or self-edges. Results SHALL exclude edges to omitted projected endpoints and use deterministic main-first workspace traversal/declaration order, with stable documented ordering for derived records. Projection SHALL NOT mutate the model.

#### Scenario: Remove an endpoint from the view
- **WHEN** an explicit include list omits a relationship endpoint
- **THEN** that relationship disappears from the view but remains in the model

#### Scenario: Retain parallel edges and repeat projection
- **WHEN** an explicit view selects both endpoints of two named parallel relationships twice
- **THEN** both calls return both relationship identities in the same order without mutation

#### Scenario: Relationship declared by a dependency
- **WHEN** an imported relationship has both endpoints selected
- **THEN** projection includes it with its declaring workspace and original source
