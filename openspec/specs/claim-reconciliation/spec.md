# Claim Reconciliation

## Purpose

Specify source-preserving comparison of claims made by explicitly correlated software systems.

## Requirements

### Requirement: Reconcile claims without discarding evidence
The core SHALL expose `reconcile(&ComposedModel, &CorrelationIndex) -> Result<ClaimSummary, Vec<Diagnostic>>` for valid software-system correlations. It SHALL depend only on model and shared source/diagnostic types. Name and description SHALL be singular text fields compared by exact parsed value; responsibilities, tags and application stages SHALL be additive. Responsibility equality SHALL use role and resolved assignee identity, without inferred person/team correlation. Equal claims SHALL retain all evidence; absent claims SHALL mean unknown, not contradiction. Distinct singular values SHALL be conflicts with all source IDs and spans. Consumer claims SHALL follow the same rules without priority over member claims. Output order SHALL follow member order then consumer claims and SHALL NOT imply precedence. Incompatible members SHALL fail validation before reconciliation; invalid supplied indices SHALL return diagnostics rather than panic. Reconciliation SHALL NOT mutate sources, choose winners, perform I/O or depend on DSL, transport or rendering. Other element-kind reconciliation SHALL be deferred.

#### Scenario: Matching claims are corroborated
- **WHEN** correlated declarations make the same claim in two imported workspaces
- **THEN** one claim summary retains both pieces of source evidence and reports agreement rather than conflict

#### Scenario: Singular claims disagree
- **WHEN** correlated software systems claim different descriptions
- **THEN** the result reports both values and their source locations as an unresolved conflict, without choosing one

#### Scenario: Additive claims complement each other
- **WHEN** correlated software systems contribute different responsibilities or application stages
- **THEN** the result retains all additive claims with their respective evidence

#### Scenario: Missing information is not a contradiction
- **WHEN** one correlated declaration omits a field asserted by another
- **THEN** the present claim remains visible and the omission is not reported as a conflicting value

#### Scenario: Structural disagreement prevents reconciliation
- **WHEN** an assertion attempts to correlate a system with a container
- **THEN** validation rejects the correlation before reconciliation and no conflict-bearing successful view is fabricated
