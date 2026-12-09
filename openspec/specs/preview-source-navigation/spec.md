# Preview Source Navigation

## Purpose

Specify safe, revision-correct navigation and highlighting between visible items in the VS Code architecture preview and declarations in its bound DSL document.

## Requirements

### Requirement: Deliberate navigation from diagram to source
The preview SHALL map each current visible element and boundary to the declaration it represents using host-owned stable target IDs, source ranges and the current compilation's permitted loaded-source URI map. Single click SHALL select/show details without editor movement; double-click or Enter SHALL open/select that declaration without retargeting the entry. APIs, components, capabilities, environments, topics, organization elements and deployment nodes SHALL use their own declarations. Deployment instances SHALL use their instance declaration, with their referenced definition independently available in details. Correlated logical systems SHALL use the consumer correlation declaration, with every member declaration and claim occurrence separately available in details. All relationship edges SHALL remain non-navigable; derived-edge evidence SHALL be exposed in selected endpoint details rather than assigned an invented declaration. Webview requests SHALL carry only a mapped target ID and rendered revision, never paths/ranges. The host SHALL reject malformed, unknown, non-current or unmapped targets and recheck session, revision and source freshness after asynchronous opening. Diagram and detail navigation SHALL use the existing Unicode-scalar-to-UTF-16 conversion and permitted-source checks. Pending/stale output SHALL disable all its navigation targets, including details.

#### Scenario: Double-click reveals a visible element declaration
- **WHEN** a current visible person, container or system boundary is double-clicked
- **THEN** its actual loaded source document opens with the declaration selected, without saving, modifying or retargeting the preview

#### Scenario: Keyboard activation reveals source
- **WHEN** a user focuses a visible diagram item and presses Enter
- **THEN** the preview performs the same source navigation as a double-click

#### Scenario: Single click does not move the editor
- **WHEN** a user single-clicks a visible diagram item
- **THEN** the item is selected/highlighted in the diagram and the editor selection remains unchanged

#### Scenario: Pan gesture is not navigation
- **WHEN** a user drags the diagram to pan across it
- **THEN** the preview does not navigate to source, even if the drag begins over a diagram item

#### Scenario: Invalid navigation request
- **WHEN** the extension host receives a malformed, unknown-ID, stale-revision, or path-bearing navigation message
- **THEN** it ignores the request and opens no document selected by that message

#### Scenario: Result becomes obsolete during document opening
- **WHEN** navigation starts opening an external document but its source changes or the session is replaced before opening completes
- **THEN** the obsolete callback does not select an outdated range or act on the replacement session

#### Scenario: Deployment instance and definition have distinct targets
- **WHEN** an instance is activated and then its definition link is activated in details
- **THEN** the first opens the instance declaration and the second opens its referenced definition using separately validated targets

#### Scenario: Correlated node has no arbitrary preferred member
- **WHEN** a logical system is activated
- **THEN** navigation opens the consumer correlation assertion, and details offer every member declaration and claim occurrence individually

#### Scenario: Derived relationship exposes evidence without invented source
- **WHEN** a selected endpoint's details show its incident derived relationships
- **THEN** contributing claim/relationship source occurrences are available individually, while activating the diagram edge does not navigate

#### Scenario: Stale details cannot navigate
- **WHEN** an edit or selection change makes an open detail view stale
- **THEN** its claim, member, definition and evidence targets cannot navigate until replaced by current mappings

### Requirement: Editor cursor highlights the corresponding visible item
With a current valid result, cursor positions in any loaded participating source editor SHALL map to visible element/boundary ranges from that same source and send the matching stable ID without rerendering or changing editor state. The narrowest containing range SHALL win. Positions outside visible declarations, including unrelated documents, SHALL clear source-driven highlighting. Omitted elements SHALL NOT be highlighted.

#### Scenario: Cursor inside a visible declaration
- **WHEN** the editor cursor moves inside a visible person's, container's or system boundary's source declaration
- **THEN** the corresponding diagram item is highlighted without rerendering the view or changing the editor selection

#### Scenario: Nested declarations choose the most specific item
- **WHEN** the cursor is inside a container declaration nested within a software-system declaration
- **THEN** the container is highlighted rather than its enclosing system boundary

#### Scenario: Cursor outside a visible declaration clears the highlight
- **WHEN** the cursor moves outside visible ranges or into an unrelated document
- **THEN** the source-driven diagram highlight is cleared

#### Scenario: Omitted element has no diagram target
- **WHEN** the cursor is inside a valid DSL declaration for an element omitted from the current view
- **THEN** no diagram item is highlighted

### Requirement: Source locations are converted and validated at the editor boundary
The extension SHALL convert one-based Unicode-scalar locations to zero-based UTF-16 positions using the corresponding compilation source snapshot and check freshness against the actual document before applying navigation. Only sources in the current valid result's permitted loaded-source mapping SHALL be eligible. Canonical filesystem filenames SHALL be converted through validated file URI mappings, not assumed equal to entry URI strings. Invalid ranges, unknown sources and source changes SHALL be rejected rather than clamped or redirected.

#### Scenario: Unicode before a declaration
- **WHEN** a visible declaration follows supplementary Unicode characters on its source line
- **THEN** navigation selects the declaration's exact range in VS Code despite the difference between Unicode-scalar and UTF-16 columns

#### Scenario: Location is not valid for a loaded document
- **WHEN** a location names an unmapped source or cannot be represented in its source snapshot
- **THEN** the extension does not navigate to an unrelated path or select a clamped range

#### Scenario: Known external source is not rejected as foreign
- **WHEN** a current visible container belongs to a permitted loaded dependency rather than the entry file
- **THEN** its source mapping is accepted and resolved to the dependency document

### Requirement: Stale preview mappings are not interactive
When a newer source revision is pending or its result is invalid, the preview SHALL keep showing the last valid diagram as stale but SHALL NOT navigate or map editor cursor positions using that diagram's outdated source ranges. On a successful current result, the extension SHALL replace the source map and SHALL reevaluate the editor's current cursor so navigation and highlighting resume without requiring another cursor movement. Messages from an obsolete revision SHALL NOT change the current highlight or source selection.

#### Scenario: Pending edit disables stale navigation
- **WHEN** a source edit marks the last valid diagram stale while the newer revision is being compiled
- **THEN** the diagram remains visible, but activating one of its old source mappings does not move the editor

#### Scenario: Invalid edit retains but does not use old locations
- **WHEN** the current DSL edit produces diagnostics and the prior diagram remains visible as stale
- **THEN** editor cursor movement does not highlight from the old source map and diagram activation does not navigate through it

#### Scenario: Valid recovery restores mapping for the current cursor
- **WHEN** a later revision compiles successfully while the editor cursor is already inside a visible declaration
- **THEN** the new diagram is current and the corresponding item is highlighted without requiring the cursor to move

#### Scenario: Obsolete selection message is ignored
- **WHEN** an editor-selection message for an older rendered revision arrives after a newer result
- **THEN** the webview keeps the highlight state for the newer result
