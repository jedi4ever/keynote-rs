//! The bundle configuration agrees with the rest of the repository.

use std::path::Path;

fn read(relative: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).expect(relative)
}

fn conf() -> serde_json::Value {
    serde_json::from_str(&read("tauri.conf.json")).unwrap()
}

#[test]
fn version_matches_the_workspace() {
    let root = read("../Cargo.toml");
    let line = root.lines().find(|l| l.starts_with("version = ")).unwrap();
    assert_eq!(line, format!("version = \"{}\"", env!("CARGO_PKG_VERSION")));
}

/// The web player's meta policy, directive by directive.
fn web_policy() -> Vec<(String, String)> {
    let html = read("../web/src/index.html");
    let marker = "Content-Security-Policy\" content=\"";
    let start = html.find(marker).unwrap() + marker.len();
    let end = start + html[start..].find('"').unwrap();
    html[start..end]
        .split(';')
        .map(|d| d.trim().split_once(' ').unwrap())
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

#[test]
fn csp_is_the_web_players_without_the_network_plus_the_ipc() {
    let conf = conf();
    let csp = conf["app"]["security"]["csp"].as_object().unwrap();
    let web = web_policy();
    assert_eq!(csp.len(), web.len(), "same directives");
    for (key, value) in web {
        let ours = csp[&key].as_str().unwrap();
        let want = if key == "connect-src" {
            // The web page allows `https:` for `?src=` links; the app opens only decks the
            // OS hands it and keeps no network access (offline).
            format!("{} ipc: http://ipc.localhost", value.replace(" https:", ""))
        } else {
            value
        };
        assert_eq!(ours, want, "{key}");
    }
}

#[test]
fn no_remote_content_and_only_our_permissions() {
    let conf = conf();
    assert_eq!(
        conf["build"]["frontendDist"], "dist",
        "bundled files, never a URL"
    );
    assert!(conf["build"].get("devUrl").is_none());
    let caps: serde_json::Value = serde_json::from_str(&read("capabilities/default.json")).unwrap();
    assert!(caps.get("remote").is_none(), "no remote URL gets the IPC");
    let mut permissions: Vec<&str> = caps["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    permissions.sort_unstable();
    assert_eq!(
        permissions,
        [
            "allow-read-opened",
            "allow-report",
            "allow-take-opened",
            "core:event:allow-listen",
            "core:event:allow-unlisten"
        ]
    );
}

#[test]
fn the_registered_extensions_agree() {
    let conf = conf();
    let ext = &conf["bundle"]["fileAssociations"][0]["ext"];
    assert_eq!(ext, &serde_json::json!(crate::file_type::DECK_EXTENSIONS));
    let plist = read("Info.plist");
    assert!(plist.contains("<string>key</string>"));
    assert!(
        plist.contains("com.apple.package"),
        "package folders are documents"
    );
}

#[test]
fn the_host_page_frames_the_player_and_loads_only_classic_scripts() {
    let html = read("frontend/desktop.html");
    assert!(html.contains("<iframe id=\"player\""));
    assert!(read("frontend/desktop.js").contains("const PLAYER = \"index.html\";"));
    assert!(!html.contains("type=\"module\""));
    assert!(
        !html.contains("http-equiv"),
        "the policy comes from tauri.conf.json"
    );
    assert!(html.contains("<script src=\"desktop.js\""));
}
