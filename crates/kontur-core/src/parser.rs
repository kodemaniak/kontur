use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::source::{SourceFile, SourceSpan};
use pest::Parser;
use pest::error::InputLocation;
use pest::iterators::Pair;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "parser.pest"]
struct StructurizrParser;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParsedElementKind {
    Person,
    SoftwareSystem,
    Container,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdentifierRef {
    pub value: String,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedElement {
    pub id: IdentifierRef,
    pub kind: ParsedElementKind,
    pub name: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub tags: Vec<String>,
    pub parent: Option<IdentifierRef>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedRelationship {
    pub id: IdentifierRef,
    pub source: IdentifierRef,
    pub target: IdentifierRef,
    pub description: String,
    pub technology: Option<String>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedView {
    pub key: IdentifierRef,
    pub scope: IdentifierRef,
    pub includes: Vec<IdentifierRef>,
    pub layout_direction: Option<String>,
    pub span: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParsedViewKind {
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
pub struct ParsedArchitectureView {
    pub kind: ParsedViewKind,
    pub name: IdentifierRef,
    pub scope: Option<IdentifierRef>,
    pub environment: Option<IdentifierRef>,
    pub stage: Option<IdentifierRef>,
    pub includes: Vec<IdentifierRef>,
    pub include_all: bool,
    pub layout_direction: Option<String>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedResponsibility {
    pub role: String,
    pub target: IdentifierRef,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedCorrelation {
    pub id: IdentifierRef,
    pub members: Vec<IdentifierRef>,
    pub description: Option<IdentifierRef>,
    pub responsibilities: Vec<ParsedResponsibility>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedProperty {
    pub name: String,
    pub values: Vec<ParsedPropertyValue>,
    pub span: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParsedPropertyValueKind {
    String,
    Identifier,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedPropertyValue {
    pub value: String,
    pub kind: ParsedPropertyValueKind,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedExpandedElement {
    pub id: IdentifierRef,
    pub kind: ParsedExpandedElementKind,
    pub name: IdentifierRef,
    pub name_is_reference: bool,
    pub parent: Option<IdentifierRef>,
    pub properties: Vec<ParsedProperty>,
    pub stages: Vec<IdentifierRef>,
    pub responsibilities: Vec<ParsedResponsibility>,
    pub span: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParsedExpandedElementKind {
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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedExpandedRelationship {
    pub id: Option<IdentifierRef>,
    pub source: IdentifierRef,
    pub target: IdentifierRef,
    pub kind: ParsedExpandedRelationshipKind,
    pub description: Option<IdentifierRef>,
    pub properties: Vec<ParsedProperty>,
    pub scope: Option<IdentifierRef>,
    pub span: SourceSpan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParsedExpandedRelationshipKind {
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
pub struct ParsedBinding {
    pub source: IdentifierRef,
    pub stage: IdentifierRef,
    pub target: IdentifierRef,
    pub environment: IdentifierRef,
    pub evidence: Option<IdentifierRef>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedExternal {
    pub path: IdentifierRef,
    pub alias: IdentifierRef,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedWorkspace {
    pub name: String,
    pub name_source: SourceSpan,
    pub namespace: Option<IdentifierRef>,
    pub externals: Vec<ParsedExternal>,
    pub elements: Vec<ParsedElement>,
    pub relationships: Vec<ParsedRelationship>,
    pub correlations: Vec<ParsedCorrelation>,
    pub expanded_elements: Vec<ParsedExpandedElement>,
    pub expanded_relationships: Vec<ParsedExpandedRelationship>,
    pub bindings: Vec<ParsedBinding>,
    pub views: Vec<ParsedView>,
    pub architecture_views: Vec<ParsedArchitectureView>,
    pub implied_relationships_disabled: bool,
}

pub fn parse(source: &SourceFile) -> Result<ParsedWorkspace, Vec<Diagnostic>> {
    let pairs = StructurizrParser::parse(Rule::workspace, &source.text).map_err(|error| {
        let position = match error.location {
            InputLocation::Pos(position) => position,
            InputLocation::Span((start, _)) => start,
        };
        vec![parse_error(source, position)]
    })?;

    let workspace_pair = pairs.into_iter().next().expect("workspace pair");
    let mut children = workspace_pair.into_inner();
    let name_pair = children.next().expect("workspace name");
    let mut workspace = ParsedWorkspace {
        name: decode_string(name_pair.as_str()),
        name_source: source_span(
            source,
            name_pair.as_span().start(),
            name_pair.as_span().end(),
        ),
        namespace: None,
        externals: Vec::new(),
        elements: Vec::new(),
        relationships: Vec::new(),
        correlations: Vec::new(),
        expanded_elements: Vec::new(),
        expanded_relationships: Vec::new(),
        bindings: Vec::new(),
        views: Vec::new(),
        architecture_views: Vec::new(),
        implied_relationships_disabled: false,
    };
    for pair in children {
        match pair.as_rule() {
            Rule::namespace_decl => {
                let namespace_pair = pair.into_inner().next().expect("namespace string");
                let namespace = IdentifierRef {
                    value: decode_string(namespace_pair.as_str()),
                    span: source_span(
                        source,
                        namespace_pair.as_span().start(),
                        namespace_pair.as_span().end(),
                    ),
                };
                if workspace.namespace.is_some() {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::Syntax,
                        "A workspace can declare its namespace only once.",
                        Some(namespace.span),
                    )]);
                }
                if !valid_namespace(&namespace.value) {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::Syntax,
                        "A namespace must contain dot-separated identifier segments.",
                        Some(namespace.span),
                    )]);
                }
                workspace.namespace = Some(namespace);
            }
            Rule::implied_directive => {
                if workspace.implied_relationships_disabled {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::Syntax,
                        "`!impliedRelationships false` can be declared only once.",
                        Some(source_span(
                            source,
                            pair.as_span().start(),
                            pair.as_span().end(),
                        )),
                    )]);
                }
                workspace.implied_relationships_disabled = true;
            }
            Rule::external_decl => {
                let mut external = pair.clone().into_inner();
                let path_pair = external.next().expect("external path");
                let alias_pair = external.next().expect("external alias");
                let path = IdentifierRef {
                    value: decode_string(path_pair.as_str()),
                    span: source_span(
                        source,
                        path_pair.as_span().start(),
                        path_pair.as_span().end(),
                    ),
                };
                if path.value.is_empty() {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::Syntax,
                        "An external workspace path must not be empty.",
                        Some(path.span),
                    )]);
                }
                workspace.externals.push(ParsedExternal {
                    path,
                    alias: identifier(source, alias_pair),
                    span: source_span(source, pair.as_span().start(), pair.as_span().end()),
                });
            }
            Rule::model_block => {
                for item in pair.into_inner() {
                    parse_model_item(source, item, None, &mut workspace);
                }
            }
            Rule::correlations_block => {
                for declaration in pair.into_inner() {
                    workspace
                        .correlations
                        .push(parse_correlation(source, declaration));
                }
            }
            Rule::bindings_block => {
                for binding in pair.into_inner() {
                    workspace.bindings.push(parse_binding(source, binding));
                }
            }
            Rule::views_block => {
                for view in pair.into_inner() {
                    match view.as_rule() {
                        Rule::container_view => workspace.views.push(parse_view(source, view)),
                        Rule::expanded_view => workspace
                            .architecture_views
                            .push(parse_expanded_view(source, view)),
                        _ => unreachable!("view declaration rule"),
                    }
                }
            }
            _ => {}
        }
    }

    if !workspace.implied_relationships_disabled {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::UnsupportedFeature,
            "This subset requires `!impliedRelationships false` in the workspace.",
            Some(source.span(0, 0).expect("empty source span is valid")),
        )]);
    }
    workspace
        .expanded_elements
        .sort_by_key(|element| element.span.start);
    workspace
        .expanded_relationships
        .sort_by_key(|relationship| relationship.span.start);
    Ok(workspace)
}

fn parse_expanded_view(source: &SourceFile, pair: Pair<'_, Rule>) -> ParsedArchitectureView {
    let mut inner = pair.clone().into_inner();
    let kind = match inner.next().expect("view kind").as_str() {
        "landscape" => ParsedViewKind::Landscape,
        "containers" => ParsedViewKind::Containers,
        "components" => ParsedViewKind::Components,
        "apis" => ParsedViewKind::Apis,
        "ownership" => ParsedViewKind::Ownership,
        "deployment" => ParsedViewKind::Deployment,
        "platformCapabilities" => ParsedViewKind::PlatformCapabilities,
        "technicalDependencies" => ParsedViewKind::TechnicalDependencies,
        _ => unreachable!("expanded view kind"),
    };
    let name = string_ref(source, inner.next().expect("view name"));
    let mut view = ParsedArchitectureView {
        kind,
        name,
        scope: None,
        environment: None,
        stage: None,
        includes: Vec::new(),
        include_all: false,
        layout_direction: None,
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    };
    for body in inner {
        for property in body.into_inner() {
            let mut value = property.into_inner();
            let item = value.next().expect("view parameter");
            match item.as_rule() {
                Rule::expanded_scope => {
                    view.scope = Some(reference(source, item.into_inner().next().unwrap()));
                }
                Rule::expanded_environment => {
                    view.environment = Some(reference(source, item.into_inner().next().unwrap()));
                }
                Rule::expanded_stage => {
                    view.stage = Some(identifier(source, item.into_inner().next().unwrap()));
                }
                Rule::expanded_include => {
                    view.include_all |= item.as_str().contains('*');
                    view.includes
                        .extend(item.into_inner().map(|value| reference(source, value)));
                }
                Rule::expanded_layout => {
                    view.layout_direction =
                        Some(item.into_inner().next().unwrap().as_str().to_owned());
                }
                _ => unreachable!("expanded view property"),
            }
        }
    }
    view
}

fn parse_correlation(source: &SourceFile, pair: Pair<'_, Rule>) -> ParsedCorrelation {
    let mut inner = pair.clone().into_inner();
    let id = identifier(source, inner.next().expect("correlation identifier"));
    let mut correlation = ParsedCorrelation {
        id,
        members: Vec::new(),
        description: None,
        responsibilities: Vec::new(),
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    };
    for item in inner {
        match item.as_rule() {
            Rule::correlation_member => {
                correlation.members.push(reference(
                    source,
                    item.into_inner().next().expect("member reference"),
                ));
            }
            Rule::correlation_body => {
                for property in item.into_inner() {
                    let value = property
                        .into_inner()
                        .next()
                        .expect("correlation property value");
                    match value.as_rule() {
                        Rule::correlation_description => {
                            let text = value.into_inner().next().expect("description string");
                            correlation.description = Some(string_ref(source, text));
                        }
                        Rule::correlation_responsibility => {
                            let span =
                                source_span(source, value.as_span().start(), value.as_span().end());
                            let mut fields = value.into_inner();
                            let role = fields
                                .next()
                                .expect("responsibility role")
                                .as_str()
                                .to_owned();
                            let target =
                                identifier(source, fields.next().expect("responsibility target"));
                            correlation.responsibilities.push(ParsedResponsibility {
                                role,
                                target,
                                span,
                            });
                        }
                        _ => unreachable!("correlation property rule"),
                    }
                }
            }
            _ => unreachable!("correlation declaration rule"),
        }
    }
    correlation
}

fn parse_binding(source: &SourceFile, pair: Pair<'_, Rule>) -> ParsedBinding {
    let span = source_span(source, pair.as_span().start(), pair.as_span().end());
    let mut inner = pair.into_inner();
    let source_ref = reference(source, inner.next().expect("binding source"));
    let stage = identifier(source, inner.next().expect("binding stage"));
    let target = reference(source, inner.next().expect("binding capability"));
    let environment = reference(source, inner.next().expect("binding environment"));
    let evidence = inner.next().map(|value| string_ref(source, value));
    ParsedBinding {
        source: source_ref,
        stage,
        target,
        environment,
        evidence,
        span,
    }
}

fn parse_model_item(
    source: &SourceFile,
    pair: Pair<'_, Rule>,
    parent: Option<IdentifierRef>,
    workspace: &mut ParsedWorkspace,
) {
    match pair.as_rule() {
        Rule::model_item => {
            for child in pair.into_inner() {
                parse_model_item(source, child, parent.clone(), workspace);
            }
        }
        Rule::expanded_element_decl => parse_expanded_element(source, pair, parent, workspace),
        Rule::expanded_relationship => parse_expanded_relationship(source, pair, parent, workspace),
        Rule::person_decl => {
            let mut inner = pair.clone().into_inner();
            let id = identifier(source, inner.next().expect("person identifier"));
            let name = decode_string(inner.next().expect("person name").as_str());
            let description = inner.next().map(|value| decode_string(value.as_str()));
            workspace.elements.push(ParsedElement {
                id,
                kind: ParsedElementKind::Person,
                name,
                description,
                technology: None,
                tags: Vec::new(),
                parent: None,
                span: source_span(source, pair.as_span().start(), pair.as_span().end()),
            });
        }
        Rule::software_system_decl => {
            let mut inner = pair.clone().into_inner().peekable();
            let id = identifier(source, inner.next().expect("software system identifier"));
            let name = decode_string(inner.next().expect("software system name").as_str());
            let description = if inner
                .peek()
                .is_some_and(|child| child.as_rule() == Rule::quoted_string)
            {
                Some(decode_string(
                    inner.next().expect("system description").as_str(),
                ))
            } else {
                None
            };
            let system = ParsedElement {
                id: id.clone(),
                kind: ParsedElementKind::SoftwareSystem,
                name,
                description,
                technology: None,
                tags: Vec::new(),
                parent: None,
                span: source_span(source, pair.as_span().start(), pair.as_span().end()),
            };
            workspace.elements.push(system);
            for child in inner {
                parse_model_item(source, child, Some(id.clone()), workspace);
            }
        }
        Rule::container_decl => {
            let mut inner = pair.clone().into_inner();
            let id = identifier(source, inner.next().expect("container identifier"));
            let name = decode_string(inner.next().expect("container name").as_str());
            let description = inner.next().map(|value| decode_string(value.as_str()));
            let technology = inner.next().map(|value| decode_string(value.as_str()));
            let mut tags = Vec::new();
            for tag_block in inner {
                for tag_stmt in tag_block.into_inner() {
                    if tag_stmt.as_rule() == Rule::tag_stmt {
                        if let Some(tag) = tag_stmt.into_inner().next() {
                            tags.extend(
                                decode_string(tag.as_str())
                                    .split(',')
                                    .map(|tag| tag.trim().to_owned())
                                    .filter(|tag| !tag.is_empty()),
                            );
                        }
                    }
                }
            }
            workspace.elements.push(ParsedElement {
                id,
                kind: ParsedElementKind::Container,
                name,
                description,
                technology,
                tags,
                parent,
                span: source_span(source, pair.as_span().start(), pair.as_span().end()),
            });
        }
        Rule::relationship_decl => {
            let mut inner = pair.clone().into_inner();
            let id = identifier(source, inner.next().expect("relationship identifier"));
            let source_id = reference(source, inner.next().expect("relationship source"));
            let target_id = reference(source, inner.next().expect("relationship target"));
            let description =
                decode_string(inner.next().expect("relationship description").as_str());
            let technology = inner.next().map(|value| decode_string(value.as_str()));
            workspace.relationships.push(ParsedRelationship {
                id,
                source: source_id,
                target: target_id,
                description,
                technology,
                span: source_span(source, pair.as_span().start(), pair.as_span().end()),
            });
        }
        _ => {}
    }
}

fn parse_expanded_element(
    source: &SourceFile,
    pair: Pair<'_, Rule>,
    parent: Option<IdentifierRef>,
    workspace: &mut ParsedWorkspace,
) {
    let declaration = pair
        .into_inner()
        .next()
        .expect("expanded declaration variant");
    let declaration_rule = declaration.as_rule();
    let span = source_span(
        source,
        declaration.as_span().start(),
        declaration.as_span().end(),
    );
    let mut inner = declaration.into_inner();
    let (id, kind_text) = match declaration_rule {
        Rule::expanded_assignment_element => (
            identifier(source, inner.next().expect("expanded element identifier")),
            inner
                .next()
                .expect("expanded element kind")
                .as_str()
                .to_owned(),
        ),
        Rule::expanded_type_first_element => {
            let kind = inner
                .next()
                .expect("expanded element kind")
                .as_str()
                .to_owned();
            let id = identifier(source, inner.next().expect("expanded element identifier"));
            (id, kind)
        }
        _ => unreachable!("expanded declaration variant"),
    };
    let path = parent.as_ref().map_or_else(
        || id.value.clone(),
        |parent| format!("{}.{}", parent.value, id.value),
    );
    let kind = match kind_text.as_str() {
        "softwareSystem" | "system" => ParsedExpandedElementKind::SoftwareSystem,
        "organization" => ParsedExpandedElementKind::Organization,
        "team" => ParsedExpandedElementKind::Team,
        "person" => ParsedExpandedElementKind::Person,
        "actor" => ParsedExpandedElementKind::Actor,
        "platform" => ParsedExpandedElementKind::Platform,
        "container" => ParsedExpandedElementKind::Container,
        "service" => ParsedExpandedElementKind::Service,
        "datastore" => ParsedExpandedElementKind::Datastore,
        "component" => ParsedExpandedElementKind::Component,
        "api" => ParsedExpandedElementKind::Api,
        "businessProcess" => ParsedExpandedElementKind::BusinessProcess,
        "deploymentEnvironment" => ParsedExpandedElementKind::DeploymentEnvironment,
        "deploymentNode" => ParsedExpandedElementKind::DeploymentNode,
        "infrastructureNode" => ParsedExpandedElementKind::InfrastructureNode,
        "containerInstance" => ParsedExpandedElementKind::ContainerInstance,
        "softwareSystemInstance" => ParsedExpandedElementKind::SoftwareSystemInstance,
        "capability" => ParsedExpandedElementKind::Capability,
        "environment" => ParsedExpandedElementKind::Environment,
        "topic" => ParsedExpandedElementKind::Topic,
        _ => unreachable!("expanded element kind"),
    };
    let name_pair = inner
        .next()
        .expect("expanded element name")
        .into_inner()
        .next()
        .expect("expanded element name value");
    let name_is_reference = name_pair.as_rule() != Rule::quoted_string;
    let name = if !name_is_reference {
        string_ref(source, name_pair)
    } else {
        reference(source, name_pair)
    };
    let mut element = ParsedExpandedElement {
        id: id.clone(),
        kind,
        name,
        name_is_reference,
        parent: parent.clone(),
        properties: Vec::new(),
        stages: Vec::new(),
        responsibilities: Vec::new(),
        span,
    };
    for body in inner {
        for item in body.into_inner().map(|item| {
            if item.as_rule() == Rule::expanded_element_item {
                item.into_inner().next().expect("expanded element item")
            } else {
                item
            }
        }) {
            match item.as_rule() {
                Rule::expanded_element_decl => parse_expanded_element(
                    source,
                    item,
                    Some(IdentifierRef {
                        value: path.clone(),
                        span: id.span.clone(),
                    }),
                    workspace,
                ),
                Rule::expanded_relationship => parse_expanded_relationship(
                    source,
                    item,
                    Some(IdentifierRef {
                        value: path.clone(),
                        span: id.span.clone(),
                    }),
                    workspace,
                ),
                Rule::stages_decl => element
                    .stages
                    .extend(item.into_inner().map(|stage| identifier(source, stage))),
                Rule::responsibilities_block => {
                    for responsibility in item.into_inner() {
                        let span = source_span(
                            source,
                            responsibility.as_span().start(),
                            responsibility.as_span().end(),
                        );
                        let mut fields = responsibility.into_inner();
                        let role = fields
                            .next()
                            .expect("responsibility role")
                            .as_str()
                            .to_owned();
                        let target =
                            identifier(source, fields.next().expect("responsibility target"));
                        element
                            .responsibilities
                            .push(ParsedResponsibility { role, target, span });
                    }
                }
                Rule::property_stmt => element.properties.push(parse_property(source, item)),
                _ => unreachable!("expanded element item"),
            }
        }
    }
    workspace.expanded_elements.push(element);
}

fn parse_expanded_relationship(
    source: &SourceFile,
    pair: Pair<'_, Rule>,
    scope: Option<IdentifierRef>,
    workspace: &mut ParsedWorkspace,
) {
    let span = source_span(source, pair.as_span().start(), pair.as_span().end());
    let mut inner = pair.clone().into_inner().peekable();
    let mut id = None;
    if inner
        .peek()
        .is_some_and(|item| item.as_rule() == Rule::identifier)
    {
        id = Some(identifier(
            source,
            inner.next().expect("relationship identifier"),
        ));
    }
    let source_ref = reference(source, inner.next().expect("relationship source"));
    let kind = match inner.next().expect("relationship kind").as_str() {
        "partOf" => ParsedExpandedRelationshipKind::PartOf,
        "developedBy" => ParsedExpandedRelationshipKind::DevelopedBy,
        "operatedBy" => ParsedExpandedRelationshipKind::OperatedBy,
        "providedBy" => ParsedExpandedRelationshipKind::ProvidedBy,
        "customer" => ParsedExpandedRelationshipKind::Customer,
        "basedOn" => ParsedExpandedRelationshipKind::BasedOn,
        "supportedBy" => ParsedExpandedRelationshipKind::SupportedBy,
        "provides" => ParsedExpandedRelationshipKind::Provides,
        "consumes" => ParsedExpandedRelationshipKind::Consumes,
        "publishes" => ParsedExpandedRelationshipKind::Publishes,
        "subscribes" => ParsedExpandedRelationshipKind::Subscribes,
        "dependsOn" => ParsedExpandedRelationshipKind::DependsOn,
        "usesCapability" => ParsedExpandedRelationshipKind::UsesCapability,
        "runsIn" => ParsedExpandedRelationshipKind::RunsIn,
        "->" => ParsedExpandedRelationshipKind::Flow,
        _ => unreachable!("expanded relationship kind"),
    };
    let target = reference(source, inner.next().expect("relationship target"));
    let mut description = None;
    let mut properties = Vec::new();
    for item in inner {
        match item.as_rule() {
            Rule::quoted_string => description = Some(string_ref(source, item)),
            Rule::relationship_body => {
                properties.extend(
                    item.into_inner()
                        .map(|property| parse_property(source, property)),
                );
            }
            _ => unreachable!("expanded relationship item"),
        }
    }
    workspace
        .expanded_relationships
        .push(ParsedExpandedRelationship {
            id,
            source: source_ref,
            target,
            kind,
            description,
            properties,
            scope,
            span,
        });
}

fn parse_property(source: &SourceFile, pair: Pair<'_, Rule>) -> ParsedProperty {
    let span = source_span(source, pair.as_span().start(), pair.as_span().end());
    let mut inner = pair.into_inner();
    let first = inner.next().expect("property name");
    let (name, values) = if first.as_rule() == Rule::contract_property {
        (
            "contract".to_owned(),
            first.into_inner().collect::<Vec<_>>(),
        )
    } else {
        (first.as_str().to_owned(), inner.collect::<Vec<_>>())
    };
    let values = values
        .into_iter()
        .map(|value| {
            let value = value.into_inner().next().expect("property value");
            let (value, kind, span) = if value.as_rule() == Rule::quoted_string {
                let reference = string_ref(source, value);
                (
                    reference.value,
                    ParsedPropertyValueKind::String,
                    reference.span,
                )
            } else {
                let reference = reference(source, value);
                (
                    reference.value,
                    ParsedPropertyValueKind::Identifier,
                    reference.span,
                )
            };
            ParsedPropertyValue { value, kind, span }
        })
        .collect();
    ParsedProperty { name, values, span }
}

fn parse_view(source: &SourceFile, pair: Pair<'_, Rule>) -> ParsedView {
    let mut inner = pair.clone().into_inner();
    let scope = reference(source, inner.next().expect("view scope"));
    let key = string_ref(source, inner.next().expect("view key"));
    let mut includes = Vec::new();
    let mut layout_direction = None;
    for item in inner {
        if item.as_rule() == Rule::view_item {
            for child in item.into_inner() {
                match child.as_rule() {
                    Rule::include_stmt => {
                        includes.extend(child.into_inner().map(|id| reference(source, id)))
                    }
                    Rule::auto_layout => layout_direction = Some("lr".into()),
                    _ => {}
                }
            }
        }
    }
    ParsedView {
        key,
        scope,
        includes,
        layout_direction,
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    }
}

fn identifier(source: &SourceFile, pair: Pair<'_, Rule>) -> IdentifierRef {
    IdentifierRef {
        value: pair.as_str().to_owned(),
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    }
}

fn reference(source: &SourceFile, pair: Pair<'_, Rule>) -> IdentifierRef {
    IdentifierRef {
        value: pair.as_str().to_owned(),
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    }
}

fn valid_namespace(namespace: &str) -> bool {
    !namespace.is_empty()
        && namespace.split('.').all(|segment| {
            let mut chars = segment.chars();
            chars
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
                && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
        })
}

fn string_ref(source: &SourceFile, pair: Pair<'_, Rule>) -> IdentifierRef {
    IdentifierRef {
        value: decode_string(pair.as_str()),
        span: source_span(source, pair.as_span().start(), pair.as_span().end()),
    }
}

fn source_span(source: &SourceFile, start: usize, end: usize) -> SourceSpan {
    source
        .span(start, end)
        .expect("Pest spans are UTF-8 boundaries within the source")
}

fn decode_string(raw: &str) -> String {
    let mut output = String::with_capacity(raw.len().saturating_sub(2));
    let mut chars = raw[1..raw.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(escaped) = chars.next() {
                output.push(escaped);
            }
        } else {
            output.push(ch);
        }
    }
    output
}

fn parse_error(source: &SourceFile, position: usize) -> Diagnostic {
    let position = position.min(source.text.len());
    let line_start = source.text[..position]
        .rfind(['\n', '\r'])
        .map_or(0, |index| index + 1);
    let line_end = source.text[position..]
        .find(['\n', '\r'])
        .map_or(source.text.len(), |relative| position + relative);
    let line = &source.text[line_start..line_end];
    let trimmed = line.trim_start();
    let unsupported = [
        "!include",
        "!script",
        "!identifiers hierarchical",
        "!impliedRelationships true",
        "include *",
        "include \"",
        "exclude",
        "styles",
        "systemContext",
        "systemLandscape",
        "dynamic",
    ]
    .iter()
    .any(|feature| line.contains(feature))
        || trimmed.starts_with('!')
        || ["person \"", "softwareSystem \"", "container \""]
            .iter()
            .any(|feature| trimmed.starts_with(feature))
        || (trimmed.starts_with("include ")
            && trimmed.split_whitespace().any(|token| {
                token.contains('*')
                    || token.contains('.')
                    || token.contains("==")
                    || token.contains("!=")
            }))
        || (line.contains("autoLayout") && !line.contains("autoLayout lr"));
    let code = if unsupported {
        DiagnosticCode::UnsupportedFeature
    } else {
        DiagnosticCode::Syntax
    };
    let message = if unsupported {
        format!(
            "Unsupported Structurizr DSL construct: `{}`.",
            trimmed.trim()
        )
    } else if source.text[position..].starts_with("/*")
        || (source.text.contains("/*") && !source.text.contains("*/"))
    {
        "Unclosed block comment.".to_owned()
    } else if has_unclosed_string(&source.text) {
        "Unclosed quoted string.".to_owned()
    } else {
        "Unexpected or incomplete syntax in the supported Structurizr DSL subset.".to_owned()
    };
    let end = source.text[position..]
        .chars()
        .next()
        .map_or(position, |ch| position + ch.len_utf8());
    Diagnostic::error(code, message, Some(source_span(source, position, end)))
}

fn has_unclosed_string(text: &str) -> bool {
    let mut quoted = false;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut chars = text.char_indices().peekable();
    while let Some((_, ch)) = chars.next() {
        let next = chars.peek().map(|(_, ch)| *ch);
        if line_comment {
            if ch == '\n' {
                line_comment = false;
            }
            continue;
        }
        if block_comment {
            if ch == '*' && next == Some('/') {
                chars.next();
                block_comment = false;
            }
            continue;
        }
        if quoted {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        if ch == '/' && next == Some('/') {
            chars.next();
            line_comment = true;
        } else if ch == '/' && next == Some('*') {
            chars.next();
            block_comment = true;
        } else if ch == '"' {
            quoted = true;
        }
    }
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_orders_payments_fixture_with_spans() {
        let source = SourceFile::new(
            "orders-payments",
            "workspace.dsl",
            include_str!("../../../examples/orders-payments/workspace.dsl"),
        );
        let parsed = parse(&source).expect("valid DSL subset");
        assert_eq!(parsed.elements.len(), 10);
        assert_eq!(parsed.relationships.len(), 9);
        assert_eq!(parsed.views.len(), 1);
        assert!(parsed.implied_relationships_disabled);
        assert_eq!(parsed.views[0].includes.len(), 7);
        assert!(
            parsed
                .elements
                .iter()
                .all(|element| source.slice(&element.span).is_ok())
        );
    }

    #[test]
    fn migration_examples_parse_as_complete_source_located_workspaces() {
        for (name, text) in [
            (
                "bookshop",
                include_str!("../../../examples/migration/bookshop.kontur"),
            ),
            (
                "platform",
                include_str!("../../../examples/migration/platform.kontur"),
            ),
            (
                "company",
                include_str!("../../../examples/migration/company.kontur"),
            ),
        ] {
            let source = SourceFile::new(name, format!("{name}.kontur"), text);
            let parsed = parse(&source).unwrap_or_else(|diagnostics| {
                panic!("migration fixture {name} must parse completely: {diagnostics:?}")
            });
            assert!(
                !parsed.elements.is_empty() || !parsed.expanded_elements.is_empty(),
                "{name} declarations"
            );
            assert!(
                !parsed.views.is_empty() || !parsed.architecture_views.is_empty(),
                "{name} views"
            );
            assert!(
                parsed
                    .elements
                    .iter()
                    .all(|element| source.slice(&element.span).is_ok()),
                "{name} element source spans"
            );
            assert!(
                parsed
                    .relationships
                    .iter()
                    .all(|relationship| source.slice(&relationship.span).is_ok()),
                "{name} relationship source spans"
            );
            assert!(
                parsed
                    .expanded_elements
                    .iter()
                    .all(|element| source.slice(&element.span).is_ok()),
                "{name} expanded element source spans"
            );
            assert!(
                parsed
                    .architecture_views
                    .iter()
                    .all(|view| source.slice(&view.span).is_ok()),
                "{name} architecture view source spans"
            );
            assert!(
                parsed.expanded_elements.iter().all(|element| {
                    element.properties.iter().all(|property| {
                        source.slice(&property.span).is_ok()
                            && property
                                .values
                                .iter()
                                .all(|value| source.slice(&value.span).is_ok())
                    }) && element
                        .stages
                        .iter()
                        .all(|stage| source.slice(&stage.span).is_ok())
                        && element.responsibilities.iter().all(|claim| {
                            source.slice(&claim.span).is_ok()
                                && source.slice(&claim.target.span).is_ok()
                        })
                }),
                "{name} expanded property source spans"
            );
            assert!(
                parsed.expanded_relationships.iter().all(|relationship| {
                    source.slice(&relationship.source.span).is_ok()
                        && source.slice(&relationship.target.span).is_ok()
                        && relationship.properties.iter().all(|property| {
                            source.slice(&property.span).is_ok()
                                && property
                                    .values
                                    .iter()
                                    .all(|value| source.slice(&value.span).is_ok())
                        })
                }),
                "{name} expanded relationship source spans"
            );
            assert!(
                parsed.bindings.iter().all(|binding| {
                    source.slice(&binding.source.span).is_ok()
                        && source.slice(&binding.stage.span).is_ok()
                        && source.slice(&binding.target.span).is_ok()
                        && source.slice(&binding.environment.span).is_ok()
                }),
                "{name} binding source spans"
            );
            if name == "bookshop" {
                assert_eq!(parsed.architecture_views.len(), 8);
                assert_eq!(parsed.bindings.len(), 3);
                let deployment = parsed
                    .architecture_views
                    .iter()
                    .find(|view| view.kind == ParsedViewKind::Deployment)
                    .unwrap();
                assert_eq!(deployment.environment.as_ref().unwrap().value, "production");
                assert_eq!(deployment.stage.as_ref().unwrap().value, "prod");
                assert_eq!(deployment.scope.as_ref().unwrap().value, "shop");
                assert!(
                    parsed
                        .architecture_views
                        .iter()
                        .any(|view| { view.kind == ParsedViewKind::Landscape && view.include_all })
                );
                assert!(
                    parsed
                        .expanded_elements
                        .iter()
                        .any(|element| element.kind == ParsedExpandedElementKind::DeploymentNode)
                );
                assert!(parsed.expanded_relationships.iter().any(
                    |relationship| relationship.kind == ParsedExpandedRelationshipKind::RunsIn
                ));
            }
            if name == "company" {
                assert_eq!(parsed.correlations.len(), 1);
                assert_eq!(parsed.correlations[0].members.len(), 2);
                assert_eq!(parsed.correlations[0].members[0].value, "shop.shop");
            }
        }
    }

    #[test]
    fn parses_workspace_namespace_and_external_aliases_before_model() {
        let source = SourceFile::new(
            "company",
            "company.kontur",
            r#"workspace "Company" {
    namespace "acme.company"
    !external "../bookshop.kontur" as bs
    !external "../platform.kontur" as pf
    !impliedRelationships false
    model {
        customer = person "Customer"
        order = customer -> bs.orders "Places order"
    }

    views {
        container bs.shop "main" {
            include customer bs.orders pf.database
        }
    }
}"#,
        );

        let parsed = parse(&source).expect("workspace metadata and qualified references parse");
        assert_eq!(parsed.name, "Company");
        assert_eq!(parsed.namespace.as_ref().unwrap().value, "acme.company");
        assert_eq!(parsed.externals.len(), 2);
        assert_eq!(parsed.externals[0].alias.value, "bs");
        assert_eq!(parsed.externals[0].path.value, "../bookshop.kontur");
        assert_eq!(
            source.slice(&parsed.externals[0].path.span).unwrap(),
            r#""../bookshop.kontur""#
        );
        assert_eq!(parsed.relationships[0].target.value, "bs.orders");
        assert_eq!(parsed.views[0].scope.value, "bs.shop");
        assert_eq!(parsed.views[0].includes[1].value, "bs.orders");
    }

    #[test]
    fn parses_consumer_correlation_assertions_without_resolving_members() {
        let text = r#"workspace "Company" {
    !impliedRelationships false
    model { user = person "User" }
    correlations {
        orders = sameSystem shop.orders, billing.orders {
            description "Shared order processing"
            businessOwner user
        }
    }

    views { container system "legacy" { include user } }
}"#;
        let source = SourceFile::new("company", "company.kontur", text);
        let parsed = parse(&source).expect("correlation syntax is owned by the parser");
        let [correlation] = parsed.correlations.as_slice() else {
            panic!("expected one correlation assertion");
        };
        assert_eq!(correlation.id.value, "orders");
        assert_eq!(
            correlation
                .members
                .iter()
                .map(|member| member.value.as_str())
                .collect::<Vec<_>>(),
            ["shop.orders", "billing.orders"]
        );
        assert_eq!(
            correlation.description.as_ref().unwrap().value,
            "Shared order processing"
        );
        assert_eq!(correlation.responsibilities[0].role, "businessOwner");
        assert_eq!(
            source.slice(&correlation.members[0].span).unwrap(),
            "shop.orders"
        );
        assert_eq!(
            source
                .slice(&correlation.responsibilities[0].target.span)
                .unwrap(),
            "user"
        );
    }

    #[test]
    fn parses_expanded_platform_element_and_view() {
        let source = SourceFile::new(
            "platform",
            "platform.kontur",
            r#"workspace "Platform" {
    !impliedRelationships false
    model { core = platform "Core" { capability messaging "Messages" } }
    views { platformCapabilities "Capabilities" { scope core stage prod autoLayout lr } }
}"#,
        );
        let parsed = parse(&source).unwrap();
        assert_eq!(parsed.expanded_elements[0].id.value, "core");
        assert_eq!(
            parsed.expanded_elements[0].kind,
            ParsedExpandedElementKind::Platform
        );
        assert_eq!(
            parsed.architecture_views[0].kind,
            ParsedViewKind::PlatformCapabilities
        );
    }

    #[test]
    fn malformed_workspace_composition_syntax_fails_at_its_location() {
        let valid_tail = r#"!impliedRelationships false
model { p = person "P" system = softwareSystem "S" { app = container "App" } }
views { container system "v" { include p app } }"#;
        let cases = [
            (
                "invalid namespace",
                format!("namespace \"acme..books\"\n{valid_tail}"),
                DiagnosticCode::Syntax,
            ),
            (
                "duplicate namespace",
                format!("namespace \"one\"\nnamespace \"two\"\n{valid_tail}"),
                DiagnosticCode::Syntax,
            ),
            (
                "missing alias",
                format!("!external \"bookshop.kontur\"\n{valid_tail}"),
                DiagnosticCode::UnsupportedFeature,
            ),
            (
                "three reference segments",
                format!("!external \"bookshop.kontur\" as bs\n{valid_tail}").replace(
                    "include p app",
                    "include p bs.shop.orders",
                ),
                DiagnosticCode::Syntax,
            ),
            (
                "qualified declaration",
                "!impliedRelationships false\nmodel { bs.orders = person \"P\" }\nviews { container x \"v\" {} }".to_owned(),
                DiagnosticCode::Syntax,
            ),
            (
                "misplaced import",
                "!impliedRelationships false\nmodel {\n    !external \"bookshop.kontur\" as bs\n}\nviews { container x \"v\" {} }".to_owned(),
                DiagnosticCode::UnsupportedFeature,
            ),
            (
                "unsupported include",
                "!include \"other.kontur\"".to_owned(),
                DiagnosticCode::UnsupportedFeature,
            ),
        ];

        for (name, body, expected) in cases {
            let source = SourceFile::new(
                name,
                format!("{name}.kontur"),
                format!("workspace \"Test\" {{\n{body}\n}}"),
            );
            let errors = parse(&source).expect_err(name);
            assert_eq!(errors[0].code, expected, "{name}: {errors:?}");
            assert!(errors[0].span.is_some(), "{name}: {errors:?}");
        }
    }

    #[test]
    fn preserves_forward_references_and_parallel_relationship_ids() {
        let source = SourceFile::new(
            "forward",
            "forward.dsl",
            r#"
workspace "Test" {
    !impliedRelationships false
    model {
        first_link = source -> target "first"
        second_link = source -> target "second"
        source = person "autoLayout → { source }"
        target = softwareSystem "Target" {
            app = container "Application"
        }
    }
    views {
        container target "test" {
            include source app
        }
    }
}
"#,
        );
        let parsed = parse(&source).expect("forward references are syntax, not resolution");
        assert_eq!(parsed.relationships[0].source.value, "source");
        assert_eq!(parsed.relationships[0].target.value, "target");
        assert_ne!(
            parsed.relationships[0].id.value,
            parsed.relationships[1].id.value
        );
        assert_eq!(source.slice(&parsed.elements[0].id.span).unwrap(), "source");
    }

    #[test]
    fn accepts_crlf_comments_and_escaped_quotes() {
        let dsl = "workspace \"Test\" {\r\n    !impliedRelationships false\r\n    model {\r\n        // comment with -> and { ignored\r\n        user = person \"Op\\\"s\" \"ø\"\r\n        app = softwareSystem \"App\" {\r\n            ui = container \"UI\"\r\n        }\r\n    }\r\n    views {\r\n        container app \"view\" {\r\n            include user ui\r\n        }\r\n    }\r\n}\r\n";
        let parsed = parse(&SourceFile::new("crlf", "crlf.dsl", dsl)).expect("CRLF input");
        assert_eq!(parsed.elements[0].name, "Op\"s");
        assert_eq!(parsed.elements[0].description.as_deref(), Some("ø"));
    }

    #[test]
    fn keyword_prefixes_remain_identifiers_and_strings() {
        let source = SourceFile::new(
            "prefixes",
            "prefixes.dsl",
            r#"workspace "Keyword names" {
    !impliedRelationships false
    model {
        person_id = person "person"
        softwareSystem_id = softwareSystem "softwareSystem" {
            container_id = container "container"
        }
    }
    views {
        container softwareSystem_id "view" {
            include person_id container_id
        }
    }
}"#,
        );
        let parsed = parse(&source).expect("keyword prefixes are ordinary identifiers");
        assert_eq!(parsed.elements[0].id.value, "person_id");
        assert_eq!(parsed.elements[1].id.value, "softwareSystem_id");
        assert_eq!(parsed.views[0].includes.len(), 2);
    }

    #[test]
    fn known_unsupported_features_have_their_own_category() {
        for dsl in [
            "workspace \"x\" { !include \"other.dsl\" }",
            "workspace \"x\" {\n    !unsupportedDirective\n    model {}\n    views { container x \"v\" {} }\n}",
            "workspace \"x\" { !impliedRelationships false model { p = person \"P\" s = softwareSystem \"S\" {} } views { container s \"v\" { include * } } }",
            "workspace \"x\" { !impliedRelationships false model { s = softwareSystem \"S\" {} } views { systemContext s \"v\" { include * } } }",
            "workspace \"x\" {\n!impliedRelationships false\nmodel {\np = person \"P\"\ns = softwareSystem \"S\" {}\n}\nviews {\ncontainer s \"v\" {\ninclude \"element.tag==Database\"\n}\n}\n}",
            "workspace \"x\" {\n!impliedRelationships false\nmodel {\nperson \"anonymous\"\n}\nviews { container x \"v\" {} }\n}",
        ] {
            let errors =
                parse(&SourceFile::new("unsupported", "unsupported.dsl", dsl)).unwrap_err();
            assert_eq!(errors[0].code, DiagnosticCode::UnsupportedFeature, "{dsl}");
            assert!(errors[0].span.is_some());
        }
    }

    #[test]
    fn requires_explicitly_disabled_implied_relationships() {
        let source = SourceFile::new(
            "implied",
            "implied.dsl",
            r#"workspace "x" {
model { p = person "P" }
views { container p "v" { include p } }
}"#,
        );
        let errors = parse(&source).unwrap_err();
        assert_eq!(errors[0].code, DiagnosticCode::UnsupportedFeature);
        assert!(errors[0].message.contains("!impliedRelationships false"));
    }

    #[test]
    fn rejects_trailing_tokens_and_truncated_strings_without_panicking() {
        for dsl in [
            "workspace \"x\" { !impliedRelationships false model { p = person \"P\" } views { container p \"v\" { include p } } } trailing",
            "workspace \"x\" { !impliedRelationships false model { p = person \"unfinished } views { container p \"v\" { include p } } }",
            "workspace \"x\" { /* unfinished",
        ] {
            let errors = parse(&SourceFile::new("broken", "broken.dsl", dsl)).unwrap_err();
            assert_eq!(errors[0].code, DiagnosticCode::Syntax);
            assert!(errors[0].span.is_some());
        }
    }
}
