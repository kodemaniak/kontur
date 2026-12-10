## 1. Freeze migration contract

- [x] 1.1 Inventory the Playground grammar, eight views, view parameters, semantic behaviors, conflict cases, and visual patterns; extend the existing architecture examples so they collectively cover every supported feature and serve as repository-owned acceptance fixtures.
- [x] 1.2 Document the minimum system-only correlation syntax, disjoint consumer-local groups and claim rules defined in the design/specs; settle the user-facing conflict/provenance interaction without expanding correlation scope.
- [x] 1.3 Record intentional syntax or behavior changes from the Playground fixtures with explicit replacement examples; exclude browser-only source selection, persistence, language-reference UI, and export behavior.

## 2. Expand the Rust DSL and semantic model

- [x] 2.1 Write and run failing parser tests for the retained DSL corpus, including supported declarations, relationships, metadata, all eight view kinds, parameters, consumer correlations, source spans, malformed syntax, and explicitly unsupported constructs.
- [x] 2.2 Implement the documented DSL grammar and owned parsed records with no filesystem access, resolution, or partial successful output on failure.
- [x] 2.3 Write and run failing core model/resolution tests for expanded element kinds, nested relationships, direct-import references, source ownership, and explicit consumer-owned correlations.
- [x] 2.4 Implement typed renderer-independent model records and resolution for the expanded DSL while preserving existing single-workspace and `!external` composition identities/contracts.
- [x] 2.5 Write and run failing semantic-validation tests for new containment, relationship, view-parameter, import-visibility, and correlation invariants, including diagnostics with source locations.
- [x] 2.6 Implement pure validation for the expanded model without mutating sources, inferring correlations, or reconciling claims.

## 3. Add source-preserving claim reconciliation

- [x] 3.1 Write and run failing tests for compatible-system groups, rejected incompatible/overlapping/nested members, consumer-added claims, corroboration, additive facts, scalar conflicts, absent claims, deterministic ordering, and preserved evidence; structural errors must stop before reconciliation.
- [x] 3.2 Implement the pure reconciliation API over validated models and explicit consumer correlations; retain all variants and do not select winners or mutate source declarations.
- [x] 3.3 Add tests proving separate consumers can make independent correlations over the same imported workspaces without changing their identities or source claims.

## 4. Project all eight views in Rust

- [x] 4.1 Capture current Playground projection and generated-view behavior as retained golden fixtures, including known component-scope limitations; run failing Rust contracts against those memberships, boundaries, derived relationships, parameters and provenance. Defer view refinements.
- [x] 4.2 Implement typed renderer-independent projections for landscape, containers, components, APIs, ownership, deployment, platform capabilities, and technical dependencies.
- [x] 4.3 Add projection tests for invalid/missing selections and verify projection leaves complete models and correlations unchanged.

## 5. Carry selections and results through the preview service

- [x] 5.1 Add failing service/transport contract tests for explicit view selection and parameters, expanded projections, claim summaries/conflicts, invalid selections, and compatibility behavior for current preview inputs.
- [x] 5.2 Implement envelope version 3/result schema 5 for expanded selections, choices, projections and claim evidence, shipped with the extension. Preserve CLI schemas 1/4 for legacy explicit container selections and the sole-view helper's zero/multiple-view diagnostics; keep DTO serialization outside the core.
- [x] 5.3 Validate new TypeScript transport records strictly and add tests rejecting malformed identities, correlations, claim evidence, selections, and projection records.

## 6. Deliver the VS Code experience and visual parity

- [x] 6.1 Add and run preview integration tests for selection changes racing source edits/renders, revision-plus-tuple matching, no-fallback removal recovery, same-selection viewport retention, changed-selection fit, and restoration while a different selection is pending.
- [x] 6.2 Implement VS Code-native view and parameter selection against Rust-returned choices, with no duplicated DSL/view semantics in TypeScript.
- [x] 6.3 Add and run navigation/detail tests for ordinary expanded kinds, instance versus definition targets, correlation assertion versus member/claim targets, derived-edge evidence in endpoint details, and stale/forged target rejection; implement mapped host-validated navigation and accessible conflict details without choosing claim winners.
- [x] 6.4 Use the former Playground styling as a starting point and manually inspect all eight views in the packaged VS Code preview. Record observations; do not require screenshots, pixel matching or exact visual parity as a migration/removal gate. Retain accessibility, readable state indicators and offline resources.
- [x] 6.5 Verify hostile labels and claim values remain inert, and existing stale-preview, webview restoration, pan/zoom, navigation, and offline packaging guarantees remain intact.

## 7. Prove parity and retire the Playground

- [x] 7.1 Run the retained migration corpus through Rust and the packaged VS Code preview; compare all eight views, selected parameters and conflict/provenance behavior, and document deliberate visual/syntax differences.
- [x] 7.2 Verify invalid-to-valid recovery, dependency edits/missing-file recovery, selected-view changes, and packaged-extension acceptance on the supported Linux x64 baseline.
- [x] 7.3 After parity acceptance passed, remove the Playground application, dependencies/build artifacts, dedicated CI and Pages publication assembly, and browser-only docs/tests.
- [x] 7.4 Retain the extended examples as readable documentation and migration fixtures; verify they cover the supported DSL, all eight views/parameters, external-workspace references, consumer-owned correlations, and complementary/conflicting claims. Update the root README, DSL documentation, roadmap, canonical OpenSpec specs, repository guidance, and extension docs.
- [x] 7.5 Run Rust formatting/lint/workspace tests, preview typecheck/unit/browser tests/build, VS Code typecheck/unit/package/installed-VSIX acceptance, OpenSpec validation, and `git diff --check`.

## Verification

- Rust: `cargo fmt --all -- --check`, strict workspace Clippy, and locked workspace tests passed.
- Preview: typecheck, unit tests (13), production build, and browser acceptance (22) passed.
- VS Code: typecheck, unit tests (21), package contract, and installed Linux x64 VSIX acceptance passed. The packaged acceptance covers all eight migration views, deployment parameters, claim conflicts/evidence/navigation, and invalid-to-valid recovery.
- OpenSpec: `openspec validate --all --strict --no-interactive` passed (18 items). `git diff --check` passed.
- Manual visual review covered all eight packaged views; observations and the narrow-pane evidence wrapping fix are recorded in the migration README. No required check was skipped.
