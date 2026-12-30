//! `docs/javascript.md` documents every JavaScript export of the wasm module: each
//! `#[wasm_bindgen]` function and method in the bindings must appear there as `name(`, each
//! getter as `` `.name` `` (ADR 0017), so a new export cannot ship undocumented.

/// How the guide must name the public functions of a bindings source file: the `js_name` of
/// the attribute above each `pub fn`, else the Rust name (wasm-bindgen keeps it), as `name(`
/// for a call and `` `.name` `` for a getter.
fn exported_names(source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut names = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("pub fn ") else {
            continue;
        };
        let rust_name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let attributes: Vec<&str> = (lines[..index].iter().rev())
            .take_while(|l| l.trim_start().starts_with("#["))
            .copied()
            .collect();
        let js_name = (attributes.iter())
            .filter_map(|l| l.split("js_name = ").nth(1))
            .map(|n| n.trim_end_matches(")]").to_string())
            .next();
        let name = js_name.unwrap_or(rust_name);
        if attributes.iter().any(|l| l.contains("getter")) {
            names.push(format!("`.{name}`"));
        } else if name != "new" {
            names.push(format!("{name}("));
        }
    }
    names
}

#[test]
fn every_javascript_export_is_in_the_javascript_guide() {
    let root =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"));
    let guide = std::fs::read_to_string(root.join("../../docs/javascript.md")).unwrap();
    let mut names = Vec::new();
    names.extend(exported_names(
        &std::fs::read_to_string(root.join("src/lib.rs")).unwrap(),
    ));
    assert!(names.len() >= 9, "found only {names:?}");
    let missing: Vec<&String> = names.iter().filter(|n| !guide.contains(n.as_str())).collect();
    assert!(missing.is_empty(), "not in docs/javascript.md: {missing:?}");
    assert!(guide.contains("`new Deck("), "the constructor is not documented");
}

#[test]
fn reads_js_names_and_plain_names() {
    let source = "#[wasm_bindgen(js_name = plainText)]\npub fn plain_text() {}\n\
                  #[wasm_bindgen(getter)]\n#[must_use]\npub fn name() {}\npub fn new() {}\n";
    assert_eq!(exported_names(source), vec!["plainText(", "`.name`"]);
}
