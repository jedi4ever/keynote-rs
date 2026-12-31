//! `--password` / `KN_PASSWORD` open a password-protected deck (ADR 0044); without one the
//! error names the hint and how to give the password.

use std::process::{Command, Output};

use iwork_testkit::{locked_package_09, Lock};

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:slide-list>
  <key:slide sfa:ID="s1"/><key:slide sfa:ID="s2"/></key:slide-list></key:presentation>"#;

fn deck(tag: &str) -> std::path::PathBuf {
    let lock = Lock {
        password: "tika",
        hint: Some("the cat"),
        iterations: 100,
    };
    let path = std::env::temp_dir().join(format!("kn-password-{tag}-{}.key", std::process::id()));
    std::fs::write(&path, locked_package_09(&[("index.apxl", XML, true)], &lock)).unwrap();
    path
}

fn kn(args: &[&str], password_variable: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kn"));
    command.args(args).env_remove("KN_PASSWORD");
    if let Some(value) = password_variable {
        command.env("KN_PASSWORD", value);
    }
    command.output().expect("kn runs")
}

#[test]
fn without_a_password_kn_says_how_to_give_one() {
    let path = deck("none");
    let output = kn(&["info", path.to_str().unwrap()], None);
    std::fs::remove_file(&path).unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1));
    assert!(error.contains("password protected (hint: the cat)"), "{error}");
    assert!(error.contains("--password"), "{error}");
}

#[test]
fn the_password_option_opens_the_deck() {
    let path = deck("option");
    let output = kn(&["info", "--password", "tika", path.to_str().unwrap()], None);
    let after = kn(&["info", path.to_str().unwrap(), "--password=tika"], None);
    std::fs::remove_file(&path).unwrap();
    for output in [output, after] {
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.lines().any(|l| l == "slides: 2"), "{text}");
        assert!(
            text.lines()
                .any(|l| l == "password protected: yes (iWork '09 lock, hint: the cat)"),
            "{text}"
        );
    }
}

#[test]
fn the_password_variable_opens_the_deck_and_a_wrong_one_is_named() {
    let path = deck("variable");
    let right = kn(&["text", path.to_str().unwrap()], Some("tika"));
    let wrong = kn(&["text", path.to_str().unwrap()], Some("dog"));
    std::fs::remove_file(&path).unwrap();
    assert!(
        right.status.success(),
        "{}",
        String::from_utf8_lossy(&right.stderr)
    );
    assert_eq!(wrong.status.code(), Some(1));
    let error = String::from_utf8_lossy(&wrong.stderr);
    assert!(
        error.contains("the password does not open this presentation"),
        "{error}"
    );
}
