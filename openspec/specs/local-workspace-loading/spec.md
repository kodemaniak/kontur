# Local Workspace Loading

## Purpose

Specify native, bounded loading of explicitly imported local workspace sources, including path permissions and stable source keys.

## Requirements

### Requirement: Native local source loading boundary
The native host SHALL accept an entry path and additional allowed-root directories, parse each unique source once to discover imports, and supply source units/edges to pure core composition assembly. It SHALL return a loaded composition with its `SourceId`-indexed source collection, or diagnostics together with sources successfully read before failure. File access, path interpretation and loading policy SHALL belong to the host, not the parser, model, resolver, validator or projector. It SHALL load only explicitly referenced regular UTF-8 files, validate each as a complete workspace and perform no directory discovery, glob expansion, shell invocation or network request.

#### Scenario: Complete local sources
- **WHEN** an entry imports a valid `.kontur` file that imports a valid `.dsl` file
- **THEN** loading returns all source snapshots and their import edges without depending on filename extension for syntax validation

#### Scenario: Invalid dependency preserves diagnostic text sources
- **WHEN** an imported file contains malformed syntax
- **THEN** loading fails while retaining that file and its importer for source-location conversion

### Requirement: Importer-relative paths and explicit allowed roots
External paths SHALL be nonempty relative filesystem paths resolved from the canonical parent directory of the file declaring the external directive, including declarations in transitive dependencies. The entry directory and process working directory SHALL NOT replace this base or be searched as fallbacks. A source opened through a symlink SHALL resolve imports from its canonical target's parent. Allowed roots SHALL comprise the canonical entry parent plus explicitly supplied canonical directories; supplied roots SHALL be interpreted relative to the process working directory and grant permission without changing path resolution. The host SHALL canonicalize import targets, check containment component-wise including symlink targets before reading their contents, and reject targets outside all allowed roots. Absolute paths, URL/URI schemes and Git source forms SHALL produce unsupported-feature diagnostics. Root/entry failures without readable source SHALL remain representable without a span; dependency failures SHALL identify the importing path occurrence in the actual declaring file. Path resolution SHALL remain host-owned, outside core parsing, resolution, validation and projection. Canonical entry-relative source-key assignment, canonical deduplication, resource limits and cycle checks SHALL remain enforced.

#### Scenario: Dependency-relative resolution is independent of working directory
- **WHEN** Company imports Bookshop and Bookshop imports a sibling Platform file, with the command run from another directory
- **THEN** Bookshop's path resolves relative to Bookshop's canonical file parent, independent of the entry and process directories

#### Scenario: Dependency works standalone and composed
- **WHEN** Company imports `../bookshop/bookshop.dsl` and directly imports `../bookshop/platform.dsl`, Bookshop imports `platform.dsl`, and Bookshop is loaded either independently or through Company with sufficient allowed roots
- **THEN** Bookshop's declaration reaches the same canonical Platform file in both invocations, independently of the process working directory
- **AND** each invocation assigns source-derived identities relative to its own canonical entry directory and retains canonical absolute source filenames

#### Scenario: Declaring directory wins over an entry-relative decoy
- **WHEN** a transitive import path resolves to different existing files relative to the declaring file and the entry file
- **THEN** loading selects only the declaring-file-relative target

#### Scenario: No entry-relative fallback
- **WHEN** a transitive dependency is missing relative to its declaring file but exists at the entry-relative location
- **THEN** loading fails at the declaring import occurrence without trying the entry directory or returning a partial successful view

#### Scenario: Sibling checkout requires permission
- **WHEN** an entry or transitive declaration references a canonical target outside the default entry root
- **THEN** loading fails with a host diagnostic at that declaration unless an explicit allowed root contains the target
- **AND** permission roots do not become alternative import bases or automatically expand through imports

#### Scenario: Symlink escape and misleading path prefix
- **WHEN** an import resolves through a symlink outside allowed roots or into a sibling whose name merely starts with an allowed-root name
- **THEN** loading rejects the target without reading its source contents

#### Scenario: Remote source is unsupported
- **WHEN** an external path is an absolute path, HTTPS URL or Git source form
- **THEN** loading returns a located unsupported-feature diagnostic without making a network request

### Requirement: Canonical entry-relative source keys
The native loader SHALL cache/deduplicate by canonical target path and assign each composed source an opaque `SourceId` encoding its canonical path relative to the canonical entry directory. The relative path SHALL use `/` separators and `..` for unmatched entry-directory ancestors. UTF-8 bytes except ASCII letters/digits, `-._~` and `/` SHALL be percent-escaped using uppercase hexadecimal. Unrepresentable/non-UTF-8 paths SHALL fail with a host diagnostic rather than lossy identity conversion. Source snapshots SHALL retain canonical absolute filenames for human locations. The same key SHALL be used by entry lookup, assembly, diagnostic span lookup and identity resolution on success and failure. Distinct canonical paths SHALL remain distinct even if contents, names or namespaces match; hard links SHALL NOT be deduplicated by inode. Existing bounded-file/text/source/depth limits and cycle checks SHALL remain enforced.

#### Scenario: Different spellings and aliases reach the same file
- **WHEN** direct and transitive imports use different relative spellings, symlinks or aliases that canonicalize to one permitted target
- **THEN** loading reads/counts one source with one source key, preserving every local import occurrence and binding
- **AND** the entry's direct binding remains necessary for references from the entry workspace to that dependency

#### Scenario: Symlinked declaring workspace
- **WHEN** a workspace is imported through a symlink and its dependency exists beside the canonical target rather than beside the symlink
- **THEN** its relative import resolves from the canonical target's parent and remains subject to allowed-root checks

#### Scenario: Relocate the checkout tree
- **WHEN** an entry and all dependency files move together to another absolute directory without changing relative layout
- **THEN** composed source keys remain unchanged while source filenames reflect the new canonical locations

#### Scenario: Escape identity delimiters
- **WHEN** a target filename contains literal `%` or `#`
- **THEN** its source key escapes those bytes as `%25` or `%23` and cannot collide with another raw filename or an architectural-ID delimiter

#### Scenario: Imported syntax failure retains source lookup
- **WHEN** a transitive file selected relative to its declaring source contains malformed syntax after Unicode text and CRLF lines
- **THEN** failure retains its source snapshot and maps the entry-relative source key to the original canonical filename and correct coordinates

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
