use kontur_core::composition::ParsedComposition;
use kontur_core::diagnostic::{Diagnostic, Severity};
use kontur_core::model::{
    ArchitectureProjection, ArchitectureViewKind, Element, ElementKind, LayoutDirection,
    Relationship, ResolvedComposedView, ResolvedView, ViewKey,
};
use kontur_core::source::{SourceCollection, SourceFile, SourceSpan};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewRequest {
    pub schema_version: u32,
    pub revision: u64,
    pub entry_uri: String,
    pub documents: Vec<DocumentSnapshot>,
    pub allowed_roots: Vec<String>,
    #[serde(default)]
    pub selection: Option<ViewSelection>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewSelection {
    pub view_key: String,
    pub parameters: std::collections::HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentSnapshot {
    pub document_uri: String,
    pub text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResponse {
    pub schema_version: u32,
    pub revision: u64,
    pub entry_uri: String,
    pub result: ServiceResult,
    pub dependencies: Vec<ServiceDependency>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ServiceResult {
    Legacy(PreviewResult),
    Composed(ComposedResult),
    Expanded(ExpandedResult),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpandedResult {
    pub schema_version: u32,
    pub status: &'static str,
    pub views: Vec<serde_json::Value>,
    pub selection: serde_json::Value,
    pub projection: Option<serde_json::Value>,
    pub claims: Option<serde_json::Value>,
    pub diagnostics: Option<Vec<DiagnosticDto>>,
    pub main_workspace_id: String,
    pub workspaces: Vec<ComposedWorkspaceDto>,
    pub imports: Vec<ComposedImportDto>,
}

impl ExpandedResult {
    pub fn success(
        projection: &ArchitectureProjection,
        model: &kontur_core::model::ComposedModel,
        claims: &kontur_core::reconcile::ClaimSummary,
        key: &ViewKey,
        sources: &SourceCollection,
    ) -> Self {
        let views = view_descriptors(model, sources);
        let selected = serde_json::json!({
            "viewKey": key.0,
            "parameters": {
                "environment": projection.environment_id.as_ref().map(|id| id.0.as_str()),
                "stage": projection.stage,
            }
        });
        let projection_value = projection_json(projection, model, sources);
        let claims_value = claims_json(claims, sources);
        Self {
            schema_version: 5,
            status: "ok",
            views,
            selection: selected,
            projection: Some(projection_value),
            claims: Some(claims_value),
            diagnostics: None,
            main_workspace_id: model.main_workspace.0.clone(),
            workspaces: model
                .workspaces
                .iter()
                .map(|workspace| ComposedWorkspaceDto {
                    id: workspace.id.0.clone(),
                    name: workspace.name.clone(),
                })
                .collect(),
            imports: model
                .imports
                .iter()
                .map(|import| ComposedImportDto {
                    workspace_id: import.target.0.clone(),
                    alias: import.alias.clone(),
                })
                .collect(),
        }
    }

    pub fn view_descriptors(
        model: &kontur_core::model::ComposedModel,
        sources: &SourceCollection,
    ) -> Vec<serde_json::Value> {
        view_descriptors(model, sources)
    }

    pub fn failure(
        views: Vec<serde_json::Value>,
        selection: serde_json::Value,
        diagnostics: &[Diagnostic],
        sources: &SourceCollection,
        main_workspace_id: String,
        workspaces: Vec<ComposedWorkspaceDto>,
        imports: Vec<ComposedImportDto>,
    ) -> Self {
        Self {
            schema_version: 5,
            status: "error",
            views,
            selection,
            projection: None,
            claims: None,
            diagnostics: Some(
                diagnostics
                    .iter()
                    .map(|diagnostic| DiagnosticDto {
                        code: diagnostic.code.as_str(),
                        severity: match diagnostic.severity {
                            Severity::Error => "error",
                            Severity::Warning => "warning",
                        },
                        message: diagnostic.message.clone(),
                        location: diagnostic
                            .span
                            .as_ref()
                            .and_then(|span| location_in(sources, span)),
                        related: diagnostic
                            .related
                            .iter()
                            .map(|related| RelatedDto {
                                message: related.message.clone(),
                                location: location_in(sources, &related.span),
                            })
                            .collect(),
                    })
                    .collect(),
            ),
            main_workspace_id,
            workspaces,
            imports,
        }
    }
}

fn view_descriptors(
    model: &kontur_core::model::ComposedModel,
    sources: &SourceCollection,
) -> Vec<serde_json::Value> {
    let Some(main) = model
        .workspaces
        .iter()
        .find(|workspace| workspace.id == model.main_workspace)
    else {
        return Vec::new();
    };
    main.workspace
        .architecture_views
        .iter()
        .map(|view| {
            let environments = if view.kind == ArchitectureViewKind::Deployment {
                model
                    .workspaces
                    .iter()
                    .flat_map(|workspace| &workspace.workspace.architecture_elements)
                    .filter(|element| {
                        element.kind
                            == kontur_core::model::ArchitectureElementKind::DeploymentEnvironment
                    })
                    .map(|element| serde_json::json!({"id": element.id.0, "name": element.name}))
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let stages = if matches!(
                view.kind,
                ArchitectureViewKind::Deployment
                    | ArchitectureViewKind::PlatformCapabilities
                    | ArchitectureViewKind::TechnicalDependencies
            ) {
                let mut stages = Vec::new();
                for element in model
                    .workspaces
                    .iter()
                    .flat_map(|workspace| &workspace.workspace.architecture_elements)
                {
                    for value in &element.stages {
                        if !stages.contains(&value.value) {
                            stages.push(value.value.clone());
                        }
                    }
                }
                stages
            } else {
                Vec::new()
            };
            serde_json::json!({
                "key": view.key.0,
                "kind": view_kind(view.kind),
                "scopeId": view.scope_id.as_ref().map(|id| id.0.as_str()),
                "environmentChoices": environments,
                "stageChoices": stages,
                "source": location_in(sources, &view.source),
            })
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceDependency {
    pub document_uri: String,
    pub state: &'static str,
    pub source_id: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "status")]
pub enum PreviewResult {
    #[serde(rename = "ok")]
    Ok {
        #[serde(rename = "schemaVersion")]
        schema_version: u32,
        view: ResolvedViewDto,
    },
    #[serde(rename = "error")]
    Error {
        #[serde(rename = "schemaVersion")]
        schema_version: u32,
        diagnostics: Vec<DiagnosticDto>,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedResult {
    pub schema_version: u32,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_workspace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspaces: Option<Vec<ComposedWorkspaceDto>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imports: Option<Vec<ComposedImportDto>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ComposedViewDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<DiagnosticDto>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedWorkspaceDto {
    pub id: String,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedImportDto {
    pub workspace_id: String,
    pub alias: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedViewDto {
    pub key: String,
    pub scope_id: String,
    pub elements: Vec<ComposedElementDto>,
    pub boundaries: Vec<ComposedBoundaryDto>,
    pub relationships: Vec<ComposedRelationshipDto>,
    pub layout_direction: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedElementDto {
    pub workspace_id: String,
    #[serde(flatten)]
    pub element: ElementDto,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedBoundaryDto {
    pub workspace_id: String,
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: Option<LocationDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedRelationshipDto {
    pub workspace_id: String,
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub label: String,
    pub technology: Option<String>,
    pub source: Option<LocationDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedViewDto {
    pub key: String,
    pub scope_id: String,
    pub elements: Vec<ElementDto>,
    pub boundaries: Vec<BoundaryDto>,
    pub relationships: Vec<RelationshipDto>,
    pub layout_direction: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementDto {
    pub id: String,
    pub kind: &'static str,
    pub name: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub tags: Vec<String>,
    pub parent_id: Option<String>,
    pub source: Option<LocationDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: Option<LocationDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipDto {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub label: String,
    pub technology: Option<String>,
    pub source: Option<LocationDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationDto {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticDto {
    pub code: &'static str,
    pub severity: &'static str,
    pub message: String,
    pub location: Option<LocationDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<RelatedDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedDto {
    pub message: String,
    pub location: Option<LocationDto>,
}

impl PreviewResult {
    pub fn success(view: &ResolvedView, source: &SourceFile) -> Self {
        Self::Ok {
            schema_version: 1,
            view: ResolvedViewDto {
                key: view.key.0.clone(),
                scope_id: view.scope_id.0.clone(),
                elements: view
                    .elements
                    .iter()
                    .map(|element| element_dto(element, source))
                    .collect(),
                boundaries: view
                    .boundaries
                    .iter()
                    .map(|boundary| BoundaryDto {
                        id: boundary.id.0.clone(),
                        name: boundary.name.clone(),
                        description: boundary.description.clone(),
                        source: location(source, &boundary.source),
                    })
                    .collect(),
                relationships: view
                    .relationships
                    .iter()
                    .map(|relationship| relationship_dto(relationship, source))
                    .collect(),
                layout_direction: view.layout_direction.map(|direction| match direction {
                    LayoutDirection::LeftToRight => "lr",
                }),
            },
        }
    }

    pub fn failure(diagnostics: &[Diagnostic], source: Option<&SourceFile>) -> Self {
        Self::Error {
            schema_version: 1,
            diagnostics: diagnostics
                .iter()
                .map(|diagnostic| DiagnosticDto {
                    code: diagnostic.code.as_str(),
                    severity: match diagnostic.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                    },
                    message: diagnostic.message.clone(),
                    location: diagnostic
                        .span
                        .as_ref()
                        .and_then(|span| source.and_then(|source| location(source, span))),
                    related: diagnostic
                        .related
                        .iter()
                        .map(|related| RelatedDto {
                            message: related.message.clone(),
                            location: source.and_then(|source| location(source, &related.span)),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

impl ComposedResult {
    pub fn success(
        view: &ResolvedComposedView,
        composition: &ParsedComposition,
        sources: &SourceCollection,
    ) -> Self {
        let mut imports = composition
            .imports
            .iter()
            .filter(|import| import.importer == composition.entry)
            .collect::<Vec<_>>();
        imports.sort_by_key(|import| import.declaration.span.start);
        Self {
            schema_version: 4,
            status: "ok",
            main_workspace_id: Some(view.main_workspace.0.clone()),
            workspaces: Some(
                view.workspaces
                    .iter()
                    .map(|workspace| ComposedWorkspaceDto {
                        id: workspace.id.0.clone(),
                        name: workspace.name.clone(),
                    })
                    .collect(),
            ),
            imports: Some(
                imports
                    .into_iter()
                    .map(|import| ComposedImportDto {
                        workspace_id: import.target.0.clone(),
                        alias: import.declaration.alias.value.clone(),
                    })
                    .collect(),
            ),
            view: Some(ComposedViewDto {
                key: view.key.0.clone(),
                scope_id: view.scope_id.0.clone(),
                elements: view
                    .elements
                    .iter()
                    .map(|composed| ComposedElementDto {
                        workspace_id: composed.workspace_id.0.clone(),
                        element: element_dto_with_sources(&composed.element, sources),
                    })
                    .collect(),
                boundaries: view
                    .boundaries
                    .iter()
                    .map(|composed| ComposedBoundaryDto {
                        workspace_id: composed.workspace_id.0.clone(),
                        id: composed.boundary.id.0.clone(),
                        name: composed.boundary.name.clone(),
                        description: composed.boundary.description.clone(),
                        source: location_in(sources, &composed.boundary.source),
                    })
                    .collect(),
                relationships: view
                    .relationships
                    .iter()
                    .map(|composed| ComposedRelationshipDto {
                        workspace_id: composed.workspace_id.0.clone(),
                        id: composed.relationship.id.0.clone(),
                        source_id: composed.relationship.source_id.0.clone(),
                        target_id: composed.relationship.target_id.0.clone(),
                        label: composed.relationship.description.clone(),
                        technology: composed.relationship.technology.clone(),
                        source: location_in(sources, &composed.relationship.source),
                    })
                    .collect(),
                layout_direction: view.layout_direction.map(|direction| match direction {
                    LayoutDirection::LeftToRight => "lr",
                }),
            }),
            diagnostics: None,
        }
    }

    pub fn failure(diagnostics: &[Diagnostic], sources: &SourceCollection) -> Self {
        Self {
            schema_version: 4,
            status: "error",
            main_workspace_id: None,
            workspaces: None,
            imports: None,
            view: None,
            diagnostics: Some(
                diagnostics
                    .iter()
                    .map(|diagnostic| DiagnosticDto {
                        code: diagnostic.code.as_str(),
                        severity: match diagnostic.severity {
                            Severity::Error => "error",
                            Severity::Warning => "warning",
                        },
                        message: diagnostic.message.clone(),
                        location: diagnostic
                            .span
                            .as_ref()
                            .and_then(|span| location_in(sources, span)),
                        related: diagnostic
                            .related
                            .iter()
                            .map(|related| RelatedDto {
                                message: related.message.clone(),
                                location: location_in(sources, &related.span),
                            })
                            .collect(),
                    })
                    .collect(),
            ),
        }
    }
}

fn view_kind(kind: ArchitectureViewKind) -> &'static str {
    match kind {
        ArchitectureViewKind::Landscape => "landscape",
        ArchitectureViewKind::Containers => "containers",
        ArchitectureViewKind::Components => "components",
        ArchitectureViewKind::Apis => "apis",
        ArchitectureViewKind::Ownership => "ownership",
        ArchitectureViewKind::Deployment => "deployment",
        ArchitectureViewKind::PlatformCapabilities => "platformCapabilities",
        ArchitectureViewKind::TechnicalDependencies => "technicalDependencies",
    }
}

fn element_kind(kind: kontur_core::model::ArchitectureElementKind) -> &'static str {
    use kontur_core::model::ArchitectureElementKind as K;
    match kind {
        K::SoftwareSystem => "softwareSystem",
        K::Organization => "organization",
        K::Team => "team",
        K::Person => "person",
        K::Actor => "actor",
        K::Platform => "platform",
        K::Container => "container",
        K::Service => "service",
        K::Datastore => "datastore",
        K::Component => "component",
        K::Api => "api",
        K::BusinessProcess => "businessProcess",
        K::DeploymentEnvironment => "deploymentEnvironment",
        K::DeploymentNode => "deploymentNode",
        K::InfrastructureNode => "infrastructureNode",
        K::ContainerInstance => "containerInstance",
        K::SoftwareSystemInstance => "softwareSystemInstance",
        K::Capability => "capability",
        K::Environment => "environment",
        K::Topic => "topic",
    }
}

fn relationship_kind(kind: kontur_core::model::ArchitectureRelationshipKind) -> &'static str {
    use kontur_core::model::ArchitectureRelationshipKind as K;
    match kind {
        K::PartOf => "partOf",
        K::DevelopedBy => "developedBy",
        K::OperatedBy => "operatedBy",
        K::ProvidedBy => "providedBy",
        K::Customer => "customer",
        K::BasedOn => "basedOn",
        K::SupportedBy => "supportedBy",
        K::Provides => "provides",
        K::Consumes => "consumes",
        K::Publishes => "publishes",
        K::Subscribes => "subscribes",
        K::DependsOn => "dependsOn",
        K::UsesCapability => "usesCapability",
        K::RunsIn => "runsIn",
        K::Flow => "flow",
    }
}

fn projection_json(
    projection: &ArchitectureProjection,
    model: &kontur_core::model::ComposedModel,
    sources: &SourceCollection,
) -> serde_json::Value {
    serde_json::json!({
        "key": projection.key.0,
        "kind": view_kind(projection.kind),
        "scopeId": projection.scope_id.as_ref().map(|id| id.0.as_str()),
        "environmentId": projection.environment_id.as_ref().map(|id| id.0.as_str()),
        "stage": projection.stage,
        "elements": projection.elements.iter().map(|record| {
            let element = &record.element;
            serde_json::json!({
                "workspaceId": record.workspace_id.0,
                "id": element.id.0,
                "kind": element_kind(element.kind),
                "name": element.name,
                "parentId": element.parent_id.as_ref().map(|id| id.0.as_str()),
                "definitionId": element.definition_id.as_ref().map(|id| id.0.as_str()),
                "definitionSource": element.definition_id.as_ref().and_then(|id| {
                    model.workspaces.iter().flat_map(|workspace| &workspace.workspace.architecture_elements)
                        .find(|definition| definition.id == *id)
                        .and_then(|definition| location_in(sources, &definition.source))
                }),
                "definitionReference": element.definition_source.as_ref().and_then(|span| location_in(sources, span)),
                "source": location_in(sources, &element.source),
                "nameSource": location_in(sources, &element.name_source),
                "properties": element.properties.iter().map(|property| serde_json::json!({
                    "name": property.name,
                    "values": property.values.iter().map(|value| serde_json::json!({
                        "value": value.value,
                        "kind": match value.kind { kontur_core::model::MetadataValueKind::String => "string", kontur_core::model::MetadataValueKind::Identifier => "identifier" },
                        "source": location_in(sources, &value.source),
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        }).collect::<Vec<_>>(),
        "boundaries": projection.boundaries.iter().map(|boundary| serde_json::json!({
            "workspaceId": boundary.workspace_id.0,
            "id": boundary.id.0,
            "sourceId": boundary.source_id.0,
            "members": boundary.members.iter().map(|id| id.0.as_str()).collect::<Vec<_>>(),
            "name": boundary.name,
            "source": location_in(sources, &boundary.source),
            "assertionSource": boundary.assertion_source.as_ref().and_then(|span| location_in(sources, span)),
        })).collect::<Vec<_>>(),
        "relationships": projection.relationships.iter().map(|edge| serde_json::json!({
            "workspaceId": edge.workspace_id.as_ref().map(|id| id.0.as_str()),
            "id": edge.id.as_ref().map(|id| id.0.as_str()),
            "sourceId": edge.source_id.0,
            "targetId": edge.target_id.0,
            "originalSourceId": edge.original_source_id.0,
            "originalTargetId": edge.original_target_id.0,
            "kind": relationship_kind(edge.kind),
            "description": edge.description,
            "derived": edge.derived,
            "evidence": edge.evidence.iter().filter_map(|span| location_in(sources, span)).collect::<Vec<_>>(),
            "source": location_in(sources, &edge.source),
        })).collect::<Vec<_>>(),
        "correlationGroups": projection.correlation_groups.iter().map(|group| serde_json::json!({
            "id": group.id.0,
            "members": group.members.iter().map(|(id, source)| serde_json::json!({"id": id.0, "source": location_in(sources, source)})).collect::<Vec<_>>(),
            "assertionSource": location_in(sources, &group.assertion_source),
        })).collect::<Vec<_>>(),
    })
}

fn claims_json(
    summary: &kontur_core::reconcile::ClaimSummary,
    sources: &SourceCollection,
) -> serde_json::Value {
    serde_json::json!({ "correlations": summary.correlations.iter().map(|group| {
        let singular = |claim: &kontur_core::reconcile::SingularClaim| serde_json::json!({
            "status": match claim.status { kontur_core::reconcile::ClaimState::Agreement => "agreement", kontur_core::reconcile::ClaimState::Conflict => "conflict" },
            "variants": claim.variants.iter().map(|variant| serde_json::json!({
                "value": variant.value,
                "evidence": variant.evidence.iter().map(|evidence| serde_json::json!({"sourceId": evidence.source_id.0, "location": location_in(sources, &evidence.span)})).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        });
        serde_json::json!({
            "id": group.id.0,
            "label": group.label,
            "members": group.members.iter().map(|id| id.0.as_str()).collect::<Vec<_>>(),
            "name": singular(&group.name),
            "description": singular(&group.description),
            "responsibilities": group.responsibilities.iter().map(|claim| serde_json::json!({
                "role": claim.value.0,
                "assigneeId": claim.value.1.0,
                "evidence": claim.evidence.iter().map(|evidence| serde_json::json!({"sourceId": evidence.source_id.0, "location": location_in(sources, &evidence.span)})).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "stages": group.stages.iter().map(|claim| serde_json::json!({"value": claim.value, "evidence": claim.evidence.iter().map(|evidence| location_in(sources, &evidence.span)).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "tags": group.tags.iter().map(|claim| serde_json::json!({"value": claim.value, "evidence": claim.evidence.iter().map(|evidence| location_in(sources, &evidence.span)).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        })
    }).collect::<Vec<_>>() })
}

fn element_dto(element: &Element, source: &SourceFile) -> ElementDto {
    ElementDto {
        id: element.id.0.clone(),
        kind: match element.kind {
            ElementKind::Person => "person",
            ElementKind::Container => "container",
            ElementKind::SoftwareSystem => "softwareSystem",
        },
        name: element.name.clone(),
        description: element.description.clone(),
        technology: element.technology.clone(),
        tags: element.tags.clone(),
        parent_id: element.parent_id.as_ref().map(|id| id.0.clone()),
        source: location(source, &element.source),
    }
}

fn element_dto_with_sources(element: &Element, sources: &SourceCollection) -> ElementDto {
    ElementDto {
        id: element.id.0.clone(),
        kind: match element.kind {
            ElementKind::Person => "person",
            ElementKind::Container => "container",
            ElementKind::SoftwareSystem => "softwareSystem",
        },
        name: element.name.clone(),
        description: element.description.clone(),
        technology: element.technology.clone(),
        tags: element.tags.clone(),
        parent_id: element.parent_id.as_ref().map(|id| id.0.clone()),
        source: location_in(sources, &element.source),
    }
}

fn relationship_dto(relationship: &Relationship, source: &SourceFile) -> RelationshipDto {
    RelationshipDto {
        id: relationship.id.0.clone(),
        source_id: relationship.source_id.0.clone(),
        target_id: relationship.target_id.0.clone(),
        label: relationship.description.clone(),
        technology: relationship.technology.clone(),
        source: location(source, &relationship.source),
    }
}

fn location(source: &SourceFile, span: &SourceSpan) -> Option<LocationDto> {
    if span.source_id != source.id {
        return None;
    }
    let start = source.location(span.start).ok()?;
    let end = source.location(span.end).ok()?;
    Some(LocationDto {
        file: source.name.clone(),
        line: start.line,
        column: start.column,
        end_line: end.line,
        end_column: end.column,
    })
}

fn location_in(sources: &SourceCollection, span: &SourceSpan) -> Option<LocationDto> {
    let source = sources.get(&span.source_id)?;
    let (start, end) = sources.location(span).ok()?;
    Some(LocationDto {
        file: source.name.clone(),
        line: start.line,
        column: start.column,
        end_line: end.line,
        end_column: end.column,
    })
}
