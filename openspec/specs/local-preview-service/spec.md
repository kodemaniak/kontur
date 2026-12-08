# Local Preview Service

## Purpose

Specify the bounded, versioned CLI stdio service for compiling complete in-memory DSL snapshots using the shared Rust core.

## Requirements

### Requirement: In-memory document service boundary
The bundled `kontur preview-service` SHALL accept an entry URI, revision, complete open-document text snapshots, allowed roots and optional explicit view selection/parameters. The native host SHALL reuse the loader and shared resolve/validate/correlate/reconcile/project orchestration, with buffers overriding reachable existing files and disk otherwise. It SHALL return ordered main-workspace view descriptors, parameter choices, selected key/parameters, a typed projection with claim summaries or diagnostics, and dependency/source metadata. Null selection SHALL choose the first declared main view; an explicit absent/invalid selection SHALL return diagnostics, not silently choose another. Imported view declarations SHALL not be selected. The service SHALL NOT save files, render Mermaid or duplicate semantic rules. Filesystem/DTO/process concerns SHALL stay in the host, not the core. Existing explicit-key container CLI and single-view text compilation callers SHALL remain supported through their documented entry points.

#### Scenario: Buffer differs from saved file
- **WHEN** a request contains an imported container name different from its saved file
- **THEN** the result reflects the supplied text, leaves disk unchanged and preserves source-derived identity

#### Scenario: Entry must exist
- **WHEN** a request supplies valid text for an entry URI whose file does not exist
- **THEN** the service returns a recoverable load diagnostic rather than inventing a canonical identity

#### Scenario: Only the main view is selected
- **WHEN** the main workspace declares several views and imports workspaces with additional views
- **THEN** descriptors/default/explicit selection use only the main workspace's views in declaration order

#### Scenario: Conflicts remain successful compilation data
- **WHEN** compatible correlated systems make contradictory descriptions
- **THEN** the service returns a current projection with all claim variants rather than a source error or winning description

### Requirement: Versioned correlated JSON-line contract
The service SHALL use exact envelope version 3 and expanded result schema 5, shipped atomically with the extension; version-2 service compatibility SHALL NOT be required. Requests SHALL contain `schemaVersion`, positive JavaScript-safe `revision`, local `entryUri`, unique `{documentUri,text}` snapshots in `documents`, `allowedRoots`, and `selection` (null or `{viewKey, parameters}`). Parameter keys/values SHALL be checked against the selected view contract. Responses SHALL contain matching `schemaVersion`, `revision`, `entryUri`, `result` and `dependencies`. Schema-5 results SHALL discriminate success/error: success contains view descriptors, selected tuple, checked projection and claim/correlation evidence; error contains diagnostics and no successful projection. Dependencies SHALL preserve `documentUri`, `state` (`loaded`, `missing`, `unreadable`) and nullable `sourceId`. Composed metadata SHALL preserve main workspace, workspace membership, canonical source mappings and direct-import alias records in declaration order. Unknown fields/versions, nonlocal/query/fragment URIs, invalid identities, absent endpoints, malformed claim evidence or correlation members SHALL be rejected. Stdout SHALL remain protocol-only, sequential responses SHALL be flushed and locations SHALL retain one-based Unicode-scalar coordinates. TypeScript SHALL validate exact DTO shapes against real Rust fixtures before rendering/restoring state, without repairing data. Legacy CLI result schemas 1/4 SHALL remain for existing explicit container selections without correlation; expanded selections SHALL use schema 5. Unsupported old persisted preview states SHALL be discarded safely and recompiled.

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
- **WHEN** an old envelope or unsupported nested result version reaches the new service/consumer
- **THEN** it is rejected clearly rather than interpreted as an expanded valid result

### Requirement: Compilation failures are recoverable results
Syntax, unsupported-feature, reference, semantic, main-view selection, path-permission and file-load failures SHALL return error results with diagnostics and discovered dependency/source metadata, without a partial view. A failed request SHALL NOT terminate the service or return a prior success as current. Metadata SHALL include permitted missing targets and loaded invalid sources so the extension can recover on creation/correction. Subsequent valid requests SHALL be processed normally.

#### Scenario: Valid, invalid and corrected snapshots
- **WHEN** one running service receives valid sources, an invalid imported buffer and its correction
- **THEN** it returns success, a source-located error without a view, and success without restarting

#### Scenario: Missing dependency is later supplied on disk
- **WHEN** a first request reaches a permitted missing target and a later request follows its creation
- **THEN** the first response contains the missing target and no view, and the second can compile successfully

### Requirement: Bounded protocol failure and stream lifecycle
Encoded version-3 request/response frames SHALL retain the 128 MiB limit during accumulation/serialization, including expanded evidence and projections. Documents SHALL retain limits of 128 snapshots, 5 MiB UTF-8 each and 20 MiB aggregate; URIs SHALL remain limited to 16 KiB, roots to 128, dependency records to 256, with existing reachable-source limits independently enforced. No evidence or snapshot SHALL be silently discarded to fit limits. Invalid JSON, unsupported fields/versions, invalid values, oversized or truncated frames SHALL cause concise stderr diagnostics and nonzero exit without fabricated success. Clean EOF between complete frames SHALL terminate successfully. Operational output SHALL not contain document text. The extension SHALL reject malformed, oversized, unexpected or uncorrelated output rather than repair it.

#### Scenario: Valid encoded text exceeds the old frame budget
- **WHEN** a request within source/count limits encodes beyond 5 MiB through JSON escaping
- **THEN** version 3 accepts it within the 128 MiB frame bound

#### Scenario: Invalid protocol cannot become a diagram
- **WHEN** invalid JSON, an unsupported version or an oversized frame is received
- **THEN** the service exits nonzero with an operational reason and emits no successful view for that frame

#### Scenario: Clean shutdown and truncated input differ
- **WHEN** stdin closes between complete exchanges or within a nonempty unterminated frame
- **THEN** the former terminates successfully and the latter fails the protocol

#### Scenario: Invalid service output is rejected
- **WHEN** the extension receives a response whose revision/URI does not match its in-flight request, whose alias record references an absent workspace, or whose result has an invalid shape or absent relationship endpoint
- **THEN** it reports a transport failure and does not accept a new diagram

### Requirement: Selection errors retain available choices
When discovery succeeds but explicit view/parameter selection fails, the service SHALL return the requested tuple, current ordered view descriptors/parameter choices and diagnostics without a successful projection or automatic fallback. Every success SHALL identify its selected tuple so the host can match it to the request. Discovery/load/parse failure SHALL not fabricate descriptors. Results SHALL retain the existing request revision and entry correlation. Core view lookup failure SHALL not be conflated with a malformed protocol frame; an obsolete but syntactically valid key/parameter tuple SHALL produce a recoverable selection error, not terminate the service.

#### Scenario: Recover after a selected view is removed
- **WHEN** a source edit removes the selected key but the remaining model/view descriptors are valid
- **THEN** the error result supplies current choices for explicit reselection and no substituted successful view
