use std::collections::HashMap;

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::model::{
    ArchitectureElement, ArchitectureElementKind, ArchitectureProperty, ArchitectureRelationship,
    ArchitectureRelationshipKind, ArchitectureViewDefinition, ArchitectureViewKind, ComposedModel,
    Element, ElementId, ElementKind, IdentityCorrelation, LayoutDirection, MetadataValue,
    MetadataValueKind, PlatformBinding, Relationship, RelationshipId, Responsibility,
    ViewDefinition, ViewKey, Workspace, WorkspaceDefinition, WorkspaceId, WorkspaceImport,
};
use crate::parser::{
    IdentifierRef, ParsedElementKind, ParsedExpandedElementKind, ParsedExpandedRelationshipKind,
    ParsedViewKind, ParsedWorkspace,
};
use crate::source::{SourceId, SourceSpan};

pub fn resolve(parsed: &ParsedWorkspace) -> Result<Workspace, Vec<Diagnostic>> {
    if let Some(span) = expanded_record_span(parsed) {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "The single-workspace resolver does not compile expanded architecture records yet.",
            Some(span),
        )]);
    }
    if let Some(namespace) = &parsed.namespace {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "The single-workspace resolver does not support namespaced compositions.",
            Some(namespace.span.clone()),
        )]);
    }
    if let Some(external) = parsed.externals.first() {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "The single-workspace resolver does not load external workspaces.",
            Some(external.span.clone()),
        )]);
    }
    let mut declarations: HashMap<String, SourceSpan> = HashMap::new();
    let mut errors = Vec::new();
    for (id, span) in parsed
        .elements
        .iter()
        .map(|element| (&element.id, &element.span))
        .chain(
            parsed
                .relationships
                .iter()
                .map(|relationship| (&relationship.id, &relationship.span)),
        )
    {
        if let Some(previous) = declarations.get(&id.value) {
            errors.push(
                Diagnostic::error(
                    DiagnosticCode::DuplicateIdentifier,
                    format!("Identifier `{}` is declared more than once.", id.value),
                    Some(id.span.clone()),
                )
                .with_related("First declaration is here.", previous.clone()),
            );
        } else {
            declarations.insert(id.value.clone(), span.clone());
        }
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let elements_by_name: HashMap<_, _> = parsed
        .elements
        .iter()
        .map(|element| {
            (
                element.id.value.clone(),
                ElementId(element.id.value.clone()),
            )
        })
        .collect();
    let mut workspace = Workspace::default();

    for parsed_element in &parsed.elements {
        let parent_id = parsed_element.parent.as_ref().and_then(|parent| {
            match elements_by_name.get(&parent.value) {
                Some(id) => Some(id.clone()),
                None => {
                    errors.push(unknown_reference(&parent.value, &parent.span));
                    None
                }
            }
        });
        workspace.elements.push(Element {
            id: ElementId(parsed_element.id.value.clone()),
            kind: match parsed_element.kind {
                ParsedElementKind::Person => ElementKind::Person,
                ParsedElementKind::SoftwareSystem => ElementKind::SoftwareSystem,
                ParsedElementKind::Container => ElementKind::Container,
            },
            name: parsed_element.name.clone(),
            description: parsed_element.description.clone(),
            technology: parsed_element.technology.clone(),
            tags: parsed_element.tags.clone(),
            parent_id,
            source: parsed_element.span.clone(),
        });
    }

    for parsed_relationship in &parsed.relationships {
        let Some(source_id) =
            resolve_element(&parsed_relationship.source, &elements_by_name, &mut errors)
        else {
            continue;
        };
        let Some(target_id) =
            resolve_element(&parsed_relationship.target, &elements_by_name, &mut errors)
        else {
            continue;
        };
        workspace.relationships.push(Relationship {
            id: RelationshipId(parsed_relationship.id.value.clone()),
            source_id,
            target_id,
            description: parsed_relationship.description.clone(),
            technology: parsed_relationship.technology.clone(),
            source: parsed_relationship.span.clone(),
            source_endpoint: parsed_relationship.source.span.clone(),
            target_endpoint: parsed_relationship.target.span.clone(),
        });
    }

    for parsed_view in &parsed.views {
        let scope_id = resolve_element(&parsed_view.scope, &elements_by_name, &mut errors);
        let mut includes = Vec::with_capacity(parsed_view.includes.len());
        for include in &parsed_view.includes {
            if let Some(id) = resolve_element(include, &elements_by_name, &mut errors) {
                includes.push(id);
            }
        }
        if let Some(scope_id) = scope_id {
            workspace.views.push(ViewDefinition {
                key: ViewKey(parsed_view.key.value.clone()),
                scope_id,
                includes,
                include_sources: parsed_view
                    .includes
                    .iter()
                    .map(|include| include.span.clone())
                    .collect(),
                scope_source: parsed_view.scope.span.clone(),
                layout_direction: parsed_view
                    .layout_direction
                    .as_ref()
                    .map(|_| LayoutDirection::LeftToRight),
                source: parsed_view.span.clone(),
            });
        }
    }

    if errors.is_empty() {
        Ok(workspace)
    } else {
        sort_diagnostics(&mut errors);
        Err(errors)
    }
}

fn expanded_record_span(parsed: &ParsedWorkspace) -> Option<SourceSpan> {
    parsed
        .expanded_elements
        .first()
        .map(|record| record.span.clone())
        .or_else(|| {
            parsed
                .expanded_relationships
                .first()
                .map(|record| record.span.clone())
        })
        .or_else(|| {
            parsed
                .correlations
                .first()
                .map(|record| record.span.clone())
        })
        .or_else(|| parsed.bindings.first().map(|record| record.span.clone()))
        .or_else(|| {
            parsed
                .architecture_views
                .first()
                .map(|record| record.span.clone())
        })
}

pub fn resolve_composition(
    composition: &crate::composition::ParsedComposition,
) -> Result<ComposedModel, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let mut workspace_ids = HashMap::<SourceId, WorkspaceId>::new();
    for unit in &composition.units {
        workspace_ids.insert(
            unit.source_id.clone(),
            WorkspaceId(unit.source_id.0.clone()),
        );
    }
    let Some(main_workspace) = workspace_ids.get(&composition.entry).cloned() else {
        errors.push(Diagnostic::error(
            DiagnosticCode::Composition,
            "The entry workspace is missing from the composition.",
            None,
        ));
        sort_diagnostics(&mut errors);
        return Err(errors);
    };

    let mut elements_by_workspace = HashMap::<SourceId, HashMap<String, ElementId>>::new();
    for unit in &composition.units {
        let Some(workspace_id) = workspace_ids.get(&unit.source_id) else {
            continue;
        };
        let mut declarations = HashMap::<String, SourceSpan>::new();
        for (id, span) in unit
            .workspace
            .elements
            .iter()
            .map(|element| (&element.id, &element.span))
            .chain(
                unit.workspace
                    .relationships
                    .iter()
                    .map(|relationship| (&relationship.id, &relationship.span)),
            )
        {
            if let Some(first) = declarations.get(&id.value) {
                errors.push(
                    Diagnostic::error(
                        DiagnosticCode::DuplicateIdentifier,
                        format!("Identifier `{}` is declared more than once.", id.value),
                        Some(id.span.clone()),
                    )
                    .with_related("First declaration is here.", first.clone()),
                );
            } else {
                declarations.insert(id.value.clone(), span.clone());
            }
        }
        let mut symbols: HashMap<_, _> = unit
            .workspace
            .elements
            .iter()
            .map(|element| {
                (
                    element.id.value.clone(),
                    ElementId(workspace_id.qualify(&element.id.value)),
                )
            })
            .collect();
        for (name, id) in expanded_symbols(&unit.workspace, workspace_id, &mut errors) {
            if symbols.insert(name.clone(), id).is_some() {
                errors.push(Diagnostic::error(
                    DiagnosticCode::DuplicateIdentifier,
                    format!("Identifier `{name}` is declared more than once."),
                    unit.workspace
                        .expanded_elements
                        .iter()
                        .find(|element| element.id.value == name)
                        .map(|element| element.id.span.clone()),
                ));
            }
        }
        for correlation in &unit.workspace.correlations {
            let id = ElementId(workspace_id.qualify(&correlation.id.value));
            if symbols.insert(correlation.id.value.clone(), id).is_some() {
                errors.push(Diagnostic::error(
                    DiagnosticCode::DuplicateIdentifier,
                    format!(
                        "Identifier `{}` is declared more than once.",
                        correlation.id.value
                    ),
                    Some(correlation.id.span.clone()),
                ));
            }
        }
        elements_by_workspace.insert(unit.source_id.clone(), symbols);
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let mut aliases = HashMap::<SourceId, HashMap<String, HashMap<String, ElementId>>>::new();
    let mut model_imports = Vec::new();
    for import in &composition.imports {
        let (Some(importer), Some(target), Some(target_symbols)) = (
            workspace_ids.get(&import.importer),
            workspace_ids.get(&import.target),
            elements_by_workspace.get(&import.target),
        ) else {
            errors.push(Diagnostic::error(
                DiagnosticCode::Composition,
                "An import refers to a workspace missing from the composition.",
                Some(import.declaration.span.clone()),
            ));
            continue;
        };
        aliases.entry(import.importer.clone()).or_default().insert(
            import.declaration.alias.value.clone(),
            target_symbols.clone(),
        );
        model_imports.push(WorkspaceImport {
            importer: importer.clone(),
            alias: import.declaration.alias.value.clone(),
            target: target.clone(),
            source: import.declaration.span.clone(),
        });
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let mut workspaces = Vec::with_capacity(composition.units.len());
    for unit in &composition.units {
        let workspace_id = &workspace_ids[&unit.source_id];
        let local_symbols = &elements_by_workspace[&unit.source_id];
        let external_symbols = aliases.get(&unit.source_id);
        let mut workspace = Workspace::default();

        for parsed_element in &unit.workspace.elements {
            let parent_id = parsed_element.parent.as_ref().and_then(|parent| {
                match local_symbols.get(&parent.value) {
                    Some(id) => Some(id.clone()),
                    None => {
                        errors.push(unknown_reference(&parent.value, &parent.span));
                        None
                    }
                }
            });
            workspace.elements.push(Element {
                id: local_symbols[&parsed_element.id.value].clone(),
                kind: match parsed_element.kind {
                    ParsedElementKind::Person => ElementKind::Person,
                    ParsedElementKind::SoftwareSystem => ElementKind::SoftwareSystem,
                    ParsedElementKind::Container => ElementKind::Container,
                },
                name: parsed_element.name.clone(),
                description: parsed_element.description.clone(),
                technology: parsed_element.technology.clone(),
                tags: parsed_element.tags.clone(),
                parent_id,
                source: parsed_element.span.clone(),
            });
        }

        for parsed_relationship in &unit.workspace.relationships {
            let source_id = resolve_composed_element(
                &parsed_relationship.source,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            let target_id = resolve_composed_element(
                &parsed_relationship.target,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            if let (Some(source_id), Some(target_id)) = (source_id, target_id) {
                workspace.relationships.push(Relationship {
                    id: RelationshipId(workspace_id.qualify(&parsed_relationship.id.value)),
                    source_id,
                    target_id,
                    description: parsed_relationship.description.clone(),
                    technology: parsed_relationship.technology.clone(),
                    source: parsed_relationship.span.clone(),
                    source_endpoint: parsed_relationship.source.span.clone(),
                    target_endpoint: parsed_relationship.target.span.clone(),
                });
            }
        }

        for parsed_view in &unit.workspace.views {
            let scope_id = resolve_composed_element(
                &parsed_view.scope,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            let mut includes = Vec::with_capacity(parsed_view.includes.len());
            for include in &parsed_view.includes {
                if let Some(id) =
                    resolve_composed_element(include, local_symbols, external_symbols, &mut errors)
                {
                    includes.push(id);
                }
            }
            if let Some(scope_id) = scope_id {
                workspace.views.push(ViewDefinition {
                    key: ViewKey(parsed_view.key.value.clone()),
                    scope_id,
                    includes,
                    include_sources: parsed_view
                        .includes
                        .iter()
                        .map(|include| include.span.clone())
                        .collect(),
                    scope_source: parsed_view.scope.span.clone(),
                    layout_direction: parsed_view
                        .layout_direction
                        .as_ref()
                        .map(|_| LayoutDirection::LeftToRight),
                    source: parsed_view.span.clone(),
                });
            }
        }

        for parsed_element in &unit.workspace.expanded_elements {
            let declaration_path = parsed_element.parent.as_ref().map_or_else(
                || parsed_element.id.value.clone(),
                |parent| format!("{}.{}", parent.value, parsed_element.id.value),
            );
            let id = local_symbols[&declaration_path].clone();
            let kind: ArchitectureElementKind = parsed_element.kind.into();
            let definition_id = if parsed_element.name_is_reference {
                resolve_composed_element(
                    &parsed_element.name,
                    local_symbols,
                    external_symbols,
                    &mut errors,
                )
            } else {
                None
            };
            let parent_id = parsed_element.parent.as_ref().and_then(|parent| {
                match local_symbols.get(&parent.value) {
                    Some(id) => Some(id.clone()),
                    None => {
                        errors.push(unknown_reference(&parent.value, &parent.span));
                        None
                    }
                }
            });
            let responsibilities = parsed_element
                .responsibilities
                .iter()
                .filter_map(|claim| {
                    resolve_composed_element(
                        &claim.target,
                        local_symbols,
                        external_symbols,
                        &mut errors,
                    )
                    .map(|target_id| Responsibility {
                        role: claim.role.clone(),
                        target_id,
                        source: claim.span.clone(),
                        target_source: claim.target.span.clone(),
                    })
                })
                .collect();
            workspace.architecture_elements.push(ArchitectureElement {
                id,
                kind,
                name: parsed_element.name.value.clone(),
                name_source: parsed_element.name.span.clone(),
                definition_id,
                definition_source: parsed_element
                    .name_is_reference
                    .then(|| parsed_element.name.span.clone()),
                parent_id,
                properties: parsed_element
                    .properties
                    .iter()
                    .map(|property| {
                        resolve_property(property, local_symbols, external_symbols, &mut errors)
                    })
                    .collect(),
                stages: parsed_element
                    .stages
                    .iter()
                    .map(|stage| MetadataValue {
                        value: stage.value.clone(),
                        kind: MetadataValueKind::Identifier,
                        source: stage.span.clone(),
                    })
                    .collect(),
                responsibilities,
                source: parsed_element.span.clone(),
            });
        }

        for parsed_relationship in &unit.workspace.expanded_relationships {
            let source_id = resolve_scoped_composed_element(
                &parsed_relationship.source,
                parsed_relationship.scope.as_ref(),
                local_symbols,
                external_symbols,
                &mut errors,
            );
            let target_id = resolve_scoped_composed_element(
                &parsed_relationship.target,
                parsed_relationship.scope.as_ref(),
                local_symbols,
                external_symbols,
                &mut errors,
            );
            if let (Some(source_id), Some(target_id)) = (source_id, target_id) {
                let id =
                    parsed_relationship.id.as_ref().map_or_else(
                        || {
                            RelationshipId(workspace_id.qualify(&format!(
                                "relationship@{}",
                                parsed_relationship.span.start
                            )))
                        },
                        |id| RelationshipId(workspace_id.qualify(&id.value)),
                    );
                workspace
                    .architecture_relationships
                    .push(ArchitectureRelationship {
                        id,
                        source_id,
                        target_id,
                        kind: parsed_relationship.kind.into(),
                        description: parsed_relationship
                            .description
                            .as_ref()
                            .map(|description| description.value.clone()),
                        properties: parsed_relationship
                            .properties
                            .iter()
                            .map(|property| {
                                resolve_property(
                                    property,
                                    local_symbols,
                                    external_symbols,
                                    &mut errors,
                                )
                            })
                            .collect(),
                        source: parsed_relationship.span.clone(),
                        source_endpoint: parsed_relationship.source.span.clone(),
                        target_endpoint: parsed_relationship.target.span.clone(),
                    });
            }
        }

        for parsed_view in &unit.workspace.architecture_views {
            let scope_id = parsed_view.scope.as_ref().and_then(|reference| {
                resolve_composed_element(reference, local_symbols, external_symbols, &mut errors)
            });
            let environment_id = parsed_view.environment.as_ref().and_then(|reference| {
                resolve_composed_element(reference, local_symbols, external_symbols, &mut errors)
            });
            let includes = parsed_view
                .includes
                .iter()
                .filter_map(|reference| {
                    resolve_composed_element(
                        reference,
                        local_symbols,
                        external_symbols,
                        &mut errors,
                    )
                })
                .collect();
            workspace
                .architecture_views
                .push(ArchitectureViewDefinition {
                    kind: parsed_view.kind.into(),
                    key: ViewKey(parsed_view.name.value.clone()),
                    scope_id,
                    scope_source: parsed_view.scope.as_ref().map(|value| value.span.clone()),
                    environment_id,
                    environment_source: parsed_view
                        .environment
                        .as_ref()
                        .map(|value| value.span.clone()),
                    stage: parsed_view.stage.as_ref().map(|stage| stage.value.clone()),
                    stage_source: parsed_view.stage.as_ref().map(|stage| stage.span.clone()),
                    includes,
                    include_sources: parsed_view
                        .includes
                        .iter()
                        .map(|value| value.span.clone())
                        .collect(),
                    include_all: parsed_view.include_all,
                    layout_direction: parsed_view.layout_direction.clone(),
                    source: parsed_view.span.clone(),
                });
        }

        for binding in &unit.workspace.bindings {
            let source_id = resolve_composed_element(
                &binding.source,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            let capability_id = resolve_composed_element(
                &binding.target,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            let environment_id = resolve_composed_element(
                &binding.environment,
                local_symbols,
                external_symbols,
                &mut errors,
            );
            if let (Some(source_id), Some(capability_id), Some(environment_id)) =
                (source_id, capability_id, environment_id)
            {
                workspace.platform_bindings.push(PlatformBinding {
                    source_id,
                    stage: binding.stage.value.clone(),
                    stage_source: binding.stage.span.clone(),
                    capability_id,
                    environment_id,
                    evidence: binding.evidence.as_ref().map(|value| value.value.clone()),
                    source: binding.span.clone(),
                    source_endpoint: binding.source.span.clone(),
                    capability_endpoint: binding.target.span.clone(),
                    environment_endpoint: binding.environment.span.clone(),
                });
            }
        }

        for correlation in &unit.workspace.correlations {
            let members = correlation
                .members
                .iter()
                .filter_map(|member| {
                    resolve_composed_element(member, local_symbols, external_symbols, &mut errors)
                        .map(|id| (id, member.span.clone()))
                })
                .collect();
            let responsibilities = correlation
                .responsibilities
                .iter()
                .filter_map(|claim| {
                    resolve_composed_element(
                        &claim.target,
                        local_symbols,
                        external_symbols,
                        &mut errors,
                    )
                    .map(|target_id| Responsibility {
                        role: claim.role.clone(),
                        target_id,
                        source: claim.span.clone(),
                        target_source: claim.target.span.clone(),
                    })
                })
                .collect();
            workspace.correlations.push(IdentityCorrelation {
                id: ElementId(workspace_id.qualify(&correlation.id.value)),
                consumer_workspace: workspace_id.clone(),
                members,
                description: correlation
                    .description
                    .as_ref()
                    .map(|description| MetadataValue {
                        value: description.value.clone(),
                        kind: MetadataValueKind::String,
                        source: description.span.clone(),
                    }),
                responsibilities,
                source: correlation.span.clone(),
            });
        }

        workspaces.push(WorkspaceDefinition {
            id: workspace_id.clone(),
            name: unit.workspace.name.clone(),
            namespace: unit
                .workspace
                .namespace
                .as_ref()
                .map(|namespace| namespace.value.clone()),
            name_source: unit.workspace.name_source.clone(),
            workspace,
        });
    }

    if errors.is_empty() {
        Ok(ComposedModel {
            main_workspace,
            workspaces,
            imports: model_imports,
        })
    } else {
        sort_diagnostics(&mut errors);
        Err(errors)
    }
}

fn expanded_symbols(
    parsed: &ParsedWorkspace,
    workspace_id: &WorkspaceId,
    errors: &mut Vec<Diagnostic>,
) -> HashMap<String, ElementId> {
    let mut symbols = HashMap::new();
    let mut leaf_candidates = HashMap::<String, Vec<(ElementId, bool, SourceSpan)>>::new();
    for element in &parsed.expanded_elements {
        let path = element.parent.as_ref().map_or_else(
            || element.id.value.clone(),
            |parent| format!("{}.{}", parent.value, element.id.value),
        );
        let id = ElementId(workspace_id.qualify(&path));
        if symbols.insert(path.clone(), id.clone()).is_some() {
            errors.push(Diagnostic::error(
                DiagnosticCode::DuplicateIdentifier,
                format!("Identifier `{path}` is declared more than once."),
                Some(element.id.span.clone()),
            ));
        }
        leaf_candidates
            .entry(element.id.value.clone())
            .or_default()
            .push((id, element.parent.is_none(), element.id.span.clone()));
    }
    for (name, candidates) in leaf_candidates {
        let root = candidates.iter().find(|(_, is_root, _)| *is_root);
        if let Some((id, _, _)) = root {
            symbols.insert(name, id.clone());
        } else if let [(id, _, _)] = candidates.as_slice() {
            symbols.insert(name, id.clone());
        }
    }
    symbols
}

fn resolve_property(
    property: &crate::parser::ParsedProperty,
    local: &HashMap<String, ElementId>,
    external: Option<&HashMap<String, HashMap<String, ElementId>>>,
    errors: &mut Vec<Diagnostic>,
) -> ArchitectureProperty {
    ArchitectureProperty {
        name: property.name.clone(),
        values: property
            .values
            .iter()
            .map(|value| MetadataValue {
                value: value.value.clone(),
                kind: match value.kind {
                    crate::parser::ParsedPropertyValueKind::String => MetadataValueKind::String,
                    crate::parser::ParsedPropertyValueKind::Identifier => {
                        MetadataValueKind::Identifier
                    }
                },
                source: value.span.clone(),
            })
            .collect(),
        references: property
            .values
            .iter()
            .filter(|value| {
                value.kind == crate::parser::ParsedPropertyValueKind::Identifier
                    && matches!(
                        property.name.as_str(),
                        "owner"
                            | "productOwner"
                            | "businessOwner"
                            | "technicalOwner"
                            | "architect"
                            | "businessTeam"
                            | "technicalTeam"
                            | "usesCapability"
                            | "topic"
                    )
            })
            .filter_map(|value| {
                let reference = IdentifierRef {
                    value: value.value.clone(),
                    span: value.span.clone(),
                };
                resolve_composed_element(&reference, local, external, errors)
                    .map(|id| (id, value.span.clone()))
            })
            .collect(),
        source: property.span.clone(),
    }
}

impl From<ParsedExpandedElementKind> for ArchitectureElementKind {
    fn from(kind: ParsedExpandedElementKind) -> Self {
        match kind {
            ParsedExpandedElementKind::SoftwareSystem => Self::SoftwareSystem,
            ParsedExpandedElementKind::Organization => Self::Organization,
            ParsedExpandedElementKind::Team => Self::Team,
            ParsedExpandedElementKind::Person => Self::Person,
            ParsedExpandedElementKind::Actor => Self::Actor,
            ParsedExpandedElementKind::Platform => Self::Platform,
            ParsedExpandedElementKind::Container => Self::Container,
            ParsedExpandedElementKind::Service => Self::Service,
            ParsedExpandedElementKind::Datastore => Self::Datastore,
            ParsedExpandedElementKind::Component => Self::Component,
            ParsedExpandedElementKind::Api => Self::Api,
            ParsedExpandedElementKind::BusinessProcess => Self::BusinessProcess,
            ParsedExpandedElementKind::DeploymentEnvironment => Self::DeploymentEnvironment,
            ParsedExpandedElementKind::DeploymentNode => Self::DeploymentNode,
            ParsedExpandedElementKind::InfrastructureNode => Self::InfrastructureNode,
            ParsedExpandedElementKind::ContainerInstance => Self::ContainerInstance,
            ParsedExpandedElementKind::SoftwareSystemInstance => Self::SoftwareSystemInstance,
            ParsedExpandedElementKind::Capability => Self::Capability,
            ParsedExpandedElementKind::Environment => Self::Environment,
            ParsedExpandedElementKind::Topic => Self::Topic,
        }
    }
}

impl From<ParsedExpandedRelationshipKind> for ArchitectureRelationshipKind {
    fn from(kind: ParsedExpandedRelationshipKind) -> Self {
        match kind {
            ParsedExpandedRelationshipKind::PartOf => Self::PartOf,
            ParsedExpandedRelationshipKind::DevelopedBy => Self::DevelopedBy,
            ParsedExpandedRelationshipKind::OperatedBy => Self::OperatedBy,
            ParsedExpandedRelationshipKind::ProvidedBy => Self::ProvidedBy,
            ParsedExpandedRelationshipKind::Customer => Self::Customer,
            ParsedExpandedRelationshipKind::BasedOn => Self::BasedOn,
            ParsedExpandedRelationshipKind::SupportedBy => Self::SupportedBy,
            ParsedExpandedRelationshipKind::Provides => Self::Provides,
            ParsedExpandedRelationshipKind::Consumes => Self::Consumes,
            ParsedExpandedRelationshipKind::Publishes => Self::Publishes,
            ParsedExpandedRelationshipKind::Subscribes => Self::Subscribes,
            ParsedExpandedRelationshipKind::DependsOn => Self::DependsOn,
            ParsedExpandedRelationshipKind::UsesCapability => Self::UsesCapability,
            ParsedExpandedRelationshipKind::RunsIn => Self::RunsIn,
            ParsedExpandedRelationshipKind::Flow => Self::Flow,
        }
    }
}

impl From<ParsedViewKind> for ArchitectureViewKind {
    fn from(kind: ParsedViewKind) -> Self {
        match kind {
            ParsedViewKind::Landscape => Self::Landscape,
            ParsedViewKind::Containers => Self::Containers,
            ParsedViewKind::Components => Self::Components,
            ParsedViewKind::Apis => Self::Apis,
            ParsedViewKind::Ownership => Self::Ownership,
            ParsedViewKind::Deployment => Self::Deployment,
            ParsedViewKind::PlatformCapabilities => Self::PlatformCapabilities,
            ParsedViewKind::TechnicalDependencies => Self::TechnicalDependencies,
        }
    }
}

fn resolve_composed_element(
    reference: &IdentifierRef,
    local: &HashMap<String, ElementId>,
    external: Option<&HashMap<String, HashMap<String, ElementId>>>,
    errors: &mut Vec<Diagnostic>,
) -> Option<ElementId> {
    if let Some(id) = local.get(&reference.value) {
        return Some(id.clone());
    }
    if let Some((alias, member)) = reference.value.split_once('.') {
        if let Some(symbols) = external.and_then(|aliases| aliases.get(alias)) {
            return match symbols.get(member) {
                Some(id) => Some(id.clone()),
                None => {
                    errors.push(unknown_reference(&reference.value, &reference.span));
                    None
                }
            };
        }
        errors.push(unknown_reference(alias, &reference.span));
        None
    } else {
        match local.get(&reference.value) {
            Some(id) => Some(id.clone()),
            None => {
                errors.push(unknown_reference(&reference.value, &reference.span));
                None
            }
        }
    }
}

fn resolve_scoped_composed_element(
    reference: &IdentifierRef,
    scope: Option<&IdentifierRef>,
    local: &HashMap<String, ElementId>,
    external: Option<&HashMap<String, HashMap<String, ElementId>>>,
    errors: &mut Vec<Diagnostic>,
) -> Option<ElementId> {
    if let Some(scope) = scope {
        let relative = format!("{}.{}", scope.value, reference.value);
        if let Some(id) = local.get(&relative) {
            return Some(id.clone());
        }
    }
    resolve_composed_element(reference, local, external, errors)
}

fn resolve_element(
    reference: &IdentifierRef,
    elements: &HashMap<String, ElementId>,
    errors: &mut Vec<Diagnostic>,
) -> Option<ElementId> {
    match elements.get(&reference.value) {
        Some(id) => Some(id.clone()),
        None => {
            errors.push(unknown_reference(&reference.value, &reference.span));
            None
        }
    }
}

fn unknown_reference(value: &str, span: &SourceSpan) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::UnknownReference,
        format!("Unknown identifier `{value}`."),
        Some(span.clone()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::DiagnosticCode;
    use crate::parser::parse;
    use crate::source::SourceFile;

    #[test]
    fn resolves_company_references_into_a_separate_bookshop_workspace() {
        use crate::composition::{ParsedSource, SourceImport, assemble};

        let company = SourceFile::new(
            "company",
            "company.kontur",
            r#"workspace "Company" {
    namespace "acme.company"
    !external "bookshop.kontur" as bs
    !impliedRelationships false
    model {
        customer = person "Customer"
        ordering = customer -> bs.orders "Places orders"
        order_status = customer -> bs.orders "Checks order status"
    }

    views { container bs.shop "main" { include customer bs.orders } }
}"#,
        );
        let bookshop = SourceFile::new(
            "bookshop",
            "bookshop.kontur",
            r#"workspace "Bookshop" {
    namespace "acme.bookshop"
    !impliedRelationships false
    model {
        shop = softwareSystem "Shop" {
            orders = container "Orders"
            inventory = container "Inventory"
        }
    }
    views {
        container shop "main" {
            include orders
        }
    }
}"#,
        );
        let company_parsed = parse(&company).unwrap();
        let bookshop_parsed = parse(&bookshop).unwrap();
        let edge = SourceImport {
            importer: company.id.clone(),
            declaration: company_parsed.externals[0].clone(),
            target: bookshop.id.clone(),
        };
        let graph = assemble(
            company.id.clone(),
            vec![
                ParsedSource {
                    source_id: company.id.clone(),
                    workspace: company_parsed,
                },
                ParsedSource {
                    source_id: bookshop.id.clone(),
                    workspace: bookshop_parsed,
                },
            ],
            vec![edge],
        )
        .unwrap();
        let model = resolve_composition(&graph).expect("cross-workspace references resolve");
        crate::compile_composed_view(&graph, &ViewKey("main".into()))
            .expect("resolve, validate, and project composed view");
        assert_eq!(model.main_workspace.0, "company");
        assert_eq!(model.workspaces.len(), 2);
        assert_eq!(
            model.workspaces[0].workspace.elements[0].id.0,
            "company#customer"
        );
        assert_eq!(
            model.workspaces[1].workspace.elements[1].id.0,
            "bookshop#orders"
        );
        assert_eq!(
            model.workspaces[0].workspace.relationships[0].target_id.0,
            "bookshop#orders"
        );
        assert_eq!(
            model.workspaces[0].workspace.views[0].scope_id.0,
            "bookshop#shop"
        );
        let view = crate::view::project_composition(&model, &ViewKey("main".into()))
            .expect("main workspace view projects");
        assert_eq!(
            view.elements
                .iter()
                .map(|element| element.element.id.0.as_str())
                .collect::<Vec<_>>(),
            ["company#customer", "bookshop#orders"]
        );
        assert_eq!(view.boundaries.len(), 1);
        assert_eq!(view.boundaries[0].boundary.id.0, "bookshop#shop");
        assert_eq!(view.boundaries[0].workspace_id.0, "bookshop");
        assert_eq!(view.relationships.len(), 2);
        assert_eq!(view.relationships[0].relationship.id.0, "company#ordering");
        assert_eq!(
            view.relationships[1].relationship.id.0,
            "company#order_status"
        );
        assert_eq!(view.relationships[0].workspace_id.0, "company");
        assert_eq!(view.workspaces.len(), 2);
        let renamed_alias_source = SourceFile::new(
            "company",
            "company.kontur",
            company
                .text
                .replace("as bs", "as books")
                .replace("bs.", "books."),
        );
        let renamed = parse(&renamed_alias_source).unwrap();
        let renamed_composition = assemble(
            renamed_alias_source.id.clone(),
            vec![
                ParsedSource {
                    source_id: renamed_alias_source.id.clone(),
                    workspace: renamed.clone(),
                },
                ParsedSource {
                    source_id: bookshop.id.clone(),
                    workspace: parse(&bookshop).unwrap(),
                },
            ],
            vec![SourceImport {
                importer: renamed_alias_source.id.clone(),
                declaration: renamed.externals[0].clone(),
                target: bookshop.id.clone(),
            }],
        )
        .unwrap();
        let renamed_model = resolve_composition(&renamed_composition).unwrap();
        assert_eq!(
            model.workspaces[0].workspace.elements[0].id,
            renamed_model.workspaces[0].workspace.elements[0].id
        );
        assert_eq!(
            crate::view::project_composition(&model, &ViewKey("main".into())).unwrap(),
            view
        );
        assert_eq!(
            crate::view::project_composition(&model, &ViewKey("bookshop".into())).unwrap_err()[0]
                .code,
            DiagnosticCode::ViewNotFound
        );

        let moved_company = SourceFile::new(
            "company-moved",
            "../company.kontur",
            company
                .text
                .replace("bookshop.kontur", "../catalog/bookshop.kontur")
                .replace("as bs", "as shop")
                .replace("bs.", "shop."),
        );
        let moved_parsed = parse(&moved_company).unwrap();
        let moved = assemble(
            moved_company.id.clone(),
            vec![
                ParsedSource {
                    source_id: moved_company.id.clone(),
                    workspace: moved_parsed.clone(),
                },
                ParsedSource {
                    source_id: bookshop.id.clone(),
                    workspace: parse(&bookshop).unwrap(),
                },
            ],
            vec![SourceImport {
                importer: moved_company.id.clone(),
                declaration: moved_parsed.externals[0].clone(),
                target: bookshop.id.clone(),
            }],
        )
        .unwrap();
        let moved_model = resolve_composition(&moved).unwrap();
        assert_ne!(
            model.workspaces[0]
                .workspace
                .elements
                .iter()
                .map(|element| &element.id)
                .collect::<Vec<_>>(),
            moved_model.workspaces[0]
                .workspace
                .elements
                .iter()
                .map(|element| &element.id)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn resolves_migration_corpus_with_source_owned_expanded_records_and_correlations() {
        use crate::composition::{ParsedSource, SourceImport, assemble};

        let sources = [
            SourceFile::new(
                "company",
                "company.kontur",
                include_str!("../../../examples/migration/company.kontur"),
            ),
            SourceFile::new(
                "bookshop",
                "bookshop.kontur",
                include_str!("../../../examples/migration/bookshop.kontur"),
            ),
            SourceFile::new(
                "platform",
                "platform.kontur",
                include_str!("../../../examples/migration/platform.kontur"),
            ),
        ];
        let parsed = sources
            .iter()
            .map(|source| ParsedSource {
                source_id: source.id.clone(),
                workspace: parse(source).expect("migration source parses"),
            })
            .collect::<Vec<_>>();
        let imports = parsed[0]
            .workspace
            .externals
            .iter()
            .zip(["bookshop", "platform"])
            .map(|(declaration, target)| SourceImport {
                importer: parsed[0].source_id.clone(),
                declaration: declaration.clone(),
                target: SourceId(target.into()),
            })
            .collect();
        let composition = assemble(parsed[0].source_id.clone(), parsed, imports).unwrap();
        let model = resolve_composition(&composition)
            .expect("expanded references resolve without losing workspace ownership");
        assert!(
            crate::validate::validate_composition(&model).is_empty(),
            "valid migration corpus should pass semantic validation: {:?}",
            crate::validate::validate_composition(&model)
        );

        assert_eq!(model.workspaces.len(), 3);
        assert_eq!(model.workspaces[0].id.0, "company");
        assert_eq!(model.workspaces[1].id.0, "bookshop");
        assert_eq!(model.workspaces[2].id.0, "platform");
        let bookshop = &model.workspaces[1].workspace;
        let system = bookshop
            .architecture_elements
            .iter()
            .find(|element| element.id.0 == "bookshop#shop")
            .unwrap();
        assert_eq!(
            system.kind,
            crate::model::ArchitectureElementKind::SoftwareSystem
        );
        assert_eq!(system.name, "Bookshop");
        let checkout = bookshop
            .architecture_elements
            .iter()
            .find(|element| element.id.0 == "bookshop#shop.orders.checkout")
            .unwrap();
        assert_eq!(
            checkout.parent_id.as_ref().unwrap().0,
            "bookshop#shop.orders"
        );
        let order_service = bookshop
            .architecture_elements
            .iter()
            .find(|element| element.id.0 == "bookshop#shop.orders")
            .unwrap();
        assert_eq!(
            order_service.kind,
            crate::model::ArchitectureElementKind::Service
        );
        assert!(order_service.properties.iter().any(|property| {
            property.name == "technology"
                && property.values[0].value == "Rust"
                && property.values[0].kind == MetadataValueKind::String
        }));
        assert!(
            bookshop
                .architecture_relationships
                .iter()
                .any(|relationship| {
                    relationship.source_id.0 == "bookshop#shop.orders"
                        && relationship.target_id.0 == "bookshop#shop.database"
                        && relationship.source_endpoint.source_id.0 == "bookshop"
                })
        );
        assert_eq!(bookshop.architecture_views.len(), 8);
        assert_eq!(bookshop.platform_bindings.len(), 3);
        assert!(bookshop.architecture_views.iter().any(|view| {
            view.kind == ArchitectureViewKind::Deployment
                && view
                    .environment_id
                    .as_ref()
                    .is_some_and(|id| id.0 == "bookshop#production")
                && view.stage.as_deref() == Some("prod")
        }));
        assert!(bookshop.architecture_elements.iter().any(|element| {
            element.kind == crate::model::ArchitectureElementKind::ContainerInstance
                && element.source.source_id.0 == "bookshop"
                && element
                    .definition_id
                    .as_ref()
                    .is_some_and(|id| id.0 == "bookshop#shop.web")
        }));

        let company = &model.workspaces[0].workspace;
        let correlation = &company.correlations[0];
        assert_eq!(correlation.id.0, "company#bookshop_identity");
        assert_eq!(correlation.consumer_workspace.0, "company");
        assert_eq!(
            correlation
                .members
                .iter()
                .map(|(id, _)| id.0.as_str())
                .collect::<Vec<_>>(),
            ["bookshop#shop", "platform#shop"]
        );
        assert!(
            company
                .relationships
                .iter()
                .any(|relationship| { relationship.target_id == correlation.id })
        );
        assert!(
            company
                .relationships
                .iter()
                .all(|relationship| { relationship.source.source_id.0 == "company" })
        );
    }

    #[test]
    fn expanded_references_require_a_direct_import_alias() {
        use crate::composition::{ParsedSource, SourceImport, assemble};

        let main = SourceFile::new(
            "main",
            "main.kontur",
            r#"workspace "Main" {
    !external "middle.kontur" as middle
    !impliedRelationships false
    model { user = person "User" }
    correlations { group = sameSystem middle.system, leaf.system }
    views { landscape "main" {} }
}"#,
        );
        let middle = SourceFile::new(
            "middle",
            "middle.kontur",
            r#"workspace "Middle" {
    !external "leaf.kontur" as leaf
    !impliedRelationships false
    model { system = system "System" }
    views { landscape "middle" {} }
}"#,
        );
        let leaf = SourceFile::new(
            "leaf",
            "leaf.kontur",
            r#"workspace "Leaf" {
    !impliedRelationships false
    model { system = system "System" }
    views { landscape "leaf" {} }
}"#,
        );
        let units = [&main, &middle, &leaf]
            .into_iter()
            .map(|source| ParsedSource {
                source_id: source.id.clone(),
                workspace: parse(source).unwrap(),
            })
            .collect::<Vec<_>>();
        let imports = vec![
            SourceImport {
                importer: main.id.clone(),
                declaration: units[0].workspace.externals[0].clone(),
                target: middle.id.clone(),
            },
            SourceImport {
                importer: middle.id.clone(),
                declaration: units[1].workspace.externals[0].clone(),
                target: leaf.id.clone(),
            },
        ];
        let composition = assemble(main.id.clone(), units, imports).unwrap();
        let errors = resolve_composition(&composition).unwrap_err();
        assert!(errors.iter().any(|error| {
            error.code == DiagnosticCode::UnknownReference
                && error.message.contains("`leaf`")
                && error
                    .span
                    .as_ref()
                    .is_some_and(|span| span.source_id == main.id)
        }));
    }

    #[test]
    fn composition_keeps_equal_local_ids_separate_and_rejects_duplicate_declarations() {
        use crate::composition::{ParsedComposition, ParsedSource};

        let make_unit = |source_id: &str, namespace: &str| {
            let source = SourceFile::new(
                source_id,
                format!("{source_id}.kontur"),
                format!(
                    "workspace \"{source_id}\" {{ namespace \"{namespace}\"\n!impliedRelationships false\nmodel {{ user = person \"User\" }}\nviews {{ container user \"v\" {{ include user }} }} }}"
                ),
            );
            ParsedSource {
                source_id: source.id.clone(),
                workspace: parse(&source).unwrap(),
            }
        };
        let main = make_unit("main", "acme.main");
        let mut other = make_unit("other", "acme.main");
        other.workspace.namespace = None;
        let composition = ParsedComposition {
            entry: main.source_id.clone(),
            units: vec![main, other],
            imports: Vec::new(),
        };
        let model = resolve_composition(&composition).expect("separate namespaces are valid");
        assert_eq!(model.workspaces[0].workspace.elements[0].id.0, "main#user");
        assert_eq!(model.workspaces[1].workspace.elements[0].id.0, "other#user");
        assert_eq!(model.workspaces[0].namespace.as_deref(), Some("acme.main"));
        assert_eq!(model.workspaces[1].namespace, None);

        let source = SourceFile::new(
            "duplicate",
            "duplicate.kontur",
            r#"workspace "Duplicate" {
    namespace "acme.duplicate"
    !impliedRelationships false
    model {
        one = person "One"
        one = person "Two"
    }
    views { container one "v" { include one } }
}"#,
        );
        let duplicate = ParsedComposition {
            entry: source.id.clone(),
            units: vec![ParsedSource {
                source_id: source.id.clone(),
                workspace: parse(&source).unwrap(),
            }],
            imports: Vec::new(),
        };
        let errors = resolve_composition(&duplicate).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.code == DiagnosticCode::DuplicateIdentifier)
        );
    }

    #[test]
    fn legacy_resolver_rejects_composition_forms_instead_of_ignoring_them() {
        let source = SourceFile::new(
            "namespaced",
            "namespaced.kontur",
            r#"workspace "Named" {
    namespace "acme.named"
    !impliedRelationships false
    model { user = person "User" }
    views { container user "v" { include user } }
}"#,
        );
        let parsed = parse(&source).unwrap();
        let errors = resolve(&parsed).unwrap_err();
        assert_eq!(errors[0].code, DiagnosticCode::UnsupportedFeature);
        assert!(errors[0].span.is_some());
    }

    #[test]
    fn composition_references_require_a_direct_alias_and_existing_member() {
        use crate::composition::{ParsedSource, SourceImport, assemble};

        let texts = [
            (
                "main",
                r#"workspace "Main" {
    namespace "acme.main"
    !external "book.kontur" as b
    !external "catalog.kontur" as direct
    !impliedRelationships false
    model {
        user = person "User"
        uses = user -> c.item "Uses"
    }
    views { container b.system "main" { include user } }
}"#,
            ),
            (
                "book",
                r#"workspace "Book" {
    namespace "acme.book"
    !external "catalog.kontur" as c
    !impliedRelationships false
    model {
        system = softwareSystem "System" {
            app = container "App"
        }
        uses = system -> c.item "Uses the catalog"
    }
    views { container system "book" { include app } }
}"#,
            ),
            (
                "catalog",
                r#"workspace "Catalog" {
    namespace "acme.catalog"
    !impliedRelationships false
    model { item = person "Item" }
    views { container item "catalog" {} }
}"#,
            ),
        ];
        let parsed: Vec<_> = texts
            .iter()
            .map(|(id, text)| {
                let source = SourceFile::new(*id, format!("{id}.kontur"), *text);
                ParsedSource {
                    source_id: source.id.clone(),
                    workspace: parse(&source).unwrap(),
                }
            })
            .collect();
        let import = |from: usize, to: usize| SourceImport {
            importer: parsed[from].source_id.clone(),
            declaration: parsed[from].workspace.externals[0].clone(),
            target: parsed[to].source_id.clone(),
        };
        let composition = assemble(
            parsed[0].source_id.clone(),
            parsed.clone(),
            vec![
                import(0, 1),
                import(1, 2),
                SourceImport {
                    importer: parsed[0].source_id.clone(),
                    declaration: parsed[0].workspace.externals[1].clone(),
                    target: parsed[2].source_id.clone(),
                },
            ],
        )
        .unwrap();
        let errors = resolve_composition(&composition).unwrap_err();
        assert!(errors.iter().any(|error| {
            error.code == DiagnosticCode::UnknownReference && error.message.contains("`c`")
        }));

        let direct_text = texts[0].1.replace("c.item", "direct.item");
        let direct_source = SourceFile::new("main", "main.kontur", direct_text);
        let mut direct = parsed.clone();
        direct[0].workspace = parse(&direct_source).unwrap();
        let composition = assemble(
            direct[0].source_id.clone(),
            direct.clone(),
            vec![
                SourceImport {
                    importer: direct[0].source_id.clone(),
                    declaration: direct[0].workspace.externals[0].clone(),
                    target: direct[1].source_id.clone(),
                },
                SourceImport {
                    importer: direct[0].source_id.clone(),
                    declaration: direct[0].workspace.externals[1].clone(),
                    target: direct[2].source_id.clone(),
                },
                import(1, 2),
            ],
        )
        .unwrap();
        let resolved = resolve_composition(&composition).unwrap();
        assert_eq!(resolved.workspaces.len(), 3);
        assert_eq!(
            resolved.workspaces[0].workspace.relationships[0]
                .target_id
                .0,
            "catalog#item"
        );
        assert_eq!(
            resolved.workspaces[0].workspace.relationships[0].target_id,
            resolved.workspaces[1].workspace.relationships[0].target_id
        );
    }

    fn compile(dsl: &str) -> (SourceFile, Workspace) {
        let source = SourceFile::new("test", "test.dsl", dsl);
        let parsed = parse(&source).expect("DSL parses");
        let workspace = resolve(&parsed).expect("references resolve");
        (source, workspace)
    }

    const BASIC: &str = r#"workspace "Test" {
    !impliedRelationships false
    model {
        first = source -> target "first label"
        second = source -> target "second label"
        source = person "User" "Description"
        target = softwareSystem "System" "System description" {
            app = container "Application" "App description" "Rust"
        }
    }
    views {
        container target "view" {
            include source app
        }
    }
}"#;

    #[test]
    fn forward_references_resolve_independent_of_declaration_order() {
        let (_, workspace) = compile(BASIC);
        assert_eq!(
            workspace.relationships[0].source_id,
            workspace.elements[0].id
        );
        assert_eq!(
            workspace.relationships[0].target_id,
            workspace.elements[1].id
        );
        assert_eq!(workspace.elements.len(), 3);
        assert_eq!(workspace.relationships.len(), 2);
        assert_eq!(workspace.views[0].includes.len(), 2);
    }

    #[test]
    fn identities_survive_display_renames_whitespace_and_comments() {
        let (_, a) = compile(BASIC);
        let changed = BASIC
            .replace("User", "Operator")
            .replace("first label", "first updated");
        let changed = format!(
            "// inserted comment\n{}",
            changed.replace("    model", "\n    model")
        );
        let (_, b) = compile(&changed);
        assert_eq!(
            a.elements.iter().map(|e| &e.id).collect::<Vec<_>>(),
            b.elements.iter().map(|e| &e.id).collect::<Vec<_>>()
        );
        assert_eq!(
            a.relationships.iter().map(|r| &r.id).collect::<Vec<_>>(),
            b.relationships.iter().map(|r| &r.id).collect::<Vec<_>>()
        );
        assert_eq!(a.relationships[0].source_id, b.relationships[0].source_id);
        assert_eq!(b.elements[0].name, "Operator");
        assert_ne!(a.elements[0].source.start, b.elements[0].source.start);
    }

    #[test]
    fn metadata_spans_and_parallel_relationships_are_preserved() {
        let (source, workspace) = compile(BASIC);
        let app = workspace.elements.iter().find(|e| e.id.0 == "app").unwrap();
        assert_eq!(app.technology.as_deref(), Some("Rust"));
        assert!(
            source
                .slice(&app.source)
                .unwrap()
                .starts_with("app = container")
        );
        assert_ne!(workspace.relationships[0].id, workspace.relationships[1].id);
        assert_eq!(workspace.relationships[0].description, "first label");
        assert_eq!(workspace.relationships[1].description, "second label");
    }

    #[test]
    fn duplicate_ids_report_later_and_original_declaration_spans() {
        let dsl = BASIC.replace("app = container", "source = container");
        let source = SourceFile::new("duplicate", "duplicate.dsl", &dsl);
        let parsed = parse(&source).expect("duplicate declarations are syntactically valid");
        let errors = resolve(&parsed).unwrap_err();
        assert_eq!(errors[0].code, DiagnosticCode::DuplicateIdentifier);
        assert!(errors[0].span.as_ref().unwrap().start > errors[0].related[0].span.start);
        assert!(errors[0].message.contains("source"));
    }

    #[test]
    fn missing_endpoint_scope_and_include_ids_are_all_reported_in_source_order() {
        let dsl = r#"workspace "Test" {
    !impliedRelationships false
    model {
        r = person_id -> missing "bad endpoint"
        person_id = person "User"
        system_id = softwareSystem "System" {}
    }
    views {
        container unknown_system "view" {
            include missing_member
        }
    }
}"#;
        let source = SourceFile::new("missing", "missing.dsl", dsl);
        let parsed = parse(&source).unwrap();
        let errors = resolve(&parsed).unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(
            errors
                .iter()
                .all(|e| e.code == DiagnosticCode::UnknownReference)
        );
        assert!(errors.windows(2).all(
            |pair| pair[0].span.as_ref().unwrap().start < pair[1].span.as_ref().unwrap().start
        ));
        for error in errors {
            assert!(source.slice(error.span.as_ref().unwrap()).is_ok());
        }
    }
}
