## 1. Storage failure isolation

- [x] 1.1 Add focused Playwright regressions for blocked storage access/reads at startup, including legacy-key reads, and for quota-failed writes during editing. Assert initialization, current diagnostics, valid recovery, no uncaught storage errors and preservation of an unreadable stored draft; run the new cases and record the expected failures before implementation.
- [x] 1.2 Handle storage exceptions at the existing browser persistence boundary so startup and all save callers continue with the in-memory workspace. Do not clear stored drafts or overwrite an unreadable workspace.
- [x] 1.3 Run the new tests to green, then remove duplicate storage handling only where needed; retain the storage keys, workspace shape and existing restoration behavior.

## 2. Unsaved warning and recovery

- [x] 2.1 Before adding warning behavior, add and run failing browser assertions for a persistent accessible unsaved warning across compilation and editor/visualization/source changes, exact current Unicode DSL download after save failure, and warning clearance plus restored latest content after a later successful save.
- [x] 2.2 Add the minimal warning UI outside mode panels and connect it to persistence outcomes. Explain refresh risk and DSL download; keep storage failures separate from DSL diagnostics and clear the warning only after a successful workspace save.
- [x] 2.3 Run the warning/export/recovery cases to green and refactor without changing core or renderer contracts. Confirm normal existing-draft restoration and source metadata/selections remain intact.

## 3. License delivery

- [x] 3.1 Inspect both locked npm trees, the bundled outputs and locked Rust/WASM dependency closure. Identify required license/NOTICE files and any applicable ELK source obligations; preserve distinct versions and document conservative dependency coverage.
- [x] 3.2 Add and run failing artifact tests requiring `LICENSE.txt`, full third-party license/NOTICE content, representative coverage of both browser dependency trees and the Rust closure, and licensing links in both pages. Add a focused failure test for a dependency with unavailable license material before changing collection behavior.
- [x] 3.3 Reuse the existing notice-collection approach with only the shared collection code needed by existing hosts and the Playground. Generate complete notices and Kontur's license into `dist`, deduplicate identical name/version entries, retain differing versions, and fail with package identity on missing material; add page links.
- [x] 3.4 Run artifact/collection tests to green, then refactor with existing preview and VSIX notice content/checks preserved. Do not introduce a new runtime dependency or a generic licensing framework.

## 4. Publication gate

- [x] 4.1 Add and run failing checks proving that missing, empty or incomplete license/notices content is rejected in both a build directory and an assembled Pages directory.
- [x] 4.2 Wire the same small artifact checker into local/CI verification and the Pages workflow after assembly and before upload; verify a complete artifact passes and a damaged artifact blocks publication.
- [x] 4.3 Re-run the gate tests to green and keep one check implementation for both artifact locations.

## 5. End-to-end verification and handoff

- [x] 5.1 Update `apps/playground/README.md` with best-effort saving, warning/export recovery, licensing files and exact build/artifact-check commands; document that the Rust example page still does not persist drafts.
- [x] 5.2 From `apps/playground`, run `npm test`, `npm run build`, `node tests/wasm-parity.mjs`, and the new artifact checker. Exercise the Pages assembly commands and check `_site/playground` as well as `dist`.
- [x] 5.3 From `apps/preview`, run `npm run typecheck`, `npm test`, `npm run build`, and `KONTUR_TEST_PLAYGROUND=1 npm run test:e2e`; include the new Lab cases and the existing WASM recovery case under the Pages subpath.
- [x] 5.4 If shared notice scripts change, run the existing VSIX packaging checks from `apps/vscode`: `npm run typecheck`, `npm run test:unit`, `npm run package`, and `node scripts/checkPackage.mjs`. Review generated notices for required existing content and correct package identities.
- [x] 5.5 Run applicable repository formatting/lint checks for touched files and `git diff --check`; if Rust changes are necessary, also run `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace`. Record red-green evidence, any unrun checks and limitations; do not claim hosted Pages or installed-VSIX acceptance without running them.

## Verification evidence

- Storage isolation: all four initial browser regressions failed before the host fix (blocked startup, overwritten unreadable draft, and diagnostics stuck at the previous result); all passed afterward.
- Warning cycle: four browser cases failed on the missing warning before the UI change; all five cases then passed, including current Unicode export and full workspace restoration. Export itself was already implemented and did not need changing.
- Notice and artifact suites were written first and initially failed because their new collector/checker modules did not exist. After implementation they passed. A further collector regression failed with a missing expected exception when `license-update.mjs` was mistaken for a license; excluding code files made it pass.
- Final checks passed: 26 Playground tests; 10 preview unit tests; 21 Chromium browser tests, including both legacy keys, a real storage quota failure and the WASM recovery case; 15 extension unit tests; five landing-page tests. Preview/extension typechecks and a separate strict typecheck of the new browser test passed.
- Playground build, complete licensing comparison, WASM/native parity, preview build, VSIX build/package contract, nine changed JavaScript syntax checks, OpenSpec strict validation and `git diff --check` passed. Pages assembly was exercised in a temporary `_site/playground`; the landing page comparison and publication licensing gate passed.
- The regenerated preview notices retain prior material and additionally include DOMPurify's separately named MPL license. No dependency versions or Rust sources changed. Rust formatting/lint/unit commands were not repeated during implementation because only JavaScript, HTML, CSS, workflows and documentation changed.
- Not checked: real GitHub Pages deployment, installed-VSIX smoke acceptance, non-Chromium browsers or a screen-reader listening session. Browser storage remains best-effort; unreadable drafts are protected by keeping that session memory-only until reload, as documented.
