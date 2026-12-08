use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::model::{
    ArchitectureElement, ArchitectureElementKind, ComposedModel, ElementId, IdentityCorrelation,
    Responsibility, WorkspaceId,
};
use crate::source::SourceSpan;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorrelationIndex {
    pub groups: Vec<CorrelationGroup>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorrelationGroup {
    pub id: ElementId,
    pub consumer_workspace: WorkspaceId,
    pub members: Vec<CorrelationMember>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorrelationMember {
    pub id: ElementId,
    pub source: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimState {
    Agreement,
    Conflict,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimEvidence {
    pub source_id: WorkspaceId,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimVariant {
    pub value: String,
    pub evidence: Vec<ClaimEvidence>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SingularClaim {
    pub status: ClaimState,
    pub variants: Vec<ClaimVariant>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdditiveClaim<T> {
    pub value: T,
    pub evidence: Vec<ClaimEvidence>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReconciledCorrelation {
    pub id: ElementId,
    pub label: String,
    pub members: Vec<ElementId>,
    pub name: SingularClaim,
    pub description: SingularClaim,
    pub responsibilities: Vec<AdditiveClaim<(String, ElementId)>>,
    pub stages: Vec<AdditiveClaim<String>>,
    pub tags: Vec<AdditiveClaim<String>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimSummary {
    pub correlations: Vec<ReconciledCorrelation>,
}

/// Build explicit consumer-scoped correlation groups from an already composed model.
pub fn correlate(model: &ComposedModel) -> Result<CorrelationIndex, Vec<Diagnostic>> {
    let errors = crate::validate::validate_composition(model);
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut groups = Vec::new();
    for workspace in &model.workspaces {
        for correlation in &workspace.workspace.correlations {
            groups.push(CorrelationGroup {
                id: correlation.id.clone(),
                consumer_workspace: correlation.consumer_workspace.clone(),
                members: correlation
                    .members
                    .iter()
                    .map(|(id, source)| CorrelationMember {
                        id: id.clone(),
                        source: source.clone(),
                    })
                    .collect(),
            });
        }
    }
    Ok(CorrelationIndex { groups })
}

/// Compare claims without choosing a winner or mutating the composed source model.
pub fn reconcile(
    model: &ComposedModel,
    index: &CorrelationIndex,
) -> Result<ClaimSummary, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let workspaces = model
        .workspaces
        .iter()
        .map(|workspace| (&workspace.id, workspace))
        .collect::<HashMap<_, _>>();
    let direct = model.imports.iter().fold(
        HashMap::<WorkspaceId, HashSet<WorkspaceId>>::new(),
        |mut imports, import| {
            imports
                .entry(import.importer.clone())
                .or_default()
                .insert(import.target.clone());
            imports
        },
    );
    let mut seen = HashSet::new();
    let mut correlations = Vec::new();
    for group in &index.groups {
        let Some(consumer) = workspaces.get(&group.consumer_workspace) else {
            errors.push(invalid_index(
                "Correlation consumer is not in the composed model.",
                None,
            ));
            continue;
        };
        let Some(assertion) = consumer
            .workspace
            .correlations
            .iter()
            .find(|assertion| assertion.id == group.id)
        else {
            errors.push(invalid_index(
                "Correlation index does not match model assertions.",
                None,
            ));
            continue;
        };
        if !seen.insert((group.consumer_workspace.clone(), group.id.clone()))
            || group.members.len() != assertion.members.len()
            || group
                .members
                .iter()
                .zip(&assertion.members)
                .any(|(member, (id, span))| member.id != *id || member.source != *span)
        {
            errors.push(invalid_index(
                "Correlation index members do not match model assertions.",
                Some(assertion.source.clone()),
            ));
            continue;
        }
        let mut members = Vec::new();
        let mut name_claims = Vec::new();
        let mut description_claims = Vec::new();
        let mut responsibilities = Vec::new();
        let mut stages = Vec::new();
        let mut tags = Vec::new();
        for member in &group.members {
            let Some((owner, element)) = find_element(model, &member.id) else {
                errors.push(invalid_index(
                    "Correlation member is not a software system in the model.",
                    Some(member.source.clone()),
                ));
                continue;
            };
            if owner != &group.consumer_workspace
                && !direct
                    .get(&group.consumer_workspace)
                    .is_some_and(|targets| targets.contains(owner))
            {
                errors.push(invalid_index(
                    "Correlation member is not directly imported by its consumer.",
                    Some(member.source.clone()),
                ));
                continue;
            }
            if element.kind != ArchitectureElementKind::SoftwareSystem
                || element.parent_id.is_some()
            {
                errors.push(invalid_index(
                    "Correlation member is not a root software system.",
                    Some(member.source.clone()),
                ));
                continue;
            }
            members.push(member.id.clone());
            name_claims.push((element.name.clone(), element.name_source.clone()));
            collect_element_claims(
                element,
                &mut description_claims,
                &mut responsibilities,
                &mut stages,
                &mut tags,
            );
        }
        collect_correlation_claims(assertion, &mut description_claims, &mut responsibilities);
        if members.len() != group.members.len() {
            continue;
        }
        correlations.push(ReconciledCorrelation {
            id: group.id.clone(),
            label: group
                .id
                .0
                .rsplit_once('#')
                .map_or(group.id.0.as_str(), |(_, label)| label)
                .to_owned(),
            members,
            name: singular_claim(name_claims),
            description: singular_claim(description_claims),
            responsibilities: unique_additive(responsibilities),
            stages: unique_additive(stages),
            tags: unique_additive(tags),
        });
    }
    let assertion_count = model
        .workspaces
        .iter()
        .map(|workspace| workspace.workspace.correlations.len())
        .sum::<usize>();
    if seen.len() != index.groups.len() || seen.len() != assertion_count {
        errors.push(invalid_index(
            "Correlation index does not contain exactly the model assertions.",
            None,
        ));
    }
    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }
    Ok(ClaimSummary { correlations })
}

fn find_element<'a>(
    model: &'a ComposedModel,
    id: &ElementId,
) -> Option<(&'a WorkspaceId, &'a ArchitectureElement)> {
    model.workspaces.iter().find_map(|workspace| {
        workspace
            .workspace
            .architecture_elements
            .iter()
            .find(|element| &element.id == id)
            .map(|element| (&workspace.id, element))
    })
}

fn collect_element_claims(
    element: &ArchitectureElement,
    descriptions: &mut Vec<(String, SourceSpan)>,
    responsibilities: &mut Vec<AdditiveClaim<(String, ElementId)>>,
    stages: &mut Vec<AdditiveClaim<String>>,
    tags: &mut Vec<AdditiveClaim<String>>,
) {
    for property in &element.properties {
        match property.name.as_str() {
            "description" => descriptions.extend(
                property
                    .values
                    .iter()
                    .map(|value| (value.value.clone(), value.source.clone())),
            ),
            "tag" | "tags" => tags.extend(property.values.iter().map(|value| AdditiveClaim {
                value: value.value.clone(),
                evidence: vec![evidence(&value.source)],
            })),
            _ => {}
        }
    }
    responsibilities.extend(element.responsibilities.iter().map(responsibility_claim));
    stages.extend(element.stages.iter().map(|stage| AdditiveClaim {
        value: stage.value.clone(),
        evidence: vec![evidence(&stage.source)],
    }));
}

fn collect_correlation_claims(
    correlation: &IdentityCorrelation,
    descriptions: &mut Vec<(String, SourceSpan)>,
    responsibilities: &mut Vec<AdditiveClaim<(String, ElementId)>>,
) {
    if let Some(description) = &correlation.description {
        descriptions.push((description.value.clone(), description.source.clone()));
    }
    responsibilities.extend(
        correlation
            .responsibilities
            .iter()
            .map(responsibility_claim),
    );
}

fn responsibility_claim(claim: &Responsibility) -> AdditiveClaim<(String, ElementId)> {
    AdditiveClaim {
        value: (claim.role.clone(), claim.target_id.clone()),
        evidence: vec![evidence(&claim.source)],
    }
}

fn evidence(source: &SourceSpan) -> ClaimEvidence {
    ClaimEvidence {
        source_id: WorkspaceId(source.source_id.0.clone()),
        span: source.clone(),
    }
}

fn singular_claim(claims: Vec<(String, SourceSpan)>) -> SingularClaim {
    let mut variants: Vec<ClaimVariant> = Vec::new();
    for (value, source) in claims {
        if let Some(existing) = variants.iter_mut().find(|variant| variant.value == value) {
            existing.evidence.push(evidence(&source));
        } else {
            variants.push(ClaimVariant {
                value,
                evidence: vec![evidence(&source)],
            });
        }
    }
    SingularClaim {
        status: if variants.len() > 1 {
            ClaimState::Conflict
        } else {
            ClaimState::Agreement
        },
        variants,
    }
}

fn unique_additive<T: Eq>(claims: Vec<AdditiveClaim<T>>) -> Vec<AdditiveClaim<T>> {
    let mut unique: Vec<AdditiveClaim<T>> = Vec::new();
    for claim in claims {
        if let Some(existing) = unique
            .iter_mut()
            .find(|existing| existing.value == claim.value)
        {
            existing.evidence.extend(claim.evidence);
        } else {
            unique.push(claim);
        }
    }
    unique
}

fn invalid_index(message: &str, span: Option<SourceSpan>) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Semantic, message, span)
}

#[cfg(test)]
mod tests {
    use super::{ClaimState, correlate, reconcile};
    use crate::model::{
        ArchitectureElement, ArchitectureElementKind, ArchitectureProperty, ComposedModel,
        ElementId, IdentityCorrelation, MetadataValue, MetadataValueKind, Workspace,
        WorkspaceDefinition, WorkspaceId, WorkspaceImport,
    };
    use crate::source::{SourceFile, SourceSpan};

    fn span(source: &str) -> SourceSpan {
        SourceFile::new(source, format!("{source}.kontur"), "claim")
            .span(0, 5)
            .unwrap()
    }

    fn system(workspace: &str, name: &str, description: &str) -> ArchitectureElement {
        let declaration = span(workspace);
        ArchitectureElement {
            id: ElementId(format!("{workspace}#orders")),
            kind: ArchitectureElementKind::SoftwareSystem,
            name: name.into(),
            name_source: declaration.clone(),
            definition_id: None,
            definition_source: None,
            parent_id: None,
            properties: vec![ArchitectureProperty {
                name: "description".into(),
                values: vec![MetadataValue {
                    value: description.into(),
                    kind: MetadataValueKind::String,
                    source: declaration.clone(),
                }],
                references: Vec::new(),
                source: declaration.clone(),
            }],
            stages: Vec::new(),
            responsibilities: Vec::new(),
            source: declaration,
        }
    }

    #[test]
    fn reconciliation_retains_conflicting_claims_and_additive_evidence() {
        let consumer_id = WorkspaceId("company".into());
        let bookshop_id = WorkspaceId("bookshop".into());
        let platform_id = WorkspaceId("platform".into());
        let assertion = IdentityCorrelation {
            id: ElementId("company#orders".into()),
            consumer_workspace: consumer_id.clone(),
            members: vec![
                (ElementId("bookshop#orders".into()), span("company")),
                (ElementId("platform#orders".into()), span("company")),
            ],
            description: Some(MetadataValue {
                value: "Consumer description".into(),
                kind: MetadataValueKind::String,
                source: span("company"),
            }),
            responsibilities: Vec::new(),
            source: span("company"),
        };
        let mut model = ComposedModel {
            main_workspace: consumer_id.clone(),
            workspaces: vec![
                WorkspaceDefinition {
                    id: consumer_id.clone(),
                    name: "Company".into(),
                    namespace: None,
                    name_source: span("company"),
                    workspace: Workspace {
                        correlations: vec![assertion],
                        ..Workspace::default()
                    },
                },
                WorkspaceDefinition {
                    id: bookshop_id.clone(),
                    name: "Bookshop".into(),
                    namespace: None,
                    name_source: span("bookshop"),
                    workspace: Workspace {
                        architecture_elements: vec![system(
                            "bookshop",
                            "Order Processing",
                            "Orders in Bookshop",
                        )],
                        ..Workspace::default()
                    },
                },
                WorkspaceDefinition {
                    id: platform_id.clone(),
                    name: "Platform".into(),
                    namespace: None,
                    name_source: span("platform"),
                    workspace: Workspace {
                        architecture_elements: vec![system(
                            "platform",
                            "Orders",
                            "Platform order service",
                        )],
                        ..Workspace::default()
                    },
                },
            ],
            imports: vec![
                WorkspaceImport {
                    importer: consumer_id.clone(),
                    alias: "shop".into(),
                    target: bookshop_id,
                    source: span("company"),
                },
                WorkspaceImport {
                    importer: consumer_id,
                    alias: "platform".into(),
                    target: platform_id,
                    source: span("company"),
                },
            ],
        };

        // Distinct stages/tags are complementary facts rather than conflicts.
        for (index, stage) in ["production", "test"].into_iter().enumerate() {
            let element = &mut model.workspaces[index + 1].workspace.architecture_elements[0];
            let source_id = if index == 0 { "bookshop" } else { "platform" };
            element.stages.push(crate::model::MetadataValue {
                value: stage.into(),
                kind: MetadataValueKind::Identifier,
                source: span(source_id),
            });
            element.properties.push(ArchitectureProperty {
                name: "tags".into(),
                values: vec![MetadataValue {
                    value: if index == 0 { "commerce" } else { "platform" }.into(),
                    kind: MetadataValueKind::String,
                    source: span(source_id),
                }],
                references: Vec::new(),
                source: span(source_id),
            });
        }

        let before = model.clone();
        let index = correlate(&model).expect("valid direct-import systems correlate");
        let summary = reconcile(&model, &index).expect("conflicting claims remain data");
        let group = &summary.correlations[0];
        assert_eq!(group.name.status, ClaimState::Conflict);
        assert_eq!(
            group
                .name
                .variants
                .iter()
                .map(|claim| claim.value.as_str())
                .collect::<Vec<_>>(),
            ["Order Processing", "Orders"]
        );
        assert_eq!(group.label, "orders");
        assert_eq!(
            group
                .stages
                .iter()
                .map(|claim| claim.value.as_str())
                .collect::<Vec<_>>(),
            ["production", "test"]
        );
        assert_eq!(
            group
                .tags
                .iter()
                .map(|claim| claim.value.as_str())
                .collect::<Vec<_>>(),
            ["commerce", "platform"]
        );
        assert_eq!(group.description.status, ClaimState::Conflict);
        assert_eq!(
            group
                .description
                .variants
                .iter()
                .map(|claim| claim.value.as_str())
                .collect::<Vec<_>>(),
            [
                "Orders in Bookshop",
                "Platform order service",
                "Consumer description"
            ]
        );
        assert_eq!(model, before, "reconciliation never mutates source models");

        // Equal singular claims merge evidence; an omitted claim does not conflict.
        model.workspaces[1].workspace.architecture_elements[0]
            .properties
            .clear();
        let platform = &mut model.workspaces[2].workspace.architecture_elements[0];
        platform.name = "Order Processing".into();
        platform.properties.clear();
        let index = correlate(&model).unwrap();
        let summary = reconcile(&model, &index).unwrap();
        let group = &summary.correlations[0];
        assert_eq!(group.name.status, ClaimState::Agreement);
        assert_eq!(group.name.variants.len(), 1);
        assert_eq!(group.name.variants[0].evidence.len(), 2);
        assert_eq!(group.description.variants.len(), 1);
        assert_eq!(group.description.variants[0].value, "Consumer description");

        let mut invalid = index;
        invalid.groups[0].members.pop();
        assert!(reconcile(&model, &invalid).is_err());

        let mut incompatible = model.clone();
        incompatible.workspaces[2].workspace.architecture_elements[0].kind =
            ArchitectureElementKind::Container;
        assert!(correlate(&incompatible).is_err());

        // A second consumer gets an independent assertion over the same source systems.
        let source_claims = model.workspaces[1..]
            .iter()
            .map(|workspace| workspace.workspace.architecture_elements.clone())
            .collect::<Vec<_>>();
        let second_id = WorkspaceId("other-consumer".into());
        let mut second = model.workspaces[0].clone();
        second.id = second_id.clone();
        second.name = "Other consumer".into();
        second.workspace.correlations[0].id = ElementId("other-consumer#orders-copy".into());
        second.workspace.correlations[0].consumer_workspace = second_id.clone();
        model.workspaces.push(second);
        for alias in ["shop", "platform"] {
            let target = model
                .imports
                .iter()
                .find(|import| import.alias == alias)
                .unwrap()
                .target
                .clone();
            model.imports.push(WorkspaceImport {
                importer: second_id.clone(),
                alias: alias.into(),
                target,
                source: span("company"),
            });
        }
        let summary = reconcile(&model, &correlate(&model).unwrap()).unwrap();
        assert_eq!(summary.correlations.len(), 2);
        assert_eq!(
            summary.correlations[0].members,
            summary.correlations[1].members
        );
        assert_eq!(
            model.workspaces[1..3]
                .iter()
                .map(|workspace| workspace.workspace.architecture_elements.clone())
                .collect::<Vec<_>>(),
            source_claims
        );
    }
}
