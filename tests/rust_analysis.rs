#![allow(clippy::unwrap_used)]

use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn analyze(path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-c4doc"))
        .args(["analyze", path.to_str().unwrap()])
        .output()
        .unwrap()
}

fn snapshot() -> tempfile::NamedTempFile {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.path().join("src/main.rs"),
        "mod api;\nmod api_v2;\nfn main() { api::run::<u8>(); api_v2::Server.run(); rerun(); }\nfn rerun() {}\n").unwrap();
    fs::write(root.path().join("src/api.rs"),
        "use std::io;\n#[cfg(feature = \"cli\")]\npub fn run<T>() {\n    prepare();\n    finish();\n}\nfn prepare() {}\nfn finish() {}\n").unwrap();
    fs::write(
        root.path().join("src/api_v2.rs"),
        "pub struct Server;\nimpl Server { pub fn run(self) { other(); } }\n",
    )
    .unwrap();
    fs::write(root.path().join("src/orphan.rs"), "fn run() {}").unwrap();
    let output = analyze(root.path());
    assert!(output.status.success(), "{output:?}");
    let file = tempfile::NamedTempFile::new().unwrap();
    fs::write(file.path(), output.stdout).unwrap();
    // Drop the checkout. A saved observation must suffice, even after a source edit.
    file
}

fn explore(path: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-c4doc"))
        .arg("explore")
        .arg(path)
        .args(args)
        .output()
        .unwrap()
}

fn page(path: &Path, args: &[&str]) -> Value {
    let output = explore(path, &[args, &["--json"]].concat());
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn explore_narrows_from_targets_to_source_without_the_checkout() {
    let file = snapshot();
    let overview = page(file.path(), &["--limit", "1"]);
    assert_eq!(overview["schema_version"], 1);
    assert_eq!(overview["summary"]["files"], 3);
    assert_eq!(overview["summary"]["definitions"], 7);
    assert_eq!(overview["summary"]["calls"], 6);
    assert_eq!(
        overview["results"]["targets"]["entries"][0]["source"],
        "src/main.rs"
    );
    assert_eq!(overview["results"]["modules"]["total"], 3);
    assert_eq!(
        overview["results"]["unlinked"]["entries"][0],
        "src/orphan.rs"
    );
    assert_eq!(overview["next_offset"], 1);

    let source = page(file.path(), &["--source", "src/api.rs"]);
    let results = &source["results"];
    assert_eq!(results["definitions"]["total"], 3);
    assert_eq!(
        results["imports"]["entries"][0]["expression"],
        "use std::io;"
    );
    let run = &results["definitions"]["entries"][0];
    assert_eq!(run["name"], "run");
    assert_eq!(run["attributes"][0], "#[cfg(feature = \"cli\")]");
    assert_eq!(run["source"]["start_line"], 3);
    assert_eq!(run["source"]["end_line"], 6);
    assert_eq!(run["source"]["sha256"].as_str().unwrap().len(), 64);
    assert!(run.get("calls").is_none());
}

#[test]
fn explore_preserves_ambiguous_call_sites_and_pages_calls_independently() {
    let file = snapshot();
    let all = page(file.path(), &["--symbol", "run"]);
    let results = &all["results"];
    assert_eq!(results["definitions"]["total"], 2);
    assert_eq!(results["definitions"]["entries"][1]["owner"], "impl Server");
    assert_eq!(results["calls"]["total"], 3);
    let sites = &results["call_sites"];
    assert_eq!(sites["total"], 2);
    let expressions: std::collections::BTreeSet<_> = sites["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|site| site["expression"].as_str().unwrap())
        .collect();
    assert_eq!(
        expressions,
        ["api::run", "api_v2::Server.run"].into_iter().collect()
    );
    assert_eq!(sites["entries"][0]["caller"], "main");
    assert_eq!(sites["entries"][0]["source"]["path"], "src/main.rs");
    assert_eq!(sites["entries"][0]["line"], 3);

    let options = ["--source", "src/api.rs", "--symbol", "run", "--limit", "1"];
    let first = page(file.path(), &options);
    assert_eq!(first["results"]["definitions"]["total"], 1);
    assert_eq!(first["results"]["call_sites"]["total"], 2);
    assert_eq!(first["results"]["calls"]["total"], 2);
    assert_eq!(
        first["results"]["calls"]["entries"][0]["expression"],
        "prepare"
    );
    assert_eq!(first["next_offset"], 1);
    let second = page(file.path(), &[&options[..], &["--offset", "1"]].concat());
    assert_eq!(
        second["results"]["definitions"]["entries"],
        serde_json::json!([])
    );
    assert_eq!(
        second["results"]["calls"]["entries"][0]["expression"],
        "finish"
    );
    assert!(second["next_offset"].is_null());
    let output = explore(file.path(), &["--symbol", "run"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("src/main.rs:3") && text.contains("api::run"));
    assert!(text.contains("same name") && text.contains("src/api.rs:3-6"));
}

#[test]
fn explore_groups_possible_next_definitions_before_paging_the_call_expressions() {
    let file = snapshot();
    let main = page(file.path(), &["--symbol", "main", "--limit", "1"]);
    assert_eq!(main["results"]["related"]["total"], 2);
    let rerun = &main["results"]["related"]["entries"][0];
    assert_eq!(rerun["name"], "rerun");
    assert_eq!(rerun["source"]["path"], "src/main.rs");
    assert_eq!(rerun["source"]["start_line"], 4);
    let next = page(
        file.path(),
        &["--symbol", "main", "--limit", "1", "--offset", "1"],
    );
    let run = &next["results"]["related"]["entries"][0];
    assert_eq!(run["name"], "run");
    assert_eq!(run["calls"], 2);
    assert_eq!(run["definitions"], 2);
    assert!(run["source"].is_null());
    let external = page(file.path(), &["--symbol", "other"]);
    assert_eq!(external["results"]["definitions"]["total"], 0);
    assert_eq!(external["results"]["call_sites"]["total"], 1);
    assert_eq!(
        external["results"]["call_sites"]["entries"][0]["owner"],
        "impl Server"
    );
}

#[test]
fn explore_counts_shared_files_once_and_keeps_each_target_context() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"shared\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.path().join("src/lib.rs"), "pub mod shared;").unwrap();
    fs::write(
        root.path().join("src/main.rs"),
        "mod shared; fn main() { shared::run(); }",
    )
    .unwrap();
    fs::write(root.path().join("src/shared.rs"), "pub fn run() {}").unwrap();
    let output = analyze(root.path());
    assert!(output.status.success(), "{output:?}");
    let input = root.path().join("saved.json");
    fs::write(&input, output.stdout).unwrap();
    let result = page(&input, &["--source", "src/shared.rs"]);
    assert_eq!(result["summary"]["files"], 3);
    assert_eq!(result["results"]["modules"]["total"], 2);
    let targets: std::collections::BTreeSet<_> = result["results"]["definitions"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["target"].as_str().unwrap())
        .collect();
    assert_eq!(targets, ["bin:shared", "lib:shared"].into_iter().collect());
}

#[test]
fn explore_reports_incomplete_analysis_and_rejects_invalid_queries() {
    let file = snapshot();
    for path in ["../src/api.rs", "src/api", "src/orphan.rs"] {
        let output = explore(file.path(), &["--source", path, "--json"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(path));
    }
    assert_eq!(
        explore(file.path(), &["--limit", "0"]).status.code(),
        Some(2)
    );
    for name in ["", "api::run", "missing"] {
        let output = explore(file.path(), &["--symbol", name]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
    }
    let mut saved: Value = serde_json::from_slice(&fs::read(file.path()).unwrap()).unwrap();
    saved["diagnostics"] = serde_json::json!(["src/api.rs: syntax error"]);
    fs::write(file.path(), saved.to_string()).unwrap();
    let partial = explore(file.path(), &["--json"]);
    assert_eq!(partial.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&partial.stdout).unwrap();
    assert_eq!(report["complete"], false);
    assert_eq!(report["diagnostics"], saved["diagnostics"]);
    let partial = explore(file.path(), &["--symbol", "missing", "--json"]);
    assert_eq!(partial.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&partial.stdout).unwrap();
    assert_eq!(report["diagnostics"], saved["diagnostics"]);
    assert_eq!(report["results"]["definitions"]["total"], 0);
    saved["schema_version"] = serde_json::json!(2);
    fs::write(file.path(), saved.to_string()).unwrap();
    let invalid = explore(file.path(), &[]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("schema_version"));
}

#[test]
fn cargo_targets_modules_interfaces_and_calls_have_source_locations() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src/nested")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"example\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        root.path().join("src/main.rs"),
        "mod api;\nmod nested { pub mod service; }\nfn main() { api::serve(); }\n",
    )
    .unwrap();
    fs::write(root.path().join("src/api.rs"), "use std::path::Path;\npub struct Server;\npub trait Handler { fn handle(&self); }\npub async fn serve() {}\nimpl Server { pub fn start(&self) { helper(); } }\nfn helper() {}\n#[cfg(test)]\nmod tests { fn ignored() {} }\n").unwrap();
    fs::write(
        root.path().join("src/nested/service.rs"),
        "pub(crate) type Id = u64;\n",
    )
    .unwrap();
    fs::write(root.path().join("src/orphan.rs"), "pub fn unused() {}\n").unwrap();
    let output = analyze(root.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["packages"][0]["name"], "example");
    assert_eq!(report["packages"][0]["targets"][0]["kind"][0], "bin");
    let items = report["items"].as_array().unwrap();
    let serve = items.iter().find(|item| item["name"] == "serve").unwrap();
    assert_eq!(serve["module"], "crate::api");
    assert_eq!(serve["source"]["path"], "src/api.rs");
    assert_eq!(serve["source"]["start_line"], 4);
    assert_eq!(serve["visibility"], "pub");
    assert!(
        serve["signature"]
            .as_str()
            .unwrap()
            .contains("async fn serve")
    );
    let method = items.iter().find(|item| item["name"] == "start").unwrap();
    assert!(method["owner"].as_str().unwrap().contains("Server"));
    assert!(
        method["calls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|call| call["expression"] == "helper")
    );
    assert!(
        items
            .iter()
            .any(|item| item["name"] == "Id" && item["module"] == "crate::nested::service")
    );
    assert!(items.iter().any(
        |item| item["name"] == "handle" && item["owner"].as_str().unwrap().contains("Handler")
    ));
    assert!(
        !items
            .iter()
            .any(|item| item["name"] == "unused" || item["name"] == "ignored")
    );
    assert!(
        report["unlinked_rust_files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|file| file == "src/orphan.rs")
    );
    assert!(
        report["imports"]
            .as_array()
            .unwrap()
            .iter()
            .any(|import| import["expression"] == "use std::path::Path;")
    );
}

#[test]
fn missing_modules_and_parse_errors_are_reported_as_incomplete_analysis() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"example\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        root.path().join("src/lib.rs"),
        "mod absent;\npub fn broken( {\n",
    )
    .unwrap();
    let output = analyze(root.path());
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["complete"], false);
    assert!(!report["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
fn explicit_and_raw_modules_follow_the_compilers_child_directories() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("src");
    fs::create_dir_all(src.join("backend/entry")).unwrap();
    fs::create_dir_all(src.join("type/async")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"paths\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        src.join("lib.rs"),
        "#[path = \"backend/entry.rs\"] pub mod api;\n#[cfg_attr(unix, doc = \"A path example\")] pub mod r#type;",
    )
    .unwrap();
    fs::write(src.join("backend/entry.rs"), "pub mod service;").unwrap();
    fs::write(src.join("backend/service.rs"), "pub fn serve() {}").unwrap();
    fs::write(
        src.join("backend/entry/service.rs"),
        "pub fn unrelated() {}",
    )
    .unwrap();
    fs::write(src.join("type.rs"), "pub mod r#async { pub mod task; }").unwrap();
    fs::write(src.join("type/async/task.rs"), "pub fn task() {}").unwrap();
    let output = analyze(root.path());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(output.status.success(), "{}", report["diagnostics"]);
    assert_eq!(
        report["unlinked_rust_files"],
        serde_json::json!(["src/backend/entry/service.rs"])
    );
    let items = report["items"].as_array().unwrap();
    assert!(
        items
            .iter()
            .any(|i| i["name"] == "serve" && i["source"]["path"] == "src/backend/service.rs")
    );
    assert!(
        items
            .iter()
            .any(|i| i["module"] == "crate::r#type::r#async::task"
                && i["source"]["path"] == "src/type/async/task.rs")
    );
}

#[test]
fn conditional_inline_module_paths_are_incomplete_even_when_a_default_file_exists() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("src");
    fs::create_dir_all(src.join("api")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"conditional\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        src.join("lib.rs"),
        "#[cfg_attr(unix, path = \"other\")] mod api { mod child; }",
    )
    .unwrap();
    fs::write(src.join("api/child.rs"), "fn unrelated() {}").unwrap();
    let output = analyze(root.path());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(report["complete"], false);
    assert!(
        report["diagnostics"][0]
            .as_str()
            .unwrap()
            .contains("conditional #[path]")
    );
    assert!(report["items"].as_array().unwrap().is_empty());
}

#[test]
fn explicit_module_paths_and_feature_guards_remain_visible() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"example\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.path().join("src/lib.rs"), "#[path = \"implementation.rs\"]\npub mod api;\n#[cfg(feature = \"http\")]\npub fn http() {}\n#[cfg(not(test))]\npub fn production() {}\n").unwrap();
    fs::write(
        root.path().join("src/implementation.rs"),
        "pub fn run() {}\n",
    )
    .unwrap();
    let output = analyze(root.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let items = report["items"].as_array().unwrap();
    assert!(
        items
            .iter()
            .any(|item| item["name"] == "run" && item["module"] == "crate::api")
    );
    assert!(items.iter().any(|item| item["name"] == "production"));
    let http = items.iter().find(|item| item["name"] == "http").unwrap();
    assert!(
        http["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|attribute| attribute.as_str().unwrap().contains("feature"))
    );
}

#[test]
fn conditional_imports_keep_their_guard_and_call_summaries_omit_argument_bodies() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("Cargo.toml"),
        "[package]\nname = \"example\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.path().join("src/lib.rs"), "#[cfg(feature = \"http\")]\nuse std::io;\npub fn run() { let values = [1]; values.iter().map(|v| { let argument_body = v + 1; argument_body }).collect::<Vec<_>>(); }\n").unwrap();
    let output = analyze(root.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report["imports"][0]["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|attribute| attribute.as_str().unwrap().contains("http"))
    );
    let calls = report["items"][0]["calls"].as_array().unwrap();
    assert!(
        calls
            .iter()
            .any(|call| call["expression"].as_str().unwrap().contains("collect"))
    );
    assert!(!calls.iter().any(|call| {
        call["expression"]
            .as_str()
            .unwrap()
            .contains("argument_body")
    }));
}
