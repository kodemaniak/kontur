use std::fs;
use std::io::{ErrorKind, Write};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn dsl(label: &str) -> String {
    format!(
        r#"workspace "Δ workspace" {{
    !impliedRelationships false
    model {{
        user = person "User"
        system = softwareSystem "System" "System description" {{
            app = container "Application"
        }}
        relationship_id = user -> app "{label}"
    }}
    views {{ container system "main" {{ include user app }} }}
}}"#
    )
}

fn frame(revision: u64, document_uri: &str, text: &str) -> Vec<u8> {
    json_frame(json!({
        "schemaVersion": 3,
        "revision": revision,
        "entryUri": document_uri,
        "documents": [{ "documentUri": document_uri, "text": text }],
        "allowedRoots": [],
        "selection": null,
    }))
}

fn composition_frame(
    revision: u64,
    entry_uri: &str,
    documents: Vec<(&str, &str)>,
    allowed_roots: &[String],
) -> Vec<u8> {
    json_frame(json!({
        "schemaVersion": 3,
        "revision": revision,
        "entryUri": entry_uri,
        "documents": documents.into_iter().map(|(document_uri, text)| {
            json!({"documentUri": document_uri, "text": text})
        }).collect::<Vec<_>>(),
        "allowedRoots": allowed_roots,
        "selection": null,
    }))
}

fn json_frame(value: Value) -> Vec<u8> {
    let mut frame = serde_json::to_vec(&value).unwrap();
    frame.push(b'\n');
    frame
}

fn protocol_request() -> Value {
    json!({
        "schemaVersion": 3,
        "revision": 1,
        "entryUri": "file:///test.dsl",
        "documents": [{"documentUri":"file:///test.dsl", "text":dsl("test")}],
        "allowedRoots": [],
        "selection": null,
    })
}

fn run_service(frames: &[Vec<u8>], split_first_frame: bool) -> (Output, Option<ErrorKind>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kontur"))
        .arg("preview-service")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut input_error = None;
    for (index, frame) in frames.iter().enumerate() {
        let chunks: Vec<&[u8]> = if split_first_frame && index == 0 {
            frame.chunks(1).collect()
        } else {
            vec![frame]
        };
        for chunk in chunks {
            if let Err(error) = stdin.write_all(chunk).and_then(|()| stdin.flush()) {
                input_error = Some(error.kind());
                break;
            }
        }
        if input_error.is_some() {
            break;
        }
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    (output, input_error)
}

fn responses(output: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON response per line"))
        .collect()
}

fn expect_protocol_failure(frame: &[u8]) {
    let (output, _) = run_service(&[frame.to_vec()], false);
    assert!(
        !output.status.success(),
        "invalid protocol frame was accepted"
    );
    assert!(
        output.stdout.is_empty(),
        "protocol failure fabricated a response"
    );
    assert!(
        !output.stderr.is_empty(),
        "protocol failure needs an operational diagnostic"
    );
}

#[test]
fn preview_service_compiles_chunked_snapshots_without_reading_or_changing_the_file() {
    let path =
        std::env::temp_dir().join(format!("kontur-preview-service-{}.dsl", std::process::id()));
    let uri = format!("file://{}", path.display());
    let saved_text = dsl("saved label");
    let buffer_text = dsl("unsaved Δ label");
    fs::write(&path, &saved_text).unwrap();
    let canonical_source = fs::canonicalize(&path)
        .unwrap()
        .to_string_lossy()
        .to_string();
    let second_path = std::env::temp_dir().join(format!(
        "kontur-preview-service-second-{}.dsl",
        std::process::id()
    ));
    fs::write(&second_path, dsl("second disk")).unwrap();
    let second_source = fs::canonicalize(&second_path)
        .unwrap()
        .to_string_lossy()
        .to_string();
    let second_uri = format!("file://{}", second_path.display());
    let requests = [
        frame(1, &uri, &buffer_text),
        frame(2, &second_uri, &dsl("second buffer")),
    ];

    let (output, input_error) = run_service(&requests, true);
    let unchanged_file = fs::read_to_string(&path).unwrap();
    let _ = fs::remove_file(path);
    let _ = fs::remove_file(second_path);
    assert!(
        output.status.success(),
        "service should accept snapshots: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        input_error, None,
        "service closed stdin before all frames arrived"
    );
    assert_eq!(
        unchanged_file, saved_text,
        "service must not modify the saved file"
    );

    let responses = responses(&output);
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["revision"], 1);
    assert_eq!(responses[0]["entryUri"], uri);
    assert_eq!(responses[0]["result"]["status"], "ok");
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["id"],
        "relationship_id"
    );
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["label"],
        "unsaved Δ label"
    );
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["source"]["file"],
        canonical_source
    );
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["source"]["line"],
        8
    );
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["source"]["column"],
        9
    );
    assert_eq!(
        responses[0]["result"]["view"]["relationships"][0]["source"]["endColumn"],
        buffer_text.lines().nth(7).unwrap().chars().count() + 1
    );
    assert_eq!(responses[1]["revision"], 2);
    assert_eq!(responses[1]["entryUri"], second_uri);
    assert_eq!(responses[1]["result"]["status"], "ok");
    assert_eq!(
        responses[1]["result"]["view"]["relationships"][0]["source"]["file"],
        second_source
    );
}

#[test]
fn preview_service_recovers_after_a_source_error_without_restarting() {
    let path = std::env::temp_dir().join(format!("kontur-recovery-{}.dsl", std::process::id()));
    fs::write(&path, dsl("saved")).unwrap();
    let canonical_source = fs::canonicalize(&path)
        .unwrap()
        .to_string_lossy()
        .to_string();
    let uri = format!("file://{}", path.display());
    let valid = dsl("before");
    let invalid = valid.replace(
        "!impliedRelationships false",
        "!impliedRelationships false\n    !unsupportedDirective",
    );
    let corrected = dsl("after");
    let requests = [
        frame(1, &uri, &valid),
        frame(2, &uri, &invalid),
        frame(3, &uri, &corrected),
    ];

    let (output, input_error) = run_service(&requests, false);
    assert!(
        output.status.success(),
        "source errors should not stop the service: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        input_error, None,
        "service closed stdin before all frames arrived"
    );
    let responses = responses(&output);
    let _ = fs::remove_file(path);
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[0]["result"]["status"], "ok");
    assert_eq!(responses[1]["result"]["status"], "error");
    assert_eq!(
        responses[1]["result"]["diagnostics"][0]["code"],
        "unsupported-feature"
    );
    assert_eq!(
        responses[1]["result"]["diagnostics"][0]["location"]["file"],
        canonical_source
    );
    assert_eq!(
        responses[1]["result"]["diagnostics"][0]["location"]["line"],
        3
    );
    assert!(responses[1]["result"].get("view").is_none());
    assert_eq!(responses[2]["result"]["status"], "ok");
    assert_eq!(responses[2]["revision"], 3);
    assert_eq!(
        responses[2]["result"]["view"]["relationships"][0]["label"],
        "after"
    );
}

#[test]
fn preview_service_rejects_malformed_and_truncated_frames_but_accepts_clean_eof() {
    expect_protocol_failure(b"{\n");
    let truncated = frame(1, "file:///truncated.dsl", &dsl("incomplete"));
    expect_protocol_failure(&truncated[..truncated.len() - 1]);

    let (output, _) = run_service(&[], false);
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn preview_service_rejects_unknown_schema_versions() {
    let mut request = protocol_request();
    request["schemaVersion"] = json!(1);
    expect_protocol_failure(&json_frame(request));
}

#[test]
fn preview_service_rejects_unknown_envelope_fields() {
    let mut request = protocol_request();
    request["unexpected"] = json!(true);
    expect_protocol_failure(&json_frame(request));
}

#[test]
fn preview_service_rejects_zero_or_unsafe_revisions_and_empty_uris() {
    for (field, value) in [
        ("revision", json!(0)),
        ("revision", json!(9_007_199_254_740_992_u64)),
        ("entryUri", json!("")),
    ] {
        let mut request = protocol_request();
        request[field] = value;
        expect_protocol_failure(&json_frame(request));
    }
}

#[test]
fn preview_service_rejects_wrong_field_types_and_missing_fields() {
    let mut wrong_type = protocol_request();
    wrong_type["revision"] = json!("1");
    expect_protocol_failure(&json_frame(wrong_type));

    let mut missing = protocol_request();
    missing.as_object_mut().unwrap().remove("documents");
    expect_protocol_failure(&json_frame(missing));
}

#[test]
fn preview_service_rejects_nonlocal_or_ambiguous_request_uris() {
    for uri in [
        "https://example.test/workspace.dsl",
        "file://remote-host/workspace.dsl",
        "file:///workspace.dsl?revision=1",
        "file:///workspace.dsl#section",
        "file:///workspace%2G.dsl",
    ] {
        let mut request = protocol_request();
        request["entryUri"] = json!(uri);
        expect_protocol_failure(&json_frame(request));
    }

    let mut duplicate = protocol_request();
    duplicate["documents"] = json!([
        {"documentUri":"file:///workspace.dsl", "text":dsl("first")},
        {"documentUri":"file:///workspace.dsl", "text":dsl("second")}
    ]);
    expect_protocol_failure(&json_frame(duplicate));
}

#[test]
fn preview_service_rejects_excess_document_and_root_counts_and_nested_fields() {
    let mut excess_documents = protocol_request();
    excess_documents["documents"] = json!(
        (0..129)
            .map(|_| json!({"documentUri":"file:///workspace.dsl", "text":""}))
            .collect::<Vec<_>>()
    );
    expect_protocol_failure(&json_frame(excess_documents));

    let mut excess_roots = protocol_request();
    excess_roots["allowedRoots"] = json!((0..129).map(|_| "file:///workspace").collect::<Vec<_>>());
    expect_protocol_failure(&json_frame(excess_roots));

    let mut nested_field = protocol_request();
    nested_field["documents"][0]["unexpected"] = json!(true);
    expect_protocol_failure(&json_frame(nested_field));
}

#[test]
fn preview_service_returns_a_recoverable_error_for_a_missing_entry_file() {
    let path = std::env::temp_dir().join(format!(
        "kontur-preview-missing-entry-{}.dsl",
        std::process::id()
    ));
    let uri = format!("file://{}", path.display());
    let (output, _) = run_service(&[frame(1, &uri, &dsl("unsaved"))], false);
    assert!(output.status.success());
    let response = &responses(&output)[0];
    assert_eq!(response["result"]["status"], "error");
    assert!(response["result"]["diagnostics"][0]["location"].is_null());
    assert!(response["dependencies"].as_array().unwrap().is_empty());
}

#[test]
fn preview_service_rejects_oversized_input_frames() {
    let oversized_text = "x".repeat(5 * 1024 * 1024 + 1);
    expect_protocol_failure(&frame(1, "file:///large-input.dsl", &oversized_text));
}

#[test]
fn preview_service_rejects_overlong_entry_uris_before_loading() {
    let large_uri = format!("file://{}", "u".repeat(1_100_000));
    let oversized_result = frame(1, &large_uri, &dsl("large output"));
    let (output, _) = run_service(&[oversized_result], false);
    assert!(
        !output.status.success(),
        "oversized result frame was written"
    );
    assert!(
        output.stdout.is_empty(),
        "oversized result was partially written"
    );
    assert!(
        !output.stderr.is_empty(),
        "oversized result needs an operational diagnostic"
    );
}

#[test]
fn preview_service_accepts_valid_encoded_frames_larger_than_five_mib() {
    let path = std::env::temp_dir().join(format!(
        "kontur-preview-large-frame-{}.dsl",
        std::process::id()
    ));
    fs::write(&path, dsl("saved")).unwrap();
    let text = format!("{}{}", dsl("large frame"), "\n".repeat(2_650_000));
    let uri = format!("file://{}", path.display());
    let frame = frame(1, &uri, &text);
    assert!(frame.len() > 5 * 1024 * 1024);
    let (output, _) = run_service(&[frame], false);
    let _ = fs::remove_file(path);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(responses(&output)[0]["result"]["status"], "ok");
}

#[test]
fn preview_service_compiles_namespaced_external_workspaces() {
    let root = std::env::temp_dir().join(format!("kontur-preview-composed-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let namespaced = dsl("test").replace(
        "    !impliedRelationships false",
        "    namespace \"acme.test\"\n    !impliedRelationships false",
    );
    let imported = dsl("test")
        .replace(
            "    !impliedRelationships false",
            "    !external \"other.kontur\" as other\n    !impliedRelationships false",
        )
        .replace("\"main\"", "\"dependency-view\"");
    let namespaced_path = root.join("namespaced.dsl");
    let imported_path = root.join("imported.dsl");
    fs::write(&namespaced_path, &namespaced).unwrap();
    fs::write(&imported_path, &imported).unwrap();
    fs::write(root.join("other.kontur"), dsl("other")).unwrap();
    let frames = [
        frame(
            1,
            &format!("file://{}", namespaced_path.display()),
            &namespaced,
        ),
        frame(2, &format!("file://{}", imported_path.display()), &imported),
    ];
    let (output, _) = run_service(&frames, false);
    let _ = fs::remove_dir_all(root);
    assert!(output.status.success());
    let responses = responses(&output);
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["result"]["schemaVersion"], 4);
    assert_eq!(
        responses[0]["result"]["status"], "ok",
        "{:#?}",
        responses[0]
    );
    assert_eq!(responses[1]["result"]["schemaVersion"], 4);
    assert_eq!(responses[1]["result"]["status"], "ok");
    assert_eq!(responses[1]["result"]["view"]["key"], "dependency-view");
    assert_eq!(responses[1]["dependencies"].as_array().unwrap().len(), 2);
}

#[test]
fn expanded_service_returns_views_selection_projection_and_claim_conflicts() {
    let root = std::env::temp_dir().join(format!("kontur-expanded-service-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let entry = root.join("company.kontur");
    fs::write(
        &entry,
        include_str!("../../../examples/migration/company.kontur"),
    )
    .unwrap();
    fs::write(
        root.join("bookshop.kontur"),
        include_str!("../../../examples/migration/bookshop.kontur"),
    )
    .unwrap();
    fs::write(
        root.join("platform.kontur"),
        include_str!("../../../examples/migration/platform.kontur"),
    )
    .unwrap();
    let entry_uri = format!("file://{}", entry.display());
    let root_uri = format!("file://{}", root.display());
    let request = json_frame(json!({
        "schemaVersion": 3,
        "revision": 9,
        "entryUri": entry_uri,
        "documents": [],
        "allowedRoots": [root_uri],
        "selection": null,
    }));
    let (output, _) = run_service(&[request], false);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let response = &responses(&output)[0];
    assert_eq!(response["schemaVersion"], 3);
    assert_eq!(response["result"]["schemaVersion"], 5);
    assert_eq!(response["result"]["status"], "ok");
    assert_eq!(response["result"]["views"].as_array().unwrap().len(), 8);
    assert_eq!(
        response["result"]["selection"]["viewKey"],
        "Company landscape"
    );
    assert_eq!(response["result"]["projection"]["kind"], "landscape");
    assert!(response["result"]["claims"]["correlations"][0]["description"]["status"] == "conflict");
    assert!(
        response["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|dependency| {
                dependency["sourceId"].as_str().is_some()
                    && dependency["documentUri"]
                        .as_str()
                        .is_some_and(|uri| uri.ends_with("bookshop.kontur"))
            })
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn expanded_service_honors_selection_parameters_and_rejects_missing_views() {
    let root =
        std::env::temp_dir().join(format!("kontur-expanded-selection-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let entry = root.join("company.kontur");
    fs::write(
        &entry,
        include_str!("../../../examples/migration/company.kontur"),
    )
    .unwrap();
    fs::write(
        root.join("bookshop.kontur"),
        include_str!("../../../examples/migration/bookshop.kontur"),
    )
    .unwrap();
    fs::write(
        root.join("platform.kontur"),
        include_str!("../../../examples/migration/platform.kontur"),
    )
    .unwrap();
    let entry_uri = format!("file://{}", entry.display());
    let root_uri = format!("file://{}", root.display());
    let request = |revision, view_key: &str, parameters| {
        json_frame(json!({
            "schemaVersion": 3,
            "revision": revision,
            "entryUri": entry_uri,
            "documents": [],
            "allowedRoots": [root_uri],
            "selection": {"viewKey": view_key, "parameters": parameters},
        }))
    };
    let (output, _) = run_service(
        &[
            request(
                10,
                "Production deployment",
                json!({"environment": "bookshop.kontur#development", "stage": "dev"}),
            ),
            request(11, "missing", json!({})),
        ],
        false,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let responses = responses(&output);
    assert_eq!(
        responses[0]["result"]["status"], "ok",
        "{:#?}",
        responses[0]
    );
    assert_eq!(
        responses[0]["result"]["selection"]["viewKey"],
        "Production deployment"
    );
    assert_eq!(
        responses[0]["result"]["projection"]["environmentId"],
        "bookshop.kontur#development"
    );
    assert_eq!(responses[0]["result"]["projection"]["stage"], "dev");
    assert_eq!(responses[1]["result"]["schemaVersion"], 5);
    assert_eq!(responses[1]["result"]["status"], "error");
    assert!(
        responses[1]["result"]["diagnostics"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn preview_service_uses_reachable_dependency_snapshots_and_recovers_missing_targets() {
    let root = std::env::temp_dir().join(format!("kontur-preview-recovery-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let company = root.join("company files");
    let bookshop = root.join("bookshop Δ#1");
    fs::create_dir_all(&company).unwrap();
    fs::create_dir_all(&bookshop).unwrap();
    let entry = company.join("main.dsl");
    let dependency = bookshop.join("book shop.kontur");
    let entry_text = "workspace \"Company\" {\n    !external \"../bookshop Δ#1/book shop.kontur\" as bookshop\n    !impliedRelationships false\n    model {\n        customer = person \"Customer\"\n        orders_relationship = customer -> bookshop.app \"Places an order\"\n    }\n    views { container bookshop.system \"main\" { include customer bookshop.app } }\n}\n".to_owned();
    let disk_dependency = dsl("saved label");
    let buffer_dependency = disk_dependency.replace(
        "app = container \"Application\"",
        "app = container \"Unsaved Orders\"",
    );
    fs::write(&entry, &entry_text).unwrap();
    fs::write(&dependency, &disk_dependency).unwrap();
    let entry_uri = format!("file://{}", entry.display())
        .replace(' ', "%20")
        .replace('Δ', "%CE%94")
        .replace('#', "%23");
    let dependency_uri = format!("file://{}", dependency.display())
        .replace(' ', "%20")
        .replace('Δ', "%CE%94")
        .replace('#', "%23");
    let allowed_root = format!("file://{}", bookshop.display())
        .replace(' ', "%20")
        .replace('Δ', "%CE%94")
        .replace('#', "%23");
    let requests = [
        composition_frame(
            1,
            &entry_uri,
            vec![
                (&entry_uri, &entry_text),
                (&dependency_uri, &buffer_dependency),
            ],
            std::slice::from_ref(&allowed_root),
        ),
        composition_frame(
            2,
            &entry_uri,
            vec![(&entry_uri, &entry_text)],
            std::slice::from_ref(&allowed_root),
        ),
    ];
    fs::remove_file(&dependency).unwrap();
    let (missing_output, _) = run_service(&requests[1..], false);
    assert!(missing_output.status.success());
    let missing = responses(&missing_output);
    assert_eq!(missing[0]["result"]["status"], "error");
    assert!(
        missing[0]["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|dependency| {
                dependency["state"] == "missing" && dependency["documentUri"] == dependency_uri
            }),
        "unexpected missing response: {missing:?}"
    );

    fs::write(&dependency, &disk_dependency).unwrap();
    let (output, _) = run_service(&requests[..1], false);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let result = &responses(&output)[0];
    assert_eq!(result["result"]["status"], "ok");
    assert_eq!(
        result["result"]["view"]["elements"][1]["name"],
        "Unsaved Orders"
    );
    assert_eq!(fs::read_to_string(&dependency).unwrap(), disk_dependency);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn preview_service_returns_composed_failures_and_recovers_after_dependency_correction() {
    let root = std::env::temp_dir().join(format!("kontur-preview-invalid-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let entry = root.join("company.dsl");
    let dependency = root.join("bookshop.kontur");
    let entry_text = dsl("company label").replace(
        "    !impliedRelationships false",
        "    !external \"bookshop.kontur\" as bookshop\n    !impliedRelationships false",
    );
    let valid_dependency = dsl("bookshop label");
    fs::write(&entry, &entry_text).unwrap();
    fs::write(&dependency, &valid_dependency).unwrap();
    let entry_uri = format!("file://{}", entry.display());
    let dependency_uri = format!("file://{}", dependency.display());
    let invalid_dependency = "workspace \"Broken\" {\n  nope = ???\n}\n";
    let requests = [
        composition_frame(
            1,
            &entry_uri,
            vec![
                (&entry_uri, &entry_text),
                (&dependency_uri, &valid_dependency),
            ],
            &[],
        ),
        composition_frame(
            2,
            &entry_uri,
            vec![
                (&entry_uri, &entry_text),
                (&dependency_uri, invalid_dependency),
            ],
            &[],
        ),
        composition_frame(
            3,
            &entry_uri,
            vec![
                (&entry_uri, &entry_text),
                (&dependency_uri, &valid_dependency),
            ],
            &[],
        ),
    ];
    let (output, _) = run_service(&requests, false);
    let _ = fs::remove_dir_all(root);
    assert!(output.status.success());
    let responses = responses(&output);
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[0]["result"]["schemaVersion"], 4);
    assert_eq!(responses[0]["result"]["status"], "ok");
    assert_eq!(responses[1]["result"]["schemaVersion"], 4);
    assert_eq!(responses[1]["result"]["status"], "error");
    assert_eq!(
        responses[1]["result"]["diagnostics"][0]["location"]["file"],
        dependency.display().to_string()
    );
    assert_eq!(responses[1]["dependencies"][1]["state"], "loaded");
    assert_eq!(responses[2]["result"]["status"], "ok");
}
