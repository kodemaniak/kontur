## Context

This follows `add-local-external-workspaces`, whose implementation is present but uncommitted and whose specifications are not yet archived. That baseline resolves imports from each declaring file's parent and derives domain IDs from a supposedly unique namespace. The discussion supersedes both choices: Company is the entry workspace and all imports in its composition use Company's directory; external names/namespaces are not controlled globally.

The CLI is for local editor/CI use, not a hosted resolver. Keep file operations in the native loader and semantic rules in the Rust core. Do not edit the predecessor's historical artifacts as part of this proposal.

## Goals / Non-Goals

**Goals:**
- One canonical entry-directory base for all import occurrences, independent of the current directory and importer location.
- Importer-local aliases for authoring; resolved source identity for deduplication and domain ownership.
- Equal external names/namespaces/local IDs without collisions; same canonical target through different spellings or aliases appears once.
- Explicitly version the changed composed JSON identity contract and test directly constructed models.

**Non-Goals:**
- Globally stable identity across arbitrary repository rearrangement, automatic source migration, content-based merging or Git URL/revision identity.
- Network fetching, workspace-root configuration, source-provider traits, new crates/dependencies, `!include`, VSIX composition, alias chaining or playground parity expansion.
- Fixing every unrelated review suggestion. In particular, DTO cleanup is not required for this behavior.

## Decisions

### 1. Entry directory is the only import base

At native `load(entry: &Path, additional_roots: &[PathBuf])`, canonicalize the entry and retain its parent as `entry_root`. Resolve every nonempty relative external path as `entry_root.join(path)`, including paths declared in imported files. Diagnostic spans still belong to the declaration's actual source. The root is fixed for the load, never reset during recursion.

Example: Company imports `../bookshop/bookshop.dsl`; Bookshop declares `!external "../platform/platform.dsl" as platform`. Both are resolved relative to Company's directory. Compiling Bookshop as a separate entry deliberately creates a different path context; its source may need different paths in that separate composition. This is entry-owned composition, not relocatable package-relative dependency resolution.

Permission roots remain a separate concern: the entry parent plus canonical repeatable `--allow-root` directories, each flag interpreted relative to the process working directory. Additional roots grant permission but never change the import base. Keep bounded UTF-8 regular-file reads, component-wise canonical containment, source/depth/byte limits and cycle diagnostics.

### 2. Source keys are canonical, entry-relative identities

Keep the canonical `PathBuf` as the native cache/deduplication key. After canonicalization and permission checks, compute each target's lexical path relative to `entry_root`: remove common path components, emit `..` for unmatched root components, then target components, joined with `/`. The entry itself is its filename, not a special alias. This calculation uses standard path operations, not a new path utility dependency. An unrepresentable/non-UTF-8 path produces a located `host` diagnostic rather than lossy identity conversion.

Encode UTF-8 path bytes with percent escapes using uppercase hex, preserving only ASCII letters/digits, `-._~` and `/`. This makes `%`, `#`, literal backslashes and other filename characters unambiguous. These encoded root-relative values become composed `SourceId`s. `SourceFile.name` retains the canonical absolute filename for output locations; source ID and human filename need not match. Source collection lookup remains indexed by the exact source ID carried by spans. The loader's entry lookup on failure must use this same mapping, not reconstruct an absolute-path ID in `main.rs`.

Examples: `company.dsl`, `../bookshop/bookshop.dsl`, `../bookshop/a%23b.dsl`. Relative spellings and symlinks to the same canonical file produce the same key; distinct files with identical bytes or metadata remain distinct. Moving the whole checkout tree while preserving its relative structure retains identities; moving a source within that tree changes its identity. Hard-link paths remain distinct canonical paths; do not add inode identity.

Alternative absolute-path IDs break across machines. Alias IDs split a shared dependency when different importers name it differently. Content hashes merge independent copies and change identity on edits. Names and namespaces are metadata, not trusted keys.

### 3. Preserve typed boundaries without another identity layer

| Boundary | Contract and ownership |
| --- | --- |
| Native loader | Existing `load` returns `LoadedComposition`/`LoadFailure`, retaining sources and enough entry-source identity to format failures. Owns root selection, paths, encoding, permissions and discovery. |
| Source module | Existing `SourceId`, `SourceCollection` and checked spans remain opaque and I/O-free. No path parsing or canonicalization here. |
| Assembly | Existing `assemble(entry, units, imports)` checks source graph integrity, duplicate source keys, local alias uniqueness/collisions, cycles and deterministic traversal. No longer requires or compares namespaces. Depends on parser/shared types, not filesystem or domain construction. |
| Resolver | Existing `resolve_composition(&ParsedComposition)` maps `WorkspaceId` from the supplied source key and qualifies declarations as `<workspace-key>#<local-id>`. References resolve through the declaring workspace's local/direct-alias tables. No filesystem calls or implicit namespace lookup. |
| Model | `WorkspaceId` remains an opaque string. `WorkspaceDefinition` retains display name and optional namespace metadata; import bindings use typed IDs and local aliases, not paths to resolve. Element/relationship IDs use the workspace ID plus `#` and the existing flat local identifier. |
| Validation | Existing `validate_composition(&ComposedModel)` checks uniqueness/ownership and visibility using model records only. No path interpretation, symbolic lookup or parser dependency. |
| Projection/facade | Existing resolve → validate → project flow, explicit nodes, original parent boundaries, relationship closure, provenance and main-only view-key selection remain. IDs are opaque and propagated unchanged. |

Using source keys avoids a parallel SourceId→identity map and extra constructor fields. Core in-memory callers supply already normalized, delimiter-safe source keys; assembly must reject empty keys or keys containing literal `#` with composition diagnostics. No domain code interprets filesystem paths. Namespace syntax remains accepted and checked by the parser, but is optional in composed files and has no effect on identity. Single-text preview rejection of namespace/import forms remains intentional.

### 4. Enforce resolved ownership and direct visibility

Build one element-owner table and one workspace/direct-target index. Reject repeated workspace IDs, retaining both source locations, before constructing ambiguous lookups. Keep duplicate source-key errors in assembly; accepting duplicate namespaces does not mean accepting duplicate resolved identities.

For each relationship endpoint, view scope and include, accept only an element owned locally or by a direct import target of the declaring workspace. Loaded transitive workspaces do not become visible automatically. Containment must remain local, import targets/main workspace must exist, aliases must be unique locally, and all loaded views remain validated. Distinct aliases to the same target are permitted; duplicate alias spellings and alias/declaration collisions remain errors.

Refactor the shared validation internals to take the needed element/visibility lookup rather than calling legacy validation then discarding diagnostics by matching English message text. Keep legacy `validate` behavior and error locations unchanged; do not duplicate another set of kind/view rules. Missing records and inaccessible records are source-located semantic errors, never silently dropped.

### 5. Version native composed output

For a successfully parsed entry with externals or a namespace, emit schema 3 with the current composed result fields. `mainWorkspaceId`, workspace-array IDs, per-record `workspaceId`, architectural IDs, scope/parent/endpoint references all use the source-based contract. For example, Bookshop's Orders ID is `../bookshop/bookshop.dsl#orders`, regardless of alias or namespace. Canonical filename locations are unchanged.

Unnamespaced files with no externals still use schema 1/bare IDs. Errors before mode discovery still use schema 1; known composed-mode errors use schema 3. Exit codes and no-partial-view behavior remain unchanged. No schema-2 compatibility option: retaining a second composed identity scheme adds work without a requested consumer. Stdio/WASM remain schema-1 single-text APIs and never read imports.

## Risks / Trade-offs

- Entry-relative dependencies are context-sensitive → show the root rule explicitly in transitive examples and state that standalone compilation of a dependency uses a different root.
- IDs change from the predecessor → use schema 3 and document regeneration of derived JSON; never rewrite user source automatically.
- Relative canonical paths may contain `..` or reveal checkout structure → treat IDs as opaque, not filesystem access grants; permission checks remain canonical and separate.
- Filesystem mutation races remain → preserve the documented trusted-checkout assumption; do not claim a sandbox.
- SourceId semantics change in the CLI → update all source-collection, error-mode and DTO callers together; test Unicode/CRLF and relative entry paths.
- Future Git locators will need their own rules → defer URL normalization/revisions until Git loading is requested; keep current IDs opaque rather than inventing a provider framework.

## Migration Plan

1. Apply/synchronize the predecessor baseline before this change's delta specs. This follow-up explicitly replaces its namespace-global identity and importer-relative path decisions.
2. Establish focused red tests for entry-relative transitive paths and duplicate namespaces, then implement the loader/core contract changes and refactor green.
3. Add model-level uniqueness/visibility regressions, update composed DTOs/examples/docs and run native/single-text/WASM/package compatibility checks.
4. No automatic edits or fallback path resolution. Authors update transitive import paths to the entry context and regenerate composed output. Rollback restores predecessor code/specs and requires its old import paths and schema 2.

## Open Questions

None blocking. Repository URL/revision identity and workspace roots beyond the entry file's directory are deliberately deferred.
