## MODIFIED Requirements

### Requirement: Importer-relative paths and explicit allowed roots
External paths SHALL be nonempty relative filesystem paths resolved from the canonical entry workspace directory for the entire composition, including declarations in transitive dependencies. The declaring file's parent and process working directory SHALL NOT replace this base. Allowed roots SHALL comprise the canonical entry parent plus explicitly supplied canonical directories; supplied roots SHALL be interpreted relative to the process working directory and grant permission without changing path resolution. The host SHALL canonicalize import targets, check containment component-wise including symlink targets before reading their contents, and reject targets outside all allowed roots. Absolute paths, URL/URI schemes and Git source forms SHALL produce unsupported-feature diagnostics. Root/entry failures without readable source SHALL remain representable without a span; dependency failures SHALL identify the importing path occurrence in the actual declaring file. Path resolution SHALL remain host-owned, outside core parsing, resolution, validation and projection.

#### Scenario: Nested paths ignore importer location and current working directory
- **WHEN** Company is the entry, imports `../bookshop/bookshop.dsl`, and Bookshop imports `../platform/platform.dsl`, with the command run from another directory
- **THEN** both paths resolve from Company's canonical directory, and the Platform target is not resolved from Bookshop's parent or the process directory

#### Scenario: No importer-relative fallback
- **WHEN** a transitive path exists beside its declaring dependency but not at the entry-relative location
- **THEN** loading fails at that declaration without silently trying the dependency directory

#### Scenario: Sibling checkout requires permission
- **WHEN** an entry references `../bookshop/bookshop.kontur` outside its default root
- **THEN** loading fails with a located host diagnostic unless an additional allowed root contains the canonical target; that root does not become an alternative import base

#### Scenario: Symlink escape and misleading path prefix
- **WHEN** an import resolves through a symlink outside allowed roots or into a sibling whose name merely starts with an allowed-root name
- **THEN** loading rejects the target without reading its source contents

#### Scenario: Remote source is unsupported
- **WHEN** an external path is an HTTPS URL or Git source form
- **THEN** loading returns a located unsupported-feature diagnostic without making a network request

## ADDED Requirements

### Requirement: Canonical entry-relative source keys
The native loader SHALL cache/deduplicate by canonical target path and assign each composed source an opaque `SourceId` encoding its canonical path relative to the canonical entry directory. The relative path SHALL use `/` separators and `..` for unmatched entry-directory ancestors. UTF-8 bytes except ASCII letters/digits, `-._~` and `/` SHALL be percent-escaped using uppercase hexadecimal. Unrepresentable/non-UTF-8 paths SHALL fail with a host diagnostic rather than lossy identity conversion. Source snapshots SHALL retain canonical absolute filenames for human locations. The same key SHALL be used by entry lookup, assembly, diagnostic span lookup and identity resolution on success and failure. Distinct canonical paths SHALL remain distinct even if contents, names or namespaces match; hard links SHALL NOT be deduplicated by inode. Existing bounded-file/text/source/depth limits and cycle checks SHALL remain enforced.

#### Scenario: Different spellings and aliases reach the same file
- **WHEN** direct and transitive imports use different relative spellings, symlinks or aliases that canonicalize to one permitted target
- **THEN** loading reads/counts one source with one source key, preserving every local import occurrence and binding

#### Scenario: Relocate the checkout tree
- **WHEN** an entry and all dependency files move together to another absolute directory without changing relative layout
- **THEN** composed source keys remain unchanged while source filenames reflect the new canonical locations

#### Scenario: Escape identity delimiters
- **WHEN** a target filename contains literal `%` or `#`
- **THEN** its source key escapes those bytes as `%25` or `%23` and cannot collide with another raw filename or an architectural-ID delimiter

#### Scenario: Imported syntax failure retains source lookup
- **WHEN** a transitive file contains malformed syntax after Unicode text and CRLF lines
- **THEN** failure retains its source snapshot and maps the root-relative source key to the original canonical filename and correct coordinates
