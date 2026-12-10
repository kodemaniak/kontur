# Model Validation

## Purpose

Specify pure semantic validation of resolved architecture workspaces, including containment, references, and explicit container-view rules.

## Requirements

### Requirement: Pure semantic validation API
The validator SHALL retain `validate(&Workspace) -> Vec<Diagnostic>` for legacy standalone workspaces and expose `validate_composition(&ComposedModel) -> Vec<Diagnostic>` for composed input, returning an empty list for valid input and semantic diagnostics otherwise. It SHALL depend only on the model and shared source/diagnostic types, not on parser syntax, projection, host APIs or rendering. It SHALL NOT mutate model records, resolve symbolic names or infer extra relationships; callers SHALL be able to test it on directly constructed model values. Composition validation SHALL inspect every constituent workspace, not only members selected by the main view.

#### Scenario: Validate a model without parsing
- **WHEN** a caller constructs a resolved workspace satisfying the documented invariants
- **THEN** validation returns no diagnostics without requiring the original DSL text or parser objects

#### Scenario: Invalid unselected dependency
- **WHEN** an imported workspace has an invalid resolved view whose elements are not selected in the main view
- **THEN** composition validation reports its semantic error rather than declaring the composition valid

### Requirement: Enforce containment and resolved-reference invariants
Every container SHALL have exactly one software-system parent in its declaring workspace; people and software systems SHALL NOT have container parents. Relationship endpoints and view references SHALL identify existing records even in models built without the resolver. In composed models, endpoint and view lookups SHALL use constituent records collectively while enforcing visibility: a referenced element SHALL belong to the declaring workspace or a directly imported workspace. Transitive loading alone SHALL NOT grant visibility. Workspace IDs SHALL be nonempty, delimiter-safe and unique; each architectural ID SHALL agree with its declaring workspace and explicit local identifier. Main-workspace and import targets SHALL exist, and aliases SHALL be unique per importing workspace. Duplicate names/namespaces SHALL NOT be rejected. Cross-workspace containment SHALL NOT be permitted. Validation SHALL use only model/shared source/diagnostic types, without path interpretation, symbolic resolution, host I/O or mutation. Violations SHALL return deterministic source-associated semantic/composition diagnostics rather than panics or repaired data; duplicate workspace identities SHALL report both declarations before ambiguous lookup is used.

#### Scenario: Invalid parent kind
- **WHEN** a directly constructed container names a person as its parent
- **THEN** validation reports the incorrect parent kind and preserves the input unchanged

#### Scenario: Dangling resolved endpoint
- **WHEN** a directly constructed relationship refers to an absent element ID
- **THEN** validation returns an invariant diagnostic rather than passing a dangling edge to projection

#### Scenario: Valid cross-workspace endpoint
- **WHEN** a Company-owned relationship refers to a local person and a directly imported Bookshop-owned container with a Bookshop-owned software-system parent
- **THEN** composition validation accepts the endpoints without requiring that they all belong to Company

#### Scenario: Forged composed ownership
- **WHEN** a directly constructed composed model gives a container a parent from another workspace or declares an absent main workspace/import target
- **THEN** validation returns diagnostics without reparenting or inventing workspace records

#### Scenario: Duplicate resolved workspace identities
- **WHEN** two directly constructed workspace records have the same WorkspaceId but non-overlapping local declaration IDs
- **THEN** validation rejects the duplicate workspace identity and retains both declaration locations, regardless of differing names or namespaces

#### Scenario: Transitive target is not directly visible
- **WHEN** Company imports Bookshop, Bookshop imports Platform, and Company uses a Platform element without its own Platform import
- **THEN** validation rejects the inaccessible use at its use span; adding Company's direct Platform import makes otherwise valid uses acceptable

#### Scenario: Same metadata is not duplicate ownership
- **WHEN** two workspace records have distinct source-derived identities but equal names, namespaces and local declaration IDs
- **THEN** validation accepts them if their ownership, imports and semantic rules are otherwise valid

### Requirement: Validate explicit container-view semantics
Each supported container view SHALL have a nonempty key unique within its declaring workspace, a software-system scope and an explicit selection consisting of people and containers. In a composed model, the scope and selected elements MAY belong to directly referenced external workspaces. The validator SHALL reject wrong-kind scopes, unsupported selected kinds and duplicate keys in one workspace; equal view keys in different workspaces SHALL NOT collide. It SHALL NOT choose a default view, add wildcard members or calculate rendered membership.

#### Scenario: Scope is a person
- **WHEN** a resolved container view uses a person's ID as its scope
- **THEN** validation reports the invalid scope at the view's scope occurrence

#### Scenario: Include Payment containers in the Orders view
- **WHEN** an Orders-scoped container view explicitly includes containers owned by Payment
- **THEN** validation accepts those references without changing their original parent systems

#### Scenario: Duplicate view key
- **WHEN** directly constructed view definitions share a key
- **THEN** validation reports the duplicate rather than selecting one definition arbitrarily

### Requirement: Validate expanded Kontur concepts and correlations
The pure validator SHALL validate the expanded architecture model, including type-specific containment, relationship endpoints and kinds, view scopes and parameters, source-attributed claims, and consumer-owned correlation members. Correlation members SHALL be distinct compatible software systems from direct imports and groups SHALL be disjoint; local, nested or incompatible members SHALL be errors. Validation SHALL preserve input records, return deterministic source-associated diagnostics, and SHALL NOT infer identity, choose claim winners, perform I/O or repair invalid models. Compatible members with conflicting scalar claims SHALL remain valid for reconciliation.

#### Scenario: Invalid view parameter
- **WHEN** a view names an environment or stage not declared for its scope
- **THEN** validation reports the invalid reference at its source occurrence without selecting a fallback

#### Scenario: Correlation crosses inaccessible import boundary
- **WHEN** a consumer correlation refers to an element reachable only through a transitive import
- **THEN** validation rejects it unless the consumer directly imports that workspace

#### Scenario: Preserve conflicting claims
- **WHEN** a valid model contains different source-attributed singular claims for one correlated identity
- **THEN** validation does not overwrite or reject the claims solely for disagreement; reconciliation reports them as a conflict
