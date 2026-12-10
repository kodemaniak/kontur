use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use kontur_core::composition::{ParsedComposition, ParsedSource, SourceImport, assemble};
use kontur_core::diagnostic::{Diagnostic, DiagnosticCode, sort_diagnostics};
use kontur_core::parser::parse;
use kontur_core::source::{SourceCollection, SourceFile, SourceId, SourceSpan};

const MAX_FILE_BYTES: usize = 5 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 20 * 1024 * 1024;
const MAX_SOURCES: usize = 128;
const MAX_IMPORT_DEPTH: usize = 32;

#[derive(Debug)]
pub struct LoadedComposition {
    pub composition: ParsedComposition,
    pub sources: SourceCollection,
    pub dependencies: Vec<LoadDependency>,
}

#[derive(Debug)]
pub struct LoadFailure {
    pub diagnostics: Vec<Diagnostic>,
    pub sources: SourceCollection,
    pub dependencies: Vec<LoadDependency>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyState {
    Loaded,
    Missing,
    Unreadable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadDependency {
    pub path: PathBuf,
    pub source_id: Option<SourceId>,
    pub state: DependencyState,
}

pub fn load(entry: &Path, additional_roots: &[PathBuf]) -> Result<LoadedComposition, LoadFailure> {
    load_with_snapshots(entry, additional_roots, &HashMap::new())
}

pub fn load_with_snapshots(
    entry: &Path,
    additional_roots: &[PathBuf],
    snapshots: &HashMap<PathBuf, String>,
) -> Result<LoadedComposition, LoadFailure> {
    let mut loader = Loader {
        roots: Vec::new(),
        entry_root: PathBuf::new(),
        sources: SourceCollection::default(),
        units: Vec::new(),
        imports: Vec::new(),
        active: HashSet::new(),
        complete: HashMap::new(),
        total_bytes: 0,
        diagnostics: Vec::new(),
        snapshots,
        dependencies: Vec::new(),
    };
    let entry = match fs::canonicalize(entry) {
        Ok(path) => path,
        Err(error) => {
            return Err(loader.fail(host_error(
                format!("Could not resolve entry file: {error}"),
                None,
            )));
        }
    };
    let Some(entry_root) = entry.parent() else {
        return Err(loader.fail(host_error("Entry file has no parent directory.", None)));
    };
    match fs::canonicalize(entry_root) {
        Ok(root) => {
            loader.roots.push(root.clone());
            loader.entry_root = root;
        }
        Err(error) => {
            return Err(loader.fail(host_error(
                format!("Could not resolve entry directory: {error}"),
                None,
            )));
        }
    }
    for root in additional_roots {
        match fs::canonicalize(root) {
            Ok(path) if path.is_dir() => loader.roots.push(path),
            Ok(_) => {
                return Err(loader.fail(host_error(
                    format!("Allowed root `{}` is not a directory.", root.display()),
                    None,
                )));
            }
            Err(error) => {
                return Err(loader.fail(host_error(
                    format!(
                        "Could not resolve allowed root `{}`: {error}",
                        root.display()
                    ),
                    None,
                )));
            }
        }
    }
    loader.roots.sort();
    loader.roots.dedup();

    if let Err(diagnostic) = loader.visit(&entry, 0, None) {
        if loader.diagnostics.is_empty() {
            return Err(loader.fail(diagnostic));
        }
        return Err(LoadFailure {
            diagnostics: loader.diagnostics,
            sources: loader.sources,
            dependencies: loader.dependencies,
        });
    }
    if !loader.diagnostics.is_empty() {
        sort_diagnostics(&mut loader.diagnostics);
        return Err(LoadFailure {
            diagnostics: loader.diagnostics,
            sources: loader.sources,
            dependencies: loader.dependencies,
        });
    }
    let entry_id = match source_id(&loader.entry_root, &entry) {
        Ok(id) => id,
        Err(diagnostic) => return Err(loader.fail(diagnostic)),
    };
    match assemble(entry_id, loader.units, loader.imports) {
        Ok(composition) => Ok(LoadedComposition {
            composition,
            sources: loader.sources,
            dependencies: loader.dependencies,
        }),
        Err(diagnostics) => Err(LoadFailure {
            diagnostics,
            sources: loader.sources,
            dependencies: loader.dependencies,
        }),
    }
}

struct Loader<'a> {
    roots: Vec<PathBuf>,
    entry_root: PathBuf,
    sources: SourceCollection,
    units: Vec<ParsedSource>,
    imports: Vec<SourceImport>,
    active: HashSet<PathBuf>,
    complete: HashMap<PathBuf, SourceId>,
    total_bytes: usize,
    diagnostics: Vec<Diagnostic>,
    snapshots: &'a HashMap<PathBuf, String>,
    dependencies: Vec<LoadDependency>,
}

impl Loader<'_> {
    fn snapshot<'a>(
        &'a self,
        canonical: &Path,
        span: Option<&SourceSpan>,
    ) -> Result<Option<&'a str>, Diagnostic> {
        let mut selected = None;
        for (path, text) in self.snapshots {
            if fs::canonicalize(path).ok().as_deref() != Some(canonical) {
                continue;
            }
            if selected.is_some_and(|previous| previous != text.as_str()) {
                return Err(host_error(
                    format!(
                        "Conflicting editor snapshots resolve to `{}`.",
                        canonical.display()
                    ),
                    span.cloned(),
                ));
            }
            selected = Some(text.as_str());
        }
        Ok(selected)
    }

    fn permitted_missing_path(&self, path: &Path) -> Option<PathBuf> {
        for ancestor in path.ancestors() {
            let Ok(canonical) = fs::canonicalize(ancestor) else {
                continue;
            };
            if !fs::metadata(&canonical).is_ok_and(|metadata| metadata.is_dir())
                || !self.roots.iter().any(|root| canonical.starts_with(root))
            {
                return None;
            }
            return Some(canonical.join(path.strip_prefix(ancestor).ok()?));
        }
        None
    }

    fn visit(
        &mut self,
        path: &Path,
        depth: usize,
        import_span: Option<&SourceSpan>,
    ) -> Result<SourceId, Diagnostic> {
        if depth > MAX_IMPORT_DEPTH {
            return Err(host_error(
                format!("External workspace chain exceeds {MAX_IMPORT_DEPTH} imports."),
                import_span.cloned(),
            ));
        }
        let canonical = match fs::canonicalize(path) {
            Ok(canonical) => canonical,
            Err(error) => {
                if let Some(watch_path) = self.permitted_missing_path(path) {
                    self.dependencies.push(LoadDependency {
                        path: watch_path,
                        source_id: None,
                        state: if error.kind() == io::ErrorKind::NotFound {
                            DependencyState::Missing
                        } else {
                            DependencyState::Unreadable
                        },
                    });
                }
                return Err(host_error(
                    format!(
                        "Could not resolve imported workspace `{}`: {error}",
                        path.display()
                    ),
                    import_span.cloned(),
                ));
            }
        };
        if !self.roots.iter().any(|root| canonical.starts_with(root)) {
            return Err(Diagnostic::error(
                DiagnosticCode::Host,
                format!(
                    "Workspace `{}` is outside the allowed roots.",
                    canonical.display()
                ),
                import_span.cloned(),
            ));
        }
        let metadata = fs::metadata(&canonical).map_err(|error| {
            host_error(
                format!("Could not inspect `{}`: {error}", canonical.display()),
                import_span.cloned(),
            )
        })?;
        if !metadata.is_file() {
            self.dependencies.push(LoadDependency {
                path: canonical.clone(),
                source_id: None,
                state: DependencyState::Unreadable,
            });
            return Err(host_error(
                format!("Workspace `{}` is not a regular file.", canonical.display()),
                import_span.cloned(),
            ));
        }
        if self.active.contains(&canonical) {
            return Ok(self.complete[&canonical].clone());
        }
        if let Some(id) = self.complete.get(&canonical) {
            return Ok(id.clone());
        }
        if self.units.len() >= MAX_SOURCES {
            return Err(host_error(
                format!("Composition exceeds {MAX_SOURCES} distinct source files."),
                import_span.cloned(),
            ));
        }
        let id = source_id(&self.entry_root, &canonical).map_err(|mut diagnostic| {
            diagnostic.span = import_span.cloned();
            diagnostic
        })?;
        self.active.insert(canonical.clone());
        let text = if let Some(snapshot) = self.snapshot(&canonical, import_span)? {
            snapshot.to_owned()
        } else {
            if metadata.len() > MAX_FILE_BYTES as u64 {
                self.active.remove(&canonical);
                self.dependencies.push(LoadDependency {
                    path: canonical.clone(),
                    source_id: Some(id.clone()),
                    state: DependencyState::Unreadable,
                });
                return Err(host_error(
                    format!(
                        "Workspace `{}` exceeds the 5 MiB file limit.",
                        canonical.display()
                    ),
                    import_span.cloned(),
                ));
            }
            read_bounded(&canonical).map_err(|error| {
                self.dependencies.push(LoadDependency {
                    path: canonical.clone(),
                    source_id: Some(id.clone()),
                    state: DependencyState::Unreadable,
                });
                host_error(
                    format!("Could not read `{}`: {error}", canonical.display()),
                    import_span.cloned(),
                )
            })?
        };
        if text.len() > MAX_FILE_BYTES {
            self.active.remove(&canonical);
            self.dependencies.push(LoadDependency {
                path: canonical.clone(),
                source_id: Some(id.clone()),
                state: DependencyState::Unreadable,
            });
            return Err(host_error(
                format!(
                    "Workspace `{}` exceeds the 5 MiB file limit.",
                    canonical.display()
                ),
                import_span.cloned(),
            ));
        }
        let source = SourceFile::new(id.0.clone(), canonical.to_string_lossy(), text);
        self.sources.insert(source.clone()).map_err(|_| {
            host_error(
                "A canonical source path produced a conflicting source snapshot.",
                import_span.cloned(),
            )
        })?;
        self.dependencies.push(LoadDependency {
            path: canonical.clone(),
            source_id: Some(id.clone()),
            state: DependencyState::Loaded,
        });
        if self.total_bytes.saturating_add(source.text.len()) > MAX_TOTAL_BYTES {
            self.active.remove(&canonical);
            return Err(host_error(
                "Composition exceeds the 20 MiB total text limit.",
                import_span.cloned(),
            ));
        }
        self.total_bytes += source.text.len();
        let parsed = match parse(&source) {
            Ok(parsed) => parsed,
            Err(mut diagnostics) => {
                self.active.remove(&canonical);
                sort_diagnostics(&mut diagnostics);
                self.diagnostics = diagnostics;
                return Err(self.diagnostics[0].clone());
            }
        };
        self.units.push(ParsedSource {
            source_id: id.clone(),
            workspace: parsed.clone(),
        });
        self.complete.insert(canonical.clone(), id.clone());

        for external in &parsed.externals {
            let import_path = Path::new(&external.path.value);
            if import_path.is_absolute()
                || has_uri_scheme(&external.path.value)
                || external.path.value.starts_with("git@")
            {
                return Err(Diagnostic::error(
                    DiagnosticCode::UnsupportedFeature,
                    "External workspace paths must be relative local filesystem paths.",
                    Some(external.path.span.clone()),
                ));
            }
            let import_root = canonical.parent().ok_or_else(|| {
                host_error(
                    "Declaring workspace has no parent directory.",
                    Some(external.path.span.clone()),
                )
            })?;
            let target = self.visit(
                &import_root.join(import_path),
                depth + 1,
                Some(&external.path.span),
            )?;
            self.imports.push(SourceImport {
                importer: id.clone(),
                declaration: external.clone(),
                target,
            });
        }
        self.active.remove(&canonical);
        Ok(id)
    }

    fn fail(&mut self, diagnostic: Diagnostic) -> LoadFailure {
        self.diagnostics.push(diagnostic);
        sort_diagnostics(&mut self.diagnostics);
        LoadFailure {
            diagnostics: std::mem::take(&mut self.diagnostics),
            sources: std::mem::take(&mut self.sources),
            dependencies: std::mem::take(&mut self.dependencies),
        }
    }
}

pub fn entry_source_id(entry: &Path) -> Result<SourceId, Diagnostic> {
    let canonical = fs::canonicalize(entry)
        .map_err(|error| host_error(format!("Could not resolve entry file: {error}"), None))?;
    let root = canonical
        .parent()
        .ok_or_else(|| host_error("Entry file has no parent directory.", None))?;
    source_id(root, &canonical)
}

fn source_id(entry_root: &Path, path: &Path) -> Result<SourceId, Diagnostic> {
    let root = entry_root.components().collect::<Vec<_>>();
    let target = path.components().collect::<Vec<_>>();
    if root.first() != target.first() {
        return Err(host_error(
            "Workspace path cannot be represented relative to the entry directory.",
            None,
        ));
    }
    let common = root
        .iter()
        .zip(&target)
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts = vec!["..".to_owned(); root.len() - common];
    for component in &target[common..] {
        match component {
            std::path::Component::Normal(value) => {
                let Some(value) = value.to_str() else {
                    return Err(host_error("Workspace path is not valid UTF-8.", None));
                };
                parts.push(value.to_owned());
            }
            std::path::Component::Prefix(_) | std::path::Component::RootDir => {}
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => parts.push("..".to_owned()),
        }
    }
    let path = parts.join("/");
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            encoded.push(byte as char);
        } else {
            use std::fmt::Write as _;
            write!(encoded, "%{byte:02X}").expect("writing to String cannot fail");
        }
    }
    Ok(SourceId(encoded))
}

fn read_bounded(path: &Path) -> io::Result<String> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((MAX_FILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn host_error(message: impl Into<String>, span: Option<SourceSpan>) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::Host, message, span)
}

fn has_uri_scheme(path: &str) -> bool {
    path.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme.chars().enumerate().all(|(index, ch)| {
                ch.is_ascii_alphabetic()
                    || (index > 0 && (ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.')))
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "kontur-loader-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(fs::canonicalize(path).unwrap())
        }

        fn write(&self, relative: &str, content: &str) -> PathBuf {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, content).unwrap();
            path
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn workspace(name: &str, namespace: &str, imports: &str, id: &str) -> String {
        format!(
            "workspace \"{name}\" {{\n    namespace \"{namespace}\"\n{imports}    !impliedRelationships false\n    model {{\n        {id} = person \"{id}\"\n    }}\n    views {{ container {id} \"v\" {{ include {id} }} }}\n}}\n"
        )
    }

    #[test]
    fn loads_nested_relative_dependencies_independent_of_the_callers_directory() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "entry/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"deps/a.kontur\" as a\n    !external \"deps/b.dsl\" as b\n",
                "user",
            ),
        );
        fixture.write(
            "entry/deps/a.kontur",
            &workspace(
                "A",
                "test.a",
                "    !external \"../shared/item.dsl\" as item\n",
                "a",
            ),
        );
        fixture.write(
            "entry/deps/b.dsl",
            &workspace(
                "B",
                "test.b",
                "    !external \"../shared/../shared/item.dsl\" as item\n",
                "b",
            ),
        );
        fixture.write(
            "entry/shared/item.dsl",
            &workspace("Item", "test.item", "", "item"),
        );
        let loaded = load(&entry, &[]).expect("import resolves from entry file");
        assert_eq!(loaded.composition.units.len(), 4);
        assert_eq!(loaded.sources.iter().count(), 4);
        assert_eq!(loaded.composition.units[0].workspace.name, "Main");
        assert_eq!(
            loaded
                .composition
                .units
                .iter()
                .map(|unit| unit.source_id.0.as_str())
                .collect::<Vec<_>>(),
            ["main.dsl", "deps/a.kontur", "shared/item.dsl", "deps/b.dsl"]
        );
    }

    #[test]
    fn editor_snapshots_override_only_reachable_existing_sources() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "company/main.dsl",
            &workspace("Saved Company", "test.company", "", "customer"),
        );
        let bookshop = fixture.write(
            "bookshop/bookshop.dsl",
            &workspace("Saved Bookshop", "test.bookshop", "", "orders"),
        );
        let entry_text = workspace(
            "Unsaved Company",
            "test.company",
            "    !external \"../bookshop/bookshop.dsl\" as bookshop\n",
            "customer",
        );
        let bookshop_text = workspace("Unsaved Bookshop", "test.bookshop", "", "orders");
        let snapshots = HashMap::from([
            (entry.clone(), entry_text),
            (bookshop.clone(), bookshop_text),
            (
                fixture.0.join("unrelated.dsl"),
                "not a workspace".to_owned(),
            ),
        ]);

        let loaded =
            load_with_snapshots(&entry, std::slice::from_ref(&fixture.0), &snapshots).unwrap();
        assert_eq!(loaded.composition.units.len(), 2);
        assert_eq!(
            loaded.composition.units[0].workspace.name,
            "Unsaved Company"
        );
        assert_eq!(
            loaded.composition.units[1].workspace.name,
            "Unsaved Bookshop"
        );
        assert_eq!(loaded.composition.units[0].source_id.0, "main.dsl");
        assert_eq!(
            loaded.composition.units[1].source_id.0,
            "../bookshop/bookshop.dsl"
        );
        assert_eq!(
            fs::read_to_string(&entry).unwrap(),
            workspace("Saved Company", "test.company", "", "customer")
        );
        assert_eq!(
            fs::read_to_string(&bookshop).unwrap(),
            workspace("Saved Bookshop", "test.bookshop", "", "orders")
        );
    }

    #[test]
    fn canonical_snapshot_conflicts_are_rejected_only_when_source_is_reachable() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "company/main.dsl",
            &workspace(
                "Company",
                "test.company",
                "    !external \"../bookshop/bookshop.dsl\" as bookshop\n",
                "customer",
            ),
        );
        let bookshop = fixture.write(
            "bookshop/bookshop.dsl",
            &workspace("Bookshop", "test.bookshop", "", "orders"),
        );
        let unrelated = fixture.write(
            "unrelated.dsl",
            &workspace("Unrelated", "test.unrelated", "", "user"),
        );
        let mut snapshots = HashMap::from([
            (unrelated.clone(), "invalid and unused".to_owned()),
            (
                bookshop.clone(),
                workspace("Buffer", "test.bookshop", "", "orders"),
            ),
        ]);
        assert!(
            load_with_snapshots(&entry, std::slice::from_ref(&fixture.0), &snapshots).is_ok(),
            "unreachable snapshots are ignored"
        );

        #[cfg(unix)]
        {
            let alias = fixture.0.join("bookshop/alias.dsl");
            std::os::unix::fs::symlink(&bookshop, &alias).unwrap();
            snapshots.insert(
                alias,
                workspace("Conflicting", "test.bookshop", "", "orders"),
            );
            let failure = load_with_snapshots(&entry, std::slice::from_ref(&fixture.0), &snapshots)
                .expect_err("canonical-equivalent buffers must be unambiguous");
            assert!(
                failure.diagnostics[0]
                    .message
                    .contains("Conflicting editor snapshots")
            );
        }
    }

    #[test]
    fn missing_targets_are_reported_but_not_through_an_escaping_symlink() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "workspace/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"missing/deep/target.dsl\" as missing\n",
                "user",
            ),
        );
        let missing = load(&entry, &[]).unwrap_err();
        assert!(missing.dependencies.iter().any(|dependency| {
            dependency.path.ends_with("missing/deep/target.dsl")
                && dependency.state == DependencyState::Missing
        }));

        #[cfg(unix)]
        {
            let outside = fixture.0.join("outside");
            fs::create_dir_all(&outside).unwrap();
            let link = fixture.0.join("workspace/escape");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            let escaped_entry = fixture.write(
                "workspace/escaped.dsl",
                &workspace(
                    "Escaped",
                    "test.escaped",
                    "    !external \"escape/missing.dsl\" as missing\n",
                    "user",
                ),
            );
            let escaped = load(&escaped_entry, &[]).unwrap_err();
            assert!(
                escaped.dependencies.iter().all(|dependency| {
                    dependency.state != DependencyState::Missing
                        || !dependency.path.ends_with("escape/missing.dsl")
                }),
                "denied paths are not watchable"
            );
        }
    }

    #[test]
    fn snapshot_text_limits_override_disk_size_and_reject_oversized_selected_text() {
        let fixture = Fixture::new();
        let entry = fixture.write("large.dsl", &"x".repeat(MAX_FILE_BYTES + 1));
        let valid = workspace("Main", "test.main", "", "user");
        let snapshots = HashMap::from([(entry.clone(), valid.clone())]);
        assert_eq!(
            load_with_snapshots(&entry, &[], &snapshots)
                .unwrap()
                .composition
                .units[0]
                .workspace
                .name,
            "Main"
        );

        let oversized = HashMap::from([(entry.clone(), "x".repeat(MAX_FILE_BYTES + 1))]);
        let failure = load_with_snapshots(&entry, &[], &oversized).unwrap_err();
        assert!(failure.diagnostics[0].message.contains("5 MiB"));
        assert_eq!(failure.dependencies[0].state, DependencyState::Unreadable);
    }

    #[test]
    fn resolves_transitive_imports_from_the_declaring_directory() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "company/main.dsl",
            &workspace(
                "Company",
                "test.company",
                "    !external \"../bookshop/bookshop.dsl\" as bookshop\n",
                "user",
            ),
        );
        fixture.write(
            "bookshop/bookshop.dsl",
            &workspace(
                "Bookshop",
                "test.bookshop",
                "    !external \"platform.dsl\" as platform\n",
                "orders",
            ),
        );
        fixture.write(
            "company/platform.dsl",
            &workspace(
                "Entry-relative Platform",
                "test.entry_platform",
                "",
                "platform",
            ),
        );
        fixture.write(
            "bookshop/platform.dsl",
            &workspace(
                "Importer-relative Platform",
                "test.importer_platform",
                "",
                "platform",
            ),
        );

        let loaded = load(&entry, std::slice::from_ref(&fixture.0)).unwrap();
        assert_eq!(
            loaded.composition.units[2].workspace.name,
            "Importer-relative Platform"
        );
    }

    #[test]
    fn standalone_and_composed_entries_resolve_the_same_canonical_dependency() {
        let fixture = Fixture::new();
        let company = fixture.write(
            "company/company.dsl",
            &workspace(
                "Company",
                "test.company",
                "    !external \"../bookshop/bookshop.dsl\" as bookshop\n",
                "customer",
            ),
        );
        let bookshop = fixture.write(
            "bookshop/bookshop.dsl",
            &workspace(
                "Bookshop",
                "test.bookshop",
                "    !external \"../platform/platform.dsl\" as platform\n",
                "orders",
            ),
        );
        let platform = fixture.write(
            "platform/platform.dsl",
            &workspace("Platform", "test.platform", "", "database"),
        );

        let composed = load(&company, std::slice::from_ref(&fixture.0)).unwrap();
        let standalone = load(&bookshop, std::slice::from_ref(&fixture.0)).unwrap();
        let canonical_platform = fs::canonicalize(platform).unwrap();
        for loaded in [&composed, &standalone] {
            assert!(
                loaded
                    .sources
                    .iter()
                    .any(|source| { source.name == canonical_platform.to_string_lossy() })
            );
        }
    }

    #[test]
    fn missing_declaring_relative_target_does_not_fall_back_to_entry_directory() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "company/main.dsl",
            &workspace(
                "Company",
                "test.company",
                "    !external \"../bookshop/bookshop.dsl\" as bookshop\n",
                "customer",
            ),
        );
        fixture.write(
            "bookshop/bookshop.dsl",
            &workspace(
                "Bookshop",
                "test.bookshop",
                "    !external \"platform.dsl\" as platform\n",
                "orders",
            ),
        );
        fixture.write(
            "company/platform.dsl",
            &workspace("Entry Platform", "test.entry_platform", "", "database"),
        );

        let failure = load(&entry, std::slice::from_ref(&fixture.0)).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, DiagnosticCode::Host);
        assert!(failure.diagnostics[0].span.is_some());
        assert_eq!(failure.sources.iter().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_importer_resolves_from_canonical_parent_and_reports_its_source() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "entry/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"link/book.dsl\" as book\n",
                "user",
            ),
        );
        let canonical_book = fixture.write(
            "actual/book/book.dsl",
            &workspace(
                "Book",
                "test.book",
                "    !external \"dep.dsl\" as dep\n",
                "orders",
            ),
        );
        fixture.write(
            "entry/link/dep.dsl",
            &workspace("Wrong", "test.wrong", "", "wrong"),
        );
        fixture.write(
            "entry/dep.dsl",
            &workspace("Entry-relative decoy", "test.entry_decoy", "", "wrong"),
        );
        std::os::unix::fs::symlink(&canonical_book, fixture.0.join("entry/link/book.dsl")).unwrap();

        let failure = load(&entry, std::slice::from_ref(&fixture.0)).unwrap_err();
        let diagnostic = &failure.diagnostics[0];
        let span = diagnostic.span.as_ref().unwrap();
        assert_eq!(diagnostic.code, DiagnosticCode::Host);
        assert!(
            diagnostic.message.contains("actual/book/dep.dsl"),
            "{diagnostic:?}"
        );
        assert_eq!(
            failure.sources.get(&span.source_id).unwrap().name,
            fs::canonicalize(canonical_book).unwrap().to_string_lossy()
        );
    }

    #[test]
    fn source_ids_are_entry_relative_and_escape_identity_delimiters() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.0.join("company")).unwrap();
        let root = fs::canonicalize(fixture.0.join("company")).unwrap();
        let ids = [
            (fixture.0.join("company/main.dsl"), "main.dsl"),
            (fixture.0.join("bookshop/book.dsl"), "../bookshop/book.dsl"),
            (
                fixture.0.join("bookshop/a%#雪.dsl"),
                "../bookshop/a%25%23%E9%9B%AA.dsl",
            ),
        ];
        for (path, expected) in ids {
            assert_eq!(source_id(&root, &path).unwrap().0, expected);
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let invalid = root.join(std::ffi::OsString::from_vec(vec![b'x', 0xff]));
            assert_eq!(
                source_id(&root, &invalid).unwrap_err().code,
                DiagnosticCode::Host
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn canonical_symlink_imports_share_one_source_identity() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"target.dsl\" as target\n    !external \"alias.dsl\" as alias\n",
                "user",
            ),
        );
        fixture.write(
            "target.dsl",
            &workspace("Target", "test.target", "", "orders"),
        );
        std::os::unix::fs::symlink(fixture.0.join("target.dsl"), fixture.0.join("alias.dsl"))
            .unwrap();

        let loaded = load(&entry, &[]).unwrap();
        assert_eq!(loaded.sources.iter().count(), 2);
        assert_eq!(loaded.composition.units.len(), 2);
        assert_eq!(
            loaded.composition.imports[0].target,
            loaded.composition.imports[1].target
        );
    }

    #[test]
    fn requires_explicit_sibling_roots_and_rejects_symlink_escape() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "main/main.kontur",
            &workspace(
                "Main",
                "test.main",
                "    !external \"../sibling/book.kontur\" as book\n",
                "user",
            ),
        );
        let sibling_root = fixture.0.join("sibling");
        fs::create_dir_all(&sibling_root).unwrap();
        fs::write(
            sibling_root.join("book.kontur"),
            workspace("Book", "test.book", "", "orders"),
        )
        .unwrap();
        let denied = load(&entry, &[]).unwrap_err();
        assert!(
            denied.diagnostics[0]
                .message
                .contains("outside the allowed roots")
        );
        assert_eq!(denied.sources.iter().count(), 1);
        assert!(load(&entry, std::slice::from_ref(&sibling_root)).is_ok());

        let bookish = fixture.0.join("bookish");
        fs::create_dir_all(&bookish).unwrap();
        fs::write(
            bookish.join("book.kontur"),
            workspace("Bookish", "test.bookish", "", "orders"),
        )
        .unwrap();
        let prefix_entry = fixture.write(
            "main/prefix.kontur",
            &workspace(
                "Prefix",
                "test.prefix",
                "    !external \"../bookish/book.kontur\" as book\n",
                "user",
            ),
        );
        let prefix_denied = load(&prefix_entry, std::slice::from_ref(&sibling_root)).unwrap_err();
        assert!(
            prefix_denied.diagnostics[0]
                .message
                .contains("outside the allowed roots")
        );

        #[cfg(unix)]
        {
            let link_root = fixture.0.join("main/link");
            std::os::unix::fs::symlink(&sibling_root, &link_root).unwrap();
            let linked_entry = fixture.write(
                "main/linked.kontur",
                &workspace(
                    "Linked",
                    "test.linked",
                    "    !external \"link/book.kontur\" as book\n",
                    "user",
                ),
            );
            let denied = load(&linked_entry, &[]).unwrap_err();
            assert!(
                denied.diagnostics[0]
                    .message
                    .contains("outside the allowed roots")
            );
        }
    }

    #[test]
    fn transitive_imports_require_their_own_allowed_root() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "company/main.dsl",
            &workspace(
                "Company",
                "test.company",
                "    !external \"../bookshop/book.dsl\" as bookshop\n",
                "user",
            ),
        );
        fixture.write(
            "bookshop/book.dsl",
            &workspace(
                "Bookshop",
                "test.bookshop",
                "    !external \"../platform/platform.dsl\" as platform\n",
                "orders",
            ),
        );
        fixture.write(
            "platform/platform.dsl",
            &workspace("Platform", "test.platform", "", "database"),
        );
        let bookshop_root = fixture.0.join("bookshop");
        let platform_root = fixture.0.join("platform");

        let denied = load(&entry, std::slice::from_ref(&bookshop_root)).unwrap_err();
        assert!(
            denied.diagnostics[0]
                .message
                .contains("outside the allowed roots")
        );
        assert_eq!(denied.sources.iter().count(), 2);
        assert!(load(&entry, &[bookshop_root, platform_root]).is_ok());
    }

    #[test]
    fn reports_import_cycles_and_missing_files_at_the_import_occurrence() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "cycle/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"book.dsl\" as book\n",
                "user",
            ),
        );
        fixture.write(
            "cycle/book.dsl",
            &workspace(
                "Book",
                "test.book",
                "    !external \"main.dsl\" as main\n",
                "orders",
            ),
        );
        let cycle = load(&entry, &[]).unwrap_err();
        assert_eq!(cycle.diagnostics[0].code, DiagnosticCode::Composition);
        assert!(cycle.diagnostics[0].span.is_some());
        assert!(!cycle.diagnostics[0].related.is_empty());
        assert_eq!(cycle.sources.iter().count(), 2);

        let missing_entry = fixture.write(
            "missing/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"absent.dsl\" as absent\n",
                "user",
            ),
        );
        let missing = load(&missing_entry, &[]).unwrap_err();
        assert_eq!(missing.diagnostics[0].code, DiagnosticCode::Host);
        assert!(missing.diagnostics[0].span.is_some());
        assert_eq!(missing.sources.iter().count(), 1);
        assert!(missing.dependencies.iter().any(|dependency| {
            dependency.path.ends_with("absent.dsl")
                && dependency.state == DependencyState::Missing
                && dependency.source_id.is_none()
        }));

        let directory_entry = fixture.write(
            "directory/main.dsl",
            &workspace(
                "Main",
                "test.directory",
                "    !external \"child\" as child\n",
                "user",
            ),
        );
        fs::create_dir(fixture.0.join("directory/child")).unwrap();
        let directory = load(&directory_entry, &[]).unwrap_err();
        assert!(
            directory.diagnostics[0]
                .message
                .contains("not a regular file")
        );
    }

    #[test]
    fn rejects_remote_forms_and_invalid_utf8_before_parsing_targets() {
        let fixture = Fixture::new();
        for (index, path) in [
            "https://example.test/book.dsl",
            "ssh://example.test/book.dsl",
            "git@github.example:team/book.git",
            "/absolute/book.dsl",
        ]
        .into_iter()
        .enumerate()
        {
            let entry = fixture.write(
                &format!("remote-{index}/main.dsl"),
                &workspace(
                    "Main",
                    &format!("test.remote{index}"),
                    &format!("    !external \"{path}\" as book\n"),
                    "user",
                ),
            );
            let failure = load(&entry, &[]).unwrap_err();
            assert_eq!(
                failure.diagnostics[0].code,
                DiagnosticCode::UnsupportedFeature
            );
        }

        let invalid = fixture.write(
            "invalid/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"book.dsl\" as book\n",
                "user",
            ),
        );
        fs::write(fixture.0.join("invalid/book.dsl"), [0xff, 0xfe]).unwrap();
        let failure = load(&invalid, &[]).unwrap_err();
        assert_eq!(failure.diagnostics[0].code, DiagnosticCode::Host);
        assert_eq!(failure.sources.iter().count(), 1);
        assert!(failure.dependencies.iter().any(|dependency| {
            dependency.path.ends_with("book.dsl")
                && dependency.state == DependencyState::Unreadable
                && dependency.source_id.is_some()
        }));
    }

    #[test]
    fn invalid_dependency_keeps_its_source_for_location_conversion() {
        let fixture = Fixture::new();
        let entry = fixture.write(
            "invalid/main.dsl",
            &workspace(
                "Main",
                "test.main",
                "    !external \"book.dsl\" as book\n",
                "user",
            ),
        );
        let dependency = fixture.write(
            "invalid/book.dsl",
            "workspace \"Broken\" {\n  nope = ???\n}\n",
        );
        let failure = load(&entry, &[]).unwrap_err();
        let source_id = source_id(&fixture.0.join("invalid"), &dependency).unwrap();
        assert!(failure.sources.get(&source_id).is_some());
        assert_eq!(
            failure.diagnostics[0].span.as_ref().unwrap().source_id,
            source_id
        );
        assert!(failure.dependencies.iter().any(|dependency| {
            dependency.source_id.as_ref() == Some(&source_id)
                && dependency.state == DependencyState::Loaded
        }));
    }

    #[test]
    fn enforces_the_file_limit_at_the_exact_byte_boundary() {
        let fixture = Fixture::new();
        let base = workspace("Main", "test.main", "", "user");
        let padded = |target_len: usize| {
            let padding_len = target_len - base.len() - 9;
            let mut text = base.clone();
            let insert_at = text.find('\n').unwrap() + 1;
            text.insert_str(insert_at, &format!("    /*{}*/\n", "x".repeat(padding_len)));
            assert_eq!(text.len(), target_len);
            text
        };
        let exact = fixture.write("exact.dsl", &padded(MAX_FILE_BYTES));
        assert!(load(&exact, &[]).is_ok());

        let over = fixture.write("over.dsl", &padded(MAX_FILE_BYTES + 1));
        let failure = load(&over, &[]).unwrap_err();
        assert!(failure.diagnostics[0].message.contains("5 MiB file limit"));
    }

    #[test]
    fn enforces_the_composition_text_limit_at_the_exact_byte_boundary() {
        fn write_chain(fixture: &Fixture, last_extra_byte: bool) -> PathBuf {
            let directory = fixture.0.join(if last_extra_byte {
                "over-total"
            } else {
                "exact-total"
            });
            fs::create_dir_all(&directory).unwrap();
            for index in 0..5 {
                let imports = if index < 4 {
                    format!("    !external \"{}.dsl\" as next\n", index + 1)
                } else {
                    String::new()
                };
                let base = workspace(
                    &format!("W{index}"),
                    &format!("test.w{index}"),
                    &imports,
                    &format!("item{index}"),
                );
                let target = 4 * 1024 * 1024 + usize::from(last_extra_byte && index == 4);
                let padding_len = target - base.len() - 9;
                let mut text = base;
                let insert_at = text.find('\n').unwrap() + 1;
                text.insert_str(insert_at, &format!("    /*{}*/\n", "x".repeat(padding_len)));
                assert_eq!(text.len(), target);
                fs::write(directory.join(format!("{index}.dsl")), text).unwrap();
            }
            directory.join("0.dsl")
        }

        let fixture = Fixture::new();
        let exact = write_chain(&fixture, false);
        assert_eq!(load(&exact, &[]).unwrap().sources.iter().count(), 5);
        let over = write_chain(&fixture, true);
        let failure = load(&over, &[]).unwrap_err();
        assert!(
            failure.diagnostics[0]
                .message
                .contains("20 MiB total text limit")
        );
    }

    #[test]
    fn enforces_source_count_and_import_depth_limits() {
        fn fanout(fixture: &Fixture, imports: usize) -> PathBuf {
            let directory = fixture.0.join(format!("fanout-{imports}"));
            fs::create_dir_all(&directory).unwrap();
            let declarations = (1..=imports)
                .map(|index| format!("    !external \"w{index}.dsl\" as w{index}\n"))
                .collect::<String>();
            fs::write(
                directory.join("main.dsl"),
                workspace("Main", "test.main", &declarations, "user"),
            )
            .unwrap();
            for index in 1..=imports {
                fs::write(
                    directory.join(format!("w{index}.dsl")),
                    workspace(&format!("W{index}"), &format!("test.w{index}"), "", "item"),
                )
                .unwrap();
            }
            directory.join("main.dsl")
        }

        fn chain(fixture: &Fixture, depth: usize) -> PathBuf {
            let directory = fixture.0.join(format!("chain-{depth}"));
            fs::create_dir_all(&directory).unwrap();
            for index in 0..=depth {
                let imports = if index < depth {
                    format!("    !external \"w{}.dsl\" as next\n", index + 1)
                } else {
                    String::new()
                };
                let name = if index == 0 {
                    "main.dsl".to_owned()
                } else {
                    format!("w{index}.dsl")
                };
                fs::write(
                    directory.join(name),
                    workspace(
                        &format!("W{index}"),
                        &format!("test.w{index}"),
                        &imports,
                        "item",
                    ),
                )
                .unwrap();
            }
            directory.join("main.dsl")
        }

        let fixture = Fixture::new();
        let max_sources = fanout(&fixture, 127);
        assert_eq!(
            load(&max_sources, &[]).unwrap().sources.iter().count(),
            MAX_SOURCES
        );
        let too_many = fanout(&fixture, 128);
        assert!(
            load(&too_many, &[]).unwrap_err().diagnostics[0]
                .message
                .contains("128 distinct source files")
        );

        assert!(load(&chain(&fixture, MAX_IMPORT_DEPTH), &[]).is_ok());
        assert!(
            load(&chain(&fixture, MAX_IMPORT_DEPTH + 1), &[])
                .unwrap_err()
                .diagnostics[0]
                .message
                .contains("32 imports")
        );
    }
}
