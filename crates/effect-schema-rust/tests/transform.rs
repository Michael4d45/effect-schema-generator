use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::{tempdir, TempDir};

fn project(source: &str, root: &str) -> TempDir {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/models.rs"), source).unwrap();
    fs::write(
        dir.path().join("config.toml"),
        format!(
            r#"
sources = ["src"]
roots = ["{root}"]
output_directory = "out"
"#
        ),
    )
    .unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_effect-schema-rust"))
        .args(["transform", "--config"])
        .arg(dir.join("config.toml"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn transforms_reachable_contracts_and_keeps_other_files() {
    let dir = project(include_str!("../fixtures/models.rs"), "Report");
    let out = dir.path().join("out");
    let dry = run(dir.path(), &["--dry-run"]);
    assert!(
        dry.status.success(),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let ir: serde_json::Value = serde_json::from_slice(&dry.stdout).unwrap();
    assert_eq!(
        ir["namespaces"]["App\\Models"]["schemas"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert!(!out.exists());
    fs::create_dir(&out).unwrap();
    fs::write(out.join("keep"), "mine").unwrap();
    let result = run(dir.path(), &[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let read = |path: &str| fs::read_to_string(out.join(path)).unwrap();
    assert_eq!(read("keep"), "mine");
    let model = read("App/Models/Project.ts");
    assert!(model.contains("from '../Enums/State'"));
    assert!(model.contains("displayName: S.NullOr(S.String)"));
    assert!(model.contains("notes: S.optional(S.String)"));
    assert!(model.contains("tasks: S.optional(S.Array(S.suspend(() => TaskSchema)))"));
    assert!(!model.contains("secret"));
    assert!(read("App/Models/Task.ts")
        .contains("project: S.optional(S.NullOr(S.suspend(() => ProjectSchema)))"));
    assert!(read("App/Models/Report.ts")
        .contains(r#""time-series": Record<string, ReadonlyArray<string | null>>"#));
    assert!(read("App/Enums/State.ts").contains(r#""in_progress" | "done""#));
    assert!(read("App/Models/PaginationLink.ts").contains("page: S.optional(S.NullOr(S.Number))"));
    assert!(!out.join("App/Models/Unrelated.ts").exists());
}

#[test]
fn output_override_leaves_configured_directory_untouched() {
    let dir = project("#[model] struct Post { id: i32 }", "Post");
    let target = tempdir().unwrap();
    let result = run(
        dir.path(),
        &["--output-directory", target.path().to_str().unwrap()],
    );
    assert!(result.status.success());
    assert!(target.path().join("App/Models/Post.ts").exists());
    assert!(!dir.path().join("out").exists());
}

#[test]
fn paginator_can_be_a_root() {
    let dir = project("#[model] struct Post { id: i32 }", "Paginator<Post>");
    assert!(run(dir.path(), &[]).status.success());
    let page = fs::read_to_string(dir.path().join("out/App/Models/PostPaginator.ts")).unwrap();
    assert!(page.contains("data: S.Array(S.suspend(() => PostSchema))"));
}

#[test]
fn invalid_contracts_fail_before_writing() {
    for (source, expected) in [
        ("#[model] struct Post { body: Blob }", "field body"),
        (
            "#[model] struct Post { #[serde(flatten)] body: Body }",
            "flatten",
        ),
        (
            "#[derive(Serialize)] enum Post { Text(String) }",
            "unit variant",
        ),
        (
            "#[model] struct Post {} mod b { #[model] struct Post {} }",
            "ambiguous",
        ),
        (
            "#[model] struct Post { #[cfg(test)] id: u64 }",
            "conditional",
        ),
        ("struct Post {}", "unknown type"),
    ] {
        let dir = project(source, "Post");
        let result = run(dir.path(), &[]);
        assert!(!result.status.success());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains(expected), "{error}");
        assert!(!dir.path().join("out").exists());
    }
}

#[test]
fn input_uses_deserialization_names_and_defaults() {
    let dir = project(
        r#"#[laravel::input] struct Login {
        #[serde(rename(deserialize = "email", serialize = "other"))] username: String,
        #[serde(default)] remember: bool,
        password: Password,
        #[serde(skip_deserializing)] internal: String,
    }"#,
        "Login",
    );
    assert!(run(dir.path(), &[]).status.success());
    let ts = fs::read_to_string(dir.path().join("out/App/Models/Login.ts")).unwrap();
    assert!(ts.contains("email: S.String"));
    assert!(ts.contains("password: S.String"));
    assert!(ts.contains("remember: S.optional(S.Boolean)"));
    assert!(!ts.contains("internal"));
}
