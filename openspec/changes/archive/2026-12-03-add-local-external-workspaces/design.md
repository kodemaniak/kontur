## Context

The Rust pipeline parses one `SourceFile`, resolves flat identifiers into one `Workspace`, validates it and projects one container view. CLI JSON conversion accepts one source. The VSIX stdio service and browser/WASM entry point accept one text buffer and share strict schema-1 preview DTOs. The rich playground instead has a separate experimental JavaScript parser/merger; its reconciliation behavior is not this change's contract.

The agreed direction is to preserve independent workspaces in one composed model, with the entry workspace distinguished as main. An external workspace is an authoring boundary, not a C4 system boundary. The filesystem is a host concern; domain objects must remain independent of DSL, transport, rendering and I/O.

## Goals / Non-Goals

**Goals:**
- Compose complete local workspaces with explicit namespaces and workspace-local import aliases.
- Preserve existing element kinds, flat declaration IDs, explicit relationships, exactly one keyed container view per workspace and `!impliedRelationships false`.
- Resolve cross-workspace references and project the main workspace's view with stable identities, original locations and workspace provenance.
- Prove the feature with in-memory Rust contracts and an offline CLI fixture, preserving existing consumers.

**Non-Goals:**
- Fragment inclusion (`!include`), Git/network retrieval, lockfiles, assertion merging, overrides or mutation of external definitions.
- New element types, multiple views per workspace, hierarchical declaration IDs, implicit relationships or wildcard selections.
- VSIX multi-document support, renderer badges/grouping, LSP or playground language/view migration. Metadata enables later subtle hints; it does not prescribe visual treatment.

## Decisions

### 1. Workspace-level imports of complete workspaces

Example using only the current element/view subset:

```text
workspace "Company" {
    namespace "acme.company"
    !impliedRelationships false
    !external "../bookshop/bookshop.kontur" as bs
    model {
        customer = person "Customer"
        ordering = customer -> bs.orders "Places orders"
    }
    views {
        container bs.shop "company-orders" {
            include customer bs.orders
            autoLayout lr
        }
    }
}
```

The imported file declares `namespace "acme.bookshop"`, `shop = softwareSystem ...` containing `orders = container ...`, and its own valid keyed container view. Each file has exactly one workspace; fragments are rejected as external targets. Header directives precede `model`; namespace and `!impliedRelationships false` each occur once, and `!external` can repeat. Header order is otherwise immaterial. Namespace strings consist of dot-separated nonempty segments matching `[A-Za-z_][A-Za-z0-9_-]*`; slashes, colons, whitespace and empty segments are rejected. An importing workspace and every imported workspace require explicit namespaces. Unnamespaced files with no externals retain legacy behavior.

Aliases use the existing flat identifier syntax. Reference syntax is exactly a local identifier or `alias.identifier`; `bs.shop.orders`, `bs.platform.messaging` and direct global namespace lookup are not supported. The `orders` declaration remains flat even when contained in `shop`.

Alternative: textual insertion would lose workspace ownership and encourage preprocessing/source-map complexity. `!include` is reserved for future fragments in the same workspace, not implemented here.

### 2. Separate architectural identity from source and alias identity

Add a typed `WorkspaceId` holding the namespace. Namespaced element/relationship identity is the unambiguous string `<namespace>/<local-id>`; view identity is the pair `(WorkspaceId, ViewKey)`. Restricting namespace syntax and retaining flat declaration IDs makes the encoding collision-free. Existing unnamespaced facades keep bare IDs exactly as before.

Semantic `ComposedModel` holds `main_workspace`, ordered constituent `Workspace` records and resolved import bindings. A workspace retains its own declarations, views, name and namespace; records expose their declaring workspace in composed APIs. Domain import bindings contain aliases and typed workspace targets, never paths or AST nodes. Sources remain identified independently by `SourceId`; paths and file locations do not determine architectural identity.

Alias renames, source relocation, comments, display-name changes and import reordering do not change architectural IDs. Changing namespace or a declaration identifier does. A cross-workspace relationship belongs to its declaring workspace, regardless of endpoint ownership. A duplicate declaration inside one workspace is an error. Two distinct source documents claiming the same namespace are an error even if their text is identical; this is not assertion reconciliation.

Alternative: path-derived IDs break when checkouts move; alias-derived IDs break when import spelling changes. Flattening workspaces loses ownership and makes later view selection ambiguous.

### 3. Typed boundaries, not a source-provider framework

The following are intended contracts; concrete field layout can follow the existing module style without new crates or generic traits:

| Responsibility | Typed input → output | Ownership / dependencies |
| --- | --- | --- |
| Source collection | `SourceId` → checked `SourceFile`/location lookup | `source`; standard library only, no I/O |
| Parser | `parse(&SourceFile) -> Result<ParsedWorkspace, Vec<Diagnostic>>` | Owns namespace/import/reference syntax and spans; shared source/diagnostic types only |
| Composition assembly | `assemble(entry: SourceId, units: Vec<ParsedSource>, imports: Vec<SourceImport>) -> Result<ParsedComposition, Vec<Diagnostic>>` | Core composition module; parser/source/diagnostics, no domain or I/O |
| Reference resolution | `resolve_composition(&ParsedComposition) -> Result<ComposedModel, Vec<Diagnostic>>` | Owns per-workspace tables and syntax-to-domain conversion; parser/composition/model/shared types |
| Validation | `validate_composition(&ComposedModel) -> Vec<Diagnostic>` | Model/shared types only; no lookup of symbolic references |
| Projection | `project_composition(&ComposedModel, &ViewKey) -> Result<ResolvedComposedView, Vec<Diagnostic>>` | Model/shared types only; key selects a view in the main workspace |
| Native loader | `load_local(entry: &Path, additional_roots: &[PathBuf]) -> Result<LoadedComposition, LoadFailure>` | CLI host; filesystem policy, parsing/discovery and pure assembly |
| Composed facade | `compile_composition_view(&ParsedComposition, &ViewKey) -> Result<ResolvedComposedView, Vec<Diagnostic>>` | Core orchestration: resolve → validate → project |

`ParsedSource` pairs `SourceId` with parsed syntax. `SourceImport` binds an importer and its import declaration occurrence to a target `SourceId`. `ParsedComposition` owns source-unit ordering and import edges; it is not a semantic model. `LoadedComposition` carries the parsed composition plus its source collection. `LoadFailure` retains all sources read successfully and diagnostics, enabling locations even on failure. Missing/mismatched supplied edges, duplicate units and unreachable extra units are diagnosed by pure assembly rather than silently ignored.

The native loader parses each unique file once to discover imports and supplies the resulting graph to assembly. Core tests construct the same inputs in memory. Parsing records directives; filesystem resolution never enters the parser or semantic model. Source contents are snapshots, not concatenated text. No virtual-filesystem trait, plugin provider or network backend is introduced.

Existing single-source APIs remain available. Composition-aware APIs are additive; shared internals can be reused without duplicating semantic rules. Single-text preview facades explicitly reject namespace/import forms with an existing `unsupported-feature` diagnostic before schema-1 projection, rather than silently dropping metadata or accessing the filesystem.

### 4. Local symbols and explicit direct imports

Collect all declarations and import aliases before resolving uses. A local identifier resolves only inside its declaring workspace. `bs.orders` resolves only through that workspace's direct `bs` binding. Aliases cannot collide with local declaration identifiers or repeat, even for the same target. They are not re-exported: A importing B cannot reference B's imports through A's alias for B. A can explicitly import the same target itself.

Nested import graphs are allowed; cycles are errors with a chain of import locations. Repeated paths/diamond imports to the same canonical source produce one workspace. Distinct documents with one namespace fail with both namespace locations. No source wins by order, and imported definitions cannot be overwritten. Validate every participating workspace, including imported views, even when some elements are not projected.

### 5. Bounded and explicitly permitted local loading

CLI syntax extends to:

```sh
kontur view company/company.kontur --view company-orders --allow-root ./bookshop
```

`--allow-root <directory>` is repeatable and applies only to native `view`. Roots are canonical directories resolved against the process working directory. The default allowed root is the canonical entry file's parent; additional roots permit sibling checkouts without permitting the entire parent tree implicitly. Import paths are nonempty relative filesystem paths resolved from the importing file's canonical parent, not the current working directory. Absolute paths, URI schemes and Git/URL syntax are unsupported. Both `.dsl` and `.kontur` work; extensions are not a substitute for validating complete contents.

Canonicalize and verify component-wise root containment before reading source contents, including symlink targets; do not use string-prefix checks. Reject directories/special files, unreadable files and non-UTF-8 input. Reject symlink escapes with a located diagnostic. Root-canonicalization and entry-read errors can be source-free; import failures point to the path occurrence in the importer. Missing targets do not need a fabricated source record.

Fixed limits for this slice: 5 MiB per file, 20 MiB aggregate distinct-source text, 128 distinct files and 32 active external edges in a dependency chain. Reads are bounded before allocating the full text. Root depth is zero; repeated cached targets do not add distinct-file/byte cost. DFS checks active ancestry before the completed-source cache, so deduplication never conceals cycles. Discover imports in declaration order; produce stable main-first depth-first workspace order. No directory scanning, globbing, environment interpolation, shell invocation or network requests.

The allowed-root check is not a sandbox against another process concurrently replacing filesystem components. State that limitation; editor/CI usage assumes checkouts are not hostile concurrent filesystem mutators. Descriptor-based race-proof traversal is not added in this slice.

### 6. Project explicit selections without workspace boxes

The main workspace supplies the requested local view key. Its scope can be a directly imported software system. Selected nodes are exactly the explicitly named people/containers; preserve their original parent software systems. Consider relationships from every loaded workspace and include each exactly once only when both endpoints are selected. Sort by deterministic workspace traversal and declaration order, never hash iteration. Do not select imported elements merely because their workspace was loaded.

View-key uniqueness is workspace-local; an external workspace may have the same key as the main workspace. Imported views remain in the model but are not selected through the CLI main-view key. A resolved composed view carries main workspace ID, source-view owner, constituent workspace metadata, and declaring-workspace IDs on elements, system boundaries and relationships. Workspace membership does not alter software-system containment or imply that a system is organizationally external.

### 7. Version composed CLI output without changing the preview transport

Native `view` uses schema 2 for an entry with a namespace or external directives. Legacy unnamespaced single-file input continues to use schema 1 with unchanged IDs and DTO keys. Schema-2 success is `{"schemaVersion":2,"status":"ok","mainWorkspaceId":"acme.company","workspaces":[{"id":"acme.company","name":"Company"},...],"view":{...}}`. `view` retains existing fields; its `key` is main-workspace-local, architectural IDs are qualified, and every element, boundary and relationship has `workspaceId`. Locations retain existing 1-based Unicode-scalar coordinates and refer to canonical source filenames. Success workspace metadata follows deterministic graph order, including loaded workspaces not selected in the view.

Schema-2 failure uses `{"schemaVersion":2,"status":"error","diagnostics":[...]}` with no view or successful partial model. Syntax/read/argument failures before the entry mode is known use the existing schema-1 error envelope; every consumer must inspect `schemaVersion`. Exit codes remain 0 success, 1 source/load/semantic failure and 2 invalid CLI arguments. `--allow-root` alone does not force schema 2. Schema 2 is a separate native CLI DTO path, not fed into the strict TypeScript preview validators.

Diagnostics use existing codes for existing failures and a new stable `composition` code for graph/alias/namespace-policy errors; filesystem/limits/allowed-root failures use `host`, malformed syntax uses `syntax`, unsupported path schemes and unsupported syntax use `unsupported-feature`, and unresolved symbols use `unknown-reference`. Resolve every primary/related span through the full source collection, including failures from imported files. No schema-1 preview changes or WASM filesystem access are needed.

## Risks / Trade-offs

- Explicit namespace introduction changes architectural identity → preserve legacy bare identities and schema 1; document namespace adoption as an intentional identity migration.
- Local checkout composition is not reproducible dependency pinning → document that CI must provision the same source tree/revisions; defer Git fetching/lockfiles.
- Loading does not reconcile multiple descriptions of one system → reject duplicate namespace definitions; do not infer equality from names.
- Keeping complete imported workspaces valid requires each to declare its current single supported view → accept this subset constraint; do not add model-only fragments as hidden scope.
- Source-graph work can spread into editor changes → freeze stdio/WASM behavior, test their explicit rejection and deliver VSIX adaptation separately.
- Rendering all loaded relationships can reveal topology absent from the main file → retain relationship owner and source; selection still gates both endpoints.
- Filesystem permission checks do not protect against hostile concurrent replacements → document the trust assumption and do not claim a sandbox.

## Migration Plan

1. Establish failing contracts for namespace/import parsing, graph assembly, qualified resolution, validation and projection; implement each minimally and refactor green.
2. Add bounded local loading and native schema-2 conversion with integration tests for the two-workspace acceptance fixture and failures.
3. Keep legacy fixtures/service/WASM parity green; document both CLI modes, allowed roots, identity migration and deferred VSIX integration.
4. No source files are rewritten automatically. Rollback is returning to legacy unnamespaced single-file entry points; do not strip namespaces or imports from user models automatically.

## Open Questions

No blocking questions for this slice. Future changes must decide fragment syntax/context, explicit assertions about imported definitions, Git pinning, and VSIX workspace selection/unsaved source snapshots. None is needed for local complete-workspace composition.
