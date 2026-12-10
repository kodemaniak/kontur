## ADDED Requirements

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
