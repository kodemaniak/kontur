# Rust core and CLI contracts

The Rust core accepts source text and returns owned, renderer-neutral records. It performs no filesystem, process, network, stdout or renderer I/O. The CLI owns file access, command arguments, JSON DTOs and human line/column formatting. These are initial internal APIs, not a stable public SDK.

## Module boundaries

| Module | Public contract | Owns | Depends on |
| --- | --- | --- | --- |
| `source` | `SourceFile`, `SourceId`, `SourceSpan`, `SourceLocation`, `SourceCollection` | UTF-8 byte ranges, unique snapshots and 1-based Unicode-scalar locations | Standard library |
| `diagnostic` | `Diagnostic`, `DiagnosticCode`, `Severity`, `sort_diagnostics` | Stable error categories and related locations | `source` |
| `parser` | `parse(&SourceFile) -> Result<ParsedWorkspace, Vec<Diagnostic>>` | Pest grammar, Pest tree lowering and unresolved syntax records | `source`, `diagnostic` |
| `composition` | `assemble(entry, parsed_sources, imports) -> Result<ParsedComposition, Vec<Diagnostic>>` | Import graph integrity, deterministic traversal, source-key/alias checks and cycle rejection | `parser`, `source`, `diagnostic` |
| `model` | `Workspace`, typed IDs, `Element`, `Relationship`, `ViewDefinition`, `ResolvedView` | Semantic records, stable explicit IDs, containment, source metadata | `source` |
| `resolve` | `resolve(&ParsedWorkspace)`, `resolve_composition(&ParsedComposition)` | Local and direct-alias symbol lookup; source-qualified identities | `parser`, `composition`, `model`, `source`, `diagnostic` |
| `validate` | `validate(&Workspace)`, `validate_composition(&ComposedModel)` | Resolved model/view invariants across all workspaces | `model`, `source`, `diagnostic` |
| `view` | `project(&Workspace, &ViewKey)`, `project_composition(&ComposedModel, &ViewKey)` | Explicit membership, parent boundaries and relationship closure | `model`, `source`, `diagnostic` |
| core facade | `compile_view`, `compile_composed_view` | Ordered parse/resolve/validate/project composition | Core modules above |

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

When the entry declares a namespace or any external workspaces, the native CLI emits schema 3. Success adds `mainWorkspaceId` and ordered `workspaces`; each selected node, boundary and relationship also carries `workspaceId`. Workspace IDs are canonical entry-relative paths with `/` separators, `..` for siblings and percent-escaped UTF-8 bytes except letters/digits/`-._~/`; architectural IDs append `#<local-id>`. Schema-3 failures contain diagnostics only. A single unnamespaced file remains schema 1 with unchanged bare IDs and fields. The native loader accepts repeatable `--allow-root` directories; defaults to the entry file's directory; and caps each file at 5 MiB, total distinct text at 20 MiB, sources at 128 and dependency-chain edges at 32. Each import, including transitive imports, resolves from its canonical declaring file's parent; permission roots do not change this base. There is no network/Git loading or `!include`; CI must check out dependencies locally and pass sibling roots. Canonicalization plus root checks are not race-proof against hostile concurrent filesystem mutation.

Error diagnostics carry a stable `code`, `severity`, `message`, nullable source `location` and optional related locations. File-read and argument errors have a null location. `schemaVersion` changes only with an intentional transport contract update; the TypeScript preview validates it and rejects malformed or inconsistent records before rendering.

## VS Code preview service

The VS Code extension starts the packaged `kontur preview-service` executable as a managed child process, without a shell. It reads UTF-8 JSON Lines from stdin and writes one response line to stdout for each request. It does no file, network or renderer I/O; the host supplies the current unsaved document text.

Request envelope version 1 is strict and rejects unknown fields:

```json
{"schemaVersion":1,"revision":1,"documentUri":"file:///workspace/model.dsl","text":"workspace \"Example\" { ... }"}
```

`revision` must be a positive JavaScript-safe integer and `documentUri` must be nonempty. Each request and response line is limited to 5 MiB. The service handles requests in order; the host matches responses using both `revision` and `documentUri` and discards superseded results.

Responses echo `schemaVersion`, `revision` and `documentUri`. `result` uses the CLI result shape above: `status: "ok"` includes the selected view, while `status: "error"` includes DSL diagnostics. A DSL error is a normal response and does not stop the service. Malformed JSON/envelopes, unsupported protocol versions, invalid envelope values, incomplete/oversized frames, or output failures terminate the process with exit code 2 and a message on stderr; stdout contains no non-protocol text. EOF on stdin is a clean shutdown.

The preview service and extension currently support one local `.dsl` file with one declared container view and reject namespace/import forms in their text-only protocol. Native CLI composition does not imply VS Code multi-file input. The Linux x64 package bundles both this service and all browser assets, so running the extension does not require Cargo, a separately installed Node.js, a local server or network access.
