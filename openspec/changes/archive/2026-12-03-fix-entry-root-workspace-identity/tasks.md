## 1. Confirm predecessor baseline and caller scope

- [x] 1.1 Confirm `add-local-external-workspaces` implementation/specs are the baseline; at the user's direction, defer synchronization and leave the predecessor unarchived and its artifacts untouched.
- [x] 1.2 Trace affected callers: loader SourceIds/source lookup, ParsedComposition assembly, WorkspaceDefinition/WorkspaceId qualification, direct aliases, composition validation, projection, composed DTO/schema-2 CLI tests and examples. Preserve the separate schema-1 preview-service contracts.

## 2. Entry-root path resolution and source-key loading

- [x] 2.1 RED: Add/run a Company→Bookshop→Platform loader fixture where root-relative and importer-relative paths resolve to different files; assert that Company's directory wins even from another process working directory, with no importer-relative fallback. (Observed failure selected the importer-relative file.)
- [x] 2.2 GREEN: Retain the canonical entry directory once and use it for all import path resolution; preserve declaring-source diagnostic spans and separate allowed-root permissions.
- [x] 2.3 RED: Add/run source-key tests for sibling `..` paths, normalized path spellings, symlink deduplication, `%`/`#`/Unicode filenames, distinct copies, non-UTF-8 path rejection and relocation of the complete checkout tree. Assert canonical absolute filenames remain in locations.
- [x] 2.4 GREEN: Produce encoded canonical entry-relative SourceIds using standard path operations, cache by canonical path and update entry lookup on load failure to use the same identity mapping.
- [x] 2.5 RED → GREEN: Extend/root-policy tests for transitive escape denial, misleading prefixes, permission roots that do not change path bases, absolute/remote forms and missing targets; run existing exact/excess file/text/source/depth limits and cycles, correcting regressions.
- [x] 2.6 Refactor with tests green, keeping path handling in the host, bounded reads/deduplication intact and primary/related multi-source diagnostics usable.

## 3. Source-derived composition and architectural identity

- [x] 3.1 RED: Add/run in-memory assembly tests accepting equal names/namespaces and absent namespaces in distinct complete sources; retain failing cases for duplicate source keys, empty/delimiter-unsafe keys, alias duplicates/collisions, invalid edges and cycles.
- [x] 3.2 GREEN: Replace namespace uniqueness/requirement checks with opaque source-key integrity checks while preserving deterministic assembly and importer-local aliases.
- [x] 3.3 RED: Add/run resolver/model tests for `<source-key>#<local-id>` IDs, same-target/different-alias identity equality, distinct-target/same-metadata identity separation, namespace edits and alias renames retaining identity, and source-path changes intentionally changing identity.
- [x] 3.4 GREEN: Derive WorkspaceId from supplied source keys; update qualification and WorkspaceDefinition's optional namespace metadata, constructors and callers together. Keep local IDs, relationship owners, view ownership and source/use spans.
- [x] 3.5 RED → GREEN: Test a loaded transitive target remaining inaccessible until explicitly imported in the referencing workspace, then test direct references producing the same target IDs. Preserve forward lookup, duplicate declarations and unknown-reference diagnostics.
- [x] 3.6 Refactor with tests green; remove obsolete namespace-global identity checks/fixtures, not parser namespace syntax or legacy single-text rejection. Verify projection propagates IDs and original boundaries without workspace boxes.

## 4. Model-only invariants and shared validation

- [x] 4.1 RED: Construct/run model-only tests for duplicate WorkspaceIds with disjoint declarations, malformed ownership, missing main/import targets, and equal metadata under distinct identities. Assert both duplicate declaration locations and no mutation.
- [x] 4.2 GREEN: Validate unique, delimiter-safe workspace IDs and qualified record ownership before ambiguous global lookups; preserve valid repeated import targets under distinct aliases.
- [x] 4.3 RED: Add/run directly constructed relationship/scope/include cases targeting an existing but non-directly-imported workspace; prove each fails at its use span and passes after a direct import is added.
- [x] 4.4 GREEN: Enforce local/direct-target visibility using resolved owners/imports. Refactor shared validation lookup inputs instead of filtering diagnostics by English messages; preserve legacy kind/view/containment checks.
- [x] 4.5 Refactor with tests green; demonstrate invalid unselected dependency views still block compilation, cross-workspace parents still fail and legacy validation output remains unchanged.

## 5. CLI contract and end-to-end acceptance

- [x] 5.1 RED: Add/run schema-3 CLI acceptance with two distinct same-name/same-namespace external sources and duplicate local IDs, a root-relative transitive dependency, and another path/alias to an already loaded source. Assert distinct/canonical identities, deduplication, endpoints, provenance and deterministic output.
- [x] 5.2 GREEN: Emit schema 3 for namespace/import entry modes, update all composed DTO expectations and propagate the source-derived IDs. Retain schema 1 for legacy and pre-mode errors; retain exit codes and diagnostics-only failures.
- [x] 5.3 RED → GREEN: Exercise namespace-only mode, root permission failure and imported syntax/reference/visibility errors with Unicode/CRLF locations; verify direct import fixes visibility without duplicating target identities.
- [x] 5.4 Refactor with tests green; update the runnable external-workspace example to demonstrate the entry-root rule, duplicate metadata and explicit direct access to shared transitive targets. Keep service/WASM single-text rejection intact.

## 6. Documentation and verification

- [x] 6.1 Update README, DSL/core API docs and example README for entry-root transitive paths, optional non-unique namespace metadata, canonical entry-relative IDs/escaping, schema-3 migration, checkout relocation versus individual-file moves, permissions and standalone dependency context changes.
- [x] 6.2 Run `openspec validate fix-entry-root-workspace-identity --strict`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` and `git diff --check`; resolve applicable failures.
- [x] 6.3 Run preview `npm run verify`; VS Code `npm run typecheck`, `npm run test:unit`, `npm run package`, `node scripts/checkPackage.mjs` and `npm run test:vsix` to verify the shared-core/bundled-service boundary.
- [x] 6.4 Run playground `npm test`, `npm run build`, `npm run check:artifact` and `node tests/wasm-parity.mjs`; exercise the documented offline composed example with/without required roots and from a different working directory.
- [x] 6.5 Record actual red/green observations, check outcomes and skipped/unavailable checks. Confirm no Git/network identity, new provider abstraction, `!include`, VSIX composition or expanded playground semantics were added or claimed.

## Verification Notes

- Observed red→green: entry-root transitive path fixture initially selected the importer-relative Platform; repeated/missing namespace assembly was initially rejected; directly constructed duplicate WorkspaceId validation was initially accepted. Each passed after its implementation change.
- Later source-key, broader validation, resolver and CLI assertions were added after portions of their implementation had already landed; those individual behaviors did not each have a separately observed red run. Full tests passed afterward.
- Checks passed: strict OpenSpec validation; Rust format, clippy and workspace tests; visualization `npm run verify`; VS Code typecheck, unit tests, package contract and VSIX integration; playground tests/build/artifact licensing/WASM parity; offline example from `/tmp` with the required root (success) and without it (located host error).
- VS Code integration emitted environment warnings about Linux VAAPI/Wayland and VS Code API proposals, but exited successfully. No functional check was skipped.
- No Git/network loading, provider framework, `!include`, VS Code composition or playground semantic expansion was added. Predecessor spec synchronization remains explicitly deferred per user direction; its change directory was not archived or edited.
