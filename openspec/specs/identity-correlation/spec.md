# Identity Correlation

## Purpose

Specify explicit, consumer-owned identity assertions across directly imported architecture workspaces without merging source records.

## Requirements

### Requirement: Consumer-owned explicit identity correlation
The core SHALL expose a pure `correlate` operation from resolved, validated model assertions to `Result<CorrelationIndex, Vec<Diagnostic>>`, depending only on model and shared source/diagnostic types. A named assertion SHALL belong to the consuming workspace and contain at least two distinct directly imported software systems. Initially other kinds, local members, nested correlation targets, repeated members and overlapping groups SHALL be rejected with source-located diagnostics. `system` and `softwareSystem` syntax aliases SHALL denote the same compatible kind; platforms SHALL remain distinct and unsupported for correlation. The group identifier SHALL be unique in the consumer's declaration namespace and its logical identity SHALL be `<consumer-source-key>#<identifier>`. The operation SHALL preserve assertion/member spans and original workspace identities, declarations and parentage. Matching names SHALL NOT correlate elements; there SHALL be no implicit transitive closure or child correlation. Groups SHALL affect only the declaring consumer, not be inherited through imports. Failure SHALL return no successful partial index and SHALL NOT mutate the model or perform I/O.

#### Scenario: Correlate independently modeled systems
- **WHEN** a consumer explicitly correlates `order-processing` from two directly imported workspaces
- **THEN** the core returns one consumer-owned correlation containing both source identities while both original declarations remain intact

#### Scenario: Similar names are not identity
- **WHEN** two imported workspaces declare elements with equal names or local identifiers but the consumer makes no correlation assertion
- **THEN** they remain distinct elements in the composed model

#### Scenario: Correlation target is inaccessible
- **WHEN** a consumer assertion references an unknown element or an element outside its permitted imports
- **THEN** compilation reports a source-located diagnostic and returns no successful partial correlation

#### Scenario: Parent correlation does not merge children
- **WHEN** two software systems are explicitly correlated but their containers are not
- **THEN** the correlation contains only the two systems and leaves every container identity distinct

#### Scenario: Incompatible members are rejected
- **WHEN** a consumer correlates a software system with a platform or container
- **THEN** validation reports both member locations and compilation returns no successful view or reconciliation

#### Scenario: Overlapping groups are rejected
- **WHEN** one consumer declares groups containing A/B and B/C
- **THEN** the repeated membership of B is diagnosed rather than implicitly merging the groups

#### Scenario: Consumer scope is not inherited
- **WHEN** another workspace imports a consumer with its own correlation assertions
- **THEN** those assertions remain owned by that consumer and do not correlate the importing workspace's identities

### Requirement: Consumer claims target a named logical system
The DSL SHALL accept `correlations { orders = sameSystem a.orders, b.orders { description "Order processing" } }` after the model and before views, with the claim block optional. Its named logical system SHALL be usable in system-compatible relationships and views in the consumer. Its block SHALL support optional name/description claims and responsibilities in ordinary system metadata syntax. Consumer claims SHALL retain consumer source evidence and SHALL NOT override imported claims. Source declarations SHALL remain separately addressable; logical identity SHALL NOT be determined by a preferred member or claim value.

#### Scenario: Consumer adds a claim
- **WHEN** a consumer names a correlation `orders` and asserts a different description from an imported member
- **THEN** its views can reference `orders` and reconciliation exposes the descriptions as equal-priority source-attributed variants
