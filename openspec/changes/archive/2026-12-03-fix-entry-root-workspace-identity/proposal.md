## Why

External workspace names and namespaces are not globally controlled, so they cannot safely identify imported workspaces. The entry workspace must also define one path context for every import, rather than allowing transitive imports to change the path base.

## What Changes

- **BREAKING:** Resolve every external path, including declarations in transitive dependencies, relative to the canonical entry workspace directory. Keep direct-import visibility and importer-local aliases unchanged.
- **BREAKING:** Identify each composed workspace by its canonical source path relative to that entry directory, not by its DSL name, namespace or alias. Deduplicate different import paths and symlinks that reach the same canonical file.
- Permit distinct files with equal workspace names, namespaces and local declaration IDs. Namespace remains optional syntax metadata, not an identity or uniqueness requirement.
- **BREAKING:** Emit native composed results as schema 3 with path-derived workspace and architectural IDs. Preserve legacy unnamespaced single-file schema 1 and single-text preview behavior.
- Validate unique resolved workspace identities and direct-import visibility in directly constructed domain models, not only through DSL resolution.
- Update examples, documentation and regression tests. No Git/network loading, alias-chain syntax, `!include`, VS Code composition or playground language expansion.

Acceptance: Company imports two different files with the same DSL name/namespace/local IDs through distinct aliases; a dependency's transitive import resolves from Company's directory. The offline CLI emits distinct source-based identities, deduplicates another spelling of the same target, and rejects a Company reference to a transitive target until Company explicitly imports it.

## Capabilities

### New Capabilities

None beyond the predecessor change.

### Modified Capabilities

- `local-workspace-loading`: Entry-root path resolution and canonical root-relative source identity.
- `workspace-composition`: Deduplicate by source identity, accept repeated display namespaces, retain local alias checks.
- `architecture-model`: Source-derived opaque workspace identity and collision-free architectural IDs.
- `reference-resolution`: Resolve aliases to source-derived identities without namespace uniqueness assumptions.
- `model-validation`: Reject duplicate resolved workspace IDs and references outside local/direct-import visibility.
- `composed-workspace-cli`: Schema-3 composed identity contract and unchanged legacy/single-text boundaries.

`local-workspace-loading`, `workspace-composition` and `composed-workspace-cli` are introduced by the still-unarchived `add-local-external-workspaces` change. This follow-up depends on that baseline; its delta requirements must be applied after the predecessor's specs, not as independent new capabilities.

## Impact

Affects the native loader, pure composition assembly, resolver, model/validation contracts, composed DTOs and their callers/tests under `crates/kontur-core` and `crates/kontur-cli`. Updates `README.md`, core/DSL documentation and `examples/external-workspaces`; no dependencies or new crates are needed. Source locations continue to show canonical filenames. The previous namespace-based schema-2 identity contract is superseded, with no automatic edits to user source files.
