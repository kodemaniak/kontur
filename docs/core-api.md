# Rust core and CLI contracts

The Rust core accepts source text and returns owned, renderer-neutral records. It performs no filesystem, process, network, stdout or renderer I/O. The CLI owns file access, command arguments, JSON DTOs and human line/column formatting. These are initial internal APIs, not a stable public SDK.

## Module boundaries

| Module | Public contract | Owns | Depends on |
| --- | --- | --- | --- |
| `source` | `SourceFile`, `SourceId`, `SourceSpan`, `SourceLocation`, `SourceCollection` | UTF-8 byte ranges, unique snapshots and 1-based Unicode-scalar locations | Standard library |
| `diagnostic` | `Diagnostic`, `DiagnosticCode`, `Severity`, `sort_diagnostics` | Stable error categories and related locations | `source` |
| `parser` | `parse(&SourceFile) -> Result<ParsedWorkspace, Vec<Diagnostic>>` | Pest grammar, Pest tree lowering and unresolved syntax records | `source`, `diagnostic` |
| `composition` | `assemble(entry, parsed_sources, imports) -> Result<ParsedComposition, Vec<Diagnostic>>` | Import graph integrity, deterministic traversal, source-key/alias checks and cycle rejection | `parser`, `source`, `diagnostic` |
| `model` | Workspace/composition records, typed architecture elements/relationships/views and projections | Semantic records, stable source-qualified IDs, containment, claims and source metadata | `source` |
| `resolve` | `resolve(&ParsedWorkspace)`, `resolve_composition(&ParsedComposition)` | Local and direct-alias symbol lookup; source-qualified identities | `parser`, `composition`, `model`, `source`, `diagnostic` |
| `validate` | `validate(&Workspace)`, `validate_composition(&ComposedModel)` | Resolved model/view/correlation invariants across all workspaces | `model`, `source`, `diagnostic` |
| `reconcile` | `reconcile(&ComposedModel, &CorrelationIndex)` | Source-preserving singular and additive claim summaries | `model`, `source`, `diagnostic` |
| `view` | Typed projections for all eight declared architecture views | View membership, parent boundaries and semantic/derived relationship selection | `model`, `source`, `diagnostic` |
| core facade | Legacy compile APIs and expanded parse/resolve/validate/reconcile/project orchestration | Ordered semantic pipeline; no transport or rendering | Core modules above |

`ParsedWorkspace` and its syntax records are owned by `parser`; Pest `Pair`, `Rule`, spans and errors are private. `Workspace` never contains AST nodes, transport DTOs, layout geometry or Mermaid data. The resolver diagnoses duplicate and unknown declarations/references but does not perform semantic validation. The validator can be called with directly constructed model values. Projection expects a validated model; it defensively reports missing keys and invalid selected members rather than panicking.

Identifiers are explicit DSL strings wrapped in `ElementId`, `RelationshipId` and `ViewKey`. Renaming a display name does not change identity; renaming the identifier does. Source spans use half-open UTF-8 byte offsets and retain their `SourceId`. Convert to future LSP UTF-16 positions only at that host boundary.

Composed models preserve each workspace separately. `WorkspaceId` is the opaque canonical source path relative to the entry directory; each architectural ID is `<source-key>#<local-id>`. Namespaces are optional display metadata and do not determine identity. Import aliases are stored as importer-local bindings and are not part of identity. A view key is local to its declaring workspace; `project_composition` selects only the main workspace's key. Selected elements, boundaries and relationships carry their declaring `WorkspaceId`, while their `SourceSpan`s continue to identify the original source file.

Stable diagnostic code strings include `syntax`, `unsupported-feature`, `duplicate-identifier`, `unknown-reference`, `semantic`, `view-not-found`, `composition`, `host` and `transport`. Source-derived diagnostics have a primary span; host diagnostics such as a file-read error may omit it. Diagnostics are ordered by source ID, byte offset and code.

## CLI JSON boundary

```sh
kontur view examples/orders-payments/workspace.dsl --view orders-payments
kontur view examples/external-workspaces/company/company.dsl --view company-orders \
  --allow-root examples/external-workspaces/bookshop
```

The command writes exactly one JSON document to stdout. Exit code is zero only for success; errors exit nonzero and never include a partial `view`:

```json
{"schemaVersion":1,"status":"ok","view":{"key":"orders-payments","scopeId":"order_hub","elements":[],"boundaries":[],"relationships":[],"layoutDirection":"lr"}}
{"schemaVersion":1,"status":"error","diagnostics":[{"code":"syntax","severity":"error","message":"...","location":{"file":"workspace.dsl","line":1,"column":1,"endLine":1,"endColumn":2}}]}
```

Success views carry selected `person`/`container` nodes, separate required system boundaries, relationships whose two endpoints are selected, and optional `lr` presentation hint. Nodes preserve `id`, `name`, `description`, `technology`, `tags`, nullable `parentId` and source location. Boundaries preserve `id`, `name`, `description` and source. Relationships preserve `id`, `sourceId`, `targetId`, `label`, optional technology and source. Locations use 1-based lines and Unicode-scalar columns; spans are half-open at the core boundary.

When the entry declares a namespace or any external workspaces, legacy explicit container selections use schema 4; expanded view selections and correlation-bearing compositions use schema 5. Expanded results add the selected key/parameters, ordered view descriptors/choices, typed renderer-neutral projection and source-attributed claim summaries. Both composed schemas carry `mainWorkspaceId`, ordered `workspaces`, direct-entry `imports`, owner IDs and canonical source locations; architectural IDs append `#<local-id>` to the canonical entry-relative source key. Failures contain diagnostics only. A single unnamespaced legacy file remains schema 1 with unchanged bare IDs and fields. The native loader accepts repeatable `--allow-root` directories; defaults to the entry file's directory; and caps each file at 5 MiB, total distinct text at 20 MiB, sources at 128 and dependency-chain edges at 32. Each import, including transitive imports, resolves from its canonical declaring file's parent; permission roots do not change this base. There is no network/Git loading or `!include`; CI must check out dependencies locally and pass sibling roots. Canonicalization plus root checks are not race-proof against hostile concurrent filesystem mutation.

Error diagnostics carry a stable `code`, `severity`, `message`, nullable source `location` and optional related locations. File-read and argument errors have a null location. `schemaVersion` changes only with an intentional transport contract update; the TypeScript preview validates it and rejects malformed or inconsistent records before rendering.

## VS Code preview service

The VS Code extension starts the packaged `kontur preview-service` executable as a managed child process, without a shell. The service reads UTF-8 JSON Lines from stdin and writes one response line to stdout for each request. It reuses the native local loader and shared semantic pipeline; it does no rendering or source writes.

Request envelope version 3 is strict and rejects unknown fields. It accepts an optional explicit view/parameter selection; null selects the first declared main-workspace view:

```json
{"schemaVersion":3,"revision":1,"entryUri":"file:///workspace/model.kontur","documents":[{"documentUri":"file:///workspace/model.kontur","text":"workspace \"Example\" { ... }"}],"allowedRoots":["file:///workspace"],"selection":{"viewKey":"Production deployment","parameters":{"environment":"model.kontur#production","stage":"prod"}}}
```

The entry URI and all document/root URIs must be local absolute `file:` URIs without query or fragment. The host passes complete snapshots of open `.dsl`/`.kontur` documents, but the loader uses them only for reachable existing files; reachable closed files fall back to disk and unrelated snapshots are ignored. Allowed roots are the entry directory plus trusted local workspace folders. They grant access but do not change importer-relative resolution. The loader retains its 5 MiB per-file, 20 MiB distinct-text, 128-source and 32-edge depth limits. Requests and responses are bounded to 128 MiB; revisions are positive JavaScript-safe integers. The service handles requests sequentially, and the host discards superseded results.

Responses echo `schemaVersion`, `revision` and `entryUri`, and include dependency records (`loaded`, `missing` or `unreadable`) for watcher recovery. Results use schema 1 for single unnamespaced legacy inputs, schema 4 for legacy composed container selections and schema 5 for expanded selections/correlations. Expanded successes include view choices, selected parameters, typed projections, original/definition/reference locations, correlations and complete claim evidence; invalid or missing explicit selections return diagnostics rather than a fallback. Failures retain discovered dependencies and source locations. Missing targets are exposed for watching only when their nearest existing canonical directory is permitted. DSL errors are normal responses; malformed JSON/envelopes, unsupported versions, invalid URI/snapshot values, incomplete/oversized frames or output failures terminate the process with exit code 2 and a message on stderr. EOF is clean.

The preview remains bound to one local `.dsl` or `.kontur` entry, supports all eight declared view kinds and applicable environment/stage selections, follows reachable dependency edits/external file changes/missing-file recovery, and maps visible declarations and evidence to source files. Invalid input retains the last valid SVG as stale and disables navigation; a valid recovery preserves the requested selection. The Linux x64 package bundles the service and browser assets and needs no Cargo, separately installed Node.js, local server or network access at runtime.
