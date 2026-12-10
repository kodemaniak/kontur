## MODIFIED Requirements

### Requirement: Explicit supported DSL subset
The parser SHALL accept the documented Kontur DSL for workspaces, namespaces, direct `!external` imports, organizations, teams, people, systems/platforms, containers, components, APIs/topics, actors, business processes, deployment environments/nodes/instances, metadata, responsibilities, typed relationships, platform bindings, and consumer-owned identity-correlation assertions. It SHALL accept the eight view kinds `landscape`, `containers`, `components`, `apis`, `ownership`, `deployment`, `platformCapabilities`, and `technicalDependencies`, with their documented scope, environment, stage, inclusion and layout parameters. Syntax may be refined from the Playground where consistency or source clarity improves, but the complete supported contract SHALL be documented and migration fixtures SHALL remain parseable or have explicit documented replacements. `!external` SHALL continue to declare local workspace composition; identity correlation SHALL be a separate explicit assertion in the consuming workspace. The parser SHALL retain occurrence source spans for declarations, references, assertions, view parameters and imports, and SHALL NOT load files or resolve symbols.

#### Scenario: Parse the retained Playground DSL corpus
- **WHEN** each retained Playground example is parsed through Rust
- **THEN** the parser preserves every supported declaration, relationship, metadata value, view, parameter, correlation assertion and source location

#### Scenario: Refine syntax without losing intent
- **WHEN** a legacy Playground construct is replaced by a documented refined form
- **THEN** the replacement expresses the same intended architecture semantics and the migration fixture identifies the syntax change

#### Scenario: Parse consumer-owned correlation syntax
- **WHEN** a workspace declares `correlations { orders = sameSystem a.orders, b.orders { description "Order processing" } }` after its model and before views
- **THEN** parsing returns the correlation members and their source spans without merging records or checking whether targets exist

#### Scenario: Imports remain distinct from correlation
- **WHEN** a workspace declares `!external` imports but no identity correlation
- **THEN** parsing records imports and does not infer a shared identity from matching names or identifiers

### Requirement: Unsupported and malformed input fails visibly
The parser SHALL reject syntax outside the documented Kontur DSL with an explicit unsupported-feature or syntax diagnostic. It SHALL NOT silently discard unsupported declarations, relationships, view parameters, or directives, and SHALL NOT return a successful partial workspace. Malformed strings, comments, blocks, references, duplicate/invalid syntax, unexpected trailing tokens, and unsupported import locations SHALL produce source-located diagnostics. `!external` SHALL remain a workspace-header composition directive and SHALL NOT be reinterpreted as an identity-correlation assertion.

#### Scenario: Unsupported syntax is explicit
- **WHEN** a workspace uses an unsupported element-kind keyword, relationship operator, directive, view kind, selector, or parameter form
- **THEN** parsing fails with a source-located diagnostic naming the unsupported construct

#### Scenario: Truncated source
- **WHEN** the file ends inside a string, comment or block
- **THEN** parsing returns a syntax diagnostic identifying the unfinished construct or expected closing token, without panicking

#### Scenario: Import at an unsupported location
- **WHEN** an external directive occurs inside a model or view
- **THEN** parsing fails at that directive and does not treat it as a correlation or insert target declarations

#### Scenario: No partial model on parse failure
- **WHEN** valid declarations precede malformed or unsupported syntax
- **THEN** the parser returns diagnostics only and exposes no successful partial workspace

## ADDED Requirements

### Requirement: Existing architecture examples demonstrate the supported DSL
The repository's existing architecture examples SHALL be extended so that, collectively, they demonstrate every supported DSL feature, all eight view kinds and applicable parameters, `!external` references, consumer-owned identity correlations, and representative corroborating, complementary, and conflicting claims. The examples SHALL remain readable documentation and SHALL also be exercised as Rust parser/core and VS Code acceptance fixtures. A supported feature SHALL NOT be considered migrated solely because it appears in an isolated test string absent from the examples.

#### Scenario: Example corpus covers supported language
- **WHEN** the documented example corpus is checked against the supported DSL contract
- **THEN** every supported declaration, relationship, metadata form, view kind, view parameter, import/correlation behavior, and claim outcome has an example

#### Scenario: Examples are exercised by the Rust and plugin paths
- **WHEN** the existing examples are run through Rust compilation and the packaged VS Code preview
- **THEN** supported examples compile and render their intended views, while conflict examples expose the expected source-attributed disagreement
