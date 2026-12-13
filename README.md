# kontur

**Make architecture visible.**

Kontur is an open-source project for C4-based software architecture as code. Its goal is to make architecture models easy to describe, validate, and explore interactively within the IDE — initially locally for an individual or team, and later across multiple Git repositories.

The repository includes a local Rust DSL/model/validation pipeline, a JSON CLI, and a VS Code live-preview extension for Linux and macOS. Rust owns all eight architecture projections; the VS Code preview composes explicitly imported local workspaces, supports view/parameter selection, and presents claim provenance without choosing winners. LSP remains future work.

## Vision

Architecture descriptions should be maintained like source code: as text, versioned and reviewed through Git. A shared model provides different views of systems, containers, and their relationships.

Kontur aims to bring together three things:

- **Usability:** Modeling in VS Code with language support, clear diagnostics, and a local live preview.
- **Traceable architecture:** Git-versioned files remain the authoritative source. Diagrams and future central indexes are derived from them.
- **AI assistance:** Assistants should be able to understand and inspect models through MCP and prepare changes. Changes are made to source files and follow the normal Git review workflow.

The long-term goal is a federated architecture repository: teams maintain their models independently, while a consolidated view reveals relationships across teams.

## Core principles

- **Local first:** Modeling and visualization work offline, without an account or central service.
- **Our own Rust core:** The parser, architecture model, reference resolution, validation, and language server are developed in Rust.
- **Structurizr DSL as the first input format:** Kontur uses its own implementation and depends on neither the Structurizr server nor its libraries. Initial support covers a documented language subset; unsupported syntax produces explicit diagnostics.
- **One shared core:** VS Code support, the CLI, and the future service share model processing and validation.
- **Separate model and presentation:** The semantic architecture model remains independent of layout and visualization. Existing libraries will handle rendering and layout.
- **Open source throughout:** Kontur's own code is released under the [MIT license](LICENSE). Third-party dependencies retain their respective licenses.

## Roadmap

**Unified implementation roadmap:** [Single Core → Architecture as Context](docs/roadmap.md) tracks the Rust core, multi-source semantics, query API, Architecture Explorer and read-only MCP. The phase summary below remains a long-term product outline.

| Phase | Goal |
| --- | --- |
| **1. Local modeling** | Describe, validate, and visualize architecture in a local workspace within VS Code. |
| **2. Local AI assistance** | Query models, check consistency, and prepare changes to local files through MCP. |
| **3. Reference external models** | Include other teams' architecture workspaces from Git repositories at pinned versions. |
| **4. Consolidated central view** | Aggregate team models and explore them through search, a web interface, and read-only MCP access. |

## Current focus: local modeling

The first milestone focuses on local workspaces for an individual or team. The Rust core and VS Code preview compose complete, namespaced local files through `!external`; the preview remains attached to one `.dsl` or `.kontur` entry and its declared architecture views.

## Supported DSL elements and views

Kontur implements its own documented, Structurizr-inspired DSL in Rust. A workspace can declare people and actors; organizations and teams; software systems and platforms; containers, services, datastores and components; APIs and topics; business processes; and deployment environments, nodes and instances. Platform capabilities/environments and stage-specific API/system bindings are supported. Relationships cover ownership and responsibility, C4 dependencies, API provision/consumption and publishing/subscribing, flows, capability use, and deployment. Elements also support descriptive/technical metadata, tags, application stages, typed responsibilities and source evidence. `!external` composes local workspace files without merging identities; optional consumer-owned correlations explicitly relate imported software systems. Unsupported syntax is diagnosed rather than ignored.

The Rust core projects these eight declared view kinds; the VS Code preview lets you choose a view and its applicable parameters:

| View | Shows | Selectors |
| --- | --- | --- |
| `landscape` | Root systems, platforms, actors and system interactions | Layout direction |
| `containers` | Containers/APIs, relevant participants and system boundaries | System/platform scope, explicit includes, layout direction |
| `components` | Components, incident relationships and parent boundaries | Scope, layout direction |
| `apis` | An API and its providers/consumers | API scope, layout direction |
| `ownership` | Systems, APIs, processes and responsible organizations/people | Layout direction |
| `deployment` | An environment's nodes, instances and applicable bindings | Environment, application stage, optional scope, layout direction |
| `platformCapabilities` | Platform capabilities/environments and stage-specific bindings | Application stage, optional scope, layout direction |
| `technicalDependencies` | Capability graph and concrete API interactions | Application stage, optional scope, layout direction |

Layout directions are `lr`, `rl`, `tb` and `bt`. See the [complete supported DSL reference](docs/dsl-subset.md) and [migration examples](examples/migration/README.md) for syntax, composition/correlation rules and behavior details.

Implemented in this slice:

- A documented Kontur implementation of the supported Structurizr-inspired DSL: people, organizations, systems/platforms, containers/components, APIs/topics, relationships, metadata, responsibilities, deployments, bindings, correlations, and eight architecture views. Unsupported constructs produce explicit diagnostics.
- The Rust parser, architecture model, reference resolution, semantic validation and view projection shared by the CLI and preview.
- A VS Code preview opened with **Kontur: Open Preview**. It reflects unsaved edits, provides Rust-selected views and parameters, reports diagnostics, retains the last valid diagram as stale on errors, and preserves selection and pan/zoom through edits and webview recreation. Visible elements, correlated claims, definitions and evidence navigate to their source; the editor cursor highlights matching visible declarations.
- Offline native CLI composition through importer-relative `!external "relative/path" as alias`, entry-relative source identities, direct-import symbol resolution and schema-4 JSON with per-workspace and import-alias provenance. See the [external workspace example](examples/external-workspaces/README.md) and [loading limits](docs/dsl-subset.md#native-cli-local-composition).
- A native VSIX containing the Rust service executable and browser assets. The preview loads reachable external dependencies from trusted local workspace roots, reflects open unsaved buffers and tracks dependency recovery. At runtime it needs no separately installed Rust/Cargo or Node.js, network service, account or license server.
- A saved-file example and CI checks for formatting, linting, Rust/TypeScript contracts, package contents and browser behavior.

Still planned: an LSP with completion, hover and navigation. Composition is local-file only: no Git fetching, remote loading or `!include`; CI must check out dependencies and pass allowed roots. Relationships remain non-navigable; derived relationship evidence is available from endpoint details. The preview supports native Linux and macOS packages (x64 and arm64); additional hosts require acceptance testing. Mermaid layouts can be dense at Fit and may require zoom; layout parity or stability is not promised. See [the supported DSL](docs/dsl-subset.md), [migration fixtures and view notes](examples/migration/README.md), and [core/CLI/service contracts](docs/core-api.md).

**Overall milestone acceptance:** A team opens its repository in VS Code, describes systems with containers and labeled relationships, and visualizes and edits them locally. Diagnostics are clear, and diagram elements/evidence link back to their source declarations. The current migration change still requires review and merge before it is delivered.

## Getting started

### Install a development build

Download the native VSIX for your operating system and CPU from the [development pre-release](https://github.com/kodemaniak/kontur/releases/tag/dev). In VS Code, run **Extensions: Install from VSIX...** and select the downloaded file. No Rust or Node.js installation is needed. Download and reinstall the matching asset for updates; GitHub releases do not provide Marketplace auto-updates. SHA256 checksums are published alongside the packages.

### Build from source

Build from source requires Rust `1.94.1` (selected by `rust-toolchain.toml`), Node.js `22.12` or newer, `just` and the VS Code CLI. The package target is detected from the native Node.js host (Linux or macOS, x64 or arm64). The CI Linux baseline is Ubuntu 24.04 (glibc 2.39). The VSIX bundles the runtime binary and web assets, so these build tools are not needed to use it.

```sh
just vscode-install
```

Run from the repository root. The recipe installs both locked npm dependency trees before building the native VSIX. Use `just vscode-build` to package without installing.

Open a local `.dsl` or `.kontur` file and run **Kontur: Open Preview** from the Command Palette. The extension starts the bundled Rust preview service locally; it does not start a development server or write changes to source files. Select a declared view and applicable environment/stage parameters in the preview.

Run the CLI without the browser:

```sh
cargo run --locked -p kontur-cli -- view examples/orders-payments/workspace.dsl --view orders-payments
cargo run --locked -p kontur-cli -- view examples/external-workspaces/company/company.dsl \
  --view company-orders --allow-root examples/external-workspaces/bookshop
```

Run all local checks (install Chromium once with `npx playwright install chromium` if needed):

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cd apps/preview
npm ci
npx playwright install chromium
npm run verify
cd ../vscode
npm ci
npm run typecheck
npm run test:unit
npm run package
node scripts/checkPackage.mjs
npm run test:vsix
```

## Technical direction

The Rust core maintains the architecture model, stable element identities, and source locations. The browser-based visualization is separate from the core. The VS Code extension currently packages Mermaid assets and starts the Rust core as a managed JSON-lines stdio child process; the renderer remains replaceable. Third-party notices are generated into the extension package, including Mermaid's ELK dependency under EPL-2.0 and corresponding-source instructions.

The final visualization/layout library and packaging of the local core are still undecided. React Flow with ELK.js remains a candidate; Mermaid currently powers only the small local-preview slice. The spikes remain separate evaluation prototypes.

## Visualization spikes: interactive C4 candidates

**Question:** Can React Flow + ELK.js provide readable nested diagrams and predictable updates in an offline VS Code webview with a small amount of integration code?

Timebox: two development days, ending with a working demonstration and an adopt/reject/further-investigation recommendation. This evaluates the candidate; it does not commit the product to it.

### Scope

- Build an isolated TypeScript/React prototype under `spikes/visualization/`, using a fixed JSON view fixture with stable IDs and source locations. No parser or LSP is needed for this experiment.
- Include one person, two system boundaries, several containers, a database, and labeled relationships within and across boundaries. Include long labels and parallel relationships to expose routing problems.
- Use ELK for nested layout, edge routes and label positions; render those results in React Flow with custom C4 nodes. Keep layout state separate from the semantic fixture.
- Provide pan/zoom, keyboard selection, and scripted rename/add/remove updates. Preserve the viewport and existing positions for changes that do not affect geometry; provide an explicit re-layout action.
- Run the same viewer in a browser and a minimal VS Code webview. Bundle all assets and the layout worker locally. Clicking a node should open its fixture source location; an editor selection should highlight the corresponding node.
- Simulate an invalid-model update to verify that the previous diagram remains visible with a stale indicator. This tests presentation behavior, not DSL validation.

### Decision criteria and deliverables

- Nested boundaries, edge endpoints and relationship labels remain readable without manual repair in the representative fixture.
- Rename/add/remove updates preserve selection and viewport where applicable. Record movement of unchanged nodes and distinguish text-only updates from geometry/topology changes; stable layout must be demonstrated, not assumed.
- Verify keyboard navigation, light/dark themes, and offline operation in VS Code, including worker loading under the webview's content security policy.
- Record initial layout and update timings for the small fixture and an approximately 100-node fixture, with machine details. Check whether pan/zoom stays responsive during layout.
- Leave runnable instructions, before/after screenshots, a small automated check for the nested-layout mapping and source-ID preservation, and a short decision note describing failures and integration effort. If this candidate fails, evaluate Sprotty + ELK against the same fixtures.

### Licensing to include in the spike

- React Flow is MIT-licensed. ELK.js currently declares `EPL-2.0 OR GPL-3.0-or-later`; use its EPL-2.0 option and verify the pinned package's license.
- Include third-party license texts and copyright notices in the distributable, plus instructions for obtaining the corresponding ELK source. Distributed modifications to ELK must also be made available under EPL-2.0; kontur's independent code remains MIT.
- Record exact dependency versions and source links in `THIRD_PARTY_NOTICES.md` alongside the spike, and check transitive dependencies before packaging. Carry these notices into any eventual extension release.
- References: [React Flow license](https://github.com/xyflow/xyflow/blob/main/LICENSE), [ELK.js package declaration](https://github.com/kieler/elkjs/blob/master/package.json), [EPL-2.0 terms](https://www.eclipse.org/org/documents/epl-2.0/EPL-2.0.txt).
