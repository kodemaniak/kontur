## Context

`kontur view` already uses `kontur-cli/src/loader.rs` to recursively discover complete workspaces, canonicalize importer-relative paths, enforce roots/limits and assemble a pure parsed composition. Core resolution, validation and projection preserve workspace membership and original source spans. Current identity is canonical entry-relative source-key based; namespaces are optional metadata. This change preserves that contract.

The preview service currently accepts one text-only version-1 request and performs no filesystem I/O. VSIX schedules one bound document, closes on its editor closure, validates only legacy results and maps navigation to one document. The shared browser/WASM preview still needs its existing single-text interface.

## Goals / Non-Goals

**Goals:** Reuse native loading with editor overrides; reflect unsaved dependency edits; recover after missing/invalid dependencies; preserve safe cross-file navigation, entry ownership, source identities, viewport and honest stale state. Deliver one existing container view with subtle workspace hints.

**Non-Goals:** New language concepts, `!include`, remote fetching, reconciliation, namespace-derived identity, new view types/picker, LSP, multiple sessions, never-saved source files or incremental source synchronization.

## Decisions

### 1. Native host loads; pure core interprets

Move/share the existing concrete loader inside the native host as needed; do not introduce a generic provider framework or a TypeScript DSL parser. Extend its input with a map of canonical existing paths to immutable editor snapshots. Preserve the existing disk-only `load(entry, roots)` behavior for CLI callers through a small concrete entry point/default input. Snapshot lookup happens after regular-file, canonicalization and permission checks and before reading text. Limits apply to the chosen text, not an overridden disk size. Duplicate editor URIs resolving to one path with inconsistent text fail explicitly; reject ambiguous inputs rather than choosing an order.

The loader returns its existing composition/source collection plus dependency records on success, and diagnostics/source collection/dependency records on failure. Parsing, assembly, resolution, validation and projection remain core responsibilities, independent of paths and transport. The host chooses only the main workspace's sole declared container-view key and invokes the shared composed compilation path; it does not reproduce view membership or semantic checks. If selection requires a new helper, keep that small policy in the core facade and cover it separately.

Alternative rejected: collecting a graph in TypeScript would duplicate import discovery, canonicalization and policy; a source-request callback protocol adds unnecessary synchronization complexity.

```mermaid
sequenceDiagram
    participant E as Extension
    participant S as Native service / loader
    participant F as Filesystem
    participant C as Rust core
    E->>S: Entry URI, revision, editor snapshots, allowed roots
    S->>F: Canonicalize entry and check permissions
    Note over S: Use entry editor text
    S->>C: Parse entry
    C-->>S: Workspace and external declarations
    S->>F: Resolve/check each importer-relative target
    Note over S: Prefer editor snapshot; otherwise bounded disk read
    S->>C: Parse dependencies; assemble; compile sole main view
    C-->>S: Composed view or diagnostics
    S-->>E: Correlated result and dependency/source metadata, also on failure
```

### 2. A self-contained version-2 service protocol

Request fields are exactly `schemaVersion: 2`, positive safe-integer `revision`, `entryUri`, `documents` (unique `{ documentUri, text }` snapshots) and `allowedRoots` (local directory file URIs). The entry must have a supplied snapshot on initial open; after closing its editor it can be read from disk. Every request is independent and can contain zero snapshots. All URIs must represent local file paths without query/fragment; the native adapter converts URI/path forms explicitly, not by stripping prefixes. Canonicalization and permission checks still govern sources actually consumed.

Response fields are exactly `schemaVersion: 2`, matching `revision` and `entryUri`, `result` and `dependencies`. `result` preserves checked legacy schema-1 or composed schema-3 results; the envelope version is distinct from the result schema version. Dependency entries identify a local `documentUri`, a `state` (`loaded`, `missing` or `unreadable`) and nullable `sourceId`; loaded entries map core source IDs to canonical file URIs. Return entry and discovered reachable targets even when compilation fails. Never infer navigable sources from dependency paths alone: navigation also requires a current valid result and a loaded source mapping.

Use a 128 MiB encoded JSON-line limit for version-2 requests/responses, checked during accumulation and serialization. Bound supplied snapshot text separately to 5 MiB each, 20 MiB aggregate and 128 documents; bound URI lengths to 16 KiB, roots to 128 and dependency records to 256. The frame budget accommodates worst-case JSON escaping of 20 MiB text, while the existing reachable-source limits remain enforced. Oversized snapshot collections fail explicitly, without silently dropping buffers or using stale disk text. Transport violations terminate the service; source/load/selection failures are ordinary recoverable results. Retain the deadline, bounded stderr, sequential processing and stdout-only protocol contract. Do not log source text.

The bundled extension and service migrate together; no version-1 service compatibility layer is required. Native CLI result contracts and browser/WASM single-text entry points remain compatible. Shared TypeScript result validators accept and validate both result variants without discarding workspace ownership.

### 3. Entry-bound sessions with revision-correct snapshots

Retain one session/process and the existing debounce, one-in-flight request and latest-pending policy. Capture all open supported local source documents as immutable text at dispatch, so new imports can find unsaved dependency contents. Only relevant document changes schedule work; unrelated snapshots are not automatically parsed or loaded. While the dependency graph is unknown or changing, conservatively invalidate on supported open-document changes until discovery settles, preventing a newly introduced dependency's edit from escaping revision tracking. Record editor versions for captured documents and reject results if any relevant consumed buffer changed after capture. Avoid an asynchronous snapshot-collection gap by copying text synchronously before dispatch.

The entry URI stays fixed through editor focus changes and source navigation. Editor closure does not dispose the session: queue a fresh revision using any remaining buffers and disk fallback. Explicit Open Preview on another supported entry replaces it. Closing the panel or deactivating the extension terminates it and disposes watchers. Initial preview open accepts existing local `.dsl` and `.kontur` files.

### 4. Dependency watchers recover failures without granting permissions

Allowed roots are the canonical entry parent plus trusted local VS Code workspace folders. A sibling outside them requires adding its checkout as a workspace folder; no import-driven root expansion or new permission UI. Workspace folder changes recompile with updated roots and immediately invalidate old output/mappings. Existing unsupported Restricted Mode remains enforced.

Track loaded targets and attempted permitted missing/unreadable targets, including on failure. For missing paths, validate the nearest existing canonical ancestor against roots before returning watchable metadata; do not read outside roots. Watch the nearest suitable existing parent for creation when intermediate directories are absent, filtering events to the target chain. A denied target is diagnosed, not watched outside permitted roots. Permission checks run again when it appears, including symlink checks.

Install candidate watchers before removing old ones and queue a recheck after a changed watch set is established, closing the common load-to-watch race without an endless recompilation loop. Retain last-valid dependencies alongside current discovery on failure so correction remains observable; discard obsolete watches after successful graph replacement. Filesystem events for open documents use their editor text, never replace unsaved buffers with disk. No claim of an atomic multi-file disk snapshot or race-proof hostile-filesystem sandbox is made.

### 5. Multi-file source mapping and subtle provenance

Resolve CLI canonical source filenames through the response's loaded-source mapping to VS Code file URIs. Store item ID, source URI, range and revision; retain immutable text/version information needed to validate those ranges. Convert Unicode-scalar positions to UTF-16 against the corresponding source, not the entry document. On asynchronous document opening, recheck session/revision and source freshness before selecting. File events or edits immediately invalidate mappings. Never accept a path/range from the webview or navigate to a returned source outside the session's permitted loaded set.

Cursor selection can originate from any participating source editor. Preserve narrowest-range selection and existing person/container/system-boundary targets; relationship navigation remains deferred.

Validate workspace tables and per-item ownership before rendering composed results. The shared presenter uses `workspaceId != mainWorkspaceId` for a small external-workspace badge/hint with an accessible text label naming the workspace, never additional workspace boxes. Names remain escaped inert text. Preserve workspace metadata through webview restoration, keep viewport behavior unchanged and keep persisted invalid/stale diagrams non-navigable. Legacy results remain visually unchanged.

## Risks / Trade-offs

- [Larger bounded frames and full recompiles] → Keep explicit text/count/frame limits, coalesce requests and start without caches; disclose limits rather than silently ignoring edits.
- [Filesystem can change during compilation] → Watch/recheck dependencies, invalidate revisions on events and verify freshness before navigation; do not claim atomic disk snapshots.
- [Missing paths cannot be fully canonicalized] → Check existing canonical ancestors, watch only permitted chains and repeat full checks on creation.
- [Core IDs are entry-relative paths] → Preserve current behavior; reopening an imported file as the main entry can change IDs and starts a distinct presentation session.
- [A malformed file hides undiscovered imports] → Report all targets discovered so far; fixing that file triggers fresh parsing and discovery. Do not guess dependencies from invalid text.
- [Refactoring native loader could affect WASM builds] → Keep filesystem adapter code out of the WASM compilation closure and preserve existing WASM/native parity tests.

## Migration Plan

Implement test-first from loader through protocol, scheduler, navigation and presenter. Update bundled service and consumers in the same change; update tests/docs and regenerate package assets using existing scripts. No source migration, source mutation or new dependency is required. Existing CLI and browser/WASM contracts remain valid. Rollback consists of restoring the prior packaged extension/service pair; saved DSL files are untouched.

## Open Questions

No blocking product decisions remain. Concrete internal type names and watcher APIs can follow surrounding code, provided these observable contracts and bounds are preserved.
