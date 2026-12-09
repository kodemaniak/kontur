# View Projection

## Purpose

Define conversion of a validated architecture workspace and explicit view key into a deterministic resolved view, independent of presentation or layout.

## Requirements

### Requirement: Resolved view projection API
Projection SHALL retain `project(&Workspace, &ViewKey) -> Result<ResolvedView, Vec<Diagnostic>>` for legacy input and expose `project_composition(&ComposedModel, &ViewKey) -> Result<ResolvedComposedView, Vec<Diagnostic>>` for an already resolved and validated composition. A composed selection key SHALL identify a view in the main workspace only. The projector SHALL depend only on model and shared source/diagnostic types, not on parser syntax, validation implementation, host I/O or rendering. It SHALL own membership calculation, leave the input unchanged, and return a diagnostic for a missing key or invalid selection input rather than panic. Compilation facades SHALL validate before invoking projection.

#### Scenario: Unknown selected key
- **WHEN** a caller requests a view key absent from the workspace
- **THEN** projection returns a view-not-found diagnostic instead of silently rendering another view

#### Scenario: Equal imported view key
- **WHEN** the main workspace and an external workspace both declare the requested local view key
- **THEN** projection selects the main workspace's view and does not report a cross-workspace key collision

### Requirement: Exact explicit selection and parent boundaries
A resolved view SHALL contain exactly the explicitly selected people/containers, deduplicated by stable ID, and a separate software-system boundary for each selected container's original parent. Boundaries SHALL NOT act as independently selected diagram nodes or implicitly include unselected siblings. Composed projection SHALL look up resolved selected IDs and scope across the model while preserving main-workspace identity, constituent workspace metadata, declaring-workspace membership, architectural IDs and original source locations. Importing a workspace SHALL NOT automatically select its elements or add a workspace boundary, alter software-system containment or mark a system organizationally external. Metadata, scope and view key SHALL be preserved without geometry or Mermaid syntax.

#### Scenario: Omit a sibling container
- **WHEN** one container is selected and another container in the same software system is not
- **THEN** the resolved view contains the selected container and required system boundary but not the sibling, while the complete workspace retains both

#### Scenario: Two systems' containers
- **WHEN** the selected view explicitly includes Orders and Payment containers
- **THEN** projection supplies both original parent boundaries and retains each container's stable parent ID

#### Scenario: External scope and selected node
- **WHEN** the main view is scoped to Bookshop's system and explicitly selects a local customer and Bookshop's Orders container
- **THEN** projection returns the two nodes and Bookshop's software-system boundary with their original owners and sources, without a Company or Bookshop workspace box

### Requirement: Selected relationship closure
Projection SHALL include each declared relationship exactly once if and only if both endpoint elements are selected. For composed input it SHALL consider declarations from every constituent workspace, preserving each relationship's declaring workspace, direction, ID, label, technology and source range, including distinct parallel relationships. It SHALL NOT synthesize aggregate/implied edges or output relationships to omitted elements. Output ordering SHALL be deterministic, using main-first depth-first workspace order and declaration order within each workspace rather than hash iteration; legacy single-workspace ordering SHALL remain unchanged.

#### Scenario: Remove an endpoint from the view
- **WHEN** an included container is removed from the include list without changing model relationships
- **THEN** its incident relationships disappear from the resolved view while remaining in the complete model

#### Scenario: Retain parallel edges and repeat projection
- **WHEN** a view selects both endpoints of two named parallel relationships and is projected twice
- **THEN** each projection preserves both relationship IDs/labels and produces the same ordered result without modifying the workspace

#### Scenario: Relationship declared by a dependency
- **WHEN** an imported workspace declares a relationship whose two endpoints are explicitly selected by the main view
- **THEN** projection includes that relationship once with its external owner and source, alongside applicable main-workspace relationships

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

### Requirement: Correlated projections preserve logical and source identity
A consumer's projection SHALL remap selected correlated systems to their named logical node/boundary, preserve all original member IDs/locations and relationship evidence, and retain child source parentage separately from projected boundary mapping. It SHALL not add unselected children merely because systems are correlated. Logical nodes SHALL expose every member declaration plus the correlation assertion. Distinct parallel source relationships and remapped self-edges SHALL remain represented with their original endpoints. Conflicting singular fields SHALL use an explicit conflict indication rather than an arbitrary preferred value; the group identifier SHALL be the fallback name when no single agreed name exists.

#### Scenario: Render a correlated boundary
- **WHEN** selected containers belong to two systems correlated by the entry consumer
- **THEN** one logical system boundary contains those selected containers while their source IDs, parent IDs, relationships and all declaration locations remain available

### Requirement: Preserve the migrated view behavior baseline
For automatic/wildcard views and generated per-system/API choices, Rust SHALL reproduce the behavior captured from the former Playground in retained fixtures and examples. All eight views SHALL retain their documented scope, environment, stage, API participant, topic filtering, derived-edge and deployment-instance behavior. The known component-scope limitation SHALL remain documented for this migration; unrelated view refinements SHALL be deferred. Existing explicit Rust container include-list behavior SHALL remain available separately. Correlation remapping SHALL use explicit consumer-local logical identities, never implicit namespace/name merging.

#### Scenario: Compare all eight view types
- **WHEN** Rust projects the retained migration examples and selections
- **THEN** selected source members, derived edges, grouping, labels and parameter effects match the captured behavior except documented syntax/import/correlation adaptations

#### Scenario: Component scope remains a documented limitation
- **WHEN** the migrated component projection preserves the former baseline's scope behavior
- **THEN** migration tests document that behavior rather than silently making an unrelated scope refinement
