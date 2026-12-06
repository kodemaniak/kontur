## MODIFIED Requirements

### Requirement: Importer-relative paths and explicit allowed roots
External paths SHALL be nonempty relative filesystem paths resolved from the canonical parent directory of the file declaring the external directive, including declarations in transitive dependencies. The entry directory and process working directory SHALL NOT replace this base or be searched as fallbacks. A source opened through a symlink SHALL resolve imports from its canonical target's parent. Allowed roots SHALL comprise the canonical entry parent plus explicitly supplied canonical directories; supplied roots SHALL be interpreted relative to the process working directory and grant permission without changing path resolution. The host SHALL canonicalize import targets, check containment component-wise including symlink targets before reading their contents, and reject targets outside all allowed roots. Absolute paths, URL/URI schemes and Git source forms SHALL produce unsupported-feature diagnostics. Root/entry failures without readable source SHALL remain representable without a span; dependency failures SHALL identify the importing path occurrence in the actual declaring file. Path resolution SHALL remain host-owned, outside core parsing, resolution, validation and projection. The existing typed loading result and failure contracts, canonical entry-relative source-key assignment, canonical deduplication, resource limits and cycle checks SHALL remain unchanged.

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

#### Scenario: Shared target keeps one composition identity
- **WHEN** direct and transitive imports use distinct relative paths or symlinks that canonicalize to the same permitted file
- **THEN** loading reads and counts one source with one encoded entry-relative source key while retaining every import occurrence and local binding
- **AND** the direct binding remains necessary for references from the entry workspace to that dependency

#### Scenario: Symlinked declaring workspace
- **WHEN** a workspace is imported through a symlink and its dependency exists beside the canonical target rather than beside the symlink
- **THEN** its relative import resolves from the canonical target's parent and remains subject to allowed-root checks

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

#### Scenario: Imported syntax failure retains source lookup
- **WHEN** a transitive file selected relative to its declaring source contains malformed syntax after Unicode text and CRLF lines
- **THEN** failure retains its source snapshot and maps its entry-relative source key to the canonical filename and correct coordinates
