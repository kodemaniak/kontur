## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Enforce containment and resolved-reference invariants
Every container SHALL have exactly one software-system or platform parent in its declaring workspace; components SHALL have container parents; capabilities/platform environments SHALL have platform parents; API topics SHALL have API parents; deployment nodes/instances SHALL follow the documented Playground hierarchy. Root people, organizations, teams, actors, business processes and systems/platforms SHALL NOT acquire container parents. All relationship endpoints, view references, instance definitions and correlation members SHALL exist and have their documented kind. Composed lookups SHALL enforce local/direct-import visibility; loading a transitive dependency alone SHALL NOT grant access. Workspace IDs SHALL be nonempty, delimiter-safe and unique; architectural IDs SHALL agree with their owner and explicit local identifier. Main/import targets SHALL exist and aliases SHALL be unique per importer. Duplicate names/namespaces SHALL NOT be rejected. Cross-workspace containment SHALL NOT be permitted; a projected logical boundary SHALL NOT change source parentage. Validation SHALL use only model/shared source/diagnostic types without path interpretation, I/O, symbolic resolution or mutation. Violations SHALL produce deterministic source-associated diagnostics, including both locations for duplicate workspace identities, before ambiguous lookup is used.

#### Scenario: Invalid parent kind
- **WHEN** a directly constructed container names a person as its parent
- **THEN** validation reports the incorrect parent kind and preserves the input unchanged

#### Scenario: Dangling resolved endpoint
- **WHEN** a relationship refers to an absent element ID
- **THEN** validation returns an invariant diagnostic rather than passing a dangling edge to projection

#### Scenario: Valid cross-workspace endpoint
- **WHEN** a Company-owned relationship refers to a local person and directly imported Bookshop container
- **THEN** validation accepts the endpoints while retaining their original owners and parents

#### Scenario: Forged composed ownership
- **WHEN** a container is parented across workspace boundaries or main/import targets are absent
- **THEN** validation returns diagnostics without reparenting or inventing records

#### Scenario: Duplicate resolved workspace identities
- **WHEN** two workspace records have the same WorkspaceId
- **THEN** validation rejects them with both source locations regardless of names or namespaces

#### Scenario: Transitive target is not directly visible
- **WHEN** Company references Platform through Bookshop without directly importing Platform
- **THEN** validation rejects the use until Company adds a direct import

#### Scenario: Same metadata is not duplicate ownership
- **WHEN** distinct source identities share names, namespaces and local declaration IDs
- **THEN** they remain valid distinct declarations if other invariants hold

### Requirement: Validate explicit container-view semantics
Each view SHALL have a nonempty key unique in its declaring workspace. Explicit container views SHALL retain their software-system scope and exact people/container includes, while documented automatic/wildcard views SHALL permit Playground baseline selection and type-specific scopes/parameters. Container views SHALL additionally accept APIs and actors where the Playground baseline requires them; platform scopes and consumer logical-system scopes SHALL be supported where kind-compatible. Invalid scopes, unknown parameters/references and duplicate local keys SHALL be rejected. Equal keys across workspaces SHALL NOT collide. The validator SHALL NOT choose a view, expand wildcards or calculate rendered membership.

#### Scenario: Scope is a person
- **WHEN** a container view uses a person's ID as scope
- **THEN** validation reports the invalid scope at its occurrence

#### Scenario: Include Payment containers in the Orders view
- **WHEN** an explicit Orders view includes Payment containers
- **THEN** validation accepts them without changing original parents

#### Scenario: Duplicate view key
- **WHEN** two views in one workspace share a key
- **THEN** validation reports the duplicate instead of selecting arbitrarily
