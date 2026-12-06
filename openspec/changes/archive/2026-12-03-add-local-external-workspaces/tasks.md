## 1. Source-aware parsing contracts

- [x] 1.1 RED: Add focused parser tests for workspace name/namespace, repeated external declarations, header ordering and source spans; run them and record the intended failures before implementing support.
- [x] 1.2 GREEN: Extend owned syntax records and grammar for namespace/import headers and exactly two-segment alias-qualified reference occurrences, keeping declaration identifiers flat and all existing element/view forms unchanged.
- [x] 1.3 RED → GREEN: Test and observe failures for invalid/repeated namespaces, missing aliases, three-segment references, qualified declarations, misplaced external directives and still-unsupported `!include`; implement located diagnostics without partial parse success.
- [x] 1.4 Refactor with parser tests green; run existing parser fixtures to preserve comments, Unicode, CRLF, escaped text, explicit relationships and exactly-one-view behavior.

## 2. Source collections and composition graph

- [x] 2.1 RED → GREEN: Test a source collection's checked multi-source lookup, conflicting source-ID rejection and cross-file primary/related locations; observe failures, then add the smallest shared source API and stable `composition` diagnostic code.
- [x] 2.2 RED: Add and run in-memory assembly tests for main-first traversal, direct/diamond imports, preserved import occurrence spans, shuffled input-unit order, missing entry/target units, missing/extra/mismatched edges and unreachable units.
- [x] 2.3 GREEN: Implement typed parsed source/import/composition records and pure assembly, keeping filesystem access and semantic model construction outside this boundary.
- [x] 2.4 RED → GREEN: Test direct/indirect cycles, absent namespaces, duplicate namespace definitions, repeated aliases and alias/local-declaration collisions; observe failures, then implement deterministic primary/related diagnostics and cycle-chain reporting.
- [x] 2.5 Refactor graph/source code with tests green; verify active-ancestor checks cannot be bypassed by completed-source deduplication and that no parser-library types escape public contracts.

## 3. Semantic workspace identity and resolution

- [x] 3.1 RED: Add and run composition-resolution tests for distinct workspaces, equal local IDs across namespaces, forward references, external endpoints/view scopes/selections and declaring-workspace ownership.
- [x] 3.2 GREEN: Add minimal model-owned workspace/composed-view identities and separate workspace/import records; implement per-workspace tables and direct-alias lookup producing `<namespace>/<local-id>` identities with preserved source/use spans.
- [x] 3.3 RED → GREEN: Test unknown aliases/members, no implicit import search, no transitive alias access, duplicate local declarations and unsupported composition through legacy resolution; observe failures, then implement diagnostics while preserving bare IDs for legacy inputs.
- [x] 3.4 RED → GREEN: Test alias renames, source relocation, display-name changes, comments and declaration/import reordering for identity stability; test namespace/declaration renames for intentional identity change, then correct any failures.
- [x] 3.5 Refactor shared resolution paths with tests green, updating affected Rust callers, constructors and fixtures together; avoid a second set of semantic rules or parser dependencies in model types.

## 4. Composition validation and existing container projection

- [x] 4.1 RED: Construct composed domain models directly and run failing validation tests for valid cross-workspace endpoints/external scope, dangling targets, forged ownership, cross-workspace containment, absent main/import targets, duplicate local view keys and equal keys across different workspaces.
- [x] 4.2 GREEN: Implement pure composition validation over all constituent workspaces, retaining original source-associated errors and existing element-kind/containment rules without mutation or symbolic lookup.
- [x] 4.3 RED: Add and run failing projection tests for the Company/Bookshop selection, an omitted external sibling, main-only view-key lookup, equal external view keys, external relationship closure, parallel edges, provenance and deterministic repeated output without workspace boxes.
- [x] 4.4 GREEN: Implement composed container projection and a resolve → validate → project facade preserving architectural IDs, per-record owners, original system parents and original sources; do not auto-select imported elements.
- [x] 4.5 Refactor with tests green; demonstrate that an invalid unselected imported view still blocks compilation and existing single-workspace projection output remains unchanged.

## 5. Bounded native local loading

- [x] 5.1 RED: Add and run filesystem fixture tests for nested importer-relative paths from a different working directory, `.dsl`/`.kontur` targets, duplicate canonical paths, diamonds, missing/invalid targets and cycles.
- [x] 5.2 GREEN: Implement the CLI-host loader using regular UTF-8 source snapshots, parse-once discovery, canonical source identity, a completed-source cache, active ancestry and pure composition assembly; retain read sources on failure.
- [x] 5.3 RED → GREEN: Test default entry-root permission, explicit sibling roots, traversal, component-prefix confusion, symlink escape, absolute/remote/Git forms, directories/special files and invalid UTF-8; observe failures, then enforce policy before reading target contents.
- [x] 5.4 RED → GREEN: Test acceptance exactly at and rejection beyond each limit (5 MiB/file, 20 MiB distinct text, 128 sources, 32 external edges in a chain); observe failures, then enforce bounded reads/counting without charging cached sources twice.
- [x] 5.5 Refactor loading tests/code with tests green; verify missing files and cycles report importer locations, no network/shell path exists, and no filesystem API enters the core model/parser/resolver/validator/projector.

## 6. Native CLI JSON and host compatibility

- [x] 6.1 RED: Add a synthetic complete Company/Bookshop fixture and run failing CLI acceptance tests for `view --view` with repeatable `--allow-root`, schema-2 success, qualified IDs, workspace provenance, canonical per-file locations and existing exit/stdout rules.
- [x] 6.2 GREEN: Wire native argument handling, local loading and composed compilation; add separate schema-2 DTO conversion using the source collection while retaining the legacy schema-1 path.
- [x] 6.3 RED → GREEN: Test and observe failures for imported syntax/reference errors, namespace collisions with related cross-file locations, Unicode/CRLF conversion, forbidden roots, invalid arguments and failures before mode discovery; implement correct envelopes/exit codes without partial successful views.
- [x] 6.4 RED → GREEN: Add and run service/WASM single-text rejection tests for namespace/import forms; implement located `unsupported-feature` results without changing schema-1 envelopes, accessing files or passing composed output to preview validators.
- [x] 6.5 Refactor with tests green; run the existing CLI/service fixtures and native/WASM parity tests to prove unchanged legacy bare IDs, JSON fields and behavior. Record any unavailable WASM toolchain/check rather than claiming parity untested.

## 7. Documentation and final verification

- [x] 7.1 Document runnable example commands, complete-workspace syntax, namespace/alias identity, direct-import visibility, allowed roots/limits, schema versions, failure behavior, local checkout/CI reproducibility limits and the concurrent-filesystem trust assumption in `docs/dsl-subset.md`, `docs/core-api.md` and the example README.
- [x] 7.2 Update root README and repository status notes to distinguish delivered core/CLI composition from deferred VSIX integration, fragment includes, Git loading and playground parity; keep visualization spikes unchanged.
- [x] 7.3 Run `openspec validate add-local-external-workspaces --strict`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` and `git diff --check`; resolve applicable failures.
- [x] 7.4 Run `npm run verify` in `apps/preview`; run `npm run typecheck`, `npm run test:unit`, `npm run package`, `node scripts/checkPackage.mjs` and `npm run test:vsix` in `apps/vscode` to check the bundled core/service regression boundary.
- [x] 7.5 Run `npm test`, `npm run build`, `npm run check:artifact` and `node tests/wasm-parity.mjs` in `apps/playground` for WASM/native and distribution regressions; exercise the documented offline composed CLI command with and without the required sibling root.
- [x] 7.6 Record observed red/green cycles, final check results, unavailable/skipped checks and known limits. Confirm that no VSIX composition support, runtime workspace badges, fragment inclusion or remote fetching is claimed by this change.

## Verification record

- During implementation, the composed validation test first failed because composition validation was absent, then exposed that cross-workspace references were incorrectly rejected by single-workspace validation; the composed validator was implemented and the focused test passed. Native loader fixtures also caught an importer-relative path mistake before the nested dependency fixture passed. The CLI acceptance fixture verified allowed-root denial, schema-2 output, source ownership/locations, and cross-file error locations.
- Final Rust checks passed: formatting, Clippy with warnings denied, all workspace tests (64 unit/integration tests), strict OpenSpec validation and `git diff --check`.
- Final application checks passed: preview `npm run verify` (13 passed, 8 environment-dependent tests skipped), VS Code typecheck/unit/package/package-contract/VSIX integration, playground tests (26 passed), build, artifact contract and WASM/native preview parity.
- The documented example emitted schema 2 with the sibling root; omitting it returned a source-located `host` error and exit 1. No check was unavailable.
- Limits remain intentional: no VS Code composition, badges, fragment inclusion, `!include`, Git/network fetching or protection against hostile concurrent filesystem replacement.
