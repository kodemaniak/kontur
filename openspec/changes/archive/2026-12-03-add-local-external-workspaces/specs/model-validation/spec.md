## MODIFIED Requirements

### Requirement: Pure semantic validation API
The validator SHALL retain `validate(&Workspace) -> Vec<Diagnostic>` for legacy standalone workspaces and expose `validate_composition(&ComposedModel) -> Vec<Diagnostic>` for composed input, returning an empty list for a valid model and semantic diagnostics otherwise. It SHALL depend only on the model and shared source/diagnostic types, not on parser syntax, projection, host APIs or rendering. It SHALL NOT mutate model records, resolve symbolic names or infer extra relationships; callers SHALL be able to test it on directly constructed model values. Composition validation SHALL inspect every constituent workspace, not only selected members of the main view.

#### Scenario: Validate a model without parsing
- **WHEN** a caller constructs a resolved workspace satisfying the documented invariants
- **THEN** validation returns no diagnostics without requiring original DSL text or parser objects

#### Scenario: Invalid unselected dependency
- **WHEN** an imported workspace has an invalid resolved view whose elements are not selected in the main view
- **THEN** composition validation reports its semantic error rather than declaring the composition valid

### Requirement: Enforce containment and resolved-reference invariants
Every container SHALL have exactly one software-system parent in its declaring workspace; people and software systems SHALL NOT have container parents. Relationship endpoints and view references SHALL identify existing records even in models built without the resolver. In composed models, endpoint and view lookups SHALL use the constituent workspaces collectively while validating that workspace IDs, declaring ownership, main-workspace ID and resolved import targets are consistent and unique. Cross-workspace containment SHALL NOT be permitted. Violations SHALL return deterministic source-associated semantic diagnostics rather than panics or repaired data.

#### Scenario: Invalid parent kind
- **WHEN** a directly constructed container names a person as its parent
- **THEN** validation reports the incorrect parent kind and preserves the input unchanged

#### Scenario: Dangling resolved endpoint
- **WHEN** a directly constructed relationship refers to an absent element ID
- **THEN** validation returns an invariant diagnostic rather than passing a dangling edge to projection

#### Scenario: Valid cross-workspace endpoint
- **WHEN** a Company-owned relationship refers to a local person and a Bookshop-owned container with a Bookshop-owned software-system parent
- **THEN** composition validation accepts the endpoints without requiring that they all belong to Company

#### Scenario: Forged composed ownership
- **WHEN** a directly constructed composed model gives a container a parent from another workspace or declares an absent main workspace/import target
- **THEN** validation returns semantic diagnostics without reparenting or inventing workspace records

### Requirement: Validate explicit container-view semantics
Each supported container view SHALL have a nonempty key unique within its declaring workspace, a software-system scope and an explicit selection consisting of people and containers. Explicitly selected containers SHALL be allowed to belong to another software system, including one in a directly referenced external workspace after resolution. A composed view SHALL be allowed to use an external software system as scope. The validator SHALL reject wrong-kind scopes, unsupported selected kinds and duplicate keys in one workspace; it SHALL NOT choose a default view, add wildcard members or calculate rendered membership. Equal view keys in different workspaces SHALL NOT collide.

#### Scenario: Scope is a person
- **WHEN** a resolved container view uses a person's ID as its scope
- **THEN** validation reports the invalid scope at the view's scope occurrence

#### Scenario: Include Payment containers in the Orders view
- **WHEN** an Orders-scoped container view explicitly includes containers owned by Payment
- **THEN** validation accepts those references without changing their original parent systems

#### Scenario: Duplicate view key
- **WHEN** directly constructed view definitions in one workspace share a key
- **THEN** validation reports the duplicate rather than selecting one definition arbitrarily

#### Scenario: Same key across workspaces
- **WHEN** main and external workspaces each declare a valid view named `containers`
- **THEN** validation accepts both while preserving their different workspace-qualified view identities
