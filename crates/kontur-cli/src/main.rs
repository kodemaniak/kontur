use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use kontur_cli::{
    compile_preview,
    protocol::{
        ComposedResult, ExpandedResult, PreviewRequest, PreviewResponse, PreviewResult,
        ServiceDependency, ServiceResult,
    },
};
use kontur_core::composition::ParsedComposition;
use kontur_core::diagnostic::{Diagnostic, DiagnosticCode};
use kontur_core::model::{ElementId, ProjectionParameters, ViewKey};
use kontur_core::source::SourceCollection;
use kontur_core::{compile_composed_view, compile_view};
use serde::Serialize;

mod loader;

const MAX_SERVICE_FRAME_BYTES: usize = 128 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: usize = 5 * 1024 * 1024;
const MAX_TOTAL_SNAPSHOT_BYTES: usize = 20 * 1024 * 1024;
const MAX_DOCUMENTS: usize = 128;
const MAX_ROOTS: usize = 128;
const MAX_DEPENDENCIES: usize = 256;
const MAX_URI_BYTES: usize = 16 * 1024;
const MAX_SAFE_REVISION: u64 = 9_007_199_254_740_991;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() == ["preview-service"] {
        if let Err(error) = preview_service() {
            eprintln!("kontur preview-service: {error}");
            std::process::exit(2);
        }
        return;
    }

    let (status, result) = run(&args);
    let stdout = io::stdout();
    let mut output = stdout.lock();
    serde_json::to_writer(&mut output, &result).expect("serializing the CLI result cannot fail");
    writeln!(output).expect("writing the CLI result cannot fail");
    if status != 0 {
        std::process::exit(status);
    }
}

fn preview_service() -> Result<(), String> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();

    loop {
        let Some(frame) = read_frame(&mut input)? else {
            return Ok(());
        };

        let request: PreviewRequest =
            serde_json::from_slice(&frame).map_err(|_| "invalid request envelope")?;
        if request.schema_version != 3 {
            return Err("unsupported request schema version".into());
        }
        if request.revision == 0 || request.revision > MAX_SAFE_REVISION {
            return Err("request revision must be a positive JavaScript-safe integer".into());
        }
        let response = compile_composition_request(request)?;
        write_response(&mut output, &response)?;
    }
}

fn compile_composition_request(request: PreviewRequest) -> Result<PreviewResponse, String> {
    if request.entry_uri.len() > MAX_URI_BYTES || request.entry_uri.is_empty() {
        return Err("request entryUri must be nonempty and at most 16 KiB".into());
    }
    if request.documents.len() > MAX_DOCUMENTS || request.allowed_roots.len() > MAX_ROOTS {
        return Err("request exceeds document or allowed-root count limits".into());
    }
    let entry = file_uri_to_path(&request.entry_uri)?;
    let selection = request.selection;
    let mut snapshots = HashMap::new();
    let mut total_text = 0usize;
    for document in request.documents {
        if document.document_uri.len() > MAX_URI_BYTES {
            return Err("documentUri exceeds the 16 KiB limit".into());
        }
        if document.text.len() > MAX_SNAPSHOT_BYTES {
            return Err("document text exceeds the 5 MiB limit".into());
        }
        total_text = total_text.saturating_add(document.text.len());
        if total_text > MAX_TOTAL_SNAPSHOT_BYTES {
            return Err("document text exceeds the 20 MiB aggregate limit".into());
        }
        let path = file_uri_to_path(&document.document_uri)?;
        if snapshots.insert(path, document.text).is_some() {
            return Err("request contains duplicate document URIs".into());
        }
    }
    let roots = request
        .allowed_roots
        .iter()
        .map(|uri| {
            if uri.len() > MAX_URI_BYTES {
                return Err("allowed root URI exceeds the 16 KiB limit".to_owned());
            }
            file_uri_to_path(uri)
        })
        .collect::<Result<Vec<_>, _>>()?;

    let loaded = loader::load_with_snapshots(&entry, &roots, &snapshots);
    let (result, dependencies) = match loaded {
        Ok(loaded) => {
            let entry_unit = &loaded.composition.units[0];
            let is_composed = entry_unit.workspace.namespace.is_some()
                || !entry_unit.workspace.externals.is_empty();
            let is_expanded = !entry_unit.workspace.architecture_views.is_empty()
                || !entry_unit.workspace.expanded_elements.is_empty()
                || !entry_unit.workspace.correlations.is_empty();
            let result = if is_expanded {
                compile_expanded_request(&loaded.composition, &loaded.sources, selection)
            } else if selection.is_some() {
                let diagnostic = Diagnostic::error(
                    DiagnosticCode::ViewNotFound,
                    "Explicit expanded-view selection is unavailable for this legacy source.",
                    None,
                );
                if is_composed {
                    ServiceResult::Composed(ComposedResult::failure(
                        std::slice::from_ref(&diagnostic),
                        &loaded.sources,
                    ))
                } else {
                    ServiceResult::Legacy(PreviewResult::failure(
                        std::slice::from_ref(&diagnostic),
                        None,
                    ))
                }
            } else if is_composed {
                match sole_view_key(&entry_unit.workspace.views) {
                    Ok(key) => match compile_composed_view(&loaded.composition, &key) {
                        Ok(view) => ServiceResult::Composed(ComposedResult::success(
                            &view,
                            &loaded.composition,
                            &loaded.sources,
                        )),
                        Err(diagnostics) => ServiceResult::Composed(ComposedResult::failure(
                            &diagnostics,
                            &loaded.sources,
                        )),
                    },
                    Err(diagnostic) => ServiceResult::Composed(ComposedResult::failure(
                        std::slice::from_ref(&diagnostic),
                        &loaded.sources,
                    )),
                }
            } else {
                let source = loaded
                    .sources
                    .get(&entry_unit.source_id)
                    .expect("entry source remains in the loaded collection");
                let result = match compile_preview(source) {
                    PreviewResult::Ok { .. } => match sole_view_key(&entry_unit.workspace.views) {
                        Ok(key) => match compile_view(source, &key) {
                            Ok(view) => PreviewResult::success(&view, source),
                            Err(diagnostics) => PreviewResult::failure(&diagnostics, Some(source)),
                        },
                        Err(diagnostic) => PreviewResult::failure(&[diagnostic], Some(source)),
                    },
                    error => error,
                };
                ServiceResult::Legacy(result)
            };
            (result, loaded.dependencies)
        }
        Err(failure) => {
            let entry_id = loader::entry_source_id(&entry).ok();
            let entry_source = entry_id.as_ref().and_then(|id| failure.sources.get(id));
            let is_composed = entry_source
                .and_then(|source| kontur_core::parser::parse(source).ok())
                .is_some_and(|parsed| parsed.namespace.is_some() || !parsed.externals.is_empty());
            let result = if is_composed {
                ServiceResult::Composed(ComposedResult::failure(
                    &failure.diagnostics,
                    &failure.sources,
                ))
            } else {
                ServiceResult::Legacy(PreviewResult::failure(&failure.diagnostics, entry_source))
            };
            (result, failure.dependencies)
        }
    };
    if dependencies.len() > MAX_DEPENDENCIES {
        return Err("composition exceeds the 256 dependency metadata limit".into());
    }
    let dependencies = dependencies
        .into_iter()
        .map(|dependency| {
            Ok(ServiceDependency {
                document_uri: path_to_file_uri(&dependency.path)?,
                state: match dependency.state {
                    loader::DependencyState::Loaded => "loaded",
                    loader::DependencyState::Missing => "missing",
                    loader::DependencyState::Unreadable => "unreadable",
                },
                source_id: dependency.source_id.map(|id| id.0),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(PreviewResponse {
        schema_version: 3,
        revision: request.revision,
        entry_uri: request.entry_uri,
        result,
        dependencies,
    })
}

fn compile_expanded_request(
    composition: &ParsedComposition,
    sources: &SourceCollection,
    selection: Option<kontur_cli::protocol::ViewSelection>,
) -> ServiceResult {
    let failure = |diagnostics: &[Diagnostic], main_id: String, workspaces, imports, views| {
        ServiceResult::Expanded(ExpandedResult::failure(
            views,
            selection_json(selection.as_ref()),
            diagnostics,
            sources,
            main_id,
            workspaces,
            imports,
        ))
    };
    let model = match kontur_core::resolve::resolve_composition(composition) {
        Ok(model) => model,
        Err(diagnostics) => {
            return failure(
                &diagnostics,
                String::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            );
        }
    };
    let workspace_dtos = model
        .workspaces
        .iter()
        .map(|workspace| kontur_cli::protocol::ComposedWorkspaceDto {
            id: workspace.id.0.clone(),
            name: workspace.name.clone(),
        })
        .collect::<Vec<_>>();
    let import_dtos = model
        .imports
        .iter()
        .filter(|import| import.importer == model.main_workspace)
        .map(|import| kontur_cli::protocol::ComposedImportDto {
            workspace_id: import.target.0.clone(),
            alias: import.alias.clone(),
        })
        .collect::<Vec<_>>();
    let main_id = model.main_workspace.0.clone();
    let views = ExpandedResult::view_descriptors(&model, sources);
    let errors = kontur_core::validate::validate_composition(&model);
    if !errors.is_empty() {
        return failure(&errors, main_id, workspace_dtos, import_dtos, views);
    }
    let correlation_index = match kontur_core::reconcile::correlate(&model) {
        Ok(index) => index,
        Err(diagnostics) => {
            return failure(&diagnostics, main_id, workspace_dtos, import_dtos, views);
        }
    };
    let claims = match kontur_core::reconcile::reconcile(&model, &correlation_index) {
        Ok(claims) => claims,
        Err(diagnostics) => {
            return failure(&diagnostics, main_id, workspace_dtos, import_dtos, views);
        }
    };
    let Some(main) = model
        .workspaces
        .iter()
        .find(|workspace| workspace.id == model.main_workspace)
    else {
        let diagnostic = Diagnostic::error(
            DiagnosticCode::Composition,
            "The main workspace is missing.",
            None,
        );
        return failure(&[diagnostic], main_id, workspace_dtos, import_dtos, views);
    };
    let selected_view = if let Some(selection) = &selection {
        main.workspace
            .architecture_views
            .iter()
            .find(|view| view.key.0 == selection.view_key)
    } else {
        main.workspace.architecture_views.first()
    };
    let Some(view) = selected_view else {
        let diagnostic = Diagnostic::error(
            DiagnosticCode::ViewNotFound,
            selection.as_ref().map_or_else(
                || "Main workspace has no architecture views.".to_owned(),
                |selection| {
                    format!(
                        "Architecture view `{}` was not found in the main workspace.",
                        selection.view_key
                    )
                },
            ),
            None,
        );
        return failure(&[diagnostic], main_id, workspace_dtos, import_dtos, views);
    };
    let mut parameters = ProjectionParameters::default();
    if let Some(selection) = &selection {
        for (name, value) in &selection.parameters {
            match name.as_str() {
                "environment" => parameters.environment_id = Some(ElementId(value.clone())),
                "stage" => parameters.stage = Some(value.clone()),
                _ => {
                    let diagnostic = Diagnostic::error(
                        DiagnosticCode::Host,
                        format!("Unknown view parameter `{name}`."),
                        Some(view.source.clone()),
                    );
                    return failure(&[diagnostic], main_id, workspace_dtos, import_dtos, views);
                }
            }
        }
    }
    let key = ViewKey(view.key.0.clone());
    match kontur_core::view::project_architecture_with_correlations(
        &model,
        &key,
        &parameters,
        &correlation_index,
    ) {
        Ok(projection) => ServiceResult::Expanded(ExpandedResult::success(
            &projection,
            &model,
            &claims,
            &key,
            sources,
        )),
        Err(diagnostics) => failure(&diagnostics, main_id, workspace_dtos, import_dtos, views),
    }
}

fn selection_json(selection: Option<&kontur_cli::protocol::ViewSelection>) -> serde_json::Value {
    match selection {
        Some(selection) => serde_json::json!({
            "viewKey": selection.view_key,
            "parameters": {
                "environment": selection.parameters.get("environment"),
                "stage": selection.parameters.get("stage"),
            }
        }),
        None => {
            serde_json::json!({"viewKey": "unselected", "parameters": {"environment": null, "stage": null}})
        }
    }
}

fn sole_view_key(views: &[kontur_core::parser::ParsedView]) -> Result<ViewKey, Diagnostic> {
    match views {
        [view] => Ok(ViewKey(view.key.value.clone())),
        [] => Err(Diagnostic::error(
            DiagnosticCode::Host,
            "Main workspace has no container view.",
            None,
        )),
        _ => Err(Diagnostic::error(
            DiagnosticCode::Host,
            "Main workspace must declare exactly one container view.",
            None,
        )),
    }
}

fn file_uri_to_path(uri: &str) -> Result<PathBuf, String> {
    if !uri.starts_with("file://") || uri.contains(['?', '#']) {
        return Err("only local file URIs without query or fragment are supported".into());
    }
    let rest = &uri[7..];
    let path = if rest.starts_with('/') {
        rest
    } else if let Some(path) = rest.strip_prefix("localhost/") {
        return percent_decode_path(&format!("/{path}"));
    } else {
        return Err("file URI authority must be empty or localhost".into());
    };
    percent_decode_path(path)
}

fn percent_decode_path(path: &str) -> Result<PathBuf, String> {
    let input = path.as_bytes();
    let mut bytes = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        if input[index] == b'%' {
            if index + 2 >= input.len() {
                return Err("file URI contains an invalid percent escape".into());
            }
            let high =
                hex(input[index + 1]).ok_or("file URI contains an invalid percent escape")?;
            let low = hex(input[index + 2]).ok_or("file URI contains an invalid percent escape")?;
            bytes.push(high * 16 + low);
            index += 3;
        } else {
            bytes.push(input[index]);
            index += 1;
        }
    }
    let path = String::from_utf8(bytes).map_err(|_| "file URI path is not valid UTF-8")?;
    Ok(PathBuf::from(path))
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn path_to_file_uri(path: &Path) -> Result<String, String> {
    let path = path
        .to_str()
        .ok_or("local source path is not valid UTF-8")?;
    let mut uri = String::from("file://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'.' | b'_' | b'~') {
            uri.push(byte as char);
        } else {
            use std::fmt::Write as _;
            write!(uri, "%{byte:02X}").map_err(|_| "could not encode file URI")?;
        }
    }
    Ok(uri)
}

fn read_frame(input: &mut impl BufRead) -> Result<Option<Vec<u8>>, String> {
    let mut frame = Vec::new();
    loop {
        let (count, complete) = {
            let available = input
                .fill_buf()
                .map_err(|_| "could not read request frame")?;
            if available.is_empty() {
                return if frame.is_empty() {
                    Ok(None)
                } else {
                    Err("incomplete request frame".into())
                };
            }
            let newline = available.iter().position(|byte| *byte == b'\n');
            let count = newline.map_or(available.len(), |index| index + 1);
            if frame.len().saturating_add(count) > MAX_SERVICE_FRAME_BYTES {
                return Err("request frame exceeds 128 MiB".into());
            }
            frame.extend_from_slice(&available[..count]);
            (count, newline.is_some())
        };
        input.consume(count);
        if complete {
            frame.pop();
            return Ok(Some(frame));
        }
    }
}

fn write_response(output: &mut impl Write, response: &PreviewResponse) -> Result<(), String> {
    let mut frame = BoundedFrame::new(MAX_SERVICE_FRAME_BYTES);
    if let Err(error) = serde_json::to_writer(&mut frame, response) {
        return Err(if frame.exceeded {
            "response frame exceeds 128 MiB".into()
        } else {
            error.to_string()
        });
    }
    if frame.write_all(b"\n").is_err() {
        return Err("response frame exceeds 128 MiB".into());
    }
    output
        .write_all(&frame.bytes)
        .map_err(|_| "could not write response frame")?;
    output
        .flush()
        .map_err(|_| "could not flush response frame")?;
    Ok(())
}

struct BoundedFrame {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}

impl BoundedFrame {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
            exceeded: false,
        }
    }
}

impl Write for BoundedFrame {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len().saturating_add(bytes.len()) > self.limit {
            self.exceeded = true;
            return Err(io::Error::other("frame exceeds its limit"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum CliResult {
    Legacy(PreviewResult),
    Composed(ComposedResult),
}

fn run(args: &[String]) -> (i32, CliResult) {
    if args.len() < 4 || args[0] != "view" {
        return (
            2,
            CliResult::Legacy(PreviewResult::failure(
                &[Diagnostic::error(
                    DiagnosticCode::Host,
                    "Usage: kontur view <file> --view <key> [--allow-root <directory>]...",
                    None,
                )],
                None,
            )),
        );
    }

    let path = &args[1];
    let mut view = None;
    let mut allow_roots = Vec::new();
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--view" if view.is_none() && index + 1 < args.len() => {
                view = Some(args[index + 1].clone());
                index += 2;
            }
            "--allow-root" if index + 1 < args.len() => {
                allow_roots.push(PathBuf::from(&args[index + 1]));
                index += 2;
            }
            _ => {
                return (
                    2,
                    CliResult::Legacy(PreviewResult::failure(
                        &[Diagnostic::error(
                            DiagnosticCode::Host,
                            "Invalid view arguments.",
                            None,
                        )],
                        None,
                    )),
                );
            }
        }
    }
    let Some(view_key) = view else {
        return (
            2,
            CliResult::Legacy(PreviewResult::failure(
                &[Diagnostic::error(
                    DiagnosticCode::Host,
                    "The --view option is required.",
                    None,
                )],
                None,
            )),
        );
    };

    let loaded = match loader::load(&PathBuf::from(path), &allow_roots) {
        Ok(loaded) => loaded,
        Err(failure) => {
            let entry_id = loader::entry_source_id(Path::new(path)).ok();
            let entry = entry_id.as_ref().and_then(|id| failure.sources.get(id));
            let composed = entry
                .and_then(|source| kontur_core::parser::parse(source).ok())
                .is_some_and(|parsed| parsed.namespace.is_some() || !parsed.externals.is_empty());
            if composed {
                return (
                    1,
                    CliResult::Composed(ComposedResult::failure(
                        &failure.diagnostics,
                        &failure.sources,
                    )),
                );
            }
            let legacy_source = entry.map(|source| {
                let mut source = source.clone();
                source.name = path.clone();
                source
            });
            return (
                1,
                CliResult::Legacy(PreviewResult::failure(
                    &failure.diagnostics,
                    legacy_source.as_ref(),
                )),
            );
        }
    };
    let entry = &loaded.composition.units[0];
    if entry.workspace.namespace.is_some() || !entry.workspace.externals.is_empty() {
        return match compile_composed_view(&loaded.composition, &ViewKey(view_key)) {
            Ok(view) => (
                0,
                CliResult::Composed(ComposedResult::success(
                    &view,
                    &loaded.composition,
                    &loaded.sources,
                )),
            ),
            Err(diagnostics) => (
                1,
                CliResult::Composed(ComposedResult::failure(&diagnostics, &loaded.sources)),
            ),
        };
    }
    let source = loaded
        .sources
        .get(&entry.source_id)
        .map(|source| {
            let mut source = source.clone();
            source.name = path.clone();
            source
        })
        .expect("successfully loaded entry source is retained");
    match compile_view(&source, &ViewKey(view_key)) {
        Ok(view) => (0, CliResult::Legacy(PreviewResult::success(&view, &source))),
        Err(diagnostics) => (
            1,
            CliResult::Legacy(PreviewResult::failure(&diagnostics, Some(&source))),
        ),
    }
}
