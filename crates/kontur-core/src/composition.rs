use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use crate::parser::{ParsedExternal, ParsedWorkspace};
use crate::source::{SourceId, SourceSpan};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedSource {
    pub source_id: SourceId,
    pub workspace: ParsedWorkspace,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceImport {
    pub importer: SourceId,
    pub declaration: ParsedExternal,
    pub target: SourceId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedComposition {
    pub entry: SourceId,
    pub units: Vec<ParsedSource>,
    pub imports: Vec<SourceImport>,
}

pub fn assemble(
    entry: SourceId,
    units: Vec<ParsedSource>,
    imports: Vec<SourceImport>,
) -> Result<ParsedComposition, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let mut by_id = HashMap::new();
    for (index, unit) in units.iter().enumerate() {
        if by_id.insert(unit.source_id.clone(), index).is_some() {
            errors.push(composition_error(
                "A source unit was supplied more than once.",
                Some(unit.workspace.name_source.clone()),
            ));
        }
        if unit.source_id.0.is_empty() || unit.source_id.0.contains('#') {
            errors.push(composition_error(
                "A source identity must be nonempty and cannot contain `#`.",
                Some(unit.workspace.name_source.clone()),
            ));
        }
    }
    let Some(&entry_index) = by_id.get(&entry) else {
        errors.push(composition_error("The entry source is missing.", None));
        sort_diagnostics(&mut errors);
        return Err(errors);
    };

    let mut edges = HashMap::new();
    for import in &imports {
        let Some(&importer_index) = by_id.get(&import.importer) else {
            errors.push(composition_error(
                "An import refers to a missing importing source.",
                Some(import.declaration.span.clone()),
            ));
            continue;
        };
        if !by_id.contains_key(&import.target) {
            errors.push(composition_error(
                "An imported source was not supplied.",
                Some(import.declaration.span.clone()),
            ));
        }
        let key = (import.importer.clone(), import.declaration.span.start);
        if edges.insert(key, import).is_some() {
            errors.push(composition_error(
                "An external declaration has more than one target binding.",
                Some(import.declaration.span.clone()),
            ));
        }
        let workspace = &units[importer_index].workspace;
        if !workspace
            .externals
            .iter()
            .any(|decl| decl == &import.declaration)
        {
            errors.push(composition_error(
                "An import edge does not match an external declaration.",
                Some(import.declaration.span.clone()),
            ));
        }
    }

    for unit in &units {
        let mut aliases = HashMap::<&str, &SourceSpan>::new();
        let mut declaration_ids = HashMap::<&str, &SourceSpan>::new();
        for id in unit
            .workspace
            .elements
            .iter()
            .map(|element| &element.id)
            .chain(
                unit.workspace
                    .relationships
                    .iter()
                    .map(|relation| &relation.id),
            )
        {
            declaration_ids.insert(&id.value, &id.span);
        }
        for external in &unit.workspace.externals {
            if let Some(first) = aliases.get(external.alias.value.as_str()) {
                errors.push(
                    composition_error(
                        format!(
                            "Import alias `{}` is declared more than once.",
                            external.alias.value
                        ),
                        Some(external.alias.span.clone()),
                    )
                    .with_related("First alias declaration is here.", (*first).clone()),
                );
            } else {
                aliases.insert(&external.alias.value, &external.alias.span);
            }
            if let Some(declaration) = declaration_ids.get(external.alias.value.as_str()) {
                errors.push(
                    composition_error(
                        format!(
                            "Import alias `{}` conflicts with a local declaration.",
                            external.alias.value
                        ),
                        Some(external.alias.span.clone()),
                    )
                    .with_related(
                        "Conflicting local declaration is here.",
                        (*declaration).clone(),
                    ),
                );
            }
            let key = (unit.source_id.clone(), external.span.start);
            if !edges.contains_key(&key) {
                errors.push(composition_error(
                    format!(
                        "No source was supplied for external alias `{}`.",
                        external.alias.value
                    ),
                    Some(external.span.clone()),
                ));
            }
        }
    }

    if !errors.is_empty() {
        sort_diagnostics(&mut errors);
        return Err(errors);
    }

    let mut ordered_units = Vec::with_capacity(units.len());
    let mut ordered_imports = Vec::with_capacity(imports.len());
    let mut completed = HashSet::new();
    let mut active = HashMap::<SourceId, usize>::new();
    let mut active_edges: Vec<&SourceImport> = Vec::new();
    let mut stack = vec![Frame {
        source: entry.clone(),
        next_external: 0,
    }];
    active.insert(entry.clone(), 0);
    ordered_units.push(entry_index);
    let mut cycles = Vec::new();

    while let Some(frame) = stack.last_mut() {
        let unit_index = by_id[&frame.source];
        let externals = &units[unit_index].workspace.externals;
        if frame.next_external == externals.len() {
            let finished = stack.pop().expect("nonempty DFS stack");
            active.remove(&finished.source);
            completed.insert(finished.source);
            if !active_edges.is_empty() && active_edges.len() >= stack.len() {
                active_edges.pop();
            }
            continue;
        }

        let external = &externals[frame.next_external];
        frame.next_external += 1;
        let edge = edges[&(frame.source.clone(), external.span.start)];
        ordered_imports.push(edge.clone());
        if let Some(&cycle_start) = active.get(&edge.target) {
            let mut diagnostic = composition_error(
                "External workspace imports form a cycle.",
                Some(edge.declaration.span.clone()),
            );
            for cycle_edge in active_edges.iter().skip(cycle_start) {
                diagnostic = diagnostic.with_related(
                    "Cycle includes this external declaration.",
                    cycle_edge.declaration.span.clone(),
                );
            }
            cycles.push(diagnostic);
        } else if !completed.contains(&edge.target) {
            let target_index = by_id[&edge.target];
            active.insert(edge.target.clone(), stack.len());
            active_edges.push(edge);
            ordered_units.push(target_index);
            stack.push(Frame {
                source: units[target_index].source_id.clone(),
                next_external: 0,
            });
        }
    }

    if ordered_units.len() != units.len() {
        for unit in &units {
            if !ordered_units.contains(&by_id[&unit.source_id]) {
                cycles.push(composition_error(
                    "A supplied source is not reachable from the entry workspace.",
                    Some(unit.workspace.name_source.clone()),
                ));
            }
        }
    }
    if !cycles.is_empty() {
        sort_diagnostics(&mut cycles);
        return Err(cycles);
    }

    Ok(ParsedComposition {
        entry,
        units: ordered_units
            .into_iter()
            .map(|index| units[index].clone())
            .collect(),
        imports: ordered_imports,
    })
}

struct Frame {
    source: SourceId,
    next_external: usize,
}

fn composition_error(message: impl Into<String>, span: Option<SourceSpan>) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Composition, message, span)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{IdentifierRef, ParsedExternal, ParsedWorkspace};
    use crate::source::SourceFile;

    #[test]
    fn assembly_orders_direct_and_diamond_dependencies_from_the_entry() {
        let composition = assemble(source_id("main"), diamond_units(), diamond_imports())
            .expect("valid diamond composition");
        assert_eq!(
            composition
                .units
                .iter()
                .map(|unit| unit.source_id.0.as_str())
                .collect::<Vec<_>>(),
            ["main", "left", "shared", "right"]
        );
        assert_eq!(composition.imports.len(), 4);
        assert_eq!(
            composition.imports[1].declaration.span.source_id,
            source_id("left")
        );
    }

    #[test]
    fn assembly_order_does_not_depend_on_unit_or_edge_input_order() {
        let expected = assemble(source_id("main"), diamond_units(), diamond_imports()).unwrap();
        let mut units = diamond_units();
        units.reverse();
        let mut imports = diamond_imports();
        imports.reverse();
        assert_eq!(
            assemble(source_id("main"), units, imports).unwrap(),
            expected
        );
    }

    #[test]
    fn assembly_rejects_cycles_missing_edges_targets_and_unreachable_units() {
        let mut units = diamond_units();
        let cycle = vec![edge("main", "left", "l"), edge("left", "main", "m")];
        units[0].workspace.externals = vec![external("main", "l")];
        units[1].workspace.externals = vec![external("left", "m")];
        let errors = assemble(source_id("main"), units[..2].to_vec(), cycle).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.code == DiagnosticCode::Composition)
        );
        assert!(
            errors.iter().any(|error| !error.related.is_empty()),
            "{errors:?}"
        );

        let units = diamond_units();
        let missing_edge = assemble(
            source_id("main"),
            units.clone(),
            vec![edge("main", "left", "l")],
        )
        .unwrap_err();
        assert!(
            missing_edge
                .iter()
                .any(|error| error.message.contains("No source"))
        );

        let mut units = diamond_units();
        units[0].workspace.externals = vec![external("main", "r")];
        let mismatched = assemble(
            source_id("main"),
            units.clone(),
            vec![edge("main", "left", "l")],
        )
        .unwrap_err();
        assert!(
            mismatched
                .iter()
                .any(|error| error.message.contains("does not match"))
        );

        for unit in &mut units {
            unit.workspace.externals.clear();
        }
        let missing_target = assemble(
            source_id("main"),
            units.clone(),
            vec![edge("main", "absent", "l")],
        )
        .unwrap_err();
        assert!(
            missing_target
                .iter()
                .any(|error| error.message.contains("not supplied"))
        );

        let unreachable = assemble(source_id("main"), units, Vec::new()).unwrap_err();
        assert!(
            unreachable
                .iter()
                .any(|error| error.message.contains("not reachable"))
        );
        assert!(assemble(source_id("absent"), diamond_units(), Vec::new()).is_err());

        let mut units = diamond_units();
        units.truncate(3);
        units[0].workspace.externals = vec![external("main", "l")];
        units[1].workspace.externals = vec![external("left", "s")];
        units[2].workspace.externals = vec![external("right", "m")];
        let indirect_cycle = vec![
            edge("main", "left", "l"),
            edge("left", "right", "s"),
            edge("right", "main", "m"),
        ];
        let errors = assemble(source_id("main"), units, indirect_cycle).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| { error.message.contains("cycle") && !error.related.is_empty() })
        );
    }

    #[test]
    fn assembly_rejects_alias_conflicts_with_related_sources() {
        let mut units = diamond_units();
        units[0].workspace.externals = vec![external("main", "l"), external("main", "l")];
        let imports = vec![edge("main", "left", "l"), edge("main", "right", "l")];
        let errors = assemble(source_id("main"), units, imports).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("more than once"))
        );

        let mut units = diamond_units();
        let source = SourceFile::new("main", "main.kontur", "l");
        units[0]
            .workspace
            .elements
            .push(crate::parser::ParsedElement {
                id: IdentifierRef {
                    value: "l".into(),
                    span: source.span(0, 1).unwrap(),
                },
                kind: crate::parser::ParsedElementKind::Person,
                name: "Local".into(),
                description: None,
                technology: None,
                tags: Vec::new(),
                parent: None,
                span: source.span(0, 1).unwrap(),
            });
        let errors = assemble(source_id("main"), units, diamond_imports()).unwrap_err();
        assert!(errors.iter().any(|error| {
            error.message.contains("conflicts with a local declaration")
                && !error.related.is_empty()
        }));
    }

    #[test]
    fn assembly_accepts_repeated_and_missing_namespaces_for_distinct_sources() {
        let mut units = diamond_units();
        units[2].workspace.namespace = units[1].workspace.namespace.clone();
        units[3].workspace.namespace = None;
        assert!(assemble(source_id("main"), units, diamond_imports()).is_ok());
    }

    #[test]
    fn assembly_rejects_empty_unsafe_and_duplicate_source_keys() {
        for invalid in ["", "bad#key"] {
            let mut units = diamond_units();
            units[1].source_id = source_id(invalid);
            let errors = assemble(source_id("main"), units, diamond_imports()).unwrap_err();
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("source identity"))
            );
        }

        let mut units = diamond_units();
        units[1].source_id = units[0].source_id.clone();
        let errors = assemble(source_id("main"), units, diamond_imports()).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("supplied more than once"))
        );
    }

    fn source_id(id: &str) -> SourceId {
        SourceId(id.into())
    }

    fn diamond_units() -> Vec<ParsedSource> {
        [
            ("main", &["l", "r"][..]),
            ("left", &["s"][..]),
            ("right", &["s"][..]),
            ("shared", &[][..]),
        ]
        .into_iter()
        .map(|(id, aliases)| ParsedSource {
            source_id: source_id(id),
            workspace: workspace(id, aliases),
        })
        .collect()
    }

    fn workspace(namespace: &str, aliases: &[&str]) -> ParsedWorkspace {
        let source = SourceFile::new(namespace, format!("{namespace}.kontur"), "");
        ParsedWorkspace {
            name: namespace.into(),
            name_source: source.span(0, 0).unwrap(),
            namespace: Some(IdentifierRef {
                value: format!("acme.{namespace}"),
                span: source.span(0, 0).unwrap(),
            }),
            externals: aliases
                .iter()
                .map(|alias| external(namespace, alias))
                .collect(),
            elements: Vec::new(),
            relationships: Vec::new(),
            correlations: Vec::new(),
            expanded_elements: Vec::new(),
            expanded_relationships: Vec::new(),
            bindings: Vec::new(),
            views: Vec::new(),
            architecture_views: Vec::new(),
            implied_relationships_disabled: true,
        }
    }

    fn external(source_id: &str, alias: &str) -> ParsedExternal {
        let source = SourceFile::new(source_id, format!("{source_id}.kontur"), " ".repeat(128));
        let offset = alias.as_bytes()[0] as usize;
        ParsedExternal {
            path: IdentifierRef {
                value: format!("{alias}.kontur"),
                span: source.span(0, 0).unwrap(),
            },
            alias: IdentifierRef {
                value: alias.into(),
                span: source.span(offset, offset + 1).unwrap(),
            },
            span: source.span(offset, offset + 1).unwrap(),
        }
    }

    fn diamond_imports() -> Vec<SourceImport> {
        vec![
            edge("main", "left", "l"),
            edge("main", "right", "r"),
            edge("left", "shared", "s"),
            edge("right", "shared", "s"),
        ]
    }

    fn edge(importer: &str, target: &str, alias: &str) -> SourceImport {
        SourceImport {
            importer: source_id(importer),
            declaration: external(importer, alias),
            target: source_id(target),
        }
    }
}
