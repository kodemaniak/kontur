## MODIFIED Requirements

### Requirement: Document-bound preview command
The extension SHALL register `kontur.openPreview` with title `Kontur: Open Preview` for an active existing local `.dsl` or `.kontur` document. It SHALL open one preview beside it and bind the session to its entry URI, not its editor tab lifetime. Repeating the command for the entry SHALL reveal/reuse it without another process. Explicitly opening another supported entry SHALL replace the session and clear prior presentation; focus changes and source navigation SHALL NOT retarget it. Closing an editor SHALL NOT close the preview. The preview SHALL expose the entry's view selections and applicable parameters, initially choose the first declared view, compile through Rust, and preserve the chosen stable key and parameter tuple while valid. If that selection disappears or becomes invalid, it SHALL retain the last diagram as stale, report the diagnostic and offer explicit available choices without an automatic fallback. Unsupported inputs SHALL explain requirements without spawning Rust. Source files SHALL NOT be modified.

#### Scenario: Open beside the selected source
- **WHEN** Open Preview is invoked on a supported entry
- **THEN** its selected valid view appears beside it and repeated invocation reuses the session

#### Scenario: Focus is not document selection
- **WHEN** focus moves to an external source or the webview
- **THEN** the preview remains attached to its entry until an explicit command selects another entry

#### Scenario: Unsupported command context
- **WHEN** the command is invoked without a supported existing local source
- **THEN** it explains requirements without spawning Rust

#### Scenario: Editor closure retains the preview
- **WHEN** the entry or dependency editor closes
- **THEN** the preview remains and a fresh revision uses remaining buffers with disk fallback

#### Scenario: Select another declared view
- **WHEN** the user selects another valid view or one of its applicable parameters
- **THEN** the Rust-backed preview updates to that projection without modifying source files or retargeting the entry session

#### Scenario: Selected view is removed by an edit
- **WHEN** an unsaved edit removes or invalidates the selected view
- **THEN** the preview reports the current diagnostic and does not display a different view as though it were the requested one

### Requirement: Newest revision controls visible output
The extension SHALL correlate responses to the active session, entry URI, revision and requested view/parameter tuple. Source edits and view/parameter changes SHALL increment the same monotonic revision, immediately mark existing output pending/stale, invalidate older renders and coalesce bounded pending requests. Only matching current results SHALL commit. The presenter SHALL check revision, selection and render generation before committing an SVG; unsent newer edits/selections and host failures SHALL invalidate in-flight results. Old successes/errors SHALL not change current diagram, selection or status.

#### Scenario: Older valid result arrives before a newer invalid request is sent
- **WHEN** a source edit creates a newer revision before the next request is sent
- **THEN** the old result cannot clear pending/stale state or replace current diagnostics

#### Scenario: Slow rendering finishes late
- **WHEN** an old render finishes after a newer result or host failure
- **THEN** it cannot replace the diagram or clear the newer status

#### Scenario: Selection changes while rendering
- **WHEN** view A is rendering and the user selects view B or changes a parameter
- **THEN** the revision increments and A cannot commit as B, even when source text is unchanged

### Requirement: Webview readiness and session restoration
The extension SHALL initialize the HTML shell once, exchange validated messages after webview readiness, and restore the active requested selection, last-rendered selection/result, viewport and current pending/error state when the same panel is recreated. Hidden panels SHALL retain their sessions; closed/replaced sessions SHALL not leak prior state. A stale result for an older selection SHALL stay labeled as that older selection and SHALL not navigate using outdated source maps. Within-session restoration SHALL not fit an already restored viewport. Persistence across VS Code restarts SHALL not be required.

#### Scenario: Initial compilation beats webview startup
- **WHEN** compilation finishes before webview readiness
- **THEN** the latest state and selection are delivered after readiness

#### Scenario: Hidden stale preview is revealed
- **WHEN** a zoomed preview becomes stale and its webview is recreated
- **THEN** the last-valid diagram, its actual selection and viewport return with current stale/error status

#### Scenario: Restore during a pending view change
- **WHEN** view B is requested but the last rendered result is view A during recreation
- **THEN** B remains requested and A is shown only as stale A until a current B result fits and replaces it
