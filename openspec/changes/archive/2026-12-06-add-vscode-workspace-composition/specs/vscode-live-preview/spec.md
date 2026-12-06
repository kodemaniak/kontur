## MODIFIED Requirements

### Requirement: Document-bound preview command
The extension SHALL register `kontur.openPreview` with title `Kontur: Open Preview` for an active existing local `.dsl` or `.kontur` document. It SHALL open one preview beside it and bind the session to its entry URI, not its editor tab lifetime. Repeating the command for the entry SHALL reveal/reuse it without another process. Explicitly opening another supported entry SHALL replace the session and clear prior presentation; focus changes and source navigation SHALL NOT retarget it. Closing an editor SHALL NOT close the preview. Unsupported inputs SHALL explain requirements without spawning Rust. Source files SHALL NOT be modified.

#### Scenario: Open beside the selected source
- **WHEN** Open Preview is invoked on a supported entry
- **THEN** its main workspace's sole view appears beside it and repeated invocation reuses the session

#### Scenario: Focus is not document selection
- **WHEN** focus moves to an external source or the webview
- **THEN** the preview remains attached to its entry until an explicit command selects another entry

#### Scenario: Unsupported command context
- **WHEN** the command is invoked without a supported existing local source
- **THEN** it explains supported input and starts neither session nor process

#### Scenario: Editor closure retains the preview
- **WHEN** the entry or dependency editor closes
- **THEN** the preview remains and a fresh revision uses remaining buffers with disk fallback

### Requirement: Unsaved snapshot updates with bounded pending work
The extension SHALL capture immutable open local `.dsl`/`.kontur` document text snapshots and trusted allowed roots for each request. Entry/dependency edits SHALL immediately invalidate the composition revision, debounce compilation without requiring save and preserve at most one in-flight request plus the newest pending snapshot. While discovery is unsettled, supported document changes SHALL conservatively invalidate potentially affected requests; after discovery, unrelated documents SHALL NOT trigger compilation. Buffer snapshots SHALL take precedence over disk events. Snapshot capture and relevant document-version checks SHALL prevent edits made during dependency discovery from being lost.

#### Scenario: Unsaved relationship update
- **WHEN** a main or external source relationship label changes without saving
- **THEN** the next current result reflects it and disk remains unchanged

#### Scenario: Rapid edits coalesce
- **WHEN** several dependency edits occur during one in-flight request
- **THEN** only the newest pending composition is submitted next and no additional process is spawned

#### Scenario: New import reaches an unsaved buffer
- **WHEN** the entry introduces an import of an already open file whose text differs from disk
- **THEN** compilation uses that buffer and any subsequent relevant edit supersedes the in-flight result

### Requirement: Managed native-process lifecycle
The extension SHALL start exactly one bundled `kontur preview-service` per session using an argument array and no shell. It SHALL retain the 30-second response deadline and bounded 64 KiB stderr while draining streams. Spawn, exit, timeout and protocol failures SHALL stop the child, show actionable errors and retain last-valid output as stale. Repeating Open Preview for the entry after failure SHALL explicitly restart once using latest snapshots, without a restart loop. Panel disposal, session replacement and extension deactivation SHALL cancel work, timers, watchers/listeners and terminate the child within a bounded period; editor closure alone SHALL NOT dispose it. Disposed callbacks SHALL have no effect.

#### Scenario: Close while compilation is running
- **WHEN** the preview panel closes with an active request or queued debounce
- **THEN** its child terminates, timers/watchers/listeners are released and late callbacks cannot update another session

#### Scenario: Service fails and the user retries
- **WHEN** the service crashes or times out after a valid view and Open Preview is repeated for the entry
- **THEN** the stale view remains and one replacement service receives current source snapshots

## ADDED Requirements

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
