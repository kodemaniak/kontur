# DSL and view acceptance examples

These are retained end-to-end examples for the supported Rust DSL, composition, correlations, claim reconciliation, and VS Code architecture preview. The packaged Linux x64 acceptance test opens `company.kontur`, exercises all eight declared views and applicable parameters, checks conflict evidence/navigation, and verifies invalid-to-valid recovery. These files are ordinary source examples; the extension never saves or rewrites them.

## Retained behavior inventory

The migrated language covers workspaces/namespaces; organizations, teams and people; software systems/platforms; containers (`service` and `datastore` aliases) and components; APIs and topics; actors and business processes; deployment environments, deployment/infrastructure nodes and system/container instances; descriptions, technology, protocol, style, interaction, lifecycle, contract, external/kind/url/email metadata, stages, typed responsibilities and relationship evidence; platform capabilities/environments, `usesCapability`, `runsIn` and stage/environment bindings. Relationships include ownership, C4 dependencies, API interactions, publishing/subscribing and person-to-element flows. Invalid references and incompatible relation kinds produce located diagnostics. Container tags and explicit include lists remain supported alongside the migrated automatic view behavior.

The eight reference view kinds and their current projection behavior are:

| View | Baseline membership/behavior | Parameters in the reference |
| --- | --- | --- |
| `landscape` | Root systems/platforms and actors; derives system edges from shared API interactions and direct dependencies. | layout direction |
| `containers` | Containers and APIs; scoped mode includes related participants and parent boundaries. | system scope, layout direction; explicit include lists are supported by the Rust DSL |
| `components` | Components and their incident relationships, with parent boundaries; current Playground ignores a declared scope and falls back to containers when there are no components. | scope (known baseline limitation), layout direction |
| `apis` | APIs plus their providers/consumers. | API scope, layout direction |
| `ownership` | Systems, platforms, APIs, business processes and responsible organization elements; responsibility and ownership relations. | layout direction |
| `deployment` | One deployment environment, its nodes/instances and applicable API/capability bindings. | deployment environment, application stage, optional system/platform scope, layout direction |
| `platformCapabilities` | Platform/capability/environment relationships, stage-specific bindings and derived participant edges. | application stage (defaults to `prod`), optional scope, layout direction |
| `technicalDependencies` | The platform capability graph plus concrete API interactions instead of collapsed derived participant edges. | application stage (defaults to `prod`), optional scope, layout direction |

The Playground generates per-system container views and per-API views in addition to declared views, and generates the two platform views when a platform exists and no unscoped equivalent is declared. Layout directions are `lr`, `rl`, `tb` and `bt`. Equivalent evidence is retained; distinct singular claims are shown as conflicts with source provenance, additive facts remain additive, and no source is silently preferred. Duplicate edges are combined only when source, target, kind and rendered label match; evidence is accumulated. Correlation is deliberately not inferred from matching names.

## Fixture coverage

- `bookshop.kontur` covers people/teams/organization, actors, business processes, systems/platforms and metadata, containers/tags, components, APIs/topics, responsibilities, typed relationships, deployment, bindings, all eight declared view kinds and their parameters.
- `platform.kontur` is a directly imported workspace with a platform-owned system declaration and corroborating/differing claims.
- `company.kontur` demonstrates direct `!external` imports, consumer-owned system correlation, a consumer claim, and a relationship/view using the logical system. The correlation is local to this file; it does not rewrite either imported workspace.

The former browser Playground's visual language was used as a starting point: semantic node colors, compact labels, clear stale/conflict/provenance states, and a neutral canvas. Manual inspection of all eight views in the packaged VS Code preview found that the API and component views can be sparse, while ownership and platform/technical views are denser and benefit from Fit/zoom. Claim evidence lists can be long; their controls now wrap in narrow panes instead of forcing horizontal scrolling. The Mermaid layout is intentionally not pixel-identical. Accessibility, inert source text, readable states and offline operation remain required.

## Intentional migration differences

| Former browser behavior/syntax | Kontur behavior/example |
| --- | --- |
| Selecting multiple browser sources merges matching namespace/local-ID declarations into generated identities. | `!external` composes distinct source identities and never reconciles them implicitly. `company.kontur` uses `correlations { bookshop_identity = sameSystem shop.shop, platform.shop { ... } }` for an explicit consumer-owned root-system assertion. |
| A merged source value can appear to be one value even when evidence differs. | Correlation preserves source claims. Conflicting names/descriptions remain grouped by value with every source occurrence; the logical label is the consumer correlation ID when names conflict. |
| The browser workbench stores source selection and drafts and offers reference/export UI. | These are browser-only and intentionally have no migration target; VS Code files remain authoritative and local. |
| The Playground component view currently ignores its declared scope and falls back to containers when no components exist. | This behavior is retained as the initial view-projection acceptance baseline and documented as a limitation, not treated as an intended redesign during migration. |

The correlation snippet above is the replacement for implicit same-namespace merging; it is not an alias for an imported system and does not change imported files. Only distinct root software systems from direct imports are valid members. A platform, local declaration, nested group, duplicate member or overlapping group is an error.
