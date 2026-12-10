use crate::source::SourceSpan;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ElementId(pub String);

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RelationshipId(pub String);

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ViewKey(pub String);

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WorkspaceId(pub String);

impl ElementId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl RelationshipId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ViewKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl WorkspaceId {
    pub fn qualify(&self, local_id: &str) -> String {
        format!("{}#{local_id}", self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElementKind {
    Person,
    SoftwareSystem,
    Container,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchitectureElementKind {
    SoftwareSystem,
    Organization,
    Team,
    Person,
    Actor,
    Platform,
    Container,
    Service,
    Datastore,
    Component,
    Api,
    BusinessProcess,
    DeploymentEnvironment,
    DeploymentNode,
    InfrastructureNode,
    ContainerInstance,
    SoftwareSystemInstance,
    Capability,
    Environment,
    Topic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchitectureRelationshipKind {
    PartOf,
    DevelopedBy,
    OperatedBy,
    ProvidedBy,
    Customer,
    BasedOn,
    SupportedBy,
    Provides,
    Consumes,
    Publishes,
    Subscribes,
    DependsOn,
    UsesCapability,
    RunsIn,
    Flow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataValue {
    pub value: String,
    pub kind: MetadataValueKind,
    pub source: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataValueKind {
    String,
    Identifier,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchitectureProperty {
    pub name: String,
    pub values: Vec<MetadataValue>,
    pub references: Vec<(ElementId, SourceSpan)>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Responsibility {
    pub role: String,
    pub target_id: ElementId,
    pub source: SourceSpan,
    pub target_source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchitectureElement {
    pub id: ElementId,
    pub kind: ArchitectureElementKind,
    pub name: String,
    pub name_source: SourceSpan,
    pub definition_id: Option<ElementId>,
    pub definition_source: Option<SourceSpan>,
    pub parent_id: Option<ElementId>,
    pub properties: Vec<ArchitectureProperty>,
    pub stages: Vec<MetadataValue>,
    pub responsibilities: Vec<Responsibility>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchitectureRelationship {
    pub id: RelationshipId,
    pub source_id: ElementId,
    pub target_id: ElementId,
    pub kind: ArchitectureRelationshipKind,
    pub description: Option<String>,
    pub properties: Vec<ArchitectureProperty>,
    pub source: SourceSpan,
    pub source_endpoint: SourceSpan,
    pub target_endpoint: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchitectureViewDefinition {
    pub kind: ArchitectureViewKind,
    pub key: ViewKey,
    pub scope_id: Option<ElementId>,
    pub scope_source: Option<SourceSpan>,
    pub environment_id: Option<ElementId>,
    pub environment_source: Option<SourceSpan>,
    pub stage: Option<String>,
    pub stage_source: Option<SourceSpan>,
    pub includes: Vec<ElementId>,
    pub include_sources: Vec<SourceSpan>,
    pub include_all: bool,
    pub layout_direction: Option<String>,
    pub source: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchitectureViewKind {
    Landscape,
    Containers,
    Components,
    Apis,
    Ownership,
    Deployment,
    PlatformCapabilities,
    TechnicalDependencies,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlatformBinding {
    pub source_id: ElementId,
    pub stage: String,
    pub stage_source: SourceSpan,
    pub capability_id: ElementId,
    pub environment_id: ElementId,
    pub evidence: Option<String>,
    pub source: SourceSpan,
    pub source_endpoint: SourceSpan,
    pub capability_endpoint: SourceSpan,
    pub environment_endpoint: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdentityCorrelation {
    pub id: ElementId,
    pub consumer_workspace: WorkspaceId,
    pub members: Vec<(ElementId, SourceSpan)>,
    pub description: Option<MetadataValue>,
    pub responsibilities: Vec<Responsibility>,
    pub source: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutDirection {
    LeftToRight,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Element {
    pub id: ElementId,
    pub kind: ElementKind,
    pub name: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub tags: Vec<String>,
    pub parent_id: Option<ElementId>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Relationship {
    pub id: RelationshipId,
    pub source_id: ElementId,
    pub target_id: ElementId,
    pub description: String,
    pub technology: Option<String>,
    pub source: SourceSpan,
    pub source_endpoint: SourceSpan,
    pub target_endpoint: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewDefinition {
    pub key: ViewKey,
    pub scope_id: ElementId,
    pub scope_source: SourceSpan,
    pub includes: Vec<ElementId>,
    pub include_sources: Vec<SourceSpan>,
    pub layout_direction: Option<LayoutDirection>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Workspace {
    pub elements: Vec<Element>,
    pub relationships: Vec<Relationship>,
    pub views: Vec<ViewDefinition>,
    pub architecture_elements: Vec<ArchitectureElement>,
    pub architecture_relationships: Vec<ArchitectureRelationship>,
    pub architecture_views: Vec<ArchitectureViewDefinition>,
    pub platform_bindings: Vec<PlatformBinding>,
    pub correlations: Vec<IdentityCorrelation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceDefinition {
    pub id: WorkspaceId,
    pub name: String,
    pub namespace: Option<String>,
    pub name_source: SourceSpan,
    pub workspace: Workspace,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceImport {
    pub importer: WorkspaceId,
    pub alias: String,
    pub target: WorkspaceId,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComposedModel {
    pub main_workspace: WorkspaceId,
    pub workspaces: Vec<WorkspaceDefinition>,
    pub imports: Vec<WorkspaceImport>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProjectionParameters {
    pub environment_id: Option<ElementId>,
    pub stage: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedArchitectureElement {
    pub workspace_id: WorkspaceId,
    pub element: ArchitectureElement,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedArchitectureBoundary {
    pub workspace_id: WorkspaceId,
    pub id: ElementId,
    pub source_id: ElementId,
    pub members: Vec<ElementId>,
    pub assertion_source: Option<SourceSpan>,
    pub name: String,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedArchitectureRelationship {
    pub workspace_id: Option<WorkspaceId>,
    pub id: Option<RelationshipId>,
    pub source_id: ElementId,
    pub target_id: ElementId,
    pub original_source_id: ElementId,
    pub original_target_id: ElementId,
    pub kind: ArchitectureRelationshipKind,
    pub description: Option<String>,
    pub derived: bool,
    pub evidence: Vec<SourceSpan>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchitectureProjection {
    pub view_workspace: WorkspaceId,
    pub key: ViewKey,
    pub kind: ArchitectureViewKind,
    pub scope_id: Option<ElementId>,
    pub environment_id: Option<ElementId>,
    pub stage: Option<String>,
    pub elements: Vec<ProjectedArchitectureElement>,
    pub boundaries: Vec<ProjectedArchitectureBoundary>,
    pub relationships: Vec<ProjectedArchitectureRelationship>,
    pub correlation_groups: Vec<ProjectedCorrelationGroup>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedCorrelationGroup {
    pub id: ElementId,
    pub members: Vec<(ElementId, SourceSpan)>,
    pub assertion_source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemBoundary {
    pub id: ElementId,
    pub name: String,
    pub description: Option<String>,
    pub source: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedView {
    pub key: ViewKey,
    pub scope_id: ElementId,
    pub elements: Vec<Element>,
    pub boundaries: Vec<SystemBoundary>,
    pub relationships: Vec<Relationship>,
    pub layout_direction: Option<LayoutDirection>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComposedElement {
    pub workspace_id: WorkspaceId,
    pub element: Element,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComposedBoundary {
    pub workspace_id: WorkspaceId,
    pub boundary: SystemBoundary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComposedRelationship {
    pub workspace_id: WorkspaceId,
    pub relationship: Relationship,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceInfo {
    pub id: WorkspaceId,
    pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedComposedView {
    pub main_workspace: WorkspaceId,
    pub view_workspace: WorkspaceId,
    pub workspaces: Vec<WorkspaceInfo>,
    pub key: ViewKey,
    pub scope_id: ElementId,
    pub elements: Vec<ComposedElement>,
    pub boundaries: Vec<ComposedBoundary>,
    pub relationships: Vec<ComposedRelationship>,
    pub layout_direction: Option<LayoutDirection>,
}
