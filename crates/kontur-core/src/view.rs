use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::model::{
    ArchitectureElement, ArchitectureElementKind, ArchitectureProjection,
    ArchitectureRelationshipKind, ArchitectureViewKind, ComposedBoundary, ComposedElement,
    ComposedRelationship, ElementId, ElementKind, ProjectedArchitectureBoundary,
    ProjectedArchitectureElement, ProjectedArchitectureRelationship, ProjectedCorrelationGroup,
    ProjectionParameters, ResolvedComposedView, ResolvedView, SystemBoundary, ViewKey, Workspace,
    WorkspaceId,
};

pub fn project(workspace: &Workspace, key: &ViewKey) -> Result<ResolvedView, Vec<Diagnostic>> {
    let mut matches = workspace.views.iter().filter(|view| &view.key == key);
    let Some(view) = matches.next() else {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::ViewNotFound,
            format!("View `{}` was not found.", key.0),
            None,
        )]);
    };
    if let Some(duplicate) = matches.next() {
        return Err(vec![
            Diagnostic::error(
                DiagnosticCode::Semantic,
                format!("Duplicate view key `{}`.", key.0),
                Some(duplicate.source.clone()),
            )
            .with_related("First view with this key is here.", view.source.clone()),
        ]);
    }

    let element_map: std::collections::HashMap<_, _> = workspace
        .elements
        .iter()
        .map(|element| (element.id.clone(), element))
        .collect();
    let mut errors = Vec::new();
    match element_map.get(&view.scope_id) {
        Some(scope) if scope.kind == ElementKind::SoftwareSystem => {}
        Some(_) => errors.push(semantic(
            "A container view scope must be a software system.",
            &view.scope_source,
        )),
        None => errors.push(semantic(
            "A container view scope references an unknown element.",
            &view.scope_source,
        )),
    }

    let mut selected = HashSet::<ElementId>::new();
    let mut parent_systems = HashSet::<ElementId>::new();
    for (index, id) in view.includes.iter().enumerate() {
        let source = view.include_sources.get(index).unwrap_or(&view.source);
        let Some(element) = element_map.get(id) else {
            errors.push(semantic(
                "A view include references an unknown element.",
                source,
            ));
            continue;
        };
        if !matches!(element.kind, ElementKind::Person | ElementKind::Container) {
            errors.push(semantic(
                "A container view can include only people and containers.",
                source,
            ));
            continue;
        }
        if element.kind == ElementKind::Container {
            let Some(parent_id) = &element.parent_id else {
                errors.push(semantic(
                    "A selected container must have a software system parent.",
                    &element.source,
                ));
                continue;
            };
            match element_map.get(parent_id) {
                Some(parent) if parent.kind == ElementKind::SoftwareSystem => {
                    parent_systems.insert(parent_id.clone());
                }
                _ => {
                    errors.push(semantic(
                        "A selected container must have a software system parent.",
                        &element.source,
                    ));
                    continue;
                }
            }
        }
        selected.insert(id.clone());
    }

    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let elements = workspace
        .elements
        .iter()
        .filter(|element| selected.contains(&element.id))
        .cloned()
        .collect();
    let boundaries = workspace
        .elements
        .iter()
        .filter(|element| parent_systems.contains(&element.id))
        .map(|element| SystemBoundary {
            id: element.id.clone(),
            name: element.name.clone(),
            description: element.description.clone(),
            source: element.source.clone(),
        })
        .collect();
    let relationships = workspace
        .relationships
        .iter()
        .filter(|relationship| {
            selected.contains(&relationship.source_id) && selected.contains(&relationship.target_id)
        })
        .cloned()
        .collect();

    Ok(ResolvedView {
        key: view.key.clone(),
        scope_id: view.scope_id.clone(),
        elements,
        boundaries,
        relationships,
        layout_direction: view.layout_direction,
    })
}

pub fn project_composition(
    model: &crate::model::ComposedModel,
    key: &ViewKey,
) -> Result<ResolvedComposedView, Vec<Diagnostic>> {
    let Some(main) = model
        .workspaces
        .iter()
        .find(|workspace| workspace.id == model.main_workspace)
    else {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::Composition,
            "The main workspace is not present in the composition.",
            None,
        )]);
    };
    let mut views = main.workspace.views.iter().filter(|view| &view.key == key);
    let Some(view) = views.next() else {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::ViewNotFound,
            format!("View `{}` was not found in the main workspace.", key.0),
            None,
        )]);
    };
    if let Some(duplicate) = views.next() {
        return Err(vec![
            Diagnostic::error(
                DiagnosticCode::Semantic,
                format!("Duplicate view key `{}` in the main workspace.", key.0),
                Some(duplicate.source.clone()),
            )
            .with_related("First view with this key is here.", view.source.clone()),
        ]);
    }

    let elements: std::collections::HashMap<_, _> = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .elements
                .iter()
                .map(move |element| (element.id.clone(), (workspace, element)))
        })
        .collect();
    let mut errors = Vec::new();
    match elements
        .get(&view.scope_id)
        .map(|(_, element)| element.kind)
    {
        Some(ElementKind::SoftwareSystem) => {}
        Some(_) => errors.push(semantic(
            "A container view scope must be a software system.",
            &view.scope_source,
        )),
        None => errors.push(semantic(
            "A container view scope references an unknown element.",
            &view.scope_source,
        )),
    }

    let mut selected = HashSet::<ElementId>::new();
    let mut parent_ids = HashSet::<ElementId>::new();
    for (index, id) in view.includes.iter().enumerate() {
        let source = view.include_sources.get(index).unwrap_or(&view.source);
        let Some((_, element)) = elements.get(id) else {
            errors.push(semantic(
                "A view include references an unknown element.",
                source,
            ));
            continue;
        };
        if !matches!(element.kind, ElementKind::Person | ElementKind::Container) {
            errors.push(semantic(
                "A container view can include only people and containers.",
                source,
            ));
            continue;
        }
        if element.kind == ElementKind::Container {
            let Some(parent_id) = &element.parent_id else {
                errors.push(semantic(
                    "A selected container must have a software system parent.",
                    &element.source,
                ));
                continue;
            };
            match elements.get(parent_id).map(|(_, parent)| parent.kind) {
                Some(ElementKind::SoftwareSystem) => {
                    parent_ids.insert(parent_id.clone());
                }
                _ => {
                    errors.push(semantic(
                        "A selected container must have a software system parent.",
                        &element.source,
                    ));
                    continue;
                }
            }
        }
        selected.insert(id.clone());
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let projected_elements = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .elements
                .iter()
                .filter(|element| selected.contains(&element.id))
                .map(move |element| ComposedElement {
                    workspace_id: workspace.id.clone(),
                    element: element.clone(),
                })
        })
        .collect();
    let boundaries = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .elements
                .iter()
                .filter(|element| parent_ids.contains(&element.id))
                .map(move |element| ComposedBoundary {
                    workspace_id: workspace.id.clone(),
                    boundary: SystemBoundary {
                        id: element.id.clone(),
                        name: element.name.clone(),
                        description: element.description.clone(),
                        source: element.source.clone(),
                    },
                })
        })
        .collect();
    let relationships = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .relationships
                .iter()
                .filter(|relationship| {
                    selected.contains(&relationship.source_id)
                        && selected.contains(&relationship.target_id)
                })
                .map(move |relationship| ComposedRelationship {
                    workspace_id: workspace.id.clone(),
                    relationship: relationship.clone(),
                })
        })
        .collect();
    Ok(ResolvedComposedView {
        main_workspace: model.main_workspace.clone(),
        view_workspace: model.main_workspace.clone(),
        workspaces: model
            .workspaces
            .iter()
            .map(|workspace| crate::model::WorkspaceInfo {
                id: workspace.id.clone(),
                name: workspace.name.clone(),
            })
            .collect(),
        key: view.key.clone(),
        scope_id: view.scope_id.clone(),
        elements: projected_elements,
        boundaries,
        relationships,
        layout_direction: view.layout_direction,
    })
}

fn project_architecture_base(
    model: &crate::model::ComposedModel,
    key: &ViewKey,
    parameters: &ProjectionParameters,
) -> Result<ArchitectureProjection, Vec<Diagnostic>> {
    let Some(main) = model
        .workspaces
        .iter()
        .find(|workspace| workspace.id == model.main_workspace)
    else {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::Composition,
            "The main workspace is not present in the composition.",
            None,
        )]);
    };
    let mut matching_views = main
        .workspace
        .architecture_views
        .iter()
        .filter(|view| &view.key == key);
    let Some(view) = matching_views.next() else {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::ViewNotFound,
            format!(
                "Architecture view `{}` was not found in the main workspace.",
                key.0
            ),
            None,
        )]);
    };
    if let Some(duplicate) = matching_views.next() {
        return Err(vec![
            semantic("Duplicate architecture view key.", &duplicate.source)
                .with_related("First view with this key is here.", view.source.clone()),
        ]);
    }
    let mut errors = crate::validate::validate_composition(model);
    let all = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .architecture_elements
                .iter()
                .cloned()
                .chain(workspace.workspace.elements.iter().map(|element| {
                    ArchitectureElement {
                        id: element.id.clone(),
                        kind: match element.kind {
                            ElementKind::Person => ArchitectureElementKind::Person,
                            ElementKind::SoftwareSystem => ArchitectureElementKind::SoftwareSystem,
                            ElementKind::Container => ArchitectureElementKind::Container,
                        },
                        name: element.name.clone(),
                        name_source: element.source.clone(),
                        definition_id: None,
                        definition_source: None,
                        parent_id: element.parent_id.clone(),
                        properties: element
                            .description
                            .iter()
                            .map(|value| crate::model::ArchitectureProperty {
                                name: "description".into(),
                                values: vec![crate::model::MetadataValue {
                                    value: value.clone(),
                                    kind: crate::model::MetadataValueKind::String,
                                    source: element.source.clone(),
                                }],
                                references: Vec::new(),
                                source: element.source.clone(),
                            })
                            .chain(element.technology.iter().map(|value| {
                                crate::model::ArchitectureProperty {
                                    name: "technology".into(),
                                    values: vec![crate::model::MetadataValue {
                                        value: value.clone(),
                                        kind: crate::model::MetadataValueKind::String,
                                        source: element.source.clone(),
                                    }],
                                    references: Vec::new(),
                                    source: element.source.clone(),
                                }
                            }))
                            .chain((!element.tags.is_empty()).then(|| {
                                crate::model::ArchitectureProperty {
                                    name: "tags".into(),
                                    values: element
                                        .tags
                                        .iter()
                                        .map(|tag| crate::model::MetadataValue {
                                            value: tag.clone(),
                                            kind: crate::model::MetadataValueKind::String,
                                            source: element.source.clone(),
                                        })
                                        .collect(),
                                    references: Vec::new(),
                                    source: element.source.clone(),
                                }
                            }))
                            .collect(),
                        stages: Vec::new(),
                        responsibilities: Vec::new(),
                        source: element.source.clone(),
                    }
                }))
                .map(move |element| (element.id.clone(), (workspace.id.clone(), element)))
        })
        .collect::<HashMap<_, _>>();
    let scope_id = view.scope_id.clone();
    let environment_id = parameters
        .environment_id
        .clone()
        .or_else(|| view.environment_id.clone());
    let stage = parameters.stage.clone().or_else(|| view.stage.clone());
    if let Some(environment) = &environment_id {
        if !all.get(environment).is_some_and(|(_, element)| {
            element.kind == ArchitectureElementKind::DeploymentEnvironment
        }) {
            errors.push(semantic(
                "The selected deployment environment is not declared.",
                parameters
                    .environment_id
                    .as_ref()
                    .and(view.environment_source.as_ref())
                    .unwrap_or(&view.source),
            ));
        }
    }
    if let Some(selected_stage) = &stage {
        if !all.values().any(|(_, element)| {
            element
                .stages
                .iter()
                .any(|candidate| &candidate.value == selected_stage)
        }) {
            errors.push(semantic(
                "The selected application stage is not declared.",
                view.stage_source.as_ref().unwrap_or(&view.source),
            ));
        }
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }
    let elements = all.values().collect::<Vec<_>>();
    let relationships = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .architecture_relationships
                .iter()
                .cloned()
                .chain(
                    workspace
                        .workspace
                        .relationships
                        .iter()
                        .map(|relationship| crate::model::ArchitectureRelationship {
                            id: relationship.id.clone(),
                            source_id: relationship.source_id.clone(),
                            target_id: relationship.target_id.clone(),
                            kind: ArchitectureRelationshipKind::Flow,
                            description: Some(relationship.description.clone()),
                            properties: Vec::new(),
                            source: relationship.source.clone(),
                            source_endpoint: relationship.source_endpoint.clone(),
                            target_endpoint: relationship.target_endpoint.clone(),
                        }),
                )
                .map(move |relationship| (workspace.id.clone(), relationship))
        })
        .collect::<Vec<_>>();
    let parents = elements
        .iter()
        .map(|(_, element)| (element.id.clone(), element.parent_id.clone()))
        .collect::<HashMap<_, _>>();
    let is_descendant = |id: &ElementId, ancestor: &ElementId| {
        let mut current = parents.get(id).and_then(Option::as_ref);
        while let Some(parent) = current {
            if parent == ancestor {
                return true;
            }
            current = parents.get(parent).and_then(Option::as_ref);
        }
        false
    };
    let mut selected = HashSet::<ElementId>::new();
    let mut projected_relationships = Vec::new();
    match view.kind {
        ArchitectureViewKind::Landscape => {
            for (_, element) in &elements {
                if matches!(
                    element.kind,
                    ArchitectureElementKind::SoftwareSystem
                        | ArchitectureElementKind::Platform
                        | ArchitectureElementKind::Actor
                ) && element.parent_id.is_none()
                {
                    selected.insert(element.id.clone());
                }
            }
            let mut apis = HashMap::<ElementId, Vec<_>>::new();
            for (owner, relationship) in &relationships {
                if matches!(
                    relationship.kind,
                    ArchitectureRelationshipKind::Provides
                        | ArchitectureRelationshipKind::Consumes
                        | ArchitectureRelationshipKind::Publishes
                        | ArchitectureRelationshipKind::Subscribes
                ) {
                    apis.entry(relationship.target_id.clone())
                        .or_default()
                        .push((owner, relationship));
                }
            }
            for (api, interactions) in apis {
                for (i, (source_owner, source)) in interactions.iter().enumerate() {
                    for (target_owner, target) in interactions.iter().skip(i + 1) {
                        let source_system = root_system(&source.source_id, &parents, &all);
                        let target_system = root_system(&target.source_id, &parents, &all);
                        if let (Some(source_id), Some(target_id)) = (source_system, target_system) {
                            if source_id != target_id
                                && selected.contains(&source_id)
                                && selected.contains(&target_id)
                            {
                                projected_relationships.push(ProjectedArchitectureRelationship {
                                    workspace_id: None,
                                    id: None,
                                    source_id: source_id.clone(),
                                    target_id: target_id.clone(),
                                    original_source_id: source.source_id.clone(),
                                    original_target_id: target.source_id.clone(),
                                    kind: ArchitectureRelationshipKind::Flow,
                                    description: all
                                        .get(&api)
                                        .map(|(_, element)| element.name.clone()),
                                    derived: true,
                                    evidence: vec![source.source.clone(), target.source.clone()],
                                    source: source.source.clone(),
                                });
                            }
                        }
                        let _ = (source_owner, target_owner);
                    }
                }
            }
        }
        ArchitectureViewKind::Containers => {
            for (_, element) in &elements {
                let containerish = matches!(
                    element.kind,
                    ArchitectureElementKind::Container
                        | ArchitectureElementKind::Service
                        | ArchitectureElementKind::Datastore
                        | ArchitectureElementKind::Api
                );
                if containerish
                    && scope_id.as_ref().is_none_or(|scope| {
                        element.id == *scope || is_descendant(&element.id, scope)
                    })
                {
                    selected.insert(element.id.clone());
                }
            }
            for (_, edge) in &relationships {
                if selected.contains(&edge.target_id)
                    && all
                        .get(&edge.target_id)
                        .is_some_and(|(_, e)| e.kind == ArchitectureElementKind::Api)
                {
                    selected.insert(edge.source_id.clone());
                }
            }
        }
        ArchitectureViewKind::Components => {
            // Preserve Playground's current behavior: component scope is ignored.
            selected.extend(
                elements
                    .iter()
                    .filter(|(_, element)| element.kind == ArchitectureElementKind::Component)
                    .map(|(_, element)| element.id.clone()),
            );
            for (_, edge) in &relationships {
                if selected.contains(&edge.source_id) || selected.contains(&edge.target_id) {
                    selected.insert(edge.source_id.clone());
                    selected.insert(edge.target_id.clone());
                }
            }
        }
        ArchitectureViewKind::Apis => {
            selected.extend(
                elements
                    .iter()
                    .filter(|(_, element)| {
                        element.kind == ArchitectureElementKind::Api
                            && scope_id.as_ref().is_none_or(|scope| &element.id == scope)
                    })
                    .map(|(_, element)| element.id.clone()),
            );
            for (_, edge) in &relationships {
                if selected.contains(&edge.target_id)
                    && matches!(
                        edge.kind,
                        ArchitectureRelationshipKind::Provides
                            | ArchitectureRelationshipKind::Consumes
                            | ArchitectureRelationshipKind::Publishes
                            | ArchitectureRelationshipKind::Subscribes
                    )
                {
                    selected.insert(edge.source_id.clone());
                }
            }
        }
        ArchitectureViewKind::Ownership => {
            selected.extend(
                elements
                    .iter()
                    .filter(|(_, element)| {
                        matches!(
                            element.kind,
                            ArchitectureElementKind::SoftwareSystem
                                | ArchitectureElementKind::Platform
                                | ArchitectureElementKind::Api
                                | ArchitectureElementKind::Organization
                                | ArchitectureElementKind::Team
                                | ArchitectureElementKind::Person
                                | ArchitectureElementKind::BusinessProcess
                        ) || !element.responsibilities.is_empty()
                    })
                    .map(|(_, element)| element.id.clone()),
            );
            for (_, edge) in &relationships {
                if matches!(
                    edge.kind,
                    ArchitectureRelationshipKind::PartOf
                        | ArchitectureRelationshipKind::DevelopedBy
                        | ArchitectureRelationshipKind::OperatedBy
                        | ArchitectureRelationshipKind::ProvidedBy
                        | ArchitectureRelationshipKind::Customer
                        | ArchitectureRelationshipKind::SupportedBy
                ) {
                    selected.insert(edge.source_id.clone());
                    selected.insert(edge.target_id.clone());
                }
            }
            for workspace in &model.workspaces {
                for edge in &workspace.workspace.relationships {
                    selected.insert(edge.source_id.clone());
                    selected.insert(edge.target_id.clone());
                }
            }
            for (_, element) in &elements {
                for responsibility in &element.responsibilities {
                    selected.insert(element.id.clone());
                    selected.insert(responsibility.target_id.clone());
                }
            }
        }
        ArchitectureViewKind::Deployment => {
            let Some(environment) = &environment_id else {
                return Err(vec![semantic(
                    "A deployment view requires an environment.",
                    &view.source,
                )]);
            };
            selected.extend(
                elements
                    .iter()
                    .filter(|(_, element)| {
                        element.id == *environment || is_descendant(&element.id, environment)
                    })
                    .map(|(_, element)| element.id.clone()),
            );
            for (_, edge) in &relationships {
                if selected.contains(&edge.source_id)
                    && (selected.contains(&edge.target_id)
                        || edge.kind == ArchitectureRelationshipKind::RunsIn)
                {
                    selected.insert(edge.target_id.clone());
                }
            }
            if let Some(scope) = &scope_id {
                let instances = selected
                    .iter()
                    .filter(|id| {
                        all.get(*id).is_some_and(|(_, element)| {
                            matches!(
                                element.kind,
                                ArchitectureElementKind::ContainerInstance
                                    | ArchitectureElementKind::SoftwareSystemInstance
                            ) && element
                                .definition_id
                                .as_ref()
                                .and_then(|definition| root_system(definition, &parents, &all))
                                .as_ref()
                                == Some(scope)
                        })
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                let mut scoped = HashSet::new();
                for instance in instances {
                    let mut current = Some(instance);
                    while let Some(id) = current {
                        scoped.insert(id.clone());
                        if &id == environment {
                            break;
                        }
                        current = parents.get(&id).and_then(Option::as_ref).cloned();
                    }
                }
                let scoped_parents = scoped.clone();
                scoped.extend(
                    selected
                        .iter()
                        .filter(|id| {
                            all.get(*id).is_some_and(|(_, element)| {
                                element.kind == ArchitectureElementKind::InfrastructureNode
                                    && element
                                        .parent_id
                                        .as_ref()
                                        .is_some_and(|parent| scoped_parents.contains(parent))
                            })
                        })
                        .cloned(),
                );
                selected = scoped;
            }
        }
        ArchitectureViewKind::PlatformCapabilities => {
            selected.extend(
                elements
                    .iter()
                    .filter(|(_, element)| {
                        matches!(
                            element.kind,
                            ArchitectureElementKind::Platform
                                | ArchitectureElementKind::Capability
                                | ArchitectureElementKind::Environment
                        ) && scope_id.as_ref().is_none_or(|scope| {
                            &element.id == scope || is_descendant(&element.id, scope)
                        })
                    })
                    .map(|(_, element)| element.id.clone()),
            );
            let stage = stage.as_deref().unwrap_or("prod");
            for workspace in &model.workspaces {
                for binding in &workspace.workspace.platform_bindings {
                    if binding.stage == stage && selected.contains(&binding.capability_id) {
                        selected.insert(binding.source_id.clone());
                        selected.insert(binding.environment_id.clone());
                        projected_relationships.push(ProjectedArchitectureRelationship {
                            workspace_id: Some(workspace.id.clone()),
                            id: None,
                            source_id: binding.source_id.clone(),
                            target_id: binding.capability_id.clone(),
                            original_source_id: binding.source_id.clone(),
                            original_target_id: binding.capability_id.clone(),
                            kind: ArchitectureRelationshipKind::UsesCapability,
                            description: binding.evidence.clone(),
                            derived: true,
                            evidence: vec![
                                binding.source.clone(),
                                binding.source_endpoint.clone(),
                                binding.capability_endpoint.clone(),
                                binding.environment_endpoint.clone(),
                            ],
                            source: binding.source.clone(),
                        });
                    }
                }
            }
        }
        ArchitectureViewKind::TechnicalDependencies => {
            let stage = stage.as_deref().unwrap_or("prod");
            for workspace in &model.workspaces {
                for binding in &workspace.workspace.platform_bindings {
                    let in_scope = scope_id.as_ref().is_none_or(|scope| {
                        &binding.capability_id == scope
                            || is_descendant(&binding.capability_id, scope)
                            || &binding.source_id == scope
                            || is_descendant(&binding.source_id, scope)
                    });
                    if binding.stage == stage && in_scope {
                        selected.insert(binding.source_id.clone());
                        selected.insert(binding.capability_id.clone());
                        selected.insert(binding.environment_id.clone());
                        projected_relationships.push(ProjectedArchitectureRelationship {
                            workspace_id: Some(workspace.id.clone()),
                            id: None,
                            source_id: binding.source_id.clone(),
                            target_id: binding.capability_id.clone(),
                            original_source_id: binding.source_id.clone(),
                            original_target_id: binding.capability_id.clone(),
                            kind: ArchitectureRelationshipKind::UsesCapability,
                            description: binding.evidence.clone(),
                            derived: true,
                            evidence: vec![
                                binding.source.clone(),
                                binding.source_endpoint.clone(),
                                binding.capability_endpoint.clone(),
                                binding.environment_endpoint.clone(),
                            ],
                            source: binding.source.clone(),
                        });
                    }
                }
            }
        }
    }
    for (owner, edge) in &relationships {
        if selected.contains(&edge.source_id)
            && selected.contains(&edge.target_id)
            && !projected_relationships
                .iter()
                .any(|candidate| candidate.id.as_ref() == Some(&edge.id))
        {
            projected_relationships.push(ProjectedArchitectureRelationship {
                workspace_id: Some(owner.clone()),
                id: Some(edge.id.clone()),
                source_id: edge.source_id.clone(),
                target_id: edge.target_id.clone(),
                original_source_id: edge.source_id.clone(),
                original_target_id: edge.target_id.clone(),
                kind: edge.kind,
                description: edge.description.clone(),
                derived: false,
                evidence: vec![edge.source.clone()],
                source: edge.source.clone(),
            });
        }
    }
    let mut boundaries = Vec::new();
    let mut boundary_ids = HashSet::new();
    for id in &selected {
        let mut parent = parents.get(id).and_then(Option::as_ref);
        while let Some(parent_id) = parent {
            if let Some((owner, element)) = all.get(parent_id) {
                if matches!(
                    element.kind,
                    ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Platform
                ) && boundary_ids.insert(parent_id.clone())
                {
                    boundaries.push(ProjectedArchitectureBoundary {
                        workspace_id: owner.clone(),
                        id: parent_id.clone(),
                        source_id: parent_id.clone(),
                        members: vec![parent_id.clone()],
                        assertion_source: None,
                        name: element.name.clone(),
                        source: element.source.clone(),
                    });
                }
            }
            parent = parents.get(parent_id).and_then(Option::as_ref);
        }
    }
    let projected = all
        .into_iter()
        .filter_map(|(id, (workspace_id, element))| {
            selected
                .contains(&id)
                .then_some(ProjectedArchitectureElement {
                    workspace_id,
                    element,
                })
        })
        .collect();
    Ok(ArchitectureProjection {
        view_workspace: main.id.clone(),
        key: view.key.clone(),
        kind: view.kind,
        scope_id,
        environment_id,
        stage,
        elements: projected,
        boundaries,
        relationships: projected_relationships,
        correlation_groups: Vec::new(),
    })
}

pub fn project_architecture_with_correlations(
    model: &crate::model::ComposedModel,
    key: &ViewKey,
    parameters: &ProjectionParameters,
    correlations: &crate::reconcile::CorrelationIndex,
) -> Result<ArchitectureProjection, Vec<Diagnostic>> {
    crate::reconcile::reconcile(model, correlations)?;
    let mut projection = project_architecture_base(model, key, parameters)?;
    let groups = correlations
        .groups
        .iter()
        .filter(|group| group.consumer_workspace == model.main_workspace)
        .filter_map(|group| {
            let assertion = model
                .workspaces
                .iter()
                .find(|workspace| workspace.id == group.consumer_workspace)?
                .workspace
                .correlations
                .iter()
                .find(|assertion| assertion.id == group.id)?;
            Some((group, assertion.source.clone()))
        })
        .collect::<Vec<_>>();
    let member_to_group = groups
        .iter()
        .flat_map(|(group, _)| {
            group
                .members
                .iter()
                .map(move |member| (member.id.clone(), group.id.clone()))
        })
        .collect::<HashMap<_, _>>();
    let visible_ids = projection
        .elements
        .iter()
        .map(|record| record.element.id.clone())
        .collect::<HashSet<_>>();
    let parent_map = model
        .workspaces
        .iter()
        .flat_map(|workspace| workspace.workspace.architecture_elements.iter())
        .map(|element| (element.id.clone(), element.parent_id.clone()))
        .collect::<HashMap<_, _>>();
    let mut mapped_boundaries = Vec::new();
    for (group, assertion_source) in groups {
        let members = group
            .members
            .iter()
            .filter(|member| {
                visible_ids.contains(&member.id)
                    || visible_ids.iter().any(|id| {
                        let mut parent = parent_map.get(id).and_then(Option::as_ref);
                        while let Some(parent_id) = parent {
                            if parent_id == &member.id {
                                return true;
                            }
                            parent = parent_map.get(parent_id).and_then(Option::as_ref);
                        }
                        false
                    })
            })
            .map(|member| member.id.clone())
            .collect::<Vec<_>>();
        if members.is_empty() {
            continue;
        }
        let first = &group.members[0];
        let owner = model
            .workspaces
            .iter()
            .find(|workspace| workspace.id.0 == first.id.0.split('#').next().unwrap_or_default())
            .map(|workspace| workspace.id.clone())
            .unwrap_or_else(|| group.consumer_workspace.clone());
        projection.boundaries.retain(|boundary| {
            !group
                .members
                .iter()
                .any(|member| boundary.source_id == member.id)
        });
        mapped_boundaries.push(ProjectedArchitectureBoundary {
            workspace_id: owner,
            id: group.id.clone(),
            source_id: first.id.clone(),
            members: members.clone(),
            assertion_source: Some(assertion_source.clone()),
            name: group
                .id
                .0
                .rsplit('#')
                .next()
                .unwrap_or(&group.id.0)
                .to_owned(),
            source: assertion_source.clone(),
        });
        projection
            .correlation_groups
            .push(ProjectedCorrelationGroup {
                id: group.id.clone(),
                members: group
                    .members
                    .iter()
                    .map(|member| (member.id.clone(), member.source.clone()))
                    .collect(),
                assertion_source,
            });
    }
    projection.boundaries.extend(mapped_boundaries);
    for relationship in &mut projection.relationships {
        relationship.source_id = member_to_group
            .get(&relationship.original_source_id)
            .cloned()
            .unwrap_or_else(|| relationship.source_id.clone());
        relationship.target_id = member_to_group
            .get(&relationship.original_target_id)
            .cloned()
            .unwrap_or_else(|| relationship.target_id.clone());
    }
    Ok(projection)
}

fn root_system(
    id: &ElementId,
    parents: &HashMap<ElementId, Option<ElementId>>,
    elements: &HashMap<ElementId, (WorkspaceId, ArchitectureElement)>,
) -> Option<ElementId> {
    let mut current = id.clone();
    loop {
        let (_, element) = elements.get(&current)?;
        if element.kind == ArchitectureElementKind::SoftwareSystem {
            return Some(current);
        }
        current = parents.get(&current)?.as_ref()?.clone();
    }
}

fn semantic(message: &str, source: &crate::source::SourceSpan) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Semantic, message, Some(source.clone()))
}

#[cfg(test)]
mod tests {
    use super::project_architecture_base as project_architecture;
    use super::*;
    use crate::diagnostic::DiagnosticCode;
    use crate::model::{
        Element, ElementId, ElementKind, Relationship, RelationshipId, ViewDefinition,
    };
    use crate::source::{SourceFile, SourceSpan};

    #[test]
    fn migration_views_project_expected_members_relationships_and_parameters() {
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
            .map(|source| crate::composition::ParsedSource {
                source_id: source.id.clone(),
                workspace: crate::parser::parse(source).unwrap(),
            })
            .collect::<Vec<_>>();
        let imports = vec![
            crate::composition::SourceImport {
                importer: sources[0].id.clone(),
                declaration: parsed[0].workspace.externals[0].clone(),
                target: sources[1].id.clone(),
            },
            crate::composition::SourceImport {
                importer: sources[0].id.clone(),
                declaration: parsed[0].workspace.externals[1].clone(),
                target: sources[2].id.clone(),
            },
        ];
        let composition =
            crate::composition::assemble(sources[0].id.clone(), parsed, imports).unwrap();
        let model = crate::resolve::resolve_composition(&composition).unwrap();
        let before = model.clone();
        for (key, kind) in [
            (
                "Company landscape",
                crate::model::ArchitectureViewKind::Landscape,
            ),
            (
                "Bookshop containers",
                crate::model::ArchitectureViewKind::Containers,
            ),
            (
                "Order components",
                crate::model::ArchitectureViewKind::Components,
            ),
            ("Bookshop APIs", crate::model::ArchitectureViewKind::Apis),
            ("Ownership", crate::model::ArchitectureViewKind::Ownership),
            (
                "Production deployment",
                crate::model::ArchitectureViewKind::Deployment,
            ),
            (
                "Platform capabilities",
                crate::model::ArchitectureViewKind::PlatformCapabilities,
            ),
            (
                "Technical dependencies",
                crate::model::ArchitectureViewKind::TechnicalDependencies,
            ),
        ] {
            let projection = project_architecture(
                &model,
                &ViewKey(key.into()),
                &ProjectionParameters::default(),
            )
            .unwrap();
            assert_eq!(projection.kind, kind, "{key}");
            assert!(!projection.elements.is_empty(), "{key}: {projection:?}");
        }
        let deployment = project_architecture(
            &model,
            &ViewKey("Production deployment".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert_eq!(deployment.environment_id.unwrap().0, "bookshop#production");
        assert_eq!(deployment.stage.as_deref(), Some("prod"));
        assert!(deployment.elements.iter().any(|element| {
            element.element.kind == crate::model::ArchitectureElementKind::ContainerInstance
        }));
        let containers = project_architecture(
            &model,
            &ViewKey("Bookshop containers".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert!(
            containers
                .elements
                .iter()
                .any(|element| element.element.id.0 == "bookshop#shop.orders")
        );
        assert!(
            containers
                .boundaries
                .iter()
                .any(|boundary| boundary.id.0 == "bookshop#shop")
        );
        let components = project_architecture(
            &model,
            &ViewKey("Order components".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert_eq!(
            components
                .elements
                .iter()
                .filter(|element| element.element.kind
                    == crate::model::ArchitectureElementKind::Component)
                .count(),
            2
        );
        let apis = project_architecture(
            &model,
            &ViewKey("Bookshop APIs".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert!(
            apis.elements
                .iter()
                .any(|element| element.element.id.0 == "bookshop#ordersApi")
        );
        let landscape = project_architecture(
            &model,
            &ViewKey("Company landscape".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert!(
            landscape
                .relationships
                .iter()
                .any(|relationship| relationship.derived && relationship.evidence.len() == 2)
        );
        let platform = project_architecture(
            &model,
            &ViewKey("Platform capabilities".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert_eq!(platform.stage.as_deref(), Some("prod"));
        assert!(
            platform
                .relationships
                .iter()
                .any(|relationship| { relationship.derived && relationship.evidence.len() == 4 })
        );
        let technical = project_architecture(
            &model,
            &ViewKey("Technical dependencies".into()),
            &ProjectionParameters::default(),
        )
        .unwrap();
        assert!(technical.relationships.iter().any(|relationship| {
            relationship.derived
                && relationship.evidence.len() == 4
                && relationship
                    .evidence
                    .iter()
                    .all(|span| span.source_id.0 == "bookshop")
        }));
        let development = project_architecture(
            &model,
            &ViewKey("Production deployment".into()),
            &ProjectionParameters {
                environment_id: Some(ElementId("bookshop#development".into())),
                stage: Some("dev".into()),
            },
        )
        .unwrap();
        assert_eq!(
            development.environment_id.unwrap().0,
            "bookshop#development"
        );
        assert_eq!(development.stage.as_deref(), Some("dev"));
        assert!(
            project_architecture(
                &model,
                &ViewKey("absent".into()),
                &ProjectionParameters::default(),
            )
            .is_err()
        );
        assert!(
            project_architecture(
                &model,
                &ViewKey("Production deployment".into()),
                &ProjectionParameters {
                    environment_id: Some(ElementId("bookshop#missing".into())),
                    stage: Some("missing".into()),
                },
            )
            .is_err()
        );
        let correlations = crate::reconcile::correlate(&model).unwrap();
        let correlated = project_architecture_with_correlations(
            &model,
            &ViewKey("Ownership".into()),
            &ProjectionParameters::default(),
            &correlations,
        )
        .unwrap();
        assert_eq!(correlated.correlation_groups.len(), 1);
        assert_eq!(
            correlated.correlation_groups[0].id.0,
            "company#bookshop_identity"
        );
        assert!(correlated.boundaries.iter().any(|boundary| {
            boundary.id.0 == "company#bookshop_identity"
                && boundary.members.len() == 2
                && boundary
                    .assertion_source
                    .as_ref()
                    .is_some_and(|span| span.source_id.0 == "company")
        }));
        assert!(correlated.relationships.iter().any(|relationship| {
            relationship.target_id.0 == "company#bookshop_identity"
                && relationship.original_target_id.0 == "company#bookshop_identity"
        }));
        assert_eq!(model, before, "projection must not mutate models or claims");
    }

    fn span() -> SourceSpan {
        SourceFile::new("view", "view.dsl", "x").span(0, 1).unwrap()
    }

    fn element(id: &str, kind: ElementKind, parent: Option<&str>) -> Element {
        Element {
            id: ElementId(id.into()),
            kind,
            name: id.into(),
            description: Some(format!("{id} description")),
            technology: None,
            tags: if id.ends_with("db") {
                vec!["Database".into()]
            } else {
                Vec::new()
            },
            parent_id: parent.map(|parent| ElementId(parent.into())),
            source: span(),
        }
    }

    fn relationship(id: &str, source: &str, target: &str, label: &str) -> Relationship {
        Relationship {
            id: RelationshipId(id.into()),
            source_id: ElementId(source.into()),
            target_id: ElementId(target.into()),
            description: label.into(),
            technology: None,
            source: span(),
            source_endpoint: span(),
            target_endpoint: span(),
        }
    }

    fn workspace() -> Workspace {
        let span = span();
        Workspace {
            elements: vec![
                element("user", ElementKind::Person, None),
                element("orders", ElementKind::SoftwareSystem, None),
                element("order_api", ElementKind::Container, Some("orders")),
                element("order_db", ElementKind::Container, Some("orders")),
                element("payments", ElementKind::SoftwareSystem, None),
                element("payment_api", ElementKind::Container, Some("payments")),
            ],
            relationships: vec![
                relationship("user-api-a", "user", "order_api", "Uses A"),
                relationship("db-edge", "order_api", "order_db", "Stores"),
                relationship(
                    "api-payment",
                    "order_api",
                    "payment_api",
                    "Requests payment",
                ),
                relationship("user-api-b", "user", "order_api", "Uses B"),
                relationship(
                    "payment-order",
                    "payment_api",
                    "order_api",
                    "Returns result",
                ),
            ],
            views: vec![ViewDefinition {
                key: ViewKey("selected".into()),
                scope_id: ElementId("orders".into()),
                scope_source: span.clone(),
                includes: vec![
                    ElementId("payment_api".into()),
                    ElementId("user".into()),
                    ElementId("order_api".into()),
                    ElementId("order_api".into()),
                ],
                include_sources: vec![span.clone(); 4],
                layout_direction: None,
                source: span,
            }],
            ..Workspace::default()
        }
    }

    #[test]
    fn selects_only_explicit_members_and_required_system_boundaries() {
        let model = workspace();
        let before = model.clone();
        let view = project(&model, &ViewKey("selected".into())).expect("view projection");
        assert_eq!(
            view.elements
                .iter()
                .map(|e| e.id.0.as_str())
                .collect::<Vec<_>>(),
            ["user", "order_api", "payment_api"]
        );
        assert_eq!(
            view.boundaries
                .iter()
                .map(|b| b.id.0.as_str())
                .collect::<Vec<_>>(),
            ["orders", "payments"]
        );
        assert_eq!(
            view.relationships
                .iter()
                .map(|r| r.id.0.as_str())
                .collect::<Vec<_>>(),
            ["user-api-a", "api-payment", "user-api-b", "payment-order"]
        );
        assert!(!view.elements.iter().any(|e| e.id.0 == "order_db"));
        assert_eq!(
            view.elements
                .iter()
                .find(|e| e.id.0 == "order_api")
                .unwrap()
                .parent_id
                .as_ref()
                .unwrap()
                .0,
            "orders"
        );
        assert_eq!(model, before);
    }

    #[test]
    fn repeated_projection_is_deterministic_and_parallel_edges_remain_distinct() {
        let model = workspace();
        let first = project(&model, &ViewKey("selected".into())).unwrap();
        let second = project(&model, &ViewKey("selected".into())).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.relationships[0].id.0, "user-api-a");
        assert_eq!(first.relationships[2].id.0, "user-api-b");
    }

    #[test]
    fn missing_key_and_invalid_membership_are_diagnostics() {
        let mut model = workspace();
        let missing = project(&model, &ViewKey("missing".into())).unwrap_err();
        assert_eq!(missing[0].code, DiagnosticCode::ViewNotFound);

        model.views[0].includes.push(ElementId("orders".into()));
        model.views[0].include_sources.push(span());
        let invalid = project(&model, &ViewKey("selected".into())).unwrap_err();
        assert!(
            invalid
                .iter()
                .any(|error| error.code == DiagnosticCode::Semantic)
        );
        assert!(invalid.iter().all(|error| error.span.is_some()));
    }
}
