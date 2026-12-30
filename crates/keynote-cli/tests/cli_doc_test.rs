//! `docs/cli.md` is generated from the help text and must not drift from it.
//! Regenerate with `make cli-docs` (`KN_BLESS_CLI_DOCS=1 cargo test -p keynote-cli --test cli_doc_test`).

use std::fmt::Write;
use std::path::PathBuf;
use std::process::Command;

fn kn(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// The command names of the overview's groups (the indented lines before `Options:`).
fn commands(overview: &str) -> Vec<String> {
    let groups = overview.split("\nOptions:").next().unwrap_or("");
    groups
        .lines()
        .skip_while(|line| !line.ends_with(':') || line.starts_with("Usage"))
        .filter(|line| line.starts_with("  "))
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

fn reference() -> String {
    let overview = kn(&["--help"]);
    let mut doc = String::from(
        "# `kn` command reference\n\n\
<!-- Generated from the help text by `make cli-docs`; a test fails when it drifts. -->\n\n\
The same text is printed by `kn --help`, `kn help <command>` and `kn <command> --help`.\n\
Exit codes: 0 success (and help), 1 the file could not be read or written, 2 wrong usage.\n\n\
A PDF: `kn html --print FILE` also writes `DIR/print.html`, one slide per page at the\n\
slide's size; open it in a browser and choose Print -> Save as PDF.\n\n\
## `kn --help`\n\n```text\n",
    );
    doc.push_str(&overview);
    doc.push_str("```\n");
    for name in commands(&overview) {
        let _ = write!(doc, "\n## `kn {name}`\n\n```text\n{}```\n", kn(&["help", &name]));
    }
    doc
}

#[test]
fn docs_cli_md_matches_the_help_text() {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo");
    let path = PathBuf::from(manifest).join("../../docs/cli.md");
    let expected = reference();
    if std::env::var_os("KN_BLESS_CLI_DOCS").is_some() {
        std::fs::write(&path, &expected).unwrap();
    }
    let actual = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        actual == expected,
        "docs/cli.md is out of date with the help text: run `make cli-docs`"
    );
}

#[test]
fn every_command_has_a_section() {
    let names = commands(&kn(&["--help"]));
    assert!(names.len() >= 8, "{names:?}");
    for name in [
        "text", "table", "html", "serve", "info", "dump", "version", "update", "help",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
}
