## MODIFIED Requirements

### Requirement: Versioned correlated JSON-line contract
Each request SHALL be a newline-terminated UTF-8 JSON object with exactly `schemaVersion: 2`, positive JavaScript-safe integer `revision`, local file `entryUri`, `documents` containing unique `{documentUri, text}` snapshots and `allowedRoots` containing local directory file URIs. Query/fragment and nonlocal URI forms SHALL be rejected. Each response SHALL contain exactly `schemaVersion: 2`, matching `revision` and `entryUri`, `result` and `dependencies`. Result SHALL be a checked legacy schema-1 or composed schema-4 success/error; dependency entries SHALL contain `documentUri`, `state` (`loaded`, `missing`, `unreadable`) and nullable `sourceId`, with loaded sources mapped to canonical file URIs. Composed schema-4 successes SHALL include the main workspace's direct import records, each containing a canonical target `workspaceId` and its `alias`, in declaration order. The service SHALL process requests sequentially, flush responses and reserve stdout for protocol data. TypeScript SHALL validate exact shapes, correlation, result invariants, import aliases, workspace references and dependency/source mappings. Locations SHALL retain one-based Unicode-scalar coordinates. Unsupported envelope or nested result versions SHALL fail clearly; version-1 service compatibility SHALL NOT be required.

#### Scenario: Chunked transport and multiline source
- **WHEN** two valid requests containing multiline Unicode DSL arrive in split or combined pipe chunks
- **THEN** the service emits two complete correlated JSON-line responses without mistaking source newlines or UTF-8 byte fragments for frame boundaries

#### Scenario: Rust result reaches the TypeScript consumer
- **WHEN** the actual service compiles the Company/Bookshop example
- **THEN** TypeScript accepts workspace ownership, stable IDs, relationships, original source locations and the entry workspace's direct aliases mapped to canonical target workspace IDs

#### Scenario: Multiple aliases preserve declaration order
- **WHEN** the entry workspace imports one target under more than one alias
- **THEN** the composed schema-4 result includes one import record per declaration in source declaration order

#### Scenario: Version mismatch is explicit
- **WHEN** an old extension sends a version-1 request or a composed schema-3 result reaches the schema-4 consumer
- **THEN** the service reports unsupported protocol version or the consumer reports an unsupported nested result version rather than treating it as a valid composition result

#### Scenario: Invalid service output is rejected
- **WHEN** the extension receives a response whose revision/URI does not match its in-flight request, whose alias record references an absent workspace, or whose result has an invalid shape or absent relationship endpoint
- **THEN** it reports a transport failure and does not accept a new diagram
