## MODIFIED Requirements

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
- **WHEN** Company imports Bookshop, Bookshop imports Platform, and a directly constructed Company relationship, view scope or include targets a Platform element without Company's own Platform import
- **THEN** validation rejects each inaccessible use at its use span; adding Company's direct Platform import makes otherwise valid uses acceptable

#### Scenario: Same metadata is not duplicate ownership
- **WHEN** two workspace records have distinct source-derived identities but equal names, namespaces and local declaration IDs
- **THEN** validation accepts them if their ownership, imports and semantic rules are otherwise valid
