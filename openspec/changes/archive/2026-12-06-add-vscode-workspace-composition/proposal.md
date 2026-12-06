## Why

Native CLI composition already loads complete local workspaces through `!external`, but the VSIX still compiles only one text buffer. Reusing the Rust loader with editor-text overrides will bring that existing composition behavior into the IDE without duplicating path or language rules in TypeScript.

## What Changes

- Reuse the native Rust loader in `preview-service`; keep filesystem access outside `kontur-core`.
- Supply complete open-document snapshots that override disk text for reachable, existing local files, including unsaved edits introducing imports.
- **BREAKING** Replace the bundled extension/service version-1 protocol with an explicitly versioned composition protocol. Return dependency/source mappings on success and recoverable failures, including permitted missing targets.
- Bind one preview to its entry URI rather than the lifetime of an editor tab. Track dependency edits, external filesystem changes and missing-file creation.
- Allow the entry directory and trusted local VS Code workspace folders; canonicalize paths and enforce existing loader limits and symlink checks.
- Support `.dsl` and `.kontur` entry documents, the main workspace's sole container view, cross-file navigation/highlighting and subtle external-workspace hints without additional workspace boxes.
- Preserve existing stale-preview, revision correctness, viewport continuity, offline packaging and single-file behavior.

### Scope and acceptance

Open the Company/Bookshop fixture from two trusted sibling workspace folders. Company imports Bookshop; the preview renders the main workspace's sole container view. An unsaved Bookshop edit updates the view without changing disk; diagram navigation opens the correct declaration without retargeting the preview. Invalid edits or a missing dependency retain last-valid output as stale, and correction or file creation automatically recovers while preserving the viewport.

Non-goals: `!include`, Git/network loading, new DSL elements or view kinds, view picking, LSP, assertion merging, namespace/identity redesign, never-saved imported files, multiple preview sessions and incremental document-sync/caching infrastructure.

## Capabilities

### New Capabilities

None. Extend the existing loading, service, preview and navigation contracts.

### Modified Capabilities

- `local-workspace-loading`: Editor snapshot overrides and dependency/source metadata on successful and failed native loads.
- `local-preview-service`: Versioned entry/snapshot/root requests, native loading, composed results and bounded correlated responses.
- `vscode-live-preview`: Entry-bound sessions, workspace permission roots, multi-document scheduling and dependency recovery.
- `preview-source-navigation`: Safe cross-file navigation and highlighting against current compilation snapshots.
- `local-mermaid-preview`: Checked composed results and accessible, subtle workspace provenance hints in the shared presenter.

## Impact

- Rust: `crates/kontur-cli/src/{loader,main,lib,protocol}.rs`, loader/service/CLI tests; core APIs reused, with a small shared sole-main-view selection API only if needed.
- TypeScript: `apps/vscode/src/{extension,previewSession,serviceProcess,sourceMapping}.ts`, shared preview contracts, presenter/Mermaid adapter and persisted-state validation under `apps/preview/src/`.
- Tests/fixtures: native loader/service contracts, TypeScript request/result validation, browser presentation and installed-VSIX Company/Bookshop acceptance.
- Documentation: core/service contracts, supported subset, READMEs and repository status. Keep browser/WASM single-text callers and native CLI output compatible; no new runtime dependency or server.
