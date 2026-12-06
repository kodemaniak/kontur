# Workspace Composition

## Purpose

Specify pure assembly of parsed source units into deterministic, separately owned workspace compositions.

## Requirements

### Requirement: Pure composition assembly boundary
The core SHALL expose a typed assembly API accepting an entry `SourceId`, parsed source units and source-import edges, returning a complete `ParsedComposition` or structured diagnostics. Each edge SHALL identify one import declaration occurrence and its target source. Source keys SHALL be nonempty and contain no literal `#`; invalid keys SHALL produce composition diagnostics. Assembly SHALL treat valid keys as opaque, own graph integrity and deterministic traversal, depend only on parser-owned syntax and shared source/diagnostic types, and perform no file/network I/O, symbolic element resolution, domain construction or projection. Missing entry/target units, duplicate source units, missing/extra/mismatched edges and unreachable supplied units SHALL fail without a successful partial composition.

#### Scenario: Assemble without a filesystem
- **WHEN** a caller supplies two parsed source units with valid opaque keys and a binding from the entry's external declaration to the other unit
- **THEN** assembly returns a main-first composition preserving both units, the import occurrence and their original source IDs

#### Scenario: Inconsistent supplied graph
- **WHEN** a supplied import edge has no matching declaration or a declaration has no supplied target edge
- **THEN** assembly returns a composition diagnostic rather than discarding or guessing the binding

#### Scenario: Invalid source key
- **WHEN** a supplied source key is empty or contains literal `#`
- **THEN** assembly reports a composition diagnostic instead of allowing ambiguous composed IDs

### Requirement: Independent named workspace membership
Each unit in a composed graph SHALL contain a complete workspace; its namespace SHALL be optional metadata, not a global identity or uniqueness constraint. The entry SHALL be distinguished as main, and imported units SHALL remain separate workspaces rather than being textually inserted or merged. One source reached through several imports SHALL contribute one workspace. Distinct source keys SHALL remain separate even if workspace names, namespaces, local identifiers or contents match. Duplicate aliases and aliases colliding with local element/relationship identifiers SHALL fail at their declarations with related locations. Distinct aliases targeting the same source SHALL be permitted. Composition SHALL NOT reconcile declarations from distinct sources or infer equality from DSL metadata.

#### Scenario: Diamond dependency
- **WHEN** two imported workspaces both import the same source ID
- **THEN** the source contributes one workspace while both workspace-local import bindings remain available

#### Scenario: Namespace collision is harmless
- **WHEN** two distinct sources declare the same namespace and workspace display name
- **THEN** composition accepts both as separate workspaces without changing their source keys or choosing a namespace winner

#### Scenario: External target has no namespace
- **WHEN** a valid complete imported workspace omits its namespace
- **THEN** composition accepts it and uses its supplied source key for identity; a model fragment still fails syntax validation

#### Scenario: Alias collides with a local declaration
- **WHEN** a workspace declares `bs` as both an import alias and a local element identifier
- **THEN** composition reports both occurrences rather than making lookup order-dependent

#### Scenario: Repeated alias and repeated target
- **WHEN** two imports use the same local alias
- **THEN** composition rejects the duplicate alias even if both targets are the same; two distinct local aliases for that target remain valid

### Requirement: Cycle rejection and deterministic dependency order
Composition SHALL reject direct and indirect dependency cycles with a primary import span and related import locations describing the cycle. Active ancestors SHALL be checked before completed-source deduplication. Constituent ordering SHALL be main-first depth-first traversal of imports in declaration order, independent of supplied map/unit insertion order. Every participating source SHALL be processed; an invalid imported source SHALL prevent successful compilation even if the selected view does not use it.

#### Scenario: Indirect cycle
- **WHEN** A imports B, B imports C and C imports A
- **THEN** assembly reports the cyclic import chain without recursion overflow or a successful partial composition

#### Scenario: Stable ordering
- **WHEN** the same source graph is supplied with units inserted in a different collection order
- **THEN** assembly returns the same dependency ordering based on the entry and import declarations
