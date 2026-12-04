## Context

The completed but unarchived `fix-entry-root-workspace-identity` implementation joins every import against `Loader.entry_root`. Consequently Bookshop's `platform.dsl` selects Company's adjacent Platform when composed, but fails when Bookshop is the entry. Independent workspaces cannot depend on the caller's directory layout to interpret their own declarations.

The predecessor's encoded canonical entry-relative identity contract remains useful and is not the path-resolution rule. Both predecessor artifacts remain historical context; their synchronization is still deferred.

## Goals / Non-Goals

**Goals:**
- Each source selects dependencies relative to its own canonical parent, independently of entry and current working directory.
- Preserve source-key encoding, schema 3, direct visibility, canonical deduplication, diagnostic spans and permission/resource limits.
- Demonstrate standalone Bookshop and Company composition using one shared Platform file.

**Non-Goals:**
- Globally stable IDs across different entry contexts, configurable resolution bases or fallback search paths.
- Core API changes, new abstractions/dependencies, automatic allowed roots, network loading or additional editor composition support.

## Decisions

### Resolve from the canonical declaring source

In `Loader::visit`, join the validated relative import path with the canonical importing file's parent. Retain `entry_root` exclusively for source-key generation and the existing default permission root. A missing parent must produce a host error rather than panic. A symlinked workspace resolves dependencies beside its canonical target, not beside the symlink spelling.

Reject entry-relative fallback: it would hide broken declarations and select different dependencies when files happen to exist beside a caller. Reject a configurable base: it adds ambiguity without serving independent workspace authoring.

### Preserve the existing host/core contract

`load(&Path, &[PathBuf]) -> Result<LoadedComposition, LoadFailure>` remains unchanged. The native host owns filesystem resolution, canonicalization, permissions and bounded reads. It passes the same typed parsed sources and import edges to `assemble`; core resolution, validation and projection continue to consume opaque source keys and resolved bindings, without filesystem knowledge. Failures retain source snapshots and the actual declaring import span; no partial successful model or view is returned.

Canonical file paths remain cache keys. Identity still uses the canonical file path relative to the selected entry directory, with existing percent encoding. Thus the same physical dependency is deduplicated within one composition, while standalone and composed invocations can legitimately assign it different IDs. No schema bump is needed because schema-3 identity structure is unchanged.

### Keep permission roots explicit

Resolving a dependency does not authorize reading it. Default permission remains the canonical entry parent; additional roots are interpreted relative to the process working directory and grant permission only. Canonical component-wise checks, symlink escape protection, cycles and byte/source/depth limits stay intact.

### Make the example independently usable

Move `company/platform.dsl` to `bookshop/platform.dsl`. Bookshop declares `platform.dsl`; Company directly declares `../bookshop/platform.dsl`. This makes the relative paths differ while resolving to one canonical target, and Bookshop works independently with its default root. Company keeps its direct Platform binding because transitive loading does not grant visibility. Keep repeated Bookshop/Platform metadata to continue demonstrating source-derived identity separation.

Document both commands from the repository root:

```sh
cargo run --locked -p kontur-cli -- view examples/external-workspaces/company/company.dsl --view company-orders --allow-root examples/external-workspaces/bookshop
cargo run --locked -p kontur-cli -- view examples/external-workspaces/bookshop/bookshop.dsl --view bookshop-internal
```

## Risks / Trade-offs

- [Existing entry-relative transitive declarations break] → Document the breaking correction and rewrite each path relative to its declaring file; do not silently try both bases.
- [Different entries produce different workspace IDs] → Explicitly preserve/document entry-scoped identity; verify the canonical dependency target, not equality of IDs between invocations.
- [Broad example permission root authorizes all example siblings] → Explain narrower repeatable roots and never expand permissions automatically.
- [Unarchived predecessor deltas conflict at synchronization] → Apply `add-local-external-workspaces`, then `fix-entry-root-workspace-identity`, then this correction when synchronization is separately authorized. Do not edit historical artifacts.
- [Canonicalization is not race-proof against hostile filesystem replacement] → Preserve the documented limitation; filesystem sandbox hardening is outside this correction.

## Migration Plan

Add focused failing regressions, change the loader's join base, then update fixtures/example layout and docs. Run contract checks before marking implementation complete. No persisted data or schema migration is required. Rollback would revert this correction's implementation and example changes together, not reset unrelated uncommitted predecessor work.

## Open Questions

None.
