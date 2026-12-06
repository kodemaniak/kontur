## MODIFIED Requirements

### Requirement: Independent typed architecture model
The model module SHALL own `Workspace`, typed element/relationship/view identifiers, element and relationship records, view definitions and resolved-view types. Public records SHALL express people, software systems, containers, containment, names/descriptions, technologies, tags and source metadata. Relationships SHALL use typed endpoint IDs; view definitions SHALL express typed scope and included IDs. It SHALL additionally own typed `WorkspaceId`, a `ComposedModel` with a distinguished main workspace, separate constituent workspaces and local resolved import bindings, and resolved composed-view records exposing workspace membership. Each namespaced workspace SHALL retain its name, namespace and owned declarations/views; each composed element, relationship and view SHALL have an unambiguous declaring workspace. Resolved bindings SHALL contain aliases and typed workspace targets, not source paths or syntax nodes. Model types SHALL depend only on shared source metadata, not on parser syntax, diagnostic formatting, serialization DTOs, host I/O, Mermaid or layout engines.

#### Scenario: Model constructed without DSL
- **WHEN** a test or future input adapter constructs model records directly
- **THEN** it can express the same workspace and view definitions without a parser AST or CLI/renderer dependency

#### Scenario: Cross-workspace relationship ownership
- **WHEN** Company declares a relationship from its local customer to Bookshop's Orders container
- **THEN** the semantic model preserves Company as the relationship owner and distinct workspace owners for both endpoints without moving the external container

### Requirement: Stable explicit identities
Unnamespaced single-file element and relationship identity values SHALL retain their explicit DSL identifiers. Namespaced identity values SHALL derive only from workspace namespace and explicit declaration identifier, encoded as `<namespace>/<local-id>`, rather than aliases, source paths, display text, declaration index, byte offsets or random generation. Namespaced view identity SHALL be the pair of workspace ID and explicit local view key. Display-text changes, alias renames with their uses, source relocation, whitespace/comments, import reordering and reordering independent declarations SHALL retain architectural identities and relationship endpoints. Renaming a namespace or declaration identifier SHALL change its architectural identity and that limit SHALL be documented. `SourceId` and declaration locations SHALL remain independent from architectural identity.

#### Scenario: Rename display text and insert comments
- **WHEN** an otherwise unchanged workspace changes an element name or relationship label and inserts comments before it
- **THEN** recompilation produces the same element/relationship IDs and endpoints while updating display metadata and source positions

#### Scenario: Parallel relationships
- **WHEN** two named relationships connect the same pair of elements
- **THEN** they remain distinct model relationships with their own IDs, labels and source ranges

#### Scenario: Rename alias and relocate checkout
- **WHEN** `bs` and all of its uses are renamed to `books` and the same namespaced sources are moved to another permitted directory
- **THEN** workspace/element/relationship identities and endpoints remain unchanged while source locations reflect the relocated files

#### Scenario: Equal local identifiers in different workspaces
- **WHEN** `acme.company` and `acme.bookshop` both declare `orders`
- **THEN** their qualified element identities remain distinct without incorporating local import aliases
