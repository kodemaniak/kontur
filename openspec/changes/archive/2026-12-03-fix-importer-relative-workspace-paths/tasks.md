## 1. Confirm baseline and caller scope

- [x] 1.1 Read both completed predecessor changes and trace loader joins, source-key generation, permission checks, fixtures and documentation; leave predecessor artifacts and canonical specs untouched with synchronization explicitly deferred.

## 2. Correct import resolution with focused regressions

- [x] 2.1 RED: Add/run loader regressions proving the same dependency is selected standalone and composed, the declaring directory wins over an entry-relative decoy, and a missing importer-relative target fails without entry-relative fallback. Observe the intended failures before implementation.
- [x] 2.2 RED: Add/run a symlinked-importer regression with different dependency locations beside its canonical target and symlink; assert canonical-parent resolution and the real declaring span on failure. (Observed loader selected entry-relative decoy.)
- [x] 2.3 GREEN: Join validated import paths against the canonical declaring file's parent with explicit host error handling. Preserve entry_root for identity/default permissions and leave host/core typed APIs unchanged.
- [x] 2.4 Refactor with tests green: update obsolete entry-root fixtures and test names; retain canonical deduplication, percent encoding, whole-tree relocation behavior, bounded reads, cycles and exact/excess resource-limit checks.

## 3. Prove CLI contracts and repair the runnable example

- [x] 3.1 RED: Add/run CLI acceptance for independent Bookshop and Company composition sharing one Platform file, including execution from another working directory, schema-3 IDs/provenance, repeated metadata, direct/transitive deduplication and denial without sufficient roots. Observe failures before moving the example or correcting acceptance fixtures. (The prior entry-root fixture failed with a missing importer-relative dependency; updated acceptance passes.)
- [x] 3.2 GREEN: Move the example Platform beside Bookshop; update Company and Bookshop imports relative to each declaring file. Keep Company's explicit Platform binding and update CLI fixtures/expected source keys together.
- [x] 3.3 RED → GREEN: Add/run any missing transitive permission, symlink escape, misleading-prefix, unsupported-source and Unicode/CRLF imported-error assertions. Confirm allowed roots do not alter path bases or expand automatically, and errors contain diagnostics without a partial view.
- [x] 3.4 Refactor with tests green: verify canonical dependency targets across entry contexts without requiring cross-context ID equality; retain schema 1, schema 3 and single-text preview/WASM contracts, including rejection of composition in single-text hosts.

## 4. Document and verify

- [x] 4.1 Update README, DSL/core API docs and example README: distinguish importer-relative resolution, entry-relative identity and explicit permission roots; document both standalone/composed commands and the breaking migration without fallback search.
- [x] 4.2 Run both documented example commands with sufficient roots and without them, plus an off-directory invocation using absolute paths; record success targets and located permission failures. (Both commands succeeded from `/tmp`; Company without Bookshop's root returned a located host error.)
- [x] 4.3 Run `openspec validate fix-importer-relative-workspace-paths --strict`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` and `git diff --check`.
- [x] 4.4 Verify packaged native-service compatibility with VS Code `npm run typecheck`, `npm run test:unit`, `npm run package`, `node scripts/checkPackage.mjs` and `npm run test:vsix`; keep unrelated visualization spikes unchanged.
- [x] 4.5 Record actual red/green observations, check outcomes and any skipped/unavailable checks with reasons. Confirm no schema/core API change, new dependency, permission expansion, network loading, VS Code composition or playground semantic change was introduced.

## Verification Notes

- Observed loader red: transitive imports selected the entry-relative decoy, missing declaring-relative targets incorrectly succeeded via fallback, and a symlinked importer selected the entry-relative decoy. All focused loader regressions pass after joining imports against the canonical declaring file's parent.
- The pre-correction CLI fixture failed because standalone-style `platform.dsl` was looked up relative to Company and not found. Updated CLI acceptance passes for standalone Bookshop and Company composition from another working directory; both reach the same absolute Platform source while retaining different valid entry-relative IDs. The entry-relative decoy is ignored, the target is deduplicated, and missing allowed roots produce a located host error.
- Rust format, Clippy (`-D warnings`), workspace tests (14 loader, 5 CLI and 10 preview-service integration tests, plus 45 core unit tests), `git diff --check` and strict OpenSpec validation passed.
- VS Code typecheck, unit tests (15), package creation, package contract and VSIX integration passed. The VSIX run emitted existing Electron/VAAPI/Wayland and VS Code API/deprecation warnings; it exited successfully.
- `node tests/wasm-parity.mjs` passed: native and WASM preview agree on shared example, Unicode and syntax diagnostics. No functional check was skipped.
- No schema/core API change, dependency, permission expansion, network loading, VS Code composition or playground language change was introduced. Both predecessor change directories and canonical specs remain untouched; synchronization is deferred as previously directed.
