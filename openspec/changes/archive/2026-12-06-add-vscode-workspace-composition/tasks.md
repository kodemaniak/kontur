## 1. Shared native loader: editor snapshots and recovery metadata

- [x] 1.1 Add focused failing loader tests for unsaved entry/dependency overrides, an unsaved new import, disk fallback, ignored unrelated buffers, canonical duplicate conflicts and unchanged on-disk files/identities; run and record the expected failures.
- [x] 1.2 Implement the minimum concrete snapshot input and native loader reuse, retaining disk-only CLI behavior and keeping filesystem code outside core/WASM.
- [x] 1.3 Add and run failing tests for failure dependency metadata, invalid-source location preservation, missing intermediate directories, denied/symlink targets, selected-text bounds and existing deduplication/depth limits.
- [x] 1.4 Implement bounded success/failure dependency tracking and permission-checked snapshot selection; refactor with loader and CLI regression tests green.

## 2. Version-2 native preview service and checked transport

- [x] 2.1 Write and run failing actual-service tests for entry/root/document requests, local URI conversion (spaces, Unicode and escaped delimiters), composed success, sole-main-view selection, invalid/corrected dependency buffers and missing-file recovery. Retain tests of legacy CLI and WASM contracts.
- [x] 2.2 Route native preview compilation through the shared loader and existing semantic pipeline; implement the version-2 correlated envelope, schema-1/schema-3 results and dependency mappings without duplicating core rules.
- [x] 2.3 Add and run failing protocol tests for old/unknown versions, malformed/unknown fields, duplicate/conflicting snapshots, missing entry, unsupported URIs, exact/excess bounds, encoded frames beyond 5 MiB, chunked streams, truncated input and clean EOF.
- [x] 2.4 Implement matching Rust/TypeScript bounds, strict request/result/dependency validation and explicit mismatch failures; preserve source-text-free stderr, sequential handling and bounded process behavior.
- [x] 2.5 Run Rust-to-TypeScript contract fixtures for composed ownership and source mappings, malformed ownership/endpoints and legacy browser results; refactor only with both native and consumer tests passing.

## 3. Entry-bound VSIX session and dependency scheduling

- [x] 3.1 Write and run failing unit tests for `.dsl`/`.kontur` entries, stable entry ownership across focus/navigation/tab closure, immutable multi-document snapshots, new-import discovery races, superseded results, debounce/coalescing and unrelated-document filtering.
- [x] 3.2 Adapt the existing session/process client and extension event handlers to version-2 snapshots, composition revisions and editor-version freshness checks, retaining one process/in-flight request and latest pending work.
- [x] 3.3 Add and run failing tests for trusted folder roots, root removal/addition, dependency disk changes/deletion/recreation, missing ancestor creation, buffer precedence, watcher installation races and disposal.
- [x] 3.4 Implement bounded dependency watcher replacement/rechecks and failure recovery without TypeScript import parsing or automatic permission expansion; refactor with scheduler/process/lifecycle tests green.

## 4. Cross-file source navigation

- [x] 4.1 Add and run failing tests for external declarations, canonical path-to-URI mapping, supplementary Unicode/CRLF positions, narrowest-range highlighting, unrelated editors, invalid mappings and revision/session changes during asynchronous navigation.
- [x] 4.2 Implement current-result multi-file source maps and freshness-checked navigation/highlighting, retaining ID/revision-only webview messages and disabling stale mappings. Run existing click/keyboard/pan/security regressions, then refactor.

## 5. Shared presentation and external-workspace hints

- [x] 5.1 Add and run failing presenter/browser tests for composed result acceptance, accessible external-workspace hints, hostile workspace labels, absence of workspace boxes and unchanged legacy rendering.
- [x] 5.2 Extend the shared checked presentation path with subtle ownership-based hints while preserving all supplied identities, boundaries and relationships; do not infer semantic membership.
- [x] 5.3 Add and run failing tests for composed pending/error/recovery, superseded rendering and webview restoration with preserved provenance/viewport and disabled stale navigation; minimally update persistence/validation and refactor with tests green.

## 6. Installed VSIX acceptance, documentation and verification

- [x] 6.1 Add and run an initially failing installed-VSIX Company/Bookshop test using trusted sibling workspace folders: open main preview, navigate externally, edit without saving, verify disk unchanged, close editors, introduce/fix invalid source, delete/recreate an import and preserve the viewport. Cover missing-file creation without an entry edit.
- [x] 6.2 Complete integration wiring until acceptance and existing installed-VSIX/package/security checks pass. Preserve packaged offline Linux x64 operation and generated third-party notices; do not commit generated binaries/assets/caches.
- [x] 6.3 Update `docs/core-api.md`, `docs/dsl-subset.md`, READMEs and `AGENTS.md` status to describe the loader boundary, protocol/result versions, limits, allowed roots, entry ownership, dependency recovery, navigation, supported extensions and deferred features.
- [x] 6.4 Run `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo test --locked --workspace` from the repository root.
- [x] 6.5 Run `npm run verify` from `apps/preview`; run `npm run typecheck`, `npm run test:unit` and `npm run test:vsix` from `apps/vscode` (including package-content checks).
- [x] 6.6 Run `npm test`, `npm run build`, `npm run check:artifact` and `node tests/wasm-parity.mjs` from `apps/playground` to verify shared browser/WASM and distribution compatibility.
- [x] 6.7 Run `openspec validate add-vscode-workspace-composition --strict` and `git diff --check`; report observed red/green cycles, checks that could not run and remaining filesystem/identity limits before declaring implementation complete.
