## Why

Bookshop must load its own dependencies whether compiled independently or imported by Company. Resolving transitive imports from the entry directory makes the same Bookshop source select different files or fail depending on its caller, as demonstrated by the standalone example failure.

## What Changes

- **BREAKING:** Resolve each `!external` path relative to the canonical directory of the file declaring it, including transitive imports. Do not fall back to the entry directory.
- Preserve canonical entry-relative workspace IDs, schema 3, direct-import visibility, canonical deduplication, source diagnostics and explicit allowed-root permissions.
- Place the shared Platform beside Bookshop; make Bookshop import `platform.dsl` and Company directly import `../bookshop/platform.dsl`, so the independent and composed paths reach the same file while exposing an entry-relative decoy in regression coverage.
- Acceptance: the documented Company and standalone Bookshop commands both succeed offline and reach the same canonical Platform file; permissions remain explicitly required for sibling directories.
- Non-goals: changing identity encoding or JSON schema, automatic permission expansion, network/Git loading, `!include`, VS Code composition or playground language changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `local-workspace-loading`: Resolve imports from each declaring source rather than the entry directory, while retaining entry-relative identity and explicit permission roots. This capability exists in the completed, unarchived predecessor deltas; canonical spec synchronization remains deferred.

## Impact

- Native loader in `crates/kontur-cli/src/loader.rs`; loader and CLI acceptance tests, external-workspace fixtures and documentation.
- No changes to core semantic APIs, DTO schema, dependencies, preview service or WASM contracts are required.
- Supersedes only the import-path-base decision in `fix-entry-root-workspace-identity`. Both predecessor change directories and canonical specs remain untouched; eventual synchronization must apply predecessor deltas before this correction.
