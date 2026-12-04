use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::model::{ComposedModel, ElementId, ElementKind, ViewKey, Workspace};
use crate::source::SourceSpan;

pub fn validate(workspace: &Workspace) -> Vec<Diagnostic> {
    let visible = workspace
        .elements
        .iter()
        .map(|element| element.id.clone())
        .collect();
    validate_with_references(workspace, &HashMap::new(), &visible)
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

    sort_diagnostics(&mut errors);
    errors
}

fn semantic(message: &str, source: &crate::source::SourceSpan) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Semantic, message, Some(source.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::DiagnosticCode;
    use crate::model::{
        ComposedModel, Element, ElementId, ElementKind, Relationship, RelationshipId,
        ViewDefinition, ViewKey, WorkspaceDefinition, WorkspaceId, WorkspaceImport,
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
}
