## Why

The Playground silently stops saving and compiling edits when browser storage fails, leaving users unaware that a refresh will lose their work. Its new Pages distribution also omits required third-party license texts, so both review findings need fixing before release.

## What Changes

- Keep editing, diagnostics, preview compilation and DSL download working when browser storage is unavailable or full.
- Show a persistent, accessible warning that edits are not saved; clear it only after a successful workspace save.
- Include required license texts, copyright/NOTICE content and source references for the actual distributed JavaScript and Rust/WASM dependencies in the Playground artifact.
- Check the built and assembled Pages artifacts for required licensing files, and add regression coverage for storage failures.
- Acceptance: a browser can open the Lab with unavailable storage, edit with a failed save, see the warning and updated diagnostics, download its current DSL, and recover saving; the published artifact contains notices for both browser bundles and the WASM binary.
- Non-goals: changing DSL semantics, migrating the JavaScript prototype to Rust, adding another storage backend, cross-tab synchronization, autosave for the Rust example page, or changing VSIX behavior.

## Capabilities

### New Capabilities

- `playground-draft-persistence`: Best-effort browser draft persistence with explicit failure reporting and uninterrupted local editing.
- `playground-distribution`: License delivery and artifact verification for the static Playground and its Rust/WASM preview.

### Modified Capabilities

None. Existing packaging requirements describe the VSIX, not the Playground.

## Impact

- Browser host: `apps/playground/src/app.js`, `apps/playground/index.html`, and its styles and browser tests.
- Distribution: `apps/playground/build.mjs`, packaging checks, `.github/workflows/pages.yml`, and related CI checks and documentation.
- Reuse the existing notice-generation approach in `apps/preview/scripts/writeNotices.mjs` and existing Rust notice sources where suitable; cover the two distinct npm lockfiles and the WASM dependency set rather than assuming they match the VSIX.
- No changes to Rust domain APIs, compiler output contracts, source identities, or user source files. No new runtime dependencies or storage service.
