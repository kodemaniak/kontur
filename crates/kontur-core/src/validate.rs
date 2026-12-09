use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::model::{
    ArchitectureElement, ArchitectureElementKind, ArchitectureRelationshipKind,
    ArchitectureViewKind, ComposedModel, ElementId, ElementKind, ViewKey, Workspace, WorkspaceId,
};
use crate::source::SourceSpan;

pub fn validate(workspace: &Workspace) -> Vec<Diagnostic> {
    let visible = workspace
        .elements
        .iter()
        .map(|element| element.id.clone())
        .collect();
    let mut errors = validate_with_references(workspace, &HashMap::new(), &visible);
    if let Some(source) = workspace
        .architecture_elements
        .first()
        .map(|element| element.source.clone())
        .or_else(|| {
            workspace
                .architecture_relationships
                .first()
                .map(|edge| edge.source.clone())
        })
        .or_else(|| {
            workspace
                .architecture_views
                .first()
                .map(|view| view.source.clone())
        })
        .or_else(|| {
            workspace
                .correlations
                .first()
                .map(|item| item.source.clone())
        })
    {
        let id = WorkspaceId("single-workspace".into());
        errors.extend(validate_architecture_composition_inner(
            &ComposedModel {
                main_workspace: id.clone(),
                workspaces: vec![crate::model::WorkspaceDefinition {
                    id,
                    name: "single workspace".into(),
                    namespace: None,
                    name_source: source,
                    workspace: workspace.clone(),
                }],
                imports: Vec::new(),
            },
            false,
        ));
    }
    sort_diagnostics(&mut errors);
    errors
}

fn validate_with_references(
    workspace: &Workspace,
    external_elements: &HashMap<ElementId, (ElementKind, SourceSpan)>,
    visible_elements: &HashSet<ElementId>,
) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    let mut elements = external_elements.clone();
    let mut local_elements: HashMap<ElementId, (ElementKind, SourceSpan)> = HashMap::new();
    for element in &workspace.elements {
        if let Some(previous) = local_elements.get(&element.id) {
            errors.push(
                Diagnostic::error(
                    DiagnosticCode::DuplicateIdentifier,
                    format!("Element identifier `{}` is duplicated.", element.id.0),
                    Some(element.source.clone()),
                )
                .with_related("First element declaration is here.", previous.1.clone()),
            );
        } else {
            let record = (element.kind, element.source.clone());
            local_elements.insert(element.id.clone(), record.clone());
            elements.insert(element.id.clone(), record);
        }
    }

    for element in &workspace.elements {
        match (element.kind, &element.parent_id) {
            (ElementKind::Container, None) => errors.push(semantic(
                "A container must have exactly one software system parent.",
                &element.source,
            )),
            (ElementKind::Container, Some(parent)) => {
                match local_elements.get(parent).map(|(kind, _)| kind) {
                    Some(ElementKind::SoftwareSystem) => {}
                    Some(_) => errors.push(semantic(
                        "A container parent must be a software system.",
                        &element.source,
                    )),
                    None => errors.push(semantic(
                        "A container parent references an unknown element.",
                        &element.source,
                    )),
                }
            }
            (_, Some(_)) => errors.push(semantic(
                "People and software systems cannot have a container parent.",
                &element.source,
            )),
            (_, None) => {}
        }
    }

    for relationship in &workspace.relationships {
        if !elements.contains_key(&relationship.source_id) {
            errors.push(semantic(
                "A relationship endpoint references an unknown element.",
                &relationship.source_endpoint,
            ));
        }
        if elements.contains_key(&relationship.source_id)
            && !visible_elements.contains(&relationship.source_id)
        {
            errors.push(semantic(
                "A relationship endpoint belongs to a workspace that is not directly imported.",
                &relationship.source_endpoint,
            ));
        }
        if !elements.contains_key(&relationship.target_id) {
            errors.push(semantic(
                "A relationship endpoint references an unknown element.",
                &relationship.target_endpoint,
            ));
        }
        if elements.contains_key(&relationship.target_id)
            && !visible_elements.contains(&relationship.target_id)
        {
            errors.push(semantic(
                "A relationship endpoint belongs to a workspace that is not directly imported.",
                &relationship.target_endpoint,
            ));
        }
    }

    let mut view_keys: HashMap<ViewKey, SourceSpan> = HashMap::new();
    for view in &workspace.views {
        if view.key.0.trim().is_empty() {
            errors.push(semantic("A view key must be nonempty.", &view.source));
        }
        if let Some(first) = view_keys.get(&view.key) {
            errors.push(
                Diagnostic::error(
                    DiagnosticCode::Semantic,
                    format!("Duplicate view key `{}`.", view.key.0),
                    Some(view.source.clone()),
                )
                .with_related("First view with this key is here.", first.clone()),
            );
        } else {
            view_keys.insert(view.key.clone(), view.source.clone());
        }

        match elements.get(&view.scope_id).map(|(kind, _)| kind) {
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
        if elements.contains_key(&view.scope_id) && !visible_elements.contains(&view.scope_id) {
            errors.push(semantic(
                "A view scope belongs to a workspace that is not directly imported.",
                &view.scope_source,
            ));
        }

        for (index, include) in view.includes.iter().enumerate() {
            let source = view.include_sources.get(index).unwrap_or(&view.source);
            match elements.get(include).map(|(kind, _)| kind) {
                Some(ElementKind::Person | ElementKind::Container) => {}
                Some(_) => errors.push(semantic(
                    "A container view include must reference a person or container.",
                    source,
                )),
                None => errors.push(semantic(
                    "A container view include references an unknown element.",
                    source,
                )),
            }
            if elements.contains_key(include) && !visible_elements.contains(include) {
                errors.push(semantic(
                    "A view include belongs to a workspace that is not directly imported.",
                    source,
                ));
            }
        }
    }

    sort_diagnostics(&mut errors);
    errors
}

pub fn validate_composition(model: &ComposedModel) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    let mut workspace_ids = HashMap::new();
    let mut duplicate_workspace = false;
    let mut invalid_workspace_id = false;
    for (index, workspace) in model.workspaces.iter().enumerate() {
        if workspace.id.0.is_empty() || workspace.id.0.contains('#') {
            invalid_workspace_id = true;
            errors.push(semantic(
                "A workspace identity must be nonempty and cannot contain `#`.",
                &workspace.name_source,
            ));
        }
        if let Some(first) = workspace_ids.insert(workspace.id.clone(), index) {
            duplicate_workspace = true;
            errors.push(
                semantic(
                    "A workspace identity is duplicated.",
                    &workspace.name_source,
                )
                .with_related(
                    "First declaration of this workspace identity is here.",
                    model.workspaces[first].name_source.clone(),
                ),
            );
        }
    }
    if duplicate_workspace || invalid_workspace_id {
        sort_diagnostics(&mut errors);
        return errors;
    }
    let workspace_ids: HashSet<_> = workspace_ids.keys().cloned().collect();
    if !workspace_ids.contains(&model.main_workspace) {
        errors.push(Diagnostic::error(
            DiagnosticCode::Composition,
            "The main workspace is not present in the composition.",
            None,
        ));
    }

    let mut elements =
        HashMap::<ElementId, (crate::model::WorkspaceId, ElementKind, SourceSpan)>::new();
    for workspace in &model.workspaces {
        let prefix = format!("{}#", workspace.id.0);
        for element in &workspace.workspace.elements {
            if !element.id.0.starts_with(&prefix) || element.id.0[prefix.len()..].is_empty() {
                errors.push(semantic(
                    "An element identity does not belong to its declaring workspace.",
                    &element.source,
                ));
            }
            if let Some((_, _, first)) = elements.insert(
                element.id.clone(),
                (workspace.id.clone(), element.kind, element.source.clone()),
            ) {
                errors.push(
                    semantic(
                        "An element identity is declared in more than one workspace.",
                        &element.source,
                    )
                    .with_related("First element declaration is here.", first),
                );
            }
        }
        for relationship in &workspace.workspace.relationships {
            if !relationship.id.0.starts_with(&prefix)
                || relationship.id.0[prefix.len()..].is_empty()
            {
                errors.push(semantic(
                    "A relationship identity does not belong to its declaring workspace.",
                    &relationship.source,
                ));
            }
        }
        for element in &workspace.workspace.architecture_elements {
            let kind = match element.kind {
                ArchitectureElementKind::Person | ArchitectureElementKind::Actor => {
                    ElementKind::Person
                }
                ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Platform => {
                    ElementKind::SoftwareSystem
                }
                _ => ElementKind::Container,
            };
            if let Some((_, _, first)) = elements.insert(
                element.id.clone(),
                (workspace.id.clone(), kind, element.source.clone()),
            ) {
                errors.push(
                    semantic("An element identity is duplicated.", &element.source)
                        .with_related("First declaration is here.", first),
                );
            }
        }
        for relationship in &workspace.workspace.architecture_relationships {
            if !relationship.id.0.starts_with(&prefix)
                || relationship.id.0[prefix.len()..].is_empty()
            {
                errors.push(semantic(
                    "An architecture relationship identity does not belong to its declaring workspace.",
                    &relationship.source,
                ));
            }
        }
        for correlation in &workspace.workspace.correlations {
            elements.insert(
                correlation.id.clone(),
                (
                    workspace.id.clone(),
                    ElementKind::SoftwareSystem,
                    correlation.source.clone(),
                ),
            );
        }
    }
    let mut aliases = HashMap::<(&crate::model::WorkspaceId, &str), SourceSpan>::new();
    let mut direct_targets =
        HashMap::<crate::model::WorkspaceId, HashSet<crate::model::WorkspaceId>>::new();
    for import in &model.imports {
        if !workspace_ids.contains(&import.importer) || !workspace_ids.contains(&import.target) {
            errors.push(Diagnostic::error(
                DiagnosticCode::Composition,
                "An import binding refers to a workspace missing from the composition.",
                Some(import.source.clone()),
            ));
        }
        direct_targets
            .entry(import.importer.clone())
            .or_default()
            .insert(import.target.clone());
        if let Some(previous) =
            aliases.insert((&import.importer, &import.alias), import.source.clone())
        {
            errors.push(
                Diagnostic::error(
                    DiagnosticCode::Composition,
                    format!(
                        "Import alias `{}` is bound more than once in a workspace.",
                        import.alias
                    ),
                    Some(import.source.clone()),
                )
                .with_related("First alias binding is here.", previous),
            );
        }
    }

    for workspace in &model.workspaces {
        let local = workspace
            .workspace
            .elements
            .iter()
            .map(|element| element.id.clone())
            .collect::<HashSet<_>>();
        let mut visible = local.clone();
        visible.extend(
            workspace
                .workspace
                .architecture_elements
                .iter()
                .map(|element| element.id.clone()),
        );
        visible.extend(
            workspace
                .workspace
                .correlations
                .iter()
                .map(|correlation| correlation.id.clone()),
        );
        for target in direct_targets.get(&workspace.id).into_iter().flatten() {
            visible.extend(
                elements
                    .iter()
                    .filter_map(|(id, (owner, _, _))| (owner == target).then_some(id.clone())),
            );
        }
        let external = elements
            .iter()
            .filter_map(|(id, (_, kind, source))| {
                (!local.contains(id)).then_some((id.clone(), (*kind, source.clone())))
            })
            .collect::<HashMap<_, _>>();
        errors.extend(validate_with_references(
            &workspace.workspace,
            &external,
            &visible,
        ));
    }

    errors.extend(validate_architecture_composition(model));

    sort_diagnostics(&mut errors);
    errors
}

fn validate_architecture_composition(model: &ComposedModel) -> Vec<Diagnostic> {
    validate_architecture_composition_inner(model, true)
}

fn validate_architecture_composition_inner(
    model: &ComposedModel,
    check_workspace_ownership: bool,
) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    let mut elements =
        HashMap::<ElementId, (WorkspaceId, ArchitectureElementKind, SourceSpan)>::new();
    for workspace in &model.workspaces {
        let prefix = format!("{}#", workspace.id.0);
        for element in &workspace.workspace.architecture_elements {
            if check_workspace_ownership
                && (!element.id.0.starts_with(&prefix) || element.id.0[prefix.len()..].is_empty())
            {
                errors.push(semantic(
                    "An architecture element identity does not belong to its declaring workspace.",
                    &element.source,
                ));
            }
            if let Some((_, _, first)) = elements.insert(
                element.id.clone(),
                (workspace.id.clone(), element.kind, element.source.clone()),
            ) {
                errors.push(
                    semantic(
                        "An architecture element identity is duplicated.",
                        &element.source,
                    )
                    .with_related("First declaration is here.", first),
                );
            }
        }
        for element in &workspace.workspace.elements {
            let kind = match element.kind {
                ElementKind::Person => ArchitectureElementKind::Person,
                ElementKind::SoftwareSystem => ArchitectureElementKind::SoftwareSystem,
                ElementKind::Container => ArchitectureElementKind::Container,
            };
            elements.insert(
                element.id.clone(),
                (workspace.id.clone(), kind, element.source.clone()),
            );
        }
    }
    for workspace in &model.workspaces {
        for correlation in &workspace.workspace.correlations {
            if let Some((_, _, first)) = elements.insert(
                correlation.id.clone(),
                (
                    workspace.id.clone(),
                    ArchitectureElementKind::SoftwareSystem,
                    correlation.source.clone(),
                ),
            ) {
                errors.push(
                    semantic("A correlation identity is duplicated.", &correlation.source)
                        .with_related("First declaration is here.", first),
                );
            }
        }
    }
    let root_systems = model
        .workspaces
        .iter()
        .flat_map(|workspace| {
            workspace
                .workspace
                .architecture_elements
                .iter()
                .filter(|element| {
                    element.kind == ArchitectureElementKind::SoftwareSystem
                        && element.parent_id.is_none()
                })
                .map(|element| element.id.clone())
                .chain(
                    workspace
                        .workspace
                        .elements
                        .iter()
                        .filter(|element| {
                            element.kind == ElementKind::SoftwareSystem
                                && element.parent_id.is_none()
                        })
                        .map(|element| element.id.clone()),
                )
        })
        .collect::<HashSet<_>>();
    let declared_stages = model
        .workspaces
        .iter()
        .flat_map(|workspace| &workspace.workspace.architecture_elements)
        .map(|element| {
            let values = element
                .stages
                .iter()
                .map(|stage| stage.value.clone())
                .chain(
                    element
                        .properties
                        .iter()
                        .filter(|property| property.name == "stage")
                        .flat_map(|property| {
                            property.values.iter().map(|value| value.value.clone())
                        }),
                )
                .collect::<HashSet<_>>();
            (element.id.clone(), values)
        })
        .collect::<HashMap<_, _>>();
    let mut direct = HashMap::<WorkspaceId, HashSet<WorkspaceId>>::new();
    for import in &model.imports {
        direct
            .entry(import.importer.clone())
            .or_default()
            .insert(import.target.clone());
    }
    let mut correlated_members = HashMap::<(WorkspaceId, ElementId), SourceSpan>::new();
    for workspace in &model.workspaces {
        let local = workspace
            .workspace
            .architecture_elements
            .iter()
            .map(|element| element.id.clone())
            .chain(
                workspace
                    .workspace
                    .elements
                    .iter()
                    .map(|element| element.id.clone()),
            )
            .chain(
                workspace
                    .workspace
                    .correlations
                    .iter()
                    .map(|correlation| correlation.id.clone()),
            )
            .collect::<HashSet<_>>();
        let mut visible = local.clone();
        for target in direct.get(&workspace.id).into_iter().flatten() {
            visible.extend(
                elements
                    .iter()
                    .filter_map(|(id, (owner, _, _))| (owner == target).then_some(id.clone())),
            );
        }
        let local_kinds = workspace
            .workspace
            .architecture_elements
            .iter()
            .map(|element| (element.id.clone(), element.kind))
            .chain(workspace.workspace.elements.iter().map(|element| {
                (
                    element.id.clone(),
                    match element.kind {
                        ElementKind::Person => ArchitectureElementKind::Person,
                        ElementKind::SoftwareSystem => ArchitectureElementKind::SoftwareSystem,
                        ElementKind::Container => ArchitectureElementKind::Container,
                    },
                )
            }))
            .collect::<HashMap<_, _>>();

        for element in &workspace.workspace.architecture_elements {
            validate_architecture_element(element, &local_kinds, &elements, &visible, &mut errors);
            for property in &element.properties {
                for (id, source) in &property.references {
                    validate_architecture_reference(id, source, &elements, &visible, &mut errors);
                }
            }
            for responsibility in &element.responsibilities {
                validate_architecture_reference(
                    &responsibility.target_id,
                    &responsibility.target_source,
                    &elements,
                    &visible,
                    &mut errors,
                );
            }
        }
        for relationship in &workspace.workspace.architecture_relationships {
            for (endpoint, source) in [
                (&relationship.source_id, &relationship.source_endpoint),
                (&relationship.target_id, &relationship.target_endpoint),
            ] {
                validate_architecture_reference(endpoint, source, &elements, &visible, &mut errors);
            }
            if let (Some((_, source_kind, _)), Some((_, target_kind, _))) = (
                elements.get(&relationship.source_id),
                elements.get(&relationship.target_id),
            ) {
                if !valid_architecture_relationship(relationship.kind, *source_kind, *target_kind) {
                    errors.push(semantic(
                        "An architecture relationship has incompatible endpoint kinds.",
                        &relationship.target_endpoint,
                    ));
                }
            }
        }
        let mut view_keys = HashMap::<ViewKey, SourceSpan>::new();
        for view in &workspace.workspace.architecture_views {
            if view.key.0.trim().is_empty() {
                errors.push(semantic("A view key must be nonempty.", &view.source));
            }
            if let Some(first) = view_keys.insert(view.key.clone(), view.source.clone()) {
                errors.push(
                    semantic("An architecture view key is duplicated.", &view.source)
                        .with_related("First view with this key is here.", first),
                );
            }
            validate_architecture_view(
                view,
                &workspace.workspace.architecture_elements,
                &elements,
                &visible,
                &declared_stages,
                &mut errors,
            );
        }
        for binding in &workspace.workspace.platform_bindings {
            validate_architecture_reference(
                &binding.source_id,
                &binding.source_endpoint,
                &elements,
                &visible,
                &mut errors,
            );
            validate_architecture_reference(
                &binding.capability_id,
                &binding.capability_endpoint,
                &elements,
                &visible,
                &mut errors,
            );
            validate_architecture_reference(
                &binding.environment_id,
                &binding.environment_endpoint,
                &elements,
                &visible,
                &mut errors,
            );
            if elements
                .get(&binding.capability_id)
                .is_some_and(|(_, kind, _)| *kind != ArchitectureElementKind::Capability)
            {
                errors.push(semantic(
                    "A platform binding target must be a capability.",
                    &binding.capability_endpoint,
                ));
            }
            if elements
                .get(&binding.environment_id)
                .is_some_and(|(_, kind, _)| *kind != ArchitectureElementKind::Environment)
            {
                errors.push(semantic(
                    "A platform binding target must be an environment.",
                    &binding.environment_endpoint,
                ));
            }
            let stage_exists = workspace
                .workspace
                .architecture_elements
                .iter()
                .any(|element| {
                    element
                        .stages
                        .iter()
                        .any(|stage| stage.value == binding.stage)
                });
            if !stage_exists {
                errors.push(semantic(
                    "A platform binding references an undeclared application stage.",
                    &binding.source,
                ));
            }
        }
        for correlation in &workspace.workspace.correlations {
            if check_workspace_ownership
                && (correlation.consumer_workspace != workspace.id
                    || !correlation
                        .id
                        .0
                        .starts_with(&format!("{}#", workspace.id.0)))
            {
                errors.push(semantic(
                    "A correlation identity must belong to its consumer workspace.",
                    &correlation.source,
                ));
            }
            if correlation.members.len() < 2 {
                errors.push(semantic(
                    "A sameSystem correlation requires at least two members.",
                    &correlation.source,
                ));
            }
            let mut members = HashSet::new();
            for (id, source) in &correlation.members {
                validate_architecture_reference(id, source, &elements, &visible, &mut errors);
                match elements.get(id) {
                    Some((owner, ArchitectureElementKind::SoftwareSystem, _))
                        if !local.contains(id)
                            && root_systems.contains(id)
                            && direct
                                .get(&workspace.id)
                                .is_some_and(|targets| targets.contains(owner)) => {}
                    Some((_, ArchitectureElementKind::SoftwareSystem, _)) => {
                        errors.push(semantic("Correlation members must be root systems from directly imported workspaces.", source));
                    }
                    Some(_) => errors.push(semantic(
                        "A sameSystem correlation member must be a software system.",
                        source,
                    )),
                    None => {}
                }
                if !members.insert(id.clone()) {
                    errors.push(semantic("A correlation cannot repeat a member.", source));
                }
                let key = (workspace.id.clone(), id.clone());
                if let Some(first) = correlated_members.insert(key, source.clone()) {
                    errors.push(
                        semantic("Correlation groups must be disjoint.", source)
                            .with_related("The member is already correlated here.", first),
                    );
                }
            }
            for claim in &correlation.responsibilities {
                validate_architecture_reference(
                    &claim.target_id,
                    &claim.target_source,
                    &elements,
                    &visible,
                    &mut errors,
                );
            }
        }
    }
    errors
}

fn valid_architecture_relationship(
    relationship: ArchitectureRelationshipKind,
    source: ArchitectureElementKind,
    target: ArchitectureElementKind,
) -> bool {
    use ArchitectureElementKind as E;
    use ArchitectureRelationshipKind as R;
    match relationship {
        R::RunsIn => source == E::DeploymentNode && target == E::Environment,
        R::UsesCapability => target == E::Capability,
        R::Publishes | R::Subscribes => {
            matches!(
                source,
                E::Container | E::Service | E::Api | E::SoftwareSystem
            ) && target == E::Topic
        }
        R::Provides | R::Consumes => {
            matches!(
                source,
                E::Container | E::Service | E::Datastore | E::SoftwareSystem
            ) && target == E::Api
        }
        R::BasedOn => matches!(source, E::SoftwareSystem | E::Platform) && target == E::Platform,
        R::PartOf => {
            matches!(
                source,
                E::Person | E::Team | E::SoftwareSystem | E::Platform | E::BusinessProcess
            ) && matches!(target, E::Organization | E::Team)
        }
        R::DevelopedBy | R::OperatedBy | R::ProvidedBy => {
            matches!(
                source,
                E::SoftwareSystem | E::Platform | E::Api | E::BusinessProcess
            ) && matches!(target, E::Organization | E::Team | E::Person)
        }
        R::Customer => {
            source == E::BusinessProcess
                && matches!(target, E::Organization | E::Team | E::Person | E::Actor)
        }
        R::SupportedBy => {
            source == E::BusinessProcess
                && matches!(
                    target,
                    E::SoftwareSystem | E::Platform | E::Team | E::Person
                )
        }
        R::DependsOn | R::Flow => true,
    }
}

fn validate_architecture_element(
    element: &ArchitectureElement,
    local: &HashMap<ElementId, ArchitectureElementKind>,
    all: &HashMap<ElementId, (WorkspaceId, ArchitectureElementKind, SourceSpan)>,
    visible: &HashSet<ElementId>,
    errors: &mut Vec<Diagnostic>,
) {
    let parent = element
        .parent_id
        .as_ref()
        .and_then(|id| local.get(id).copied());
    let valid_parent = match element.kind {
        ArchitectureElementKind::Container
        | ArchitectureElementKind::Service
        | ArchitectureElementKind::Datastore => {
            matches!(
                parent,
                Some(ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Platform)
            )
        }
        ArchitectureElementKind::Component => matches!(
            parent,
            Some(ArchitectureElementKind::Container | ArchitectureElementKind::Service)
        ),
        ArchitectureElementKind::Capability | ArchitectureElementKind::Environment => {
            parent == Some(ArchitectureElementKind::Platform)
        }
        ArchitectureElementKind::Topic => parent == Some(ArchitectureElementKind::Api),
        ArchitectureElementKind::Api => {
            matches!(parent, None | Some(ArchitectureElementKind::SoftwareSystem))
        }
        ArchitectureElementKind::DeploymentNode | ArchitectureElementKind::InfrastructureNode => {
            matches!(
                parent,
                Some(
                    ArchitectureElementKind::DeploymentEnvironment
                        | ArchitectureElementKind::DeploymentNode
                )
            )
        }
        ArchitectureElementKind::ContainerInstance => {
            parent == Some(ArchitectureElementKind::DeploymentNode)
        }
        ArchitectureElementKind::SoftwareSystemInstance => {
            parent == Some(ArchitectureElementKind::DeploymentNode)
        }
        ArchitectureElementKind::DeploymentEnvironment => parent.is_none(),
        _ => parent.is_none(),
    };
    if !valid_parent {
        errors.push(semantic(
            "Architecture element has an invalid containment parent.",
            &element.source,
        ));
    }
    if let Some(definition) = &element.definition_id {
        let matches_definition = |kind| match element.kind {
            ArchitectureElementKind::ContainerInstance => matches!(
                kind,
                ArchitectureElementKind::Container
                    | ArchitectureElementKind::Service
                    | ArchitectureElementKind::Datastore
            ),
            ArchitectureElementKind::SoftwareSystemInstance => {
                kind == ArchitectureElementKind::SoftwareSystem
            }
            _ => true,
        };
        let location = element
            .definition_source
            .as_ref()
            .unwrap_or(&element.name_source);
        validate_architecture_reference(definition, location, all, visible, errors);
        if all
            .get(definition)
            .is_some_and(|(_, kind, _)| !matches_definition(*kind))
        {
            errors.push(semantic(
                "A deployment instance must reference a definition of the matching kind.",
                location,
            ));
        }
    }
}

fn validate_architecture_reference(
    id: &ElementId,
    source: &SourceSpan,
    all: &HashMap<ElementId, (WorkspaceId, ArchitectureElementKind, SourceSpan)>,
    visible: &HashSet<ElementId>,
    errors: &mut Vec<Diagnostic>,
) {
    if !all.contains_key(id) {
        errors.push(semantic(
            "An architecture reference targets an unknown element.",
            source,
        ));
    } else if !visible.contains(id) {
        errors.push(semantic(
            "An architecture reference targets a workspace that is not directly imported.",
            source,
        ));
    }
}

fn validate_architecture_view(
    view: &crate::model::ArchitectureViewDefinition,
    elements: &[ArchitectureElement],
    all: &HashMap<ElementId, (WorkspaceId, ArchitectureElementKind, SourceSpan)>,
    visible: &HashSet<ElementId>,
    declared_stages: &HashMap<ElementId, HashSet<String>>,
    errors: &mut Vec<Diagnostic>,
) {
    let local = elements
        .iter()
        .map(|element| (element.id.clone(), element.kind))
        .collect::<HashMap<_, _>>();
    let scope_kind = view
        .scope_id
        .as_ref()
        .and_then(|id| all.get(id).map(|(_, kind, _)| *kind));
    let valid_scope = match view.kind {
        ArchitectureViewKind::Landscape | ArchitectureViewKind::Ownership => {
            view.scope_id.is_none()
        }
        ArchitectureViewKind::Containers => matches!(
            scope_kind,
            Some(ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Platform)
        ),
        ArchitectureViewKind::Components => matches!(
            scope_kind,
            Some(ArchitectureElementKind::Container | ArchitectureElementKind::Service)
        ),
        ArchitectureViewKind::Apis => matches!(
            scope_kind,
            Some(ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Api)
        ),
        ArchitectureViewKind::Deployment => matches!(
            scope_kind,
            Some(ArchitectureElementKind::SoftwareSystem | ArchitectureElementKind::Platform)
        ),
        ArchitectureViewKind::PlatformCapabilities => {
            scope_kind == Some(ArchitectureElementKind::Platform)
        }
        ArchitectureViewKind::TechnicalDependencies => scope_kind.is_some(),
    };
    if !valid_scope {
        errors.push(semantic(
            "An architecture view has an invalid scope kind.",
            &view.source,
        ));
    }
    if let Some(scope) = &view.scope_id {
        validate_architecture_reference(
            scope,
            view.scope_source.as_ref().unwrap_or(&view.source),
            all,
            visible,
            errors,
        );
    }
    if matches!(view.kind, ArchitectureViewKind::Deployment) {
        match view
            .environment_id
            .as_ref()
            .and_then(|id| all.get(id).map(|(_, kind, _)| *kind))
        {
            Some(ArchitectureElementKind::DeploymentEnvironment) => {}
            _ => errors.push(semantic(
                "A deployment view must select a declared deployment environment.",
                &view.source,
            )),
        }
        if let Some(environment) = &view.environment_id {
            validate_architecture_reference(
                environment,
                view.environment_source.as_ref().unwrap_or(&view.source),
                all,
                visible,
                errors,
            );
        }
    }
    if let Some(stage) = &view.stage {
        let declared = declared_stages
            .iter()
            .any(|(id, values)| visible.contains(id) && values.contains(stage));
        if !declared {
            errors.push(semantic(
                "An architecture view selects an undeclared stage.",
                view.stage_source.as_ref().unwrap_or(&view.source),
            ));
        }
    }
    for (index, member) in view.includes.iter().enumerate() {
        let source = view.include_sources.get(index).unwrap_or(&view.source);
        validate_architecture_reference(member, source, all, visible, errors);
        if !local.contains_key(member) && !visible.contains(member) {
            errors.push(semantic(
                "A view include targets an inaccessible workspace.",
                source,
            ));
        }
    }
}

fn semantic(message: &str, source: &crate::source::SourceSpan) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Semantic, message, Some(source.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::DiagnosticCode;
    use crate::model::{
        ArchitectureElement, ArchitectureElementKind, ArchitectureRelationship,
        ArchitectureRelationshipKind, ArchitectureViewDefinition, ArchitectureViewKind,
        ComposedModel, Element, ElementId, ElementKind, IdentityCorrelation, MetadataValue,
        MetadataValueKind, PlatformBinding, Relationship, RelationshipId, ViewDefinition, ViewKey,
        WorkspaceDefinition, WorkspaceId, WorkspaceImport,
    };
    use crate::source::{SourceFile, SourceSpan};

    fn span() -> SourceSpan {
        SourceFile::new("test", "test.dsl", "x").span(0, 1).unwrap()
    }

    fn element(id: &str, kind: ElementKind, parent: Option<&str>) -> Element {
        Element {
            id: ElementId(id.into()),
            kind,
            name: id.into(),
            description: None,
            technology: None,
            tags: Vec::new(),
            parent_id: parent.map(|parent| ElementId(parent.into())),
            source: span(),
        }
    }

    fn workspace() -> Workspace {
        let source = span();
        Workspace {
            elements: vec![
                element("user", ElementKind::Person, None),
                element("orders", ElementKind::SoftwareSystem, None),
                element("payments", ElementKind::SoftwareSystem, None),
                element("order_api", ElementKind::Container, Some("orders")),
                element("payment_api", ElementKind::Container, Some("payments")),
            ],
            relationships: vec![Relationship {
                id: RelationshipId("uses".into()),
                source_id: ElementId("user".into()),
                target_id: ElementId("order_api".into()),
                description: "Uses".into(),
                technology: None,
                source: source.clone(),
                source_endpoint: source.clone(),
                target_endpoint: source.clone(),
            }],
            views: vec![ViewDefinition {
                key: ViewKey("orders".into()),
                scope_id: ElementId("orders".into()),
                scope_source: source.clone(),
                includes: vec![ElementId("user".into()), ElementId("payment_api".into())],
                include_sources: vec![source.clone(), source.clone()],
                layout_direction: None,
                source,
            }],
            ..Workspace::default()
        }
    }

    fn has_error(errors: &[Diagnostic], code: DiagnosticCode, message: &str) -> bool {
        errors.iter().any(|error| {
            error.code == code
                && error
                    .message
                    .to_lowercase()
                    .contains(&message.to_lowercase())
        })
    }

    #[test]
    fn validates_model_values_without_a_parser() {
        assert!(validate(&workspace()).is_empty());
    }

    #[test]
    fn reports_invalid_container_parent_and_dangling_relationship_endpoint() {
        let mut model = workspace();
        model.elements[3].parent_id = Some(ElementId("user".into()));
        model.relationships[0].target_id = ElementId("missing".into());
        let before = model.clone();
        let errors = validate(&model);
        assert!(has_error(
            &errors,
            DiagnosticCode::Semantic,
            "software system"
        ));
        assert!(has_error(
            &errors,
            DiagnosticCode::Semantic,
            "relationship endpoint"
        ));
        assert!(errors.iter().all(|error| error.span.is_some()));
        assert_eq!(model, before);
    }

    #[test]
    fn reports_wrong_view_scope_unknown_member_and_duplicate_keys() {
        let mut model = workspace();
        model.views[0].scope_id = ElementId("user".into());
        model.views[0].includes.push(ElementId("missing".into()));
        model.views[0].include_sources.push(span());
        model.views.push(model.views[0].clone());
        let errors = validate(&model);
        assert!(has_error(&errors, DiagnosticCode::Semantic, "scope"));
        assert!(has_error(&errors, DiagnosticCode::Semantic, "include"));
        assert!(has_error(
            &errors,
            DiagnosticCode::Semantic,
            "duplicate view key"
        ));
    }

    #[test]
    fn containers_from_another_system_are_valid_view_members() {
        let model = workspace();
        assert_eq!(model.views[0].scope_id, ElementId("orders".into()));
        assert_eq!(model.views[0].includes[1], ElementId("payment_api".into()));
        assert!(validate(&model).is_empty());
    }

    #[test]
    fn rejects_parent_on_non_container_and_empty_view_key() {
        let mut model = workspace();
        model.elements[0].parent_id = Some(ElementId("orders".into()));
        model.views[0].key = ViewKey("  ".into());
        let errors = validate(&model);
        assert!(has_error(
            &errors,
            DiagnosticCode::Semantic,
            "cannot have a container parent"
        ));
        assert!(has_error(&errors, DiagnosticCode::Semantic, "nonempty"));
    }

    #[test]
    fn validates_composed_relationships_across_workspaces_and_workspace_local_keys() {
        let main_id = WorkspaceId("main.dsl".into());
        let ext_id = WorkspaceId("../ext.dsl".into());
        let source = span();
        let main = WorkspaceDefinition {
            id: main_id.clone(),
            name: "Main".into(),
            namespace: Some("acme.main".into()),
            name_source: source.clone(),
            workspace: Workspace {
                elements: vec![element("main.dsl#user", ElementKind::Person, None)],
                relationships: vec![Relationship {
                    id: RelationshipId("main.dsl#uses".into()),
                    source_id: ElementId("main.dsl#user".into()),
                    target_id: ElementId("../ext.dsl#app".into()),
                    description: "Uses".into(),
                    technology: None,
                    source: source.clone(),
                    source_endpoint: source.clone(),
                    target_endpoint: source.clone(),
                }],
                views: vec![ViewDefinition {
                    key: ViewKey("same".into()),
                    scope_id: ElementId("../ext.dsl#system".into()),
                    scope_source: source.clone(),
                    includes: vec![ElementId("main.dsl#user".into())],
                    include_sources: vec![source.clone()],
                    layout_direction: None,
                    source: source.clone(),
                }],
                ..Workspace::default()
            },
        };
        let external = WorkspaceDefinition {
            id: ext_id.clone(),
            name: "External".into(),
            namespace: Some("acme.main".into()),
            name_source: source.clone(),
            workspace: Workspace {
                elements: vec![
                    element("../ext.dsl#system", ElementKind::SoftwareSystem, None),
                    element(
                        "../ext.dsl#app",
                        ElementKind::Container,
                        Some("../ext.dsl#system"),
                    ),
                ],
                relationships: Vec::new(),
                views: vec![ViewDefinition {
                    key: ViewKey("same".into()),
                    scope_id: ElementId("../ext.dsl#system".into()),
                    scope_source: source.clone(),
                    includes: vec![ElementId("../ext.dsl#app".into())],
                    include_sources: vec![source.clone()],
                    layout_direction: None,
                    source: source.clone(),
                }],
                ..Workspace::default()
            },
        };
        let model = ComposedModel {
            main_workspace: main_id.clone(),
            workspaces: vec![main, external.clone()],
            imports: vec![WorkspaceImport {
                importer: main_id,
                alias: "ext".into(),
                target: ext_id,
                source: source.clone(),
            }],
        };
        assert!(validate_composition(&model).is_empty());

        let mut duplicate_workspace = model.clone();
        let mut duplicate = duplicate_workspace.workspaces[0].clone();
        duplicate.workspace.elements = vec![element("main.dsl#another", ElementKind::Person, None)];
        duplicate.workspace.relationships.clear();
        duplicate.workspace.views.clear();
        duplicate_workspace.workspaces.push(duplicate);
        assert!(
            validate_composition(&duplicate_workspace)
                .iter()
                .any(|error| error.message.contains("workspace identity is duplicated"))
        );

        let mut inaccessible = model.clone();
        let platform_id = WorkspaceId("../platform.dsl".into());
        let mut platform = external.clone();
        platform.id = platform_id.clone();
        platform.namespace = None;
        platform.workspace.elements = vec![
            element("../platform.dsl#system", ElementKind::SoftwareSystem, None),
            element(
                "../platform.dsl#app",
                ElementKind::Container,
                Some("../platform.dsl#system"),
            ),
            element("../platform.dsl#person", ElementKind::Person, None),
        ];
        platform.workspace.relationships.clear();
        platform.workspace.views.clear();
        inaccessible.workspaces.push(platform);
        inaccessible.workspaces[0].workspace.relationships[0].target_id =
            ElementId("../platform.dsl#app".into());
        inaccessible.workspaces[0].workspace.views[0].scope_id =
            ElementId("../platform.dsl#system".into());
        inaccessible.workspaces[0].workspace.views[0].includes =
            vec![ElementId("../platform.dsl#person".into())];
        let errors = validate_composition(&inaccessible);
        assert_eq!(
            errors
                .iter()
                .filter(|error| error.message.contains("not directly imported"))
                .count(),
            3
        );
        inaccessible.imports.push(WorkspaceImport {
            importer: WorkspaceId("main.dsl".into()),
            alias: "platform".into(),
            target: platform_id,
            source: source.clone(),
        });
        assert!(validate_composition(&inaccessible).is_empty());

        let mut invalid = model.clone();
        invalid.workspaces[0].workspace.relationships[0].target_id =
            ElementId("acme.missing#item".into());
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Semantic,
            "unknown element"
        ));

        let mut forged = model.clone();
        forged.workspaces[0].workspace.elements[0].id = ElementId("../ext.dsl#user".into());
        assert!(has_error(
            &validate_composition(&forged),
            DiagnosticCode::Semantic,
            "workspace"
        ));

        let mut invalid = model.clone();
        invalid.workspaces[1].workspace.elements[1].parent_id =
            Some(ElementId("main.dsl#user".into()));
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Semantic,
            "unknown element"
        ));

        let mut invalid = model.clone();
        invalid.main_workspace = WorkspaceId("acme.missing".into());
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Composition,
            "main workspace"
        ));

        let mut invalid = model.clone();
        invalid.imports[0].target = WorkspaceId("acme.missing".into());
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Composition,
            "missing from the composition"
        ));

        let mut invalid = model;
        let duplicate = invalid.workspaces[0].workspace.views[0].clone();
        invalid.workspaces[0].workspace.views.push(duplicate);
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Semantic,
            "duplicate view key"
        ));

        invalid.workspaces[0].workspace.views.pop();
        invalid.workspaces[1].workspace.views[0].scope_id = ElementId("../ext.dsl#missing".into());
        assert!(has_error(
            &validate_composition(&invalid),
            DiagnosticCode::Semantic,
            "scope references an unknown"
        ));
    }

    #[test]
    fn validates_expanded_containment_references_view_parameters_and_correlations() {
        let source = span();
        let main_id = WorkspaceId("main.dsl".into());
        let imported_id = WorkspaceId("external.dsl".into());
        let mut main = Workspace {
            architecture_elements: vec![
                ArchitectureElement {
                    id: ElementId("main.dsl#person".into()),
                    kind: ArchitectureElementKind::Person,
                    name: "Person".into(),
                    name_source: source.clone(),
                    definition_id: None,
                    definition_source: None,
                    parent_id: None,
                    properties: Vec::new(),
                    stages: Vec::new(),
                    responsibilities: Vec::new(),
                    source: source.clone(),
                },
                ArchitectureElement {
                    id: ElementId("main.dsl#container".into()),
                    kind: ArchitectureElementKind::Container,
                    name: "Invalid child".into(),
                    name_source: source.clone(),
                    definition_id: None,
                    definition_source: None,
                    parent_id: Some(ElementId("main.dsl#person".into())),
                    properties: Vec::new(),
                    stages: Vec::new(),
                    responsibilities: Vec::new(),
                    source: source.clone(),
                },
                ArchitectureElement {
                    id: ElementId("main.dsl#system".into()),
                    kind: ArchitectureElementKind::SoftwareSystem,
                    name: "Local".into(),
                    name_source: source.clone(),
                    definition_id: None,
                    definition_source: None,
                    parent_id: None,
                    properties: Vec::new(),
                    stages: Vec::new(),
                    responsibilities: Vec::new(),
                    source: source.clone(),
                },
            ],
            ..Workspace::default()
        };
        main.architecture_relationships
            .push(ArchitectureRelationship {
                id: RelationshipId("main.dsl#edge".into()),
                source_id: ElementId("main.dsl#missing".into()),
                target_id: ElementId("external.dsl#system".into()),
                kind: ArchitectureRelationshipKind::Flow,
                description: None,
                properties: Vec::new(),
                source: source.clone(),
                source_endpoint: source.clone(),
                target_endpoint: source.clone(),
            });
        main.architecture_relationships
            .push(ArchitectureRelationship {
                id: RelationshipId("main.dsl#invalid-run".into()),
                source_id: ElementId("main.dsl#system".into()),
                target_id: ElementId("main.dsl#person".into()),
                kind: ArchitectureRelationshipKind::RunsIn,
                description: None,
                properties: Vec::new(),
                source: source.clone(),
                source_endpoint: source.clone(),
                target_endpoint: source.clone(),
            });
        main.architecture_views.push(ArchitectureViewDefinition {
            kind: ArchitectureViewKind::Deployment,
            key: ViewKey("deploy".into()),
            scope_id: Some(ElementId("main.dsl#person".into())),
            scope_source: Some(source.clone()),
            environment_id: Some(ElementId("external.dsl#system".into())),
            environment_source: Some(source.clone()),
            stage: Some("missing".into()),
            stage_source: Some(source.clone()),
            includes: Vec::new(),
            include_sources: Vec::new(),
            include_all: false,
            layout_direction: None,
            source: source.clone(),
        });
        main.platform_bindings.push(PlatformBinding {
            source_id: ElementId("main.dsl#system".into()),
            stage: "missing".into(),
            stage_source: source.clone(),
            capability_id: ElementId("external.dsl#capability".into()),
            environment_id: ElementId("external.dsl#environment".into()),
            evidence: None,
            source: source.clone(),
            source_endpoint: source.clone(),
            capability_endpoint: source.clone(),
            environment_endpoint: source.clone(),
        });
        main.correlations.push(IdentityCorrelation {
            id: ElementId("main.dsl#group".into()),
            consumer_workspace: main_id.clone(),
            members: vec![
                (ElementId("main.dsl#system".into()), source.clone()),
                (ElementId("external.dsl#system".into()), source.clone()),
            ],
            description: Some(MetadataValue {
                value: "claim".into(),
                kind: MetadataValueKind::String,
                source: source.clone(),
            }),
            responsibilities: Vec::new(),
            source: source.clone(),
        });
        let imported = Workspace {
            architecture_elements: vec![ArchitectureElement {
                id: ElementId("external.dsl#system".into()),
                kind: ArchitectureElementKind::SoftwareSystem,
                name: "External".into(),
                name_source: source.clone(),
                definition_id: None,
                definition_source: None,
                parent_id: None,
                properties: Vec::new(),
                stages: vec![crate::model::MetadataValue {
                    value: "prod".into(),
                    kind: MetadataValueKind::Identifier,
                    source: source.clone(),
                }],
                responsibilities: Vec::new(),
                source: source.clone(),
            }],
            ..Workspace::default()
        };
        let model = ComposedModel {
            main_workspace: main_id.clone(),
            workspaces: vec![
                WorkspaceDefinition {
                    id: main_id,
                    name: "Main".into(),
                    namespace: None,
                    name_source: source.clone(),
                    workspace: main,
                },
                WorkspaceDefinition {
                    id: imported_id,
                    name: "External".into(),
                    namespace: None,
                    name_source: source,
                    workspace: imported,
                },
            ],
            imports: Vec::new(),
        };
        let errors = validate_composition(&model);
        for expected in [
            "containment parent",
            "unknown element",
            "incompatible endpoint kinds",
            "scope kind",
            "directly imported",
            "stage",
        ] {
            assert!(
                errors.iter().any(|error| error.message.contains(expected)),
                "missing {expected}: {errors:?}"
            );
        }
        assert!(errors.iter().all(|error| error.span.is_some()));
    }
}
