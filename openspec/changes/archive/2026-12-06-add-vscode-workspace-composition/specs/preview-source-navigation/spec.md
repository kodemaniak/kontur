## MODIFIED Requirements

### Requirement: Deliberate navigation from diagram to source
The VS Code preview SHALL map each current person, container and software-system boundary to its original declaration using stable ID, source range and the compilation's loaded-source URI mapping. Single click SHALL select/highlight without editor movement. Double-click or Enter SHALL open/select the declaration in its actual source document without retargeting the entry workspace. Relationship edges SHALL remain non-navigable. Webview requests SHALL contain only stable ID and rendered revision; the host SHALL NOT accept a source path or range from the webview. Malformed, unknown-ID or non-current requests SHALL be ignored. Asynchronous document opening SHALL recheck session, revision and source freshness before selecting a range.

#### Scenario: Double-click reveals a visible element declaration
- **WHEN** a current visible person, container or system boundary is double-clicked
- **THEN** its actual loaded source document opens with the declaration selected, without saving, modifying or retargeting the preview

#### Scenario: Keyboard activation reveals source
- **WHEN** a visible item is focused and Enter is pressed
- **THEN** navigation behaves like double-click

#### Scenario: Single click does not move the editor
- **WHEN** a visible item is single-clicked
- **THEN** it is selected/highlighted and the editor selection remains unchanged

#### Scenario: Pan gesture is not navigation
- **WHEN** the diagram is dragged to pan, including starting on an item
- **THEN** the preview does not navigate

#### Scenario: Invalid navigation request
- **WHEN** a malformed, unknown-ID, stale-revision or path-bearing request arrives
- **THEN** it opens no document selected by that message

#### Scenario: Result becomes obsolete during document opening
- **WHEN** navigation starts opening an external document but its source changes or the session is replaced before opening completes
- **THEN** the obsolete callback does not select an outdated range or act on the replacement session

### Requirement: Editor cursor highlights the corresponding visible item
With a current valid result, cursor positions in any loaded participating source editor SHALL map to visible element/boundary ranges from that same source and send the matching stable ID without rerendering or changing editor state. The narrowest containing range SHALL win. Positions outside visible declarations, including unrelated documents, SHALL clear source-driven highlighting. Omitted elements SHALL NOT be highlighted.

#### Scenario: Cursor inside a visible declaration
- **WHEN** the cursor moves inside a visible declaration in the entry or an imported source
- **THEN** its diagram item is highlighted without rerendering or editor changes

#### Scenario: Nested declarations choose the most specific item
- **WHEN** the cursor is inside a container nested in a system declaration
- **THEN** the container is highlighted instead of the enclosing boundary

#### Scenario: Cursor outside a visible declaration clears the highlight
- **WHEN** the cursor moves outside visible ranges or into an unrelated document
- **THEN** source-driven highlighting is cleared

#### Scenario: Omitted element has no diagram target
- **WHEN** the cursor is in a valid declaration omitted from the selected view
- **THEN** no diagram item is highlighted

### Requirement: Source locations are converted and validated at the editor boundary
The extension SHALL convert one-based Unicode-scalar locations to zero-based UTF-16 positions using the corresponding compilation source snapshot and check freshness against the actual document before applying navigation. Only sources in the current valid result's permitted loaded-source mapping SHALL be eligible. Canonical filesystem filenames SHALL be converted through validated file URI mappings, not assumed equal to entry URI strings. Invalid ranges, unknown sources and source changes SHALL be rejected rather than clamped or redirected.

#### Scenario: Unicode before a declaration
- **WHEN** an external declaration follows supplementary Unicode on its source line
- **THEN** navigation selects the exact UTF-16 range in that external file

#### Scenario: Location is not valid for a loaded document
- **WHEN** a location names an unmapped source or cannot be represented in its source snapshot
- **THEN** the extension does not navigate to an unrelated path or select a clamped range

#### Scenario: Known external source is not rejected as foreign
- **WHEN** a current visible container belongs to a permitted loaded dependency rather than the entry file
- **THEN** its source mapping is accepted and resolved to the dependency document
