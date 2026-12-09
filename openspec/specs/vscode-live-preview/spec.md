# VS Code Live Preview

## Purpose

Specify the document-bound VS Code preview command, unsaved snapshot scheduling, revision correctness, webview restoration, native-process lifecycle and webview security boundaries.

## Requirements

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

### Requirement: Unsaved snapshot updates with bounded pending work
The extension SHALL capture immutable open local `.dsl`/`.kontur` document text snapshots and trusted allowed roots for each request. Entry/dependency edits SHALL immediately invalidate the composition revision, debounce compilation without requiring save and preserve at most one in-flight request plus the newest pending snapshot. While discovery is unsettled, supported document changes SHALL conservatively invalidate potentially affected requests; after discovery, unrelated documents SHALL NOT trigger compilation. Buffer snapshots SHALL take precedence over disk events. Snapshot capture and relevant document-version checks SHALL prevent edits made during dependency discovery from being lost.

#### Scenario: Unsaved relationship update
- **WHEN** the example's relationship label is edited and the debounce elapses without saving
- **THEN** the preview displays the new label and the on-disk file still contains its previous text

#### Scenario: Rapid edits coalesce
- **WHEN** several changes occur while a request is in flight
- **THEN** only the newest pending composition is submitted next and no additional process is spawned

#### Scenario: New import reaches an unsaved buffer
- **WHEN** the entry introduces an import of an already open file whose text differs from disk
- **THEN** compilation uses that buffer and any subsequent relevant edit supersedes the in-flight result

### Requirement: Newest revision controls visible output
The extension SHALL correlate responses to the active session, entry URI, revision and requested view/parameter tuple. Source edits and view/parameter changes SHALL increment the same monotonic revision, immediately mark existing output pending/stale, invalidate older renders and coalesce bounded pending requests. Only matching current results SHALL commit. The presenter SHALL check revision, selection and render generation before committing an SVG; unsent newer edits/selections and host failures SHALL invalidate in-flight results. Old successes/errors SHALL not change current diagram, selection or status.

#### Scenario: Older valid result arrives before a newer invalid request is sent
- **WHEN** an edit creates a newer document revision while a previous valid compilation is still running
- **THEN** the previous result does not clear pending/stale state or become current, and the newer snapshot's eventual diagnostic determines the error state

#### Scenario: Slow rendering finishes late
- **WHEN** an older Mermaid render completes after a newer result or host failure has been received
- **THEN** it does not replace the diagram or clear the newer status

#### Scenario: Selection changes while rendering
- **WHEN** view A is rendering and the user selects view B or changes a parameter
- **THEN** the revision increments and A cannot commit as B, even when source text is unchanged

### Requirement: Webview readiness and session restoration
The extension SHALL initialize the HTML shell once, exchange validated messages after webview readiness, and restore the active requested selection, last-rendered selection/result, viewport and current pending/error state when the same panel is recreated. Hidden panels SHALL retain their sessions; closed/replaced sessions SHALL not leak prior state. A stale result for an older selection SHALL stay labeled as that older selection and SHALL not navigate using outdated source maps. Within-session restoration SHALL not fit an already restored viewport. Persistence across VS Code restarts SHALL NOT be required.

#### Scenario: Initial compilation beats webview startup
- **WHEN** Rust finishes before the webview announces readiness
- **THEN** the latest session state is delivered after readiness and the preview does not remain empty from a lost message

#### Scenario: Hidden stale preview is revealed
- **WHEN** a valid zoomed/panned preview encounters an error and is then hidden and revealed
- **THEN** the prior valid diagram and viewport are restored with the current stale/error indication rather than an empty or apparently current diagram

#### Scenario: Restore during a pending view change
- **WHEN** view B is requested but the last rendered result is view A during recreation
- **THEN** B remains requested and A is shown only as stale A until a current B result fits and replaces it

### Requirement: Managed native-process lifecycle
The extension SHALL start exactly one bundled `kontur preview-service` per session using an argument array and no shell. It SHALL retain the 30-second response deadline and bounded 64 KiB stderr while draining streams. Spawn, exit, timeout and protocol failures SHALL stop the child, show actionable errors and retain last-valid output as stale. Repeating Open Preview for the entry after failure SHALL explicitly restart once using latest snapshots, without a restart loop. Panel disposal, session replacement and extension deactivation SHALL cancel work, timers, watchers/listeners and terminate the child within a bounded period; editor closure alone SHALL NOT dispose it. Disposed callbacks SHALL have no effect.

#### Scenario: Close while compilation is running
- **WHEN** the preview closes with an active request or queued debounce
- **THEN** its child terminates, timers/listeners are released and late callbacks neither recreate the preview nor update another session

#### Scenario: Service fails and the user retries
- **WHEN** the service crashes or exceeds the response deadline after a valid diagram, and the user invokes Open Preview again
- **THEN** the failure leaves that diagram visibly stale and the explicit retry starts one replacement service with the current text

### Requirement: Trusted composition roots
Allowed roots SHALL comprise the entry directory and trusted local VS Code workspace folders. Imports SHALL NOT expand permission. Outside-root diagnostics SHALL explain adding the sibling repository as a workspace folder. Workspace folder changes SHALL invalidate and recompile with updated roots. Restricted Mode SHALL remain unsupported; only packaged native code SHALL access files, never the webview.

#### Scenario: Sibling repository permission
- **WHEN** an import targets a sibling checkout outside the entry directory
- **THEN** loading succeeds only if a trusted workspace folder grants access; adding that folder triggers a retry without changing source paths

#### Scenario: Root permission is removed
- **WHEN** a workspace folder granting dependency access is removed
- **THEN** current mappings are invalidated and the next compilation enforces the narrower roots

### Requirement: Failure-aware dependency watching
The extension SHALL watch loaded and permitted missing/unreadable targets reported by Rust, including on failures. Creation, deletion, modification and relevant ancestor creation SHALL invalidate the revision and schedule recompilation. Denied targets SHALL NOT be watched outside roots. Watch replacement SHALL cover load-to-watch races through an establishing recheck and retain last-valid dependency coverage during failure. Successful replacement SHALL remove obsolete watches. Opening/closing participating documents SHALL reevaluate buffer precedence.

#### Scenario: Create a missing dependency
- **WHEN** a failed import's permitted missing file, or its missing parent directories and file, are created
- **THEN** the extension retries automatically and can recover without editing the entry

#### Scenario: Dependency deletion and recovery
- **WHEN** a loaded dependency is deleted and recreated with valid source
- **THEN** the prior diagram becomes stale on deletion and the preview recovers on recreation

#### Scenario: Disk event does not overwrite editor text
- **WHEN** an open dependency has unsaved text and a watcher reports a disk change
- **THEN** compilation still uses the editor snapshot and never saves or replaces it

#### Scenario: Watch installation race
- **WHEN** a newly discovered file changes between loading and establishment of its watcher
- **THEN** a watch-set establishing recheck observes current content without an endless self-triggering compilation loop

### Requirement: Restricted webview and process capabilities
The webview SHALL load only packaged required resources through VS Code resource URIs and restricted local resource roots under a restrictive content security policy. It SHALL use validated message passing rather than direct filesystem/process access or a local HTTP API. Messages or DSL content SHALL NOT select executable paths, issue arbitrary commands, read arbitrary files or inject executable HTML/script. The initial extension SHALL declare untrusted workspaces unsupported, letting VS Code prevent activation there.

#### Scenario: Hostile content or message
- **WHEN** source labels contain script-like content or the webview sends an unknown/file/command request
- **THEN** labels remain inert text and the host rejects the message without launching a command or opening a file

#### Scenario: Restricted workspace
- **WHEN** the repository is opened without workspace trust
- **THEN** VS Code treats the extension as unsupported in Restricted Mode and no Rust process is started
