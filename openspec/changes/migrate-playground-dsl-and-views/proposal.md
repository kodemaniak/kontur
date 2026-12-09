## Why

The browser Playground is the current reference for Kontur’s intended DSL and eight architecture views, but its richer JavaScript semantics are separate from the Rust core used by VS Code. This change makes the Rust-backed plugin the complete local modeling experience, preserves the Playground’s preferred visual style, and retires the duplicate browser product only after representative behavior is proven in VS Code.

## What Changes

- Evolve the documented Kontur DSL, Rust model, validation, and typed projections to cover the Playground’s intended declarations, relationships, metadata, and eight views; syntax may be refined where that improves consistency.
- Extend the existing architecture examples to collectively demonstrate every supported DSL feature, all eight views and their parameters, external-workspace references, consumer-owned correlations, and complementary and conflicting claims.
- Add VS Code view and applicable view-parameter selection, rendering every view from Rust projections through the shared presenter with the Playground’s visual treatment.
- Use manual inspection for the visual direction; exact styling parity is not a hard migration/removal gate and may evolve. Semantic behavior, accessibility and offline operation remain required.
- Add explicit, consumer-workspace-owned identity correlations for imported declarations and source-aware reporting of agreeing, complementary, and conflicting claims. Never infer identity from matching names or silently choose a conflicting value.
- Keep `!external` as local workspace composition; correlations are explicit assertions in the consuming workspace, not implicit merging or mutation of imported sources.
- **BREAKING** Version the expanded preview service/result contract with the bundled extension; preserve existing source-derived identities and legacy explicit container-view CLI behavior. Refined Playground syntax has documented replacements rather than an automatic source rewrite.
- Use VS Code’s native editing, workspace, and file mechanisms; do not migrate Playground-only multi-source selection, browser persistence, or browser workbench features.
- After end-to-end parity is validated, remove the Playground app and its Pages, CI, packaging, and documentation plumbing while retaining the extended examples as documentation and acceptance fixtures.

## Capabilities

### New Capabilities
- `identity-correlation`: Explicit consumer-owned assertions that imported declarations represent one logical architecture element, without changing source identities.
- `claim-reconciliation`: Source-preserving comparison of claims for correlated elements, distinguishing corroboration, complementary information, and unresolved conflicts without selecting a winner.

### Modified Capabilities
- `structurizr-dsl-parsing`: Evolve the supported Kontur DSL syntax to cover the intended Playground language and explicit correlation assertions; document refined syntax and unsupported forms.
- `architecture-model`: Represent the Playground’s architecture concepts, source-attributed claims, and correlated logical identities.
- `model-validation`: Validate the expanded DSL/model and correlation references while retaining source-located diagnostics.
- `reference-resolution`: Resolve expanded DSL references and named consumer-local correlation targets without changing source-derived identity or import visibility.
- `local-preview-service`: Replace sole-container selection and exact protocol shapes with versioned view discovery/selection, expanded projections, and claim summaries.
- `composed-workspace-cli`: Specify expanded schema-5 projections alongside retained legacy container-view output and single-text compatibility.
- `view-projection`: Project all eight Playground view types from validated Rust semantics, including applicable scope and stage selection.
- `local-mermaid-preview`: Render the expanded typed projections and conflict/provenance information through the shared, secure presenter with the adopted visual style.
- `vscode-live-preview`: Let users select available views and view parameters while preserving current live-update, stale-output, navigation, and viewport guarantees.
- `preview-source-navigation`: Define declaration/evidence targets for new diagram kinds and correlated systems, retaining host-validated, revision-current navigation.
- `playground-draft-persistence`: Retire the browser-only persistence requirement when the Playground is removed.
- `playground-distribution`: Retire Playground artifact and Pages publication requirements when the Playground is removed.

## Impact

Rust core/parser/model/validation/projection and CLI/service contracts; VS Code extension and shared preview presenter; DSL examples, fixtures, and documentation; OpenSpec requirements; Playground-specific CI, GitHub Pages assembly, licensing checks, and app assets. No new runtime service or network dependency is intended. Acceptance requires the retained Playground examples and conflict cases to be represented as Rust-backed VS Code tests before Playground removal.
