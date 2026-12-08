## Context

The VS Code preview currently compiles one supported Rust DSL subset and renders one container view. `apps/playground` has an independent JavaScript parser, validator, merger, eight Mermaid views, conflict report, and a distinct visual style. Its browser workbench features (source selection, browser persistence, language-reference dialog and DSL download) are not part of this migration. Rust remains the sole owner of language and architecture semantics; VS Code and the shared TypeScript presenter are hosts/presentation.

The local `!external` composition path preserves distinct workspace identities and currently rejects duplicate workspace identities. It must not be changed into implicit reconciliation. A consuming workspace may instead make an explicit identity-correlation assertion about imported declarations. That assertion is local to the consumer and does not edit or override the imported workspaces.

## Goals / Non-Goals

**Goals:**
- Port the Playground DSL capabilities and eight view projections into Rust, refining syntax where that improves consistency.
- Present selectable views and applicable parameters in VS Code, using the Playground’s visual style in the shared preview.
- Preserve source assertions and provenance while supporting explicit consumer-owned element correlations and visible disagreements.
- Remove the duplicate Playground implementation and publication pipeline only after VS Code acceptance coverage proves the intended functionality.

**Non-Goals:**
- Migrating the browser workbench, source-selection/reconciliation controls, local browser storage, or Playground-only export/reference UI.
- Inferring identity from matching names, silently resolving conflicting claims, mutating imported sources, or introducing organization-wide authority rules.
- Changing the security/permission model or adding Git/network loading, a hosted service, or new runtime dependencies.
- Replacing Mermaid or introducing renderer/layout logic into the Rust semantic core.

## Decisions

### Rust owns the expanded DSL and semantic pipeline

Extend the existing parser → reference resolution → validation → model → projection pipeline. Each layer receives typed data from the preceding layer and returns typed records or source-located diagnostics; the model and projections do not depend on DSL syntax, host I/O, transport DTOs, Mermaid, or browser frameworks. Keep existing single-file and `!external` composition contracts working unless a separately specified contract change is required.

Alternatives: Keep the JavaScript parser and port only its output to the plugin, or implement a second plugin parser. Both retain duplicated semantics and do not provide one source of truth.

### Keep imports and identity correlation distinct

`!external` continues to load complete, independently identified workspaces. Existing source-key-qualified identities remain unchanged: a source-derived identity is allowed; raw filesystem APIs/paths do not enter domain logic. The first correlation contract is deliberately small:

```text
correlations {
    orders = sameSystem a.order_processing, b.order_processing {
        description "Order processing across business units"
    }
}
```

The optional workspace-level `correlations` block follows `model` and precedes `views`. `sameSystem` correlates only software systems, including the `system`/`softwareSystem` syntax aliases; platforms are a distinct kind and excluded initially. Each named group has at least two distinct systems from direct imports. Its identifier shares the consumer's declaration namespace, and its logical ID is the usual `<consumer-source-key>#<identifier>`. The name is not an alias for the first member. Groups are disjoint within a consumer: repeats, overlap, nested group members, local members, incompatible kinds, and undeclared members are errors. There is no implicit transitive closure or child correlation. Restricting the first contract to root software systems avoids uncertain parent-compatibility and nested-identity rules; broader element correlation is deferred.

The consumer can use the named logical system in its own system-compatible relationship endpoints and view scopes/selections. The optional block accepts scalar system metadata (`name`, `description`) and responsibilities using the same forms as ordinary system metadata. These become consumer-attributed claims, never overrides. Member claims stay intact. The group's explicit identifier provides identity, not a preferred display name; whenever name claims disagree, display the group identifier and expose every differing name, including any consumer name claim, as a conflict.

Correlations affect only the declaring consumer's selected views and claim summaries. Imported consumers' correlation groups are validated but are not inherited as identity mappings by another consumer. Source declarations remain independently addressable. When a view selects a correlated member or the logical system, the projection uses one logical system node/boundary with the union of selected source relationships and source locations. Unselected siblings/children are not implicitly added by correlation. Containers retain original source IDs and parent IDs, with a separate projected logical-boundary mapping. All original relationship IDs/evidence are retained; remapping must not silently erase parallel relationships. Self-edges produced by remapping remain marked with their original endpoints. Logical nodes expose all member declarations and the consumer assertion, never an arbitrarily selected declaration.

The pure correlation module accepts resolved model assertions and returns `Result<CorrelationIndex, Vec<Diagnostic>>`; the index maps source system IDs to consumer-owned logical IDs and retains member/claim spans. Structural incompatibility is a validation error and returns no successful compilation or reconciliation. Valid scalar disagreement is instead a successful result with conflict summaries. No name matching or source mutation occurs.

In the preview, a correlated logical node uses the group identifier as its label whenever member names disagree; it shows a visible conflict indicator and an accessible details panel. The panel groups each scalar field by exact value and lists every evidence occurrence (source/workspace and declaration location), including consumer assertions. Additive responsibilities are listed with their evidence. Repeated equal claims show corroborating evidence, while absent claims are omitted/unknown rather than rendered as disagreement. Selecting evidence navigates to that exact source occurrence; no value is highlighted as preferred. This interaction is deliberately limited to correlation/claim details, not a general source-selection workbench.

Alternatives: Treat equal namespace/ID or display name as automatic identity, or make imports merge by default. Both can conflate distinct systems and make identity depend on accidental naming. Put the correlation in a global registry, which conflicts with local-first, Git-authoritative ownership.

### Reconcile claims without selecting a winner

Expose `reconcile(&ComposedModel, &CorrelationIndex) -> Result<ClaimSummary, Vec<Diagnostic>>` over a validated model. It retains every source and location and returns deterministic agreeing, complementary, and conflicting claims; invalid supplied indices return diagnostics. For the first system-only contract, `name` and `description` are singular text fields compared by exact parsed value, without case folding or guessed equivalence. Missing fields are unknown. Responsibilities, tags and declared application stages are additive; responsibility equality uses role plus resolved assignee identity. Different source assignees are not guessed to be the same person. Consumer claims follow the same rules as member claims and have no priority. Values are ordered by member declaration order followed by consumer claims; that ordering is not authority. Structural errors stop validation before reconciliation. Generic API/topic reconciliation and organizational authority policy are deferred; the Playground's additive topics remain supported as ordinary API semantics, not API identity merging.

Alternatives: Choose the first/importing workspace’s value, treat every repeated value as a conflict, or treat every field as additive. These lose evidence or misclassify meaningful differences. Organization-specific authority policies are deferred until concrete governance requirements exist.

### Project all views in Rust; keep presentation in the shared adapter

Add typed projections for `landscape`, `containers`, `components`, `apis`, `ownership`, `deployment`, `platformCapabilities`, and `technicalDependencies`. Projection owns membership and semantic edge derivation, accepts explicit view selection/parameters, preserves stable identities and sources, and returns renderer-neutral records. The presenter renders those checked records with Mermaid and applies the Playground’s visual language through shared Mermaid/CSS configuration. It does not duplicate selection, reconciliation, or DSL rules.

The first migration baseline is the current Playground `selectView`, `landscape`, `technicalView`, and `deploymentView` behavior in `apps/playground/src/transform.js`, and generated view choices in `src/app.js`. Preserve representative input/output selections in checked-in fixtures before deletion. Retain its current component-scope behavior as a documented limitation rather than silently redesigning it. Scope refinements, redesigned edge derivation, and richer view semantics are later changes. Existing Rust explicit include-list container views keep their exact selection/parallel-edge behavior; Playground-style automatic/wildcard views use the baseline rules. Derived edges are projection records with contributing source evidence, never fabricated declarations in the model.

### Version changed host contracts explicitly

Keep the legacy sole-view helper for callers that request it; it still rejects zero/multiple views, but accepts any documented supported single view. VS Code uses explicit selection, not that helper. Replace service envelope version 2 with version 3 and expanded result schema 5, shipped atomically with the extension; reject old service envelopes clearly. Preserve legacy CLI schema 1 and composed schema 4 for existing explicit container views without correlation, and use result schema 5 for expanded selections. Request selection is null for discovery/default selection or a typed key/parameter tuple. Discovery returns ordered main-workspace view descriptors, parameter choices, and the selected key; the first declared view is the initial default. It does not select dependency views. Each selected result carries its selection and correlation/claim metadata in addition to the current source/dependency records. Existing limits, roots, strict validation, source coordinates, and recoverable failures remain unchanged. Core orchestration is resolve → validate → correlate → reconcile → project; presentation never performs those semantic operations.

Alternatives: Port the Playground transformer to TypeScript or store view-derived edges in the model. Both duplicate semantic behavior or contaminate the renderer-independent model.

### Selection freshness and viewport policy

View/parameter changes increment the existing session revision just like source edits and immediately mark the displayed diagram pending/stale. Requests and results carry a selected view key and parameter tuple; the host and presenter check both revision and selection before committing output. The first declared view is the initial default only. Keep the chosen stable key while it exists. If it disappears or its parameters become invalid, retain the last diagram as stale with a diagnostic and prompt for explicit selection; do not fall back automatically. Return available choices alongside selection errors when discovery succeeds so the user can recover without editing source.

For source updates within the same view/parameter tuple, retain the existing relative viewport-continuity policy. A different view or parameter tuple fits its first successful render. Recreating the webview restores the current selection, last-valid result, viewport and pending/error status. Keep the last-rendered selection distinct from a newer requested selection so stale restoration never relabels an old diagram as the new view. Per-view viewport history is deferred.

### Declaration navigation and evidence details

Single click selects and exposes details without moving the editor. Double-click or Enter navigates to the declaration represented by that item. New ordinary elements (APIs, components, capabilities, environments, organization records, topics and deployment nodes) use their own declarations; deployment instances navigate to their instance declarations and expose their referenced definitions in details. Correlated logical systems navigate to the consumer's correlation assertion, with each original member and claim occurrence independently available in details. All relationship edges remain non-navigable initially; derived edges expose their contributing source evidence in selected endpoint details rather than inventing a declaration.

Use the existing host-owned source mapping: webview messages carry only validated target IDs and rendered revision, never arbitrary paths/ranges. Extend mapped targets to include claim occurrences, correlation assertions and evidence records; the host resolves them only within current permitted loaded sources. Stale diagram/detail targets are disabled. Recheck freshness after asynchronous opening, and retain Unicode coordinate conversion and entry-session binding.

### Visual direction is manually reviewed, not a hard parity gate

Use the Playground's diagram styling as a starting point, adapted to the compact VS Code preview rather than its browser workbench. Inspect all eight views manually and record observations; exact styling is expected to evolve. No automated screenshot baseline, pixel match or mandatory visual-equivalence threshold is required for migration acceptance/removal. Semantic parity, accessibility, readable focus/selection/conflict/stale states, inert text and offline operation remain required. Fonts/resources must be packaged locally or use system fallbacks; do not add network fetches for styling.

### Extend the existing examples into the feature catalog

Extend the repository's existing architecture examples—not merely a parallel synthetic test corpus—so that together they demonstrate every supported DSL feature, all eight views and their parameters, external-workspace references, consumer-owned correlations, and complementary/conflicting claims. Keep examples readable as user documentation and use them as durable parser/core/VS Code acceptance fixtures. Exercise every view and view-specific parameter end to end, including invalid input, stale recovery, source navigation, and conflict provenance. Only after these checks pass remove `apps/playground`, its build/dependencies/artifacts, CI and Pages assembly, and obsolete Playground-only specs/docs.

Alternatives: Delete the Playground first and port from memory, or add tests disconnected from the user-facing examples. Both risk losing an executable reference or leaving the documented examples behind the actual language.

## Risks / Trade-offs

- [The Playground's JavaScript semantics contain undocumented behavior or bugs] → Treat its source/examples as migration evidence, not unquestionable specification; document deliberate refinements and cover accepted behavior in Rust tests.
- [Identity correlation can be mistaken for a claim that all attributes agree] → Model correlation separately from claims; show disagreements and provenance, and never choose a winner.
- [Correlating parent systems could imply child identity] → Initially correlate only root software systems; children retain source identities and are not inferred equivalent.
- [The broader DSL and views expand the Rust model substantially] → Port in vertical slices by domain/view, keep modules cohesive, and do not add generic plugin frameworks.
- [Styling will evolve and Mermaid layout varies] → Review it manually as a non-blocking visual direction; keep semantic, accessibility and offline checks mandatory.
- [Removing the Playground removes a public browser-only entry point] → Make removal the final gated phase and preserve documented examples and fixtures; disclose the product trade-off in release notes.

## Migration Plan

1. Extend existing examples and retain Playground projection outputs as fixtures; document refined syntax and the minimum correlation/claim contract above.
2. Extend the Rust model, parser/resolution, validation, correlation/reconciliation, and projections in test-first vertical slices, preserving old contracts where practical.
3. Extend CLI/service transport and VS Code view/parameter selection; update the shared presenter and styling. Keep current stale-state, navigation, viewport, security, and offline package guarantees.
4. Run all retained fixtures through native Rust and the packaged VS Code preview; verify all eight views, conflict evidence, invalid-to-valid recovery, and supported-host packaging.
5. Once acceptance passes, remove the browser Playground and its Pages/CI/build/distribution paths, update docs/specs, and run the complete repository verification.

Rollback before step 5 is to keep the Playground available as a reference. After removal, restore it only as an explicit product decision; user DSL/source files are never rewritten by this migration.

## Deferred refinements

- Correlation of containers/APIs/people, overlapping/transitive groups, inherited correlations and organization-wide claim precedence are out of this first contract.
- The eight views retain the Playground baseline, including current limitations; deployment `environment` and `stage` semantics remain unchanged.
- Exact visual styling can evolve after manual inspection; screenshots and pixel-equivalence acceptance are not prerequisites.
