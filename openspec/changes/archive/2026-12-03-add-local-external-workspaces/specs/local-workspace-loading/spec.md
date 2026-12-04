## ADDED Requirements

### Requirement: Native local source loading boundary
The native host SHALL accept an entry path and additional allowed-root directories, parse each unique source once to discover imports, and supply source units/edges to pure core composition assembly. It SHALL return a loaded composition with its `SourceId`-indexed source collection, or diagnostics together with sources successfully read before failure. File access, path interpretation and loading policy SHALL belong to the host, not the parser, model, resolver, validator or projector. It SHALL load only explicitly referenced regular UTF-8 files, validate each as a complete workspace and perform no directory discovery, glob expansion, shell invocation or network request.

#### Scenario: Complete local sources
- **WHEN** an entry imports a valid `.kontur` file that imports a valid `.dsl` file
- **THEN** loading returns all three source snapshots and their import edges without depending on filename extension for syntax validation

#### Scenario: Invalid dependency preserves diagnostic text sources
- **WHEN** an imported file contains malformed syntax
- **THEN** loading fails while retaining that file and its importer for source-location conversion

### Requirement: Importer-relative paths and explicit allowed roots
External paths SHALL be nonempty relative filesystem paths resolved from the importing file's canonical parent, not the process working directory. Allowed roots SHALL comprise the canonical entry parent plus explicitly supplied canonical directories; supplied roots SHALL be interpreted relative to the process working directory. The host SHALL canonicalize import targets, check containment component-wise including symlink targets before reading their contents, and reject targets outside all allowed roots. Absolute paths, URL/URI schemes and Git source forms SHALL produce unsupported-feature diagnostics. Root/entry failures without readable source SHALL remain representable without a span; dependency failures SHALL identify the importing path occurrence.

#### Scenario: Nested paths ignore current working directory
- **WHEN** an imported workspace references `./platform.kontur` and the command runs from another directory
- **THEN** the target is resolved beside that imported workspace, not beside the entry or working directory

#### Scenario: Sibling checkout requires permission
- **WHEN** an entry references `../bookshop/bookshop.kontur` outside its default root
- **THEN** loading fails with a located host diagnostic unless an additional allowed root contains the canonical target

#### Scenario: Symlink escape and misleading path prefix
- **WHEN** an import resolves through a symlink outside allowed roots or into a sibling whose name merely starts with an allowed-root name
- **THEN** loading rejects the target without reading its source contents

#### Scenario: Remote source is unsupported
- **WHEN** an external path is an HTTPS URL or Git source form
- **THEN** loading returns a located unsupported-feature diagnostic without making a network request

### Requirement: Bounded deduplicated loading
Loading SHALL enforce limits of 5 MiB per file, 20 MiB aggregate distinct-source text, 128 distinct sources and 32 active external edges per dependency chain, with entry depth zero. Reads SHALL be bounded rather than allocating unbounded file contents before checking limits. Repeated canonical files SHALL be cached once and count once toward file/byte limits; active ancestors SHALL still be checked for cycles before cache reuse. Filesystem failures, non-regular files, invalid UTF-8 and exceeded limits SHALL produce diagnostics without a successful partial view. Missing targets and graph cycles SHALL terminate deterministically.

#### Scenario: Boundary and excess
- **WHEN** a graph reaches an exact documented loading limit and an otherwise equivalent graph exceeds it
- **THEN** the graph at the limit is accepted if otherwise valid and the excessive graph fails with a host diagnostic at the triggering import or entry

#### Scenario: Repeated file via different paths
- **WHEN** two relative paths canonicalize to the same regular source
- **THEN** loading reads and counts one source while preserving both import occurrences

#### Scenario: Missing target
- **WHEN** an external target does not exist
- **THEN** loading reports the importing path location and does not fabricate a target source or successful workspace
