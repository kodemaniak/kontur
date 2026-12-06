## MODIFIED Requirements

### Requirement: Explicit resolution boundary
The resolver SHALL retain the single-workspace `resolve(&ParsedWorkspace) -> Result<Workspace, Vec<Diagnostic>>` boundary for legacy input and expose `resolve_composition(&ParsedComposition) -> Result<ComposedModel, Vec<Diagnostic>>` for composed input. It SHALL own symbol lookup and syntax-to-domain mapping, depending on parser/composition-owned input types, model-owned output types and shared source/diagnostic types. It SHALL perform no parsing, host I/O, rendering or view-membership projection. Failure SHALL produce diagnostics without a successful partially resolved workspace/model; semantic rules SHALL remain the validator's responsibility. Legacy resolution SHALL explicitly reject composition forms it cannot represent rather than ignoring them.

#### Scenario: Resolve every identifier occurrence
- **WHEN** a supported parsed workspace contains relationship endpoints, view scope and explicit includes
- **THEN** resolution maps all occurrences to known typed IDs and preserves declaration/use source spans without retaining AST nodes in the output

#### Scenario: Resolve against supplied in-memory composition
- **WHEN** a caller supplies a parsed composition with a direct import and qualified references
- **THEN** resolution produces separate semantic workspaces and typed cross-workspace targets without reading a source file

### Requirement: Deterministic whole-workspace lookup
Resolution SHALL collect declarations before looking up references, retain flat declaration identifiers and use a separate symbol table for each workspace. Unqualified uses SHALL resolve only to local declarations; `alias.identifier` SHALL resolve only through a direct import binding in the declaring workspace. Imported aliases SHALL NOT be re-exported or traversed, and global namespace strings SHALL NOT serve as implicit reference aliases. Independent declaration order SHALL NOT change targets. Duplicate declaration identifiers inside one workspace SHALL produce diagnostics rather than overwrite records; identical local IDs in different namespaces SHALL remain distinct. Duplicate view keys SHALL remain available for semantic validation within their owning workspace rather than being silently overwritten in a map.

#### Scenario: Forward relationship and view references
- **WHEN** a relationship precedes the referenced element declarations
- **THEN** resolution succeeds with the same endpoint IDs as the equivalent declaration-first source

#### Scenario: Duplicate identifier
- **WHEN** two declarations in one workspace use the same identifier
- **THEN** resolution fails with a duplicate-identifier diagnostic at the later declaration and a related location for the first

#### Scenario: Direct import is explicit
- **WHEN** Company imports Bookshop as `bs` and references `bs.orders` in a relationship or view
- **THEN** the use resolves to Bookshop's qualified Orders identity and preserves the Company's use span and Bookshop's declaration span

#### Scenario: Local name does not search imports
- **WHEN** `orders` exists only in an imported workspace and the main workspace uses unqualified `orders`
- **THEN** resolution reports an unknown reference rather than searching imports for a convenient match

#### Scenario: Dependency aliases are not re-exported
- **WHEN** Company imports Bookshop and Bookshop imports Platform as `platform`
- **THEN** Company cannot resolve Platform elements without declaring its own direct import, even though Platform is present in the composition

### Requirement: Unknown references identify their use
Unknown local identifiers, import aliases, imported declaration identifiers, relationship endpoints, view scopes and included identifiers SHALL produce unknown-reference diagnostics at unresolved occurrences. The resolver SHALL NOT guess replacements, discard offending relationships/includes or manufacture elements. Multiple missing references SHALL be reported deterministically. References to known declarations of an invalid semantic kind SHALL remain the validator's responsibility.

#### Scenario: Misspelled endpoint
- **WHEN** a relationship targets `payment_ap` but only `payment_api` is declared
- **THEN** resolution fails at `payment_ap` and no successful relationship or preview view is returned

#### Scenario: Unknown included identifier
- **WHEN** an explicit include list names an undeclared element
- **THEN** resolution reports that include occurrence instead of silently omitting it from the diagram

#### Scenario: Unknown external member
- **WHEN** `bs` is a valid direct alias but `bs.ordres` names no element in its target workspace
- **THEN** resolution reports the qualified use location without rebinding it to another workspace
