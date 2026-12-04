## MODIFIED Requirements

### Requirement: Independent typed architecture model
The model module SHALL own `Workspace`, typed element/relationship/view identifiers, element and relationship records, view definitions and resolved-view types. Public records SHALL express people, software systems, containers, containment, names/descriptions, technologies, tags and source metadata. Relationships SHALL use typed endpoint IDs; view definitions SHALL express typed scope and included IDs. It SHALL additionally own typed opaque `WorkspaceId`, a `ComposedModel` with a distinguished main workspace, separate constituent workspaces and local resolved import bindings, and resolved composed-view records exposing workspace membership. Each composed workspace SHALL retain its display name, optional namespace metadata and owned declarations/views; each composed element, relationship and view SHALL have an unambiguous declaring workspace. Resolved bindings SHALL contain aliases and typed workspace targets, never unresolved paths or syntax nodes. Model types SHALL depend only on shared source metadata, not on parser syntax, path interpretation, host I/O, diagnostic formatting, serialization DTOs, Mermaid or layout engines.

#### Scenario: Model constructed without DSL
- **WHEN** a test or future input adapter constructs model records directly with opaque workspace identities
- **THEN** it can express the same workspace and view definitions without a parser AST, filesystem or CLI/renderer dependency

#### Scenario: Cross-workspace relationship ownership
- **WHEN** Company declares a relationship from its local customer to Bookshop's Orders container
- **THEN** the semantic model preserves Company as the relationship owner and distinct workspace owners for both endpoints without moving the external container

### Requirement: Stable explicit identities
Unnamespaced single-file element and relationship identity values SHALL retain their explicit DSL identifiers. For compositions, `WorkspaceId` SHALL be the supplied source key; architectural element/relationship identities SHALL be `<workspace-key>#<local-id>` using the existing flat explicit declaration identifiers. Composed view identity SHALL be the pair of workspace ID and local view key. Namespaces, display names, local import aliases, declaration indices, byte offsets and random generation SHALL NOT determine composed identity. Display-text changes, namespace edits, alias renames with their uses, whitespace/comments, import reordering and reordering independent declarations SHALL retain architectural identities and relationship endpoints. Renaming a declaration identifier or changing its canonical entry-relative source path SHALL change its identity. Moving a complete checkout without changing canonical relative source layout SHALL preserve identities. Original declaration locations SHALL remain independently available through shared source metadata.

#### Scenario: Rename display text and insert comments
- **WHEN** an otherwise unchanged workspace changes an element name or relationship label and inserts comments before it
- **THEN** recompilation produces the same element/relationship IDs and endpoints while updating display metadata and source positions

#### Scenario: Parallel relationships
- **WHEN** two named relationships connect the same pair of elements
- **THEN** they remain distinct model relationships with their own IDs, labels and source ranges

#### Scenario: Rename alias and relocate checkout
- **WHEN** `bs` and its uses are renamed to `books` and the whole checkout moves with unchanged relative layout
- **THEN** workspace/element/relationship identities and endpoints remain unchanged while source filenames reflect the relocated files

#### Scenario: Equal local identifiers in different workspaces
- **WHEN** `../books/a.dsl` and `../books/b.dsl` declare the same namespace and local `orders` identifier
- **THEN** their architectural IDs are `../books/a.dsl#orders` and `../books/b.dsl#orders`, independent of the aliases used to reach them

#### Scenario: Rename namespace or move one source
- **WHEN** a namespace changes without a source-path change
- **THEN** identity remains unchanged; moving that source to another canonical entry-relative path instead changes its workspace and architectural IDs
