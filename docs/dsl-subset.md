# Supported Kontur DSL

Kontur implements a documented Structurizr-inspired language in Rust; it does not depend on Structurizr libraries or server. This is a supported subset, not a complete Structurizr DSL implementation. Unsupported syntax produces diagnostics rather than being silently ignored. The three files in [`examples/migration`](../examples/migration/README.md) are the executable reference for the full declaration and view corpus.

## Workspace and composition

Each file declares one named workspace with an optional namespace, zero or more direct local imports, a model, and views. Imports are resolved relative to the file declaring each import. `!external` composes distinct workspaces; it never merges records based on names or namespaces.

```kontur
workspace "Company" {
    namespace "demo.company"
    !external "bookshop.kontur" as shop
    !external "platform.kontur" as platform
    !impliedRelationships false

    model { ... }
    correlations { ... }
    views { ... }
}
```

Only direct import aliases are visible, as `alias.identifier`; imports are not re-exported. Files must be complete workspaces. `!impliedRelationships false` is required. Namespaces are metadata and need not be unique. Declarations and references use local identifiers; expanded identities are qualified by source key and remain stable across display-name edits.

## Supported architecture

The model supports people, actors, organizations, teams, software systems, platforms, containers, services, datastores, components, APIs, API topics, business processes, deployment environments/nodes/infrastructure nodes and deployment instances. It supports descriptive and technical metadata, tags, application stages, typed responsibilities and relationship evidence.

Relationships include ownership and responsibility (`partOf`, `developedBy`, `operatedBy`, `providedBy`, `customer`, `supportedBy`), C4 dependencies, API interactions (`provides`, `consumes`, `publishes`, `subscribes`), flows, capability use and deployment (`usesCapability`, `runsIn`). Platform bindings associate an API or system with a platform capability/environment for an application stage. References must resolve to compatible elements in the declaring workspace or a direct import.

Examples of nested declarations and relationships:

```kontur
shop = system "Bookshop" {
    stages dev, stage, prod
    owner commerce
    businessOwner anna
    orders = service "Order Service" {
        technology "Rust"
        checkout = component "Checkout Handler"
    }
    events = api "Order Events" {
        mode async
        topic created "orders.created"
    }
    orders publishes events.created
}
```

See [`bookshop.kontur`](../examples/migration/bookshop.kontur) for the complete supported metadata, relationship, deployment, binding and view syntax. Parsers preserve source spans for declarations, references, assertions, imports and view parameters; resolution, validation and projections are separate Rust core responsibilities.

## Explicit identity correlations and claims

When two imported software-system declarations represent one logical system, the consumer may assert that explicitly:

```kontur
correlations {
    bookshop_identity = sameSystem shop.shop, platform.shop {
        description "The customer-facing and platform-owned declarations describe one service."
        businessOwner customer
    }
}
```

Correlations are consumer-local, system-only, disjoint groups of at least two distinct directly imported systems. They do not change member identities, parentage, source claims or imported files; names alone never correlate records. Name and description claims are singular: differing values remain visible conflicts with all evidence. Responsibilities, stages and tags are additive. Missing claims mean unknown, not contradiction, and no claim is selected as authoritative. The preview exposes the consumer assertion, each member and individual claim evidence as separate source targets.

## Views

Rust projects eight declared view kinds into renderer-independent records; the VS Code preview renders those records with Mermaid. The view examples, selected memberships and known baseline limitations are documented in the [migration corpus](../examples/migration/README.md).

| Kind | Purpose | Applicable parameters |
| --- | --- | --- |
| `landscape` | Root systems/platforms/actors and derived system interactions | layout direction |
| `containers` | Containers/APIs and relevant participants within a scope | system/platform scope, layout direction, explicit include lists |
| `components` | Components, incident relationships and parent boundaries | scope, layout direction |
| `apis` | An API and its providers/consumers | API scope, layout direction |
| `ownership` | Systems, APIs, processes and responsible organizations/people | layout direction |
| `deployment` | One environment and its nodes, instances and applicable bindings | environment, application stage, optional scope, layout direction |
| `platformCapabilities` | Platform capabilities/environments and stage-specific bindings | application stage, optional scope, layout direction |
| `technicalDependencies` | Capability graph and concrete API interactions | application stage, optional scope, layout direction |

Layouts are `lr`, `rl`, `tb` and `bt`. The preview selects the first declared view initially, preserves the selected view and parameter tuple while valid, and does not silently replace a removed/invalid view. It retains the last valid diagram as stale and offers current choices for recovery.

## Unsupported syntax

This is not full Structurizr compatibility. Constructs outside the documented grammar—including `!include`, implied relationships, scripts/styles/manual geometry and unsupported element or relation forms—are diagnosed. Malformed input does not produce a partial successful model or projection.

## Native CLI local composition

The native CLI loads explicitly named relative local files only. Every import resolves from the canonical parent directory of the file declaring it, including transitive dependencies; there is no entry-relative fallback. By default targets must remain under the entry file's directory; add sibling checkout roots explicitly:

```sh
cargo run --locked -p kontur-cli -- view examples/external-workspaces/company/company.dsl \
  --view company-orders --allow-root examples/external-workspaces/bookshop
```

The loader rejects absolute/remote paths, non-regular files, invalid UTF-8, cycles and targets outside allowed roots. It accepts `.dsl` and `.kontur` files and validates contents rather than inferring syntax from extensions. Limits are 5 MiB per file, 20 MiB total distinct source text, 128 distinct sources, and 32 external edges in a dependency chain. Paths are canonicalized and checked before reading targets. This protects normal editor/CI use but is not a sandbox against another process concurrently replacing filesystem components; checkouts are assumed not to be hostile concurrent mutators.

Unnamespaced single-file inputs retain schema-1 IDs and JSON. Namespaced/composed legacy selections use schema 4; expanded selections and correlations use schema 5, with `<source-key>#<local-id>` identities, workspace ownership, import aliases, canonical source locations and typed projections/claim evidence. A failure returns diagnostics only, never a partial view. Composition is local and offline; Git revision pinning, remote repository fetching and `!include` remain deferred. Reproducible CI should check out required sibling repositories and pass their roots explicitly.

`autoLayout` is a renderer-neutral layout direction hint. The core does not calculate positions or generate Mermaid.

## VS Code preview

On Linux x64, install the packaged extension, open a local `.dsl` or `.kontur` entry file and run **Kontur: Open Preview**. The session remains bound to that entry when focus changes or its editor closes. The native service receives open editor snapshots and trusted local workspace roots, then loads only reachable `!external` dependencies; unsaved buffers override disk for reachable existing files, and closed dependencies use disk. Unsaved dependency edits, external file changes and missing-file creation update or recover the preview without saving source files.

Choose a declared view and applicable environment/stage parameters from the Rust-returned choices. Single-click selects a visible item and exposes claims/relationship evidence; double-click or Enter navigates only to a host-mapped declaration. Stale diagrams retain their SVG and viewport but have no active source targets. The extension bundles its Rust service and web assets and needs no local server, Cargo, separately installed Node.js or network access at runtime. The package baseline is Ubuntu 26.04.1 x86-64 with glibc 2.43; musl/Alpine and other host architectures are unsupported.
