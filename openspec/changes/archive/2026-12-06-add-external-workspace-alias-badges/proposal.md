## Why

The composed preview currently labels external items with a verbose workspace name, which can be ambiguous when names are repeated and does not match the identifier authors use in `!external` references. Showing the entry workspace's import alias makes the item's origin recognizable in the same terms as the DSL.

## What Changes

- Replace external workspace name hints in the diagram with small badges containing only the entry workspace's import alias.
- Preserve enough checked alias-to-workspace provenance in composed results for the renderer to label external items correctly, with a new composed-result schema version.
- Keep workspace names, namespaces, element labels, relationships, and legacy single-workspace rendering otherwise unchanged; badges are visual provenance, not semantic model data.
- When the entry imports the same target under multiple aliases, show one alias badge per direct alias, in declaration order.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `composed-workspace-cli`: Version composed native CLI JSON as schema 4 and expose the main workspace's ordered direct-import aliases.
- `local-preview-service`: Expose the main workspace's direct import aliases in composed success results, mapped to canonical workspace IDs.
- `local-mermaid-preview`: Render alias-only external-workspace badges on externally owned visible elements and system boundaries; do not annotate relationship labels.

## Impact

Update the native composed-result DTO and checked TypeScript contract, shared Mermaid label/presentation path, Rust-to-TypeScript fixtures, and focused renderer/browser tests. The CLI's composed JSON schema version changes; single-workspace output stays unchanged. No DSL or core semantic behavior changes; the alias data already exists on workspace import edges.
