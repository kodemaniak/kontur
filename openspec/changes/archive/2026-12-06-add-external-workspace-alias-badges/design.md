## Context

Composed preview results currently identify each selected item by canonical `workspaceId` and include workspace names, but they omit the import alias used by the entry workspace. The renderer therefore adds a workspace-name hint to Mermaid labels, while the actual alias-to-target relationship already exists in Rust composition data. The preview service and CLI own serialized result DTOs; TypeScript validates those results before the shared Mermaid presenter consumes them.

## Goals / Non-Goals

**Goals:**
- Carry the entry workspace's direct import aliases across the composed-result boundary, tied to canonical target workspace IDs.
- Render one small, escaped badge per direct alias on externally owned visible elements and system boundaries.
- Make the new composed-result contract explicit and reject malformed alias provenance before presentation.

**Non-Goals:**
- Change DSL parsing, resolution, import visibility, or the semantic model.
- Annotate relationships, change their labels, or add workspace boxes.
- Change legacy single-workspace rendering or expose aliases as navigable source locations.
- Show aliases of transitive imports as though they were direct imports of the entry workspace.

## Decisions

1. **Add direct import provenance to composed output, not the domain view items.** Serialize the entry workspace's direct imports as ordered `{ workspaceId, alias }` records. Source the records from the loaded composition's existing import edges and canonical workspace IDs. This keeps syntax/provenance out of architecture elements while giving the host boundary the information the renderer needs. Recomputing aliases from item IDs or workspace names is not reliable.

2. **Version the composed result as schema 4.** Schema 3 cannot guarantee the new required alias table, so composed success and error DTOs use version 4; legacy schema-1 output is unchanged. The service envelope remains its existing version and correlates the result as before. The checked TypeScript contract accepts legacy schema 1 and composed schema 4, validates every import record and its workspace reference, and rejects older composed schema 3 rather than inferring an alias.

3. **Use aliases as visible badges, without replacing model labels.** The Mermaid adapter appends compact HTML label markup containing only each alias, escaping it with the existing display-text escaping path. External elements and their system boundaries receive badges; relationship labels remain as authored. Multiple direct aliases for one target produce multiple badges in declaration order. Main-workspace items and legacy results receive none.

4. **Keep accessibility provenance in the presenter.** Accessible labels identify the imported alias or aliases in addition to the element/boundary name, while the visible badge itself contains only the alias. This preserves orientation for assistive-technology users without putting explanatory text inside the badge.

## Risks / Trade-offs

- [The composed-result schema change rejects stale schema-3 service output] → Update the bundled CLI and extension contract together; retain legacy schema-1 support and return a clear unsupported-version diagnostic.
- [A target imported under multiple aliases may have repeated badges] → Preserve every direct alias in declaration order as specified; this reflects the actual names available to the entry workspace.
- [Mermaid HTML labels can be sensitive to escaping and renderer markup] → Reuse the current strict Mermaid configuration and label escaping, and cover hostile aliases plus rendered SVG behavior in tests.
- [Import records may reference absent workspaces or include duplicates/malformed aliases] → Validate exact record shape, canonical workspace membership, alias strings, and record ordering at the transport boundary; reject invalid results rather than repairing them.

## Migration Plan

Update Rust composed DTO serialization and fixtures, then the TypeScript schema validator and renderer together. The service's JSON-line envelope version does not change; only its nested composed result version changes. Ship the bundled service and its consumer in the same extension package. Rollback is a package rollback to the prior matched service/consumer pair; no source-file or persisted-data migration is needed.

## Open Questions

None. The proposal's choices are treated as the intended behavior: badges on external elements and boundaries, no relationship badges, and one badge per direct alias in declaration order.
