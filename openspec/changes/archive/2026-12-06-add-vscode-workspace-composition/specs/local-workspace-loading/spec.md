## MODIFIED Requirements

### Requirement: Native local source loading boundary
The native host SHALL accept an entry path, additional allowed-root directories and optional editor text snapshots keyed by canonical existing file paths. It SHALL parse each unique reachable source once to discover imports and supply source units/edges to pure core composition assembly. It SHALL return a loaded composition, its `SourceId`-indexed source collection and dependency metadata, or diagnostics together with sources and dependencies discovered before failure. File access, URI/path interpretation and loading policy SHALL belong to the host, not the parser, model, resolver, validator or projector. It SHALL load only explicitly referenced regular UTF-8 files, validate each as a complete workspace and perform no directory discovery, glob expansion, shell invocation or network request. Disk-only CLI callers SHALL retain their existing behavior and output contracts.

#### Scenario: Complete local sources
- **WHEN** an entry imports a valid `.kontur` file that imports a valid `.dsl` file
- **THEN** loading returns all source snapshots, import edges and dependency metadata without depending on filename extension for syntax validation

#### Scenario: Invalid dependency preserves diagnostic text sources
- **WHEN** an imported file contains malformed syntax
- **THEN** loading fails while retaining that file and its importer for source-location conversion and dependency recovery

## ADDED Requirements

### Requirement: Editor snapshots override disk without changing identity
For each reachable source, the host SHALL canonicalize and validate file type and allowed-root containment before consuming text. It SHALL prefer a supplied editor snapshot to disk text, and apply existing per-file/aggregate text limits to the selected text. Snapshots SHALL NOT bypass permissions, create sources for nonexistent files or alter canonical source keys. Conflicting snapshots for one canonical path SHALL produce an explicit failure. Unreferenced supplied sources SHALL NOT be parsed or incorporated. Loading SHALL never save supplied text or mutate source files.

#### Scenario: Unsaved dependency and new import
- **WHEN** an entry buffer introduces a new external declaration and an open existing target has unsaved changes
- **THEN** loading follows the buffer's declaration and uses the target buffer, preserving source identity and leaving both disk files unchanged

#### Scenario: Disk fallback and unused document
- **WHEN** a reachable source has no supplied snapshot and another supplied source is unrelated
- **THEN** loading reads the reachable source from disk and does not parse or count the unrelated source as part of the composition

#### Scenario: Snapshot cannot grant access
- **WHEN** a supplied target is outside allowed roots or does not exist on disk
- **THEN** loading rejects the target rather than compiling it merely because text was supplied

#### Scenario: Snapshot text has its own bounds
- **WHEN** an oversized disk file has an allowed-size editor override, or an allowed-size disk file has an oversized override
- **THEN** selected-text limits govern acceptance while file type, canonicalization, source-count and import-depth checks remain enforced

### Requirement: Failure-aware dependency metadata
Native loading SHALL report the entry and discovered reachable dependency targets on success and failure, distinguishing loaded, missing and unreadable targets. Loaded entries SHALL map source IDs to canonical local file identities. Missing target watch identities SHALL be based on importer-relative resolution and permitted existing canonical ancestors, not a fabricated loaded source. Denied targets SHALL NOT grant read, watch or navigation permission outside allowed roots. Discovery SHALL remain bounded and SHALL NOT claim knowledge of imports hidden by unparseable text.

#### Scenario: Missing target can recover
- **WHEN** an import references an absent file under a permitted directory
- **THEN** failure includes a located diagnostic and a missing target identity usable to detect its later creation without a loaded source or partial successful view

#### Scenario: Missing intermediate directory
- **WHEN** a permitted dependency's parent directory is also absent
- **THEN** failure identifies the target chain relative to an existing permitted ancestor so the host can watch for creation and rerun full permission checks

#### Scenario: Source mapping survives failure
- **WHEN** a loaded dependency fails parsing after Unicode text
- **THEN** the failure includes its actual source snapshot and canonical mapping so diagnostics use that file's correct coordinates
