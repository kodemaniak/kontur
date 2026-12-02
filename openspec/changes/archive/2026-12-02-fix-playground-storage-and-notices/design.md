## Context

The Lab keeps its working sources in memory and serializes them to `localStorage` through `saveSources()`. That function throws on failed writes, including calls made before compilation and during startup. `readDraft()` catches failures, but legacy-key reads bypass it. The page promises browser persistence without exposing a failed-save state.

The Playground build emits two browser bundles from different locked npm dependency trees and a Rust/WASM library. It does not emit notices. Existing JavaScript and Rust notice scripts demonstrate how to collect license files, but are coupled to preview/VSIX paths and particular versions. The Pages workflow copies the Playground build directly into `_site/playground`.

## Goals / Non-Goals

**Goals:**
- Preserve the current editing session when storage reads or writes fail, and clearly distinguish an unsaved draft from a DSL error.
- Preserve successful restoration, current storage keys, source metadata and DSL download behavior.
- Ship auditable licensing material for the actual Playground outputs and reject incomplete artifacts before upload.
- Establish focused failing tests before each behavioral fix.

**Non-Goals:**
- No IndexedDB, server persistence, cross-tab reconciliation, background retry service, or new runtime dependency.
- No changes to parser/model/validation/view contracts, rendering semantics, VSIX behavior, or Rust-page draft persistence.

## Decisions

### Keep persistence best-effort at the browser boundary

Retain the existing in-memory sources and `saveSources()` call sites. Handle access, read and write exceptions at the storage boundary, including legacy-key reads. A failed operation must not escape into editor initialization, source selection, diagnostics or compilation. Do not clear storage or replace an unreadable stored draft merely to recover startup; if reads are blocked, run the session in memory without overwriting an unknown saved workspace.

`saveSources()` remains a synchronous host operation, not a Rust/domain API. Its observable contract is: attempt to save the current workspace; on success remove the unsaved warning; on failure leave the in-memory workspace intact, show the warning, and return normally. Storage exceptions must not be reported as DSL diagnostics. No new transport DTO or core API is needed.

Put the warning outside editor/visualization mode panels, with an accessible live announcement and persistent visible text explaining that a refresh may lose changes and DSL download is available. Keep it visible through recompilation and mode/source changes. After an ordinary subsequent workspace save succeeds, clear it; no timer or automatic retry loop is needed.

Alternative: changing the storage backend would add migration and failure modes without fixing the missing error handling. Blocking editing on a save failure would still prevent users from inspecting and exporting their work.

### Deliver notices with the artifact, not only in the checkout

Produce `dist/LICENSE.txt` and `dist/THIRD_PARTY_NOTICES.md`. Include Kontur's MIT license and required full license/copyright/NOTICE content for dependencies distributed through both JavaScript bundles and `kontur_cli.wasm`, with locked versions and source references. For any distributed ELK code, select EPL-2.0 and provide corresponding-source instructions; do not infer ELK inclusion merely from a package being installed.

Reuse the file-discovery and locked-metadata approach in the existing notice scripts. Extract only the small shared collection functions needed to serve their existing callers and the Playground; leave host-specific output paths and dependency selection explicit. Preserve existing VSIX notice content and checks. A conservative documented dependency closure is acceptable; listing additional dependencies is safer than omitting required notices. Do not add a license-management framework or manually paste a second dependency inventory.

Collect both npm trees rather than copying the preview notice file alone: the Lab and Rust page currently use different Mermaid versions. Deduplicate identical name/version entries while retaining differing versions. Collect the locked Rust dependency closure used for the WASM build. Missing license files or unresolved metadata must fail the build with the package identity rather than silently omit it.

Alternative: esbuild's preserved license comments are insufficient because some contain only license names and URLs, not full required texts. A repository-only notice file is not part of the deployed distribution.

### Verify the files that will be published

Add a small artifact check that accepts the artifact directory and validates nonempty license/notices files and representative entries from both npm trees and the Rust closure, including actual license text. Run it on `dist` in local/CI verification and `_site/playground` before Pages upload. Test that removing or emptying a licensing file causes failure. Link the licensing material from both Playground pages so visitors can find it.

Use the existing Playwright harness for blocked storage and quota failures. Cover startup, continued compilation, warning persistence, exact DSL download and a later successful save. Keep the existing WASM/native and browser recovery checks as integration safeguards.

## Risks / Trade-offs

- Browser persistence cannot be guaranteed → make failure explicit and preserve downloadable in-memory text; do not claim crash recovery for unsaved drafts.
- Notice generators currently assume specific hosts and versions → retain existing callers' output contracts and run preview/VSIX package checks after extracting shared collection code.
- Installed dependencies can exceed bundled dependencies → document conservative coverage and use actual locked versions; do not describe the complete artifact as MIT-only.
- Browser quota varies → use deterministic storage-failure injection for regression coverage and separately exercise a real quota failure when available.

## Migration Plan

Keep storage keys and serialized workspace shape unchanged. Deploy the host fixes, notice generation and pre-upload checks together. Verify successful restoration of an existing draft before release. Rollback uses the previous static artifact and needs no data migration; it reintroduces the known storage and licensing issues, so do not roll back by deleting saved drafts or disabling the notice gate.

## Open Questions

None blocking. Confirm the distributed dependency inventory during implementation rather than hardcoding assumptions about optional renderer dependencies.
