use std::fs;
use std::process::Command;

const EXAMPLE: &str = include_str!("../../../examples/orders-payments/workspace.dsl");

fn temp_file(name: &str, contents: &str) -> String {
    let path = std::env::temp_dir().join(format!("kontur-{}-{name}.dsl", std::process::id()));
    fs::write(&path, contents).unwrap();
    path.to_string_lossy().into_owned()
}

fn invoke(args: &[&str]) -> (i32, serde_json::Value) {
    invoke_from(args, &std::env::current_dir().unwrap())
}

fn invoke_from(args: &[&str], current_dir: &std::path::Path) -> (i32, serde_json::Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_kontur"))
        .args(args)
        .current_dir(current_dir)
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(128),
        serde_json::from_slice(&output.stdout).expect("one JSON document on stdout"),
    )
}

#[test]
fn successful_view_emits_versioned_renderer_neutral_json() {
    let path = temp_file("success", EXAMPLE);
    let (status, json) = invoke(&["view", &path, "--view", "orders-payments"]);
    let _ = fs::remove_file(&path);
    assert_eq!(status, 0);
    assert_eq!(json["schemaVersion"], 1);
    assert_eq!(json["status"], "ok");
    assert_eq!(json["view"]["elements"].as_array().unwrap().len(), 7);
    assert_eq!(json["view"]["boundaries"].as_array().unwrap().len(), 3);
    assert_eq!(json["view"]["relationships"].as_array().unwrap().len(), 9);
    assert!(json["view"]["elements"][0]["source"]["line"].is_number());
}

#[test]
fn namespace_only_entry_uses_schema_three_and_source_ids() {
    let path = temp_file(
        "namespaced",
        r#"workspace "Named" {
    namespace "acme.named"
    !impliedRelationships false
    model { system = softwareSystem "System" { app = container "App" } }
    views { container system "main" { include app } }
}"#,
    );
    let (status, json) = invoke(&["view", &path, "--view", "main"]);
    let _ = fs::remove_file(&path);
    assert_eq!(status, 0, "{json}");
    assert_eq!(json["schemaVersion"], 4);
    let filename = std::path::Path::new(&path)
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(json["mainWorkspaceId"], filename);
    assert_eq!(json["view"]["elements"][0]["id"], format!("{filename}#app"));
}

#[test]
fn composed_view_uses_schema_four_and_reports_direct_import_aliases() {
    let root = std::env::temp_dir().join(format!("kontur-compose-cli-{}", std::process::id()));
    let company_dir = root.join("company");
    let bookshop_dir = root.join("bookshop");
    let elsewhere = root.join("elsewhere");
    fs::create_dir_all(&company_dir).unwrap();
    fs::create_dir_all(&bookshop_dir).unwrap();
    fs::create_dir_all(&elsewhere).unwrap();
    let company = company_dir.join("company.dsl");
    let bookshop = bookshop_dir.join("bookshop.dsl");
    fs::write(
        &company,
        r#"workspace "Company" {
    namespace "acme.company"
    !external "../bookshop/bookshop.dsl" as bs
    !external "../bookshop/bookshop.dsl" as bookstore
    !impliedRelationships false
    model {
        customer = person "Customer"
        ordering = customer -> platform.orders "Places order"
    }
    views { container bs.shop "main" { include customer platform.orders } }
}"#,
    )
    .unwrap();
    fs::write(
        &bookshop,
        r#"workspace "Bookshop" {
    namespace "acme.bookshop"
    !external "platform.dsl" as platform
    !impliedRelationships false
    model {
        shop = softwareSystem "Shop" {
            orders = container "Orders"
            inventory = container "Inventory"
        }
    }
    views { container shop "main" { include orders } }
}"#,
    )
    .unwrap();

    let platform = bookshop_dir.join("platform.dsl");
    fs::write(
        &platform,
        r#"workspace "Bookshop" {
    namespace "acme.bookshop"
    !impliedRelationships false
    model { shop = softwareSystem "Alternate Bookshop" { orders = container "Alternate Orders" } }
    views { container shop "alternate" { include orders } }
}"#,
    )
    .unwrap();

    // This entry-relative decoy must not satisfy Bookshop's importer-relative path.
    fs::write(
        company_dir.join("platform.dsl"),
        r#"workspace "Bookshop" {
    namespace "acme.bookshop"
    !impliedRelationships false
    model { shop = softwareSystem "Wrong Entry Platform" { orders = container "Wrong Orders" } }
    views { container shop "wrong" { include orders } }
}"#,
    )
    .unwrap();

    let (invisible_status, invisible) = invoke_from(
        &[
            "view",
            company.to_str().unwrap(),
            "--allow-root",
            bookshop_dir.to_str().unwrap(),
            "--view",
            "main",
        ],
        &elsewhere,
    );
    assert_eq!(invisible_status, 1);
    assert_eq!(invisible["schemaVersion"], 4);

    let company_with_direct_import = fs::read_to_string(&company).unwrap().replace(
        "!external \"../bookshop/bookshop.dsl\" as bs",
        "!external \"../bookshop/bookshop.dsl\" as bs\n    !external \"../bookshop/platform.dsl\" as platform",
    );
    fs::write(&company, &company_with_direct_import).unwrap();

    let (denied_status, denied) = invoke_from(
        &["view", company.to_str().unwrap(), "--view", "main"],
        &elsewhere,
    );
    assert_eq!(denied_status, 1);
    assert_eq!(denied["schemaVersion"], 4);
    assert_eq!(denied["status"], "error");
    assert_eq!(denied["diagnostics"][0]["code"], "host");

    let (status, json) = invoke_from(
        &[
            "view",
            company.to_str().unwrap(),
            "--allow-root",
            bookshop_dir.to_str().unwrap(),
            "--view",
            "main",
        ],
        &elsewhere,
    );
    assert_eq!(status, 0, "{json}");
    assert_eq!(json["status"], "ok");
    assert_eq!(json["mainWorkspaceId"], "company.dsl");
    assert_eq!(
        json["imports"],
        serde_json::json!([
            { "workspaceId": "../bookshop/bookshop.dsl", "alias": "bs" },
            { "workspaceId": "../bookshop/platform.dsl", "alias": "platform" },
            { "workspaceId": "../bookshop/bookshop.dsl", "alias": "bookstore" }
        ])
    );
    assert_eq!(json["schemaVersion"], 4);
    assert_eq!(json["workspaces"].as_array().unwrap().len(), 3);
    assert_eq!(json["view"]["elements"].as_array().unwrap().len(), 2);
    assert_eq!(
        json["view"]["elements"][1]["workspaceId"],
        "../bookshop/platform.dsl"
    );
    assert_eq!(
        json["view"]["elements"][1]["id"],
        "../bookshop/platform.dsl#orders"
    );
    assert_eq!(
        json["view"]["boundaries"][0]["workspaceId"],
        "../bookshop/platform.dsl"
    );
    assert_eq!(
        json["view"]["relationships"][0]["workspaceId"],
        "company.dsl"
    );
    assert!(
        json["view"]["elements"][1]["source"]["file"]
            .as_str()
            .unwrap()
            .ends_with("bookshop/platform.dsl")
    );

    let (standalone_status, standalone) = invoke_from(
        &["view", bookshop.to_str().unwrap(), "--view", "main"],
        &elsewhere,
    );
    assert_eq!(standalone_status, 0, "{standalone}");
    assert_eq!(standalone["schemaVersion"], 4);
    assert_eq!(standalone["workspaces"].as_array().unwrap().len(), 2);
    assert!(
        standalone["workspaces"]
            .as_array()
            .unwrap()
            .iter()
            .any(|workspace| workspace["id"] == "platform.dsl")
    );

    let company_unicode = fs::read_to_string(&company)
        .unwrap()
        .replace("\"Customer\"", "\"Δ Customer\"")
        .replace('\n', "\r\n");
    let bookshop_crlf = fs::read_to_string(&bookshop).unwrap().replace('\n', "\r\n");
    fs::write(&company, &company_unicode).unwrap();
    fs::write(&bookshop, &bookshop_crlf).unwrap();
    let (status, unicode) = invoke_from(
        &[
            "view",
            company.to_str().unwrap(),
            "--allow-root",
            bookshop_dir.to_str().unwrap(),
            "--view",
            "main",
        ],
        &elsewhere,
    );
    assert_eq!(status, 0, "{unicode}");
    let customer_line = company_unicode
        .lines()
        .find(|line| line.contains("customer = person"))
        .unwrap();
    assert_eq!(
        unicode["view"]["elements"][0]["source"]["endColumn"],
        customer_line.chars().count() + 1
    );

    let duplicate_namespace = fs::read_to_string(&bookshop)
        .unwrap()
        .replace("acme.bookshop", "acme.company");
    fs::write(&bookshop, duplicate_namespace).unwrap();
    let (status, collision) = invoke_from(
        &[
            "view",
            company.to_str().unwrap(),
            "--allow-root",
            bookshop_dir.to_str().unwrap(),
            "--view",
            "main",
        ],
        &elsewhere,
    );
    assert_eq!(status, 0, "{collision}");
    assert_eq!(collision["schemaVersion"], 4);
    assert_eq!(collision["workspaces"].as_array().unwrap().len(), 3);

    fs::write(&bookshop, "// Δ imported source\r\nworkspace \"broken").unwrap();
    let (status, error) = invoke_from(
        &[
            "view",
            company.to_str().unwrap(),
            "--allow-root",
            bookshop_dir.to_str().unwrap(),
            "--view",
            "main",
        ],
        &elsewhere,
    );
    let _ = fs::remove_dir_all(&root);
    assert_eq!(status, 1);
    assert_eq!(error["schemaVersion"], 4);
    assert_eq!(error["status"], "error");
    assert!(
        error["diagnostics"][0]["location"]["file"]
            .as_str()
            .unwrap()
            .ends_with("bookshop/bookshop.dsl")
    );
    assert_eq!(error["diagnostics"][0]["location"]["line"], 2);
}

#[test]
fn invalid_source_exits_nonzero_with_diagnostic_without_partial_view() {
    let path = temp_file("invalid", "workspace \"broken");
    let (status, json) = invoke(&["view", &path, "--view", "orders-payments"]);
    let _ = fs::remove_file(path);
    assert_ne!(status, 0);
    assert_eq!(json["status"], "error");
    assert!(json["view"].is_null());
    assert_eq!(json["diagnostics"][0]["code"], "syntax");
    assert!(json["diagnostics"][0]["location"]["line"].is_number());
}

#[test]
fn host_and_argument_errors_are_json_and_have_no_fabricated_location() {
    let (status, missing) = invoke(&["view", "/definitely/not/a/kontur-file.dsl", "--view", "x"]);
    assert_ne!(status, 0);
    assert_eq!(missing["diagnostics"][0]["code"], "host");
    assert!(missing["diagnostics"][0]["location"].is_null());

    let (status, arguments) = invoke(&[]);
    assert_ne!(status, 0);
    assert_eq!(arguments["status"], "error");
    assert_eq!(arguments["diagnostics"][0]["code"], "host");
}
