## ADDED Requirements

### Requirement: Resolve expanded architecture and consumer correlation references
The resolver SHALL map documented API/topic, responsibility, deployment instance, capability, binding, view parameter and correlation member occurrences from owned parsed input to typed model references, preserving declaration/use spans and existing source-key-qualified identities. It SHALL collect declaration symbols before resolving uses, including consumer correlation names in the consumer's declaration namespace. Correlation members SHALL reference original direct-import elements, never another correlation; logical names SHALL resolve only locally for kind-compatible views and relationship endpoints. Unknown references SHALL produce deterministic located diagnostics with no partial model, not be delegated to parsing. Kind and compatibility checks SHALL belong to validation. Resolution SHALL use parser/composition/model/shared types only, without I/O, projection, claim reconciliation or implicit name/namespace identity merging.

#### Scenario: Resolve a consumer logical name
- **WHEN** a consumer declares `orders = sameSystem a.orders, b.orders` and uses `orders` as a system relationship target
- **THEN** resolution returns its consumer-qualified logical identity and original member/use spans without replacing source declarations

#### Scenario: Imported group is not an implicit identity map
- **WHEN** an imported workspace has its own correlation
- **THEN** resolution retains its owned assertion without applying that identity map to the entry consumer

#### Scenario: Unknown expanded reference
- **WHEN** a binding, deployment instance, responsibility or correlation mentions an absent target
- **THEN** resolution reports an unknown-reference diagnostic at that use without returning a successful partial model
