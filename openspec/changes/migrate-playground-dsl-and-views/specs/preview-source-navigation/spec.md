## MODIFIED Requirements

### Requirement: Deliberate navigation from diagram to source
The preview SHALL map each current visible element and boundary to the declaration it represents using host-owned stable target IDs, source ranges and the current compilation's permitted loaded-source URI map. Single click SHALL select/show details without editor movement; double-click or Enter SHALL open/select that declaration without retargeting the entry. APIs, components, capabilities, environments, topics, organization elements and deployment nodes SHALL use their own declarations. Deployment instances SHALL use their instance declaration, with their referenced definition independently available in details. Correlated logical systems SHALL use the consumer correlation declaration, with every member declaration and claim occurrence separately available in details. All relationship edges SHALL remain non-navigable; derived-edge evidence SHALL be exposed in selected endpoint details rather than assigned an invented declaration. Webview requests SHALL carry only a mapped target ID and rendered revision, never paths/ranges. The host SHALL reject malformed, unknown, non-current or unmapped targets and recheck session, revision and source freshness after asynchronous opening. Diagram and detail navigation SHALL use the existing Unicode-scalar-to-UTF-16 conversion and permitted-source checks. Pending/stale output SHALL disable all its navigation targets, including details.

#### Scenario: Double-click reveals a visible element declaration
- **WHEN** a current ordinary diagram element or boundary is double-clicked
- **THEN** its actual loaded source document opens with its own declaration selected without saving or retargeting the session

#### Scenario: Keyboard activation reveals source
- **WHEN** a user focuses a current mapped item and presses Enter
- **THEN** it performs the same navigation as double-click

#### Scenario: Single click does not move the editor
- **WHEN** an item is single-clicked
- **THEN** it is selected and its details become available without changing editor selection

#### Scenario: Pan gesture is not navigation
- **WHEN** a diagram drag begins over an item
- **THEN** panning does not activate navigation

#### Scenario: Invalid navigation request
- **WHEN** a request contains an unknown ID, stale revision, arbitrary path or range
- **THEN** the host ignores it and opens no document selected by that request

#### Scenario: Result becomes obsolete during document opening
- **WHEN** source/selection/session changes while a target document is opening
- **THEN** the old callback cannot select a stale range or act on a replacement session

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
