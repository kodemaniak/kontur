## Why

Teams need to compose independently authored architecture workspaces without copying declarations or flattening ownership. A local-file implementation establishes the shared Rust semantics needed by the CLI and later VSIX integration, without introducing Git fetching or porting the playground's experimental language.

## What Changes

- Add explicit workspace namespaces and workspace-level `!external "relative/file.kontur" as alias` declarations, whose targets must be complete, namespaced workspaces.
- Preserve each workspace inside a composed model, with a distinguished main workspace, local import aliases, namespace-qualified architectural identities and original source locations.
- Resolve `alias.identifier` in relationship endpoints, container-view scope and explicit view selections. Keep declaration identifiers flat and support only existing people, software systems, containers and named relationships.
- Add bounded local source-graph loading in the CLI host, including relative paths, explicit allowed roots, symlink checks, cycle detection and dependency deduplication.
- Project the main workspace's existing container view across workspace boundaries, preserving workspace provenance without introducing workspace boxes or renderer rules.
- Introduce versioned composed CLI JSON while preserving existing unnamespaced single-file CLI, stdio service and WASM contracts. **BREAKING for consumers opting into composed output:** schema version 2 uses qualified identities and workspace metadata; schema version 1 remains unchanged.
- Acceptance: `kontur view <company.kontur> --view <key>` loads a sibling Bookshop workspace when explicitly allowed, resolves a local customer's named relationship to `bs.orders`, and returns the selected customer, Orders container and original software-system boundary with correct per-file locations and workspace ownership. It works offline and fails without a partial successful view when a dependency is invalid.
- Non-goals: `!include`, Git/network loading, assertion merging/reconciliation, imported-definition overrides, new element/view kinds, multiple local views, LSP, VSIX dependency watching/navigation/badges, and rich-playground migration. Future VSIX presentation should use subtle workspace hints, not mandatory extra boxes.

### Transitive dependencies and view membership

Loading and rendering are separate: if Company imports Bookshop and Bookshop imports Platform, all three workspaces are loaded and validated, subject to the same allowed-root and resource limits. Loading Platform does not automatically add its elements or relationships to Company's view.

- Import aliases are local to the workspace declaring them, not re-exported. Company cannot reference Bookshop's Platform alias through a chain such as `bs.platform.database`.
- To select Platform elements, Company declares its own direct external import, for example `!external "../platform/platform.kontur" as pf`. If this resolves to the same canonical source already loaded through Bookshop, it creates another local binding, not another workspace or duplicate elements.
- Company's view explicitly selects its members, for example `include customer bs.orders pf.database`. Without `pf.database` in that selection, the database and relationships to it remain absent from the diagram.
- Relationships from any loaded workspace appear exactly when both endpoints are selected. Thus a Bookshop-declared Orders-to-Database relationship appears in Company's view when `bs.orders` and `pf.database` are selected, retaining Bookshop ownership and its original source location.
- Imported views are retained but are not inherited, embedded or automatically selected. The CLI view key selects only the main workspace's view; using Bookshop as the entry selects Bookshop as main instead.
- Workspace membership supplies provenance for future subtle hints, never mandatory workspace boxes. Automatic dependency expansion and imported-view selection are deferred.

## Capabilities

### New Capabilities

- `workspace-composition`: Pure source-graph assembly, main-workspace identity, local import bindings and rejection of cycles/namespace collisions without flattening workspaces.
- `local-workspace-loading`: Bounded filesystem source discovery with relative imports, explicit allowed roots, canonical source identity and source-located failures.
- `composed-workspace-cli`: CLI composition entry point, permitted-root option, source-aware schema-version-2 output and legacy host compatibility.

### Modified Capabilities

- `structurizr-dsl-parsing`: Parse namespace/import declarations and alias-qualified references while retaining the existing element subset and explicit unsupported-feature behavior.
- `architecture-model`: Represent namespace-qualified identity, workspace membership and a composed model independently of syntax, transport and presentation.
- `reference-resolution`: Resolve local and directly imported declarations in workspace-local symbol tables.
- `model-validation`: Validate resolved references against the composed model and view-key uniqueness within each workspace.
- `view-projection`: Project a main-workspace container view over explicitly selected elements and relationship closure across constituent workspaces.
- `source-diagnostics`: Resolve source spans through a source collection and distinguish composition failures deterministically.

## Impact

- Rust core: `source.rs`, `diagnostic.rs`, `parser.pest`, `parser.rs`, `model.rs`, `resolve.rs`, `validate.rs`, `view.rs`, `lib.rs` and small cohesive composition code as needed; no new crate or generic provider/plugin framework is required.
- CLI: local loading, argument handling, source-aware DTO conversion and integration fixtures/tests in `crates/kontur-cli`.
- Contracts: preserve legacy single-file identities and schema-1 output; give composed consumers explicit workspace metadata and schema-2 output. The single-text stdio/WASM hosts must reject imports explicitly rather than read files or ignore them.
- Documentation: supported subset, core API, CLI usage, examples and repository status. Keep visualization spikes unchanged and do not claim VSIX/playground parity.
- No planned dependencies; prefer the Rust standard library and existing parser/serialization libraries.
