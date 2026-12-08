# Structurizr DSL Parsing

## Purpose

Define the source-preserving parser contract and the explicitly supported Structurizr DSL subset for local architecture modeling.

## Requirements

### Requirement: Source-preserving parser API
The parser SHALL expose `parse(&SourceFile) -> Result<ParsedWorkspace, Vec<Diagnostic>>`, owning the unresolved syntax types it returns. It SHALL accept text and return declarations, symbolic reference occurrences and spans without filesystem access, identifier lookup, model construction, view projection or rendering. Its only dependencies on other core modules SHALL be shared source/diagnostic types, not the semantic model or host. Any parsing-library tree, rule, span and error types SHALL remain implementation details and SHALL NOT appear in the public API, returned records or diagnostics. Failure SHALL return diagnostics and SHALL NOT expose a successful partial workspace.

#### Scenario: Forward reference remains symbolic
- **WHEN** a supported relationship mentions an identifier declared later in the model
- **THEN** parsing succeeds with the identifier text and occurrence span intact, leaving existence checks to resolution

#### Scenario: Library-independent parse result
- **WHEN** a caller inspects a successful parse result or a parse diagnostic
- **THEN** it uses only our owned syntax/source/diagnostic types, without importing a parsing library or converting that library's parse tree or errors

### Requirement: Explicit supported DSL subset
The parser SHALL accept the documented Kontur DSL for workspaces, namespaces, direct `!external` imports, organizations, teams, people, systems/platforms, containers, components, APIs/topics, actors, business processes, deployment environments/nodes/instances, metadata, responsibilities, typed relationships, platform bindings, and consumer-owned identity-correlation assertions. It SHALL accept the eight view kinds `landscape`, `containers`, `components`, `apis`, `ownership`, `deployment`, `platformCapabilities`, and `technicalDependencies`, with their documented scope, environment, stage, inclusion and layout parameters. Syntax may be refined from Structurizr examples where consistency or source clarity improves, but the complete supported contract SHALL be documented and migration fixtures SHALL remain parseable or have explicit documented replacements. `!external` SHALL continue to declare local workspace composition; identity correlation SHALL be a separate explicit assertion in the consuming workspace. The parser SHALL retain occurrence source spans for declarations, references, assertions, view parameters and imports, and SHALL NOT load files or resolve symbols.

#### Scenario: Orders and Payment source
- **WHEN** the real DSL example is parsed
- **THEN** syntax records preserve one person, two software systems, five containers, eight named relationships, metadata and the explicit view's scope/key/includes with source spans

#### Scenario: Text and comments do not become structure
- **WHEN** names or comments contain braces, arrows, Unicode or escaped quotes
- **THEN** parsing retains intended text and does not reinterpret string/comment contents as declarations or relationships

#### Scenario: Namespaced external syntax stays unresolved
- **WHEN** a workspace declares `namespace "acme.company"`, `!external "../bookshop.kontur" as bs` and references `bs.orders`
- **THEN** parsed records retain the namespace, path, alias and qualified symbolic use with original spans without checking filesystem contents or resolving an element

#### Scenario: Malformed namespace and alias syntax
- **WHEN** namespace segments are empty or contain slashes, the `as` alias is missing, or a reference has more than two identifier segments
- **THEN** parsing returns a located syntax or unsupported-feature diagnostic rather than accepting an ambiguous identity or dropping tokens

#### Scenario: Parse consumer-owned correlation syntax
- **WHEN** a workspace declares `correlations { orders = sameSystem a.orders, b.orders { description "Order processing" } }` after its model and before views
- **THEN** parsing returns the correlation members and their source spans without merging records or checking whether targets exist

#### Scenario: Imports remain distinct from correlation
- **WHEN** a workspace declares `!external` imports but no identity correlation
- **THEN** parsing records imports and does not infer a shared identity from matching names or identifiers

### Requirement: Unsupported and malformed input fails visibly
The parser SHALL reject unsupported constructs including anonymous declarations, hierarchical declaration identifiers, additional view kinds, wildcard/expression selectors, `exclude`, import forms other than workspace-header `!external`, scripts and styles with an unsupported-feature diagnostic. Missing required subset forms, unclosed strings/comments/blocks, unexpected tokens and extra arguments SHALL produce source-located diagnostics. No unconsumed content or disabled implicit-relationship requirement SHALL silently disappear. `!external` inside a model or view SHALL NOT be interpreted as workspace composition.

#### Scenario: Unsupported directive
- **WHEN** a workspace contains `!include` or an `include *` view selector
- **THEN** parsing fails and explains the unsupported construct at its source location without reading another file or returning a partial model

#### Scenario: Truncated source
- **WHEN** the file ends inside a string, comment or block
- **THEN** parsing returns a syntax diagnostic identifying the unfinished construct or expected closing token, without panicking

#### Scenario: Implicit relationships not disabled
- **WHEN** the workspace omits `!impliedRelationships false` or requests implicit relationships
- **THEN** the diagnostic explains that this subset requires explicit relationships instead of accepting incompatible defaults

#### Scenario: Import at an unsupported location
- **WHEN** an external directive occurs inside `model` or a container view
- **THEN** parsing fails at that directive and does not insert a target file's declarations

### Requirement: Existing architecture examples demonstrate the supported DSL
The repository's architecture examples SHALL collectively demonstrate every supported DSL feature, all eight view kinds and applicable parameters, `!external` references, consumer-owned identity correlations, and representative corroborating, complementary, and conflicting claims. They SHALL remain readable documentation and SHALL also be exercised as Rust parser/core and VS Code acceptance fixtures. A supported feature SHALL NOT be considered migrated solely because it appears in an isolated test string absent from the examples.

#### Scenario: Example corpus covers supported language
- **WHEN** the documented example corpus is checked against the supported DSL contract
- **THEN** every supported declaration, relationship, metadata form, view kind, view parameter, import/correlation behavior, and claim outcome has an example

#### Scenario: Examples are exercised by the Rust and plugin paths
- **WHEN** the architecture examples are run through Rust compilation and the packaged VS Code preview
- **THEN** supported examples compile and render their intended views, while conflict examples expose the expected source-attributed disagreement
