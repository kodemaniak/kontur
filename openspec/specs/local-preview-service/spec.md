# Local Preview Service

## Purpose

Specify the bounded, versioned CLI stdio service for compiling complete in-memory DSL snapshots using the shared Rust core.

## Requirements

### Requirement: In-memory document service boundary
The bundled `kontur preview-service` SHALL accept an entry URI, revision, complete open-document text snapshots and allowed roots. The native host SHALL reuse the local workspace loader, using supplied snapshots for reachable existing files and disk otherwise, then invoke shared core composition, resolution, validation and projection for the main workspace's sole container view. It SHALL return a resolved view or diagnostics with dependency/source metadata. The service SHALL NOT save source files, render Mermaid or duplicate semantic rules. Filesystem access, DTOs and process I/O SHALL belong to the native host; core APIs SHALL remain filesystem- and transport-independent. Existing explicit-key CLI and browser/WASM single-text callers SHALL remain compatible.

#### Scenario: Buffer differs from saved file
- **WHEN** a request contains an imported container name different from its saved file
- **THEN** the result reflects the supplied text, leaves disk unchanged and preserves source-derived identity

#### Scenario: Entry must exist
- **WHEN** a request supplies valid text for an entry URI whose file does not exist
- **THEN** the service returns a recoverable load diagnostic rather than inventing a canonical identity

#### Scenario: Only the main view is selected
- **WHEN** the main workspace imports another workspace with its own view
- **THEN** the service projects only the main workspace's sole container view and does not select or combine view declarations from dependencies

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

### Requirement: Compilation failures are recoverable results
Syntax, unsupported-feature, reference, semantic, main-view selection, path-permission and file-load failures SHALL return error results with diagnostics and discovered dependency/source metadata, without a partial view. A failed request SHALL NOT terminate the service or return a prior success as current. Metadata SHALL include permitted missing targets and loaded invalid sources so the extension can recover on creation/correction. Subsequent valid requests SHALL be processed normally.

#### Scenario: Valid, invalid and corrected snapshots
- **WHEN** one running service receives valid sources, an invalid imported buffer and its correction
- **THEN** it returns success, a source-located error without a view, and success without restarting

#### Scenario: Missing dependency is later supplied on disk
- **WHEN** a first request reaches a permitted missing target and a later request follows its creation
- **THEN** the first response contains the missing target and no view, and the second can compile successfully

### Requirement: Bounded protocol failure and stream lifecycle
Encoded version-2 request and response frames SHALL be limited to 128 MiB, enforced during accumulation and serialization. Supplied documents SHALL be bounded to 128 snapshots, 5 MiB UTF-8 text each and 20 MiB aggregate text; URIs SHALL be limited to 16 KiB, roots to 128 and dependency records to 256. Existing reachable-source loading limits SHALL remain independently enforced. Malformed JSON, unknown fields/versions, invalid values, exceeded protocol bounds or truncated frames SHALL cause concise stderr diagnostics and nonzero exit without fabricated success. No snapshot SHALL be silently discarded to fit a limit. Clean EOF between frames SHALL terminate successfully; operational output SHALL NOT contain document text. The extension SHALL reject malformed, oversized, unexpected or uncorrelated output rather than repairing it.

#### Scenario: Valid encoded text exceeds the old frame budget
- **WHEN** a request within the documented text/count limits encodes beyond 5 MiB because of multiple snapshots or JSON escaping
- **THEN** the version-2 transport accepts it within its encoded frame limit

#### Scenario: Invalid protocol cannot become a diagram
- **WHEN** invalid JSON, an unsupported version or an oversized frame is received
- **THEN** the service exits nonzero with an operational reason and emits no successful view for that frame

#### Scenario: Clean shutdown and truncated input differ
- **WHEN** stdin closes between complete exchanges or within a nonempty unterminated frame
- **THEN** the former terminates successfully and the latter fails the protocol

#### Scenario: Invalid service output is rejected
- **WHEN** the extension receives a response whose revision/URI does not match its in-flight request, whose alias record references an absent workspace, or whose result has an invalid shape or absent relationship endpoint
- **THEN** it reports a transport failure and does not accept a new diagram
