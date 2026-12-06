# Supported Structurizr DSL subset

Kontur implements this subset itself using the private Pest grammar in `crates/kontur-core/src/parser.pest`. It is not a complete Structurizr DSL parser. Syntax outside this list fails with a diagnostic; it is never silently dropped.

## Workspace shape

Each file contains one complete named workspace, one model and one explicitly keyed container view. A workspace may declare a namespace and import complete local workspace files before `model`. The subset requires `!impliedRelationships false` because implied relationships are not implemented. Declarations use flat ASCII identifiers; element references may be local or use one direct import alias.

```structurizr
workspace "Example" {
    namespace "acme.example"
    !external "../shared/payments.kontur" as payments
    !impliedRelationships false

    model {
        user = person "User" "Description"
        system = softwareSystem "System" "Description" {
            app = container "Application" "Description" "Rust · HTTP/JSON"
            database = container "Database" "Stores records" "PostgreSQL" {
                tags "Database"
            }
        }
        uses_app = user -> app "Uses the application"
        stores_records = app -> payments.database "Reads and writes records" "SQL"
    }

    views {
        container system "system-containers" {
            include user app payments.database
            autoLayout lr
        }
    }
}
```

The view scope is a declared software system. Its explicit include list can contain people and containers, including elements owned by a directly imported workspace. Selecting a container adds its original system boundary, but does not add sibling containers. A relationship is displayed exactly when both endpoints are selected. A database is a regular container with the `Database` tag.

Every imported file must itself be a complete workspace. Namespace values, when present, are dot-separated segments matching `[A-Za-z_][A-Za-z0-9_-]*`; they are metadata and need not be unique. `!external "relative/path" as alias` is a workspace-header directive, and aliases are local to the importing workspace. References are exactly `alias.identifier`; imports are not re-exported, so a workspace can reference only its own declarations and declarations in its direct imports. Imported workspaces are fully loaded and validated, but their view selections do not affect the entry workspace's selected view.

## Supported declarations

- `id = person "name" ["description"]`
- `id = softwareSystem "name" ["description"] { ...containers... }`
- `id = container "name" ["description"] ["technology"] [ { tags "Tag[,Tag...]" } ]`
- `relationship_id = source_id|alias.id -> target_id|alias.id "description" ["technology"]`
- `container softwareSystem_id|alias.id "view-key" { include id|alias.id [id|alias.id ...] [autoLayout lr] }`
- Optional workspace header declarations: `namespace "acme.team"` and repeated `!external "relative/path.kontur" as alias`

People and systems may have descriptions. Containers may have a description and technology. Relationships require a description and may have technology. Names and metadata are double-quoted. `\"` and `\\` are the supported escapes. `//` line comments and `/* ... */` block comments are supported; line endings may be LF or CRLF.

## Not supported

Anonymous declarations, qualified declarations, references with more than two segments, `!include`, other workspace directives, implied relationships, relationship tags/properties, components, deployment models/views, other view kinds, `include *`, expressions, `exclude`, styles, scripts, manual layout and full error recovery are not supported. These constructs return explicit unsupported-feature diagnostics where recognized; malformed syntax returns syntax diagnostics. No input is accepted partially.

## Native CLI local composition

The native CLI loads only explicitly named relative local files. Every import path resolves from the canonical parent directory of the file declaring it, including imports declared in transitive dependencies; there is no entry-relative fallback. By default, targets must remain under the entry file's directory; add sibling checkout roots explicitly. These roots grant permission but never change the path base:

```sh
cargo run --locked -p kontur-cli -- view examples/external-workspaces/company/company.dsl \
  --view company-orders --allow-root examples/external-workspaces/bookshop
```

The loader rejects absolute/remote paths, non-regular files, invalid UTF-8, cycles and targets outside allowed roots. It accepts `.dsl` and `.kontur` files and validates contents rather than inferring syntax from extensions. Limits are 5 MiB per file, 20 MiB total distinct source text, 128 distinct sources, and 32 external edges in a dependency chain. Paths are canonicalized and checked before reading targets. This protects normal editor/CI use but is not a sandbox against another process concurrently replacing filesystem components; checkouts are assumed not to be hostile concurrent mutators.

Unnamespaced single-file inputs retain schema-1 IDs and JSON. Namespaced/composed CLI results use schema 4 with canonical entry-relative source keys and `<source-key>#<local-id>` identities, provenance on selected records, the entry workspace's ordered direct-import alias table, canonical per-file source locations and all loaded workspaces in deterministic dependency order. Source keys use `/`, may contain `..`, and percent-escape `%`, `#` and other bytes outside ASCII letters/digits/`-._~/`. Namespaces and display names may repeat across distinct files. Moving the whole checkout while preserving relative layout keeps IDs; moving one source changes its ID. A failure returns diagnostics only, never a partial view. Composition is local and offline; Git revision pinning, remote repository fetching, VS Code multi-file support and `!include` remain deferred. Reproducible CI should check out required sibling repositories and pass their roots explicitly. Import paths remain stable when a workspace is selected standalone or as a dependency, although IDs are relative to the selected entry.

`autoLayout lr` is a renderer-neutral layout direction hint. The core does not calculate positions or generate Mermaid.

## VS Code preview scope

On Linux x64, install the packaged Kontur extension, open a local `.dsl` or `.kontur` entry file and run **Kontur: Open Preview**. The session remains bound to that entry when focus changes or its editor closes. The native service receives open editor snapshots and trusted local workspace roots, then loads only reachable `!external` dependencies; unsaved buffers override disk for reachable existing files, and closed dependencies use disk. The preview updates on dependency edits and filesystem changes, recovers when a missing dependency is created, reports diagnostics, retains the last valid diagram as stale on errors, and preserves the viewport across edits and webview recreation. Single-click selects a visible person, container or system boundary; double-click or Enter navigates to its actual declaration file. The editor cursor highlights the narrowest matching visible declaration. Stale diagrams have no active source mappings. External workspace ownership is shown as a subtle hint without extra workspace boxes. There is no view picker or LSP in this slice; relationships remain non-navigable. The extension bundles its Rust service and web assets and needs no local server, Cargo, separately installed Node.js or network access at runtime. The package baseline is Ubuntu 26.04.1 x86-64 with glibc 2.43; musl/Alpine and other host architectures are unsupported.
