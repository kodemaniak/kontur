# Architecture Model

## Purpose

Define a renderer-independent, typed semantic model for architecture elements, relationships, identities, and view definitions.

## Requirements

### Requirement: Independent typed architecture model
The model module SHALL own `Workspace`, typed element/relationship/view identifiers, element and relationship records, view definitions and resolved-view types. Public records SHALL express people, software systems, containers, containment, names/descriptions, technologies, tags and source metadata. Relationships SHALL use typed endpoint IDs; view definitions SHALL express typed scope and included IDs. It SHALL additionally own typed opaque `WorkspaceId`, a `ComposedModel` with a distinguished main workspace, separate constituent workspaces and local resolved import bindings, and resolved composed-view records exposing workspace membership. Each composed workspace SHALL retain its display name, optional namespace metadata and owned declarations/views; each composed element, relationship and view SHALL have an unambiguous declaring workspace. Resolved bindings SHALL contain aliases and typed workspace targets, never unresolved paths or syntax nodes. Model types SHALL depend only on shared source metadata, not on parser syntax, path interpretation, host I/O, diagnostic formatting, serialization DTOs, Mermaid or layout engines.

#### Scenario: Model constructed without DSL
- **WHEN** a test or future input adapter constructs model records directly
- **THEN** it can express the same workspace and view definitions without a parser AST, filesystem or CLI/renderer dependency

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
- **WHEN** two distinct sources declare the same local `orders` identifier
- **THEN** their architectural IDs are distinct source-key-qualified IDs, independent of aliases, names or namespaces

### Requirement: Semantics and view selection remain separate
The complete model SHALL retain all declared elements and relationships independently of view membership. A database SHALL be represented as a container with a `Database` tag, not a distinct semantic kind. Geometry, Mermaid text and renderer-specific node IDs SHALL NOT be stored as architecture identity or semantic model data. Source metadata SHALL survive syntax-to-model conversion.

#### Scenario: Element excluded from the explicit view
- **WHEN** an element is removed from an include list but not from the model declarations
- **THEN** the model still contains it and its relationships with the same IDs even though projection may omit them

#### Scenario: Database metadata preserved
- **WHEN** a tagged database container is resolved
- **THEN** its domain kind is container and its tags/technology/source remain available to a renderer-independent caller

### Requirement: Model intended Kontur architecture concepts and claims
The renderer-independent model SHALL express every architecture element, relationship, metadata field, responsibility, deployment construct, API/topic, platform/capability/environment, view definition and source-attributed assertion supported by the documented Kontur DSL. It SHALL represent consumer-owned software-system correlations and claim provenance as explicit typed records while preserving each source workspace's original identity and source location. Existing opaque source-key-derived identities SHALL remain unchanged; a correlation SHALL add its own consumer-qualified identity rather than replace member identities. The model SHALL not store view geometry, Mermaid syntax, DSL AST nodes, filesystem operations or host/transport DTOs.

#### Scenario: Construct intended concepts without parsing
- **WHEN** a caller directly constructs a model containing an API, platform capability, deployment node, source-attributed claim and identity correlation
- **THEN** it can express those facts through owned typed model records without parser or renderer dependencies

#### Scenario: Preserve source claims under correlation
- **WHEN** two imported elements are correlated by their consumer
- **THEN** both source declarations and source-attributed claims remain independently inspectable in the model

#### Scenario: Keep views renderer independent
- **WHEN** the model stores all eight supported view definitions
- **THEN** those definitions contain semantic selection/parameter data but no Mermaid text or diagram coordinates
