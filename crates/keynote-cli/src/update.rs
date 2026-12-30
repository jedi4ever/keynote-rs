//! `kn version` and `kn update`: report the version and replace this `kn` with a release.
//!
//! No HTTP or TLS code in the binary: the latest tag and the install come from `curl` (or
//! `wget`, or the GitHub CLI `gh` for a private repository) and the same `install.sh` as a
//! first install, which checks the download against the release's SHA256SUMS.

use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use crate::Failure;

const REPO: &str = "jedi4ever/keynote-rs";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The release archive this build installs from (`kn-<target>.tar.gz`).
pub(crate) fn target() -> &'static str {
    if cfg!(target_os = "macos") {
        "universal2-apple-darwin"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "aarch64-unknown-linux-musl"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "x86_64-unknown-linux-musl"
    } else {
        "unsupported"
    }
}

/// Fetches the latest release tag (`curl` redirect, else `gh`), e.g. `v0.2.0`.
const LATEST: &str = r#"set -u
repo=$1
loc=$(curl -fsSI -o /dev/null -w '%{redirect_url}' "https://github.com/$repo/releases/latest" 2>/dev/null) || loc=
case "$loc" in */tag/*) echo "${loc##*/}"; exit 0 ;; esac
command -v gh >/dev/null 2>&1 && gh release view -R "$repo" --json tagName -q .tagName"#;

/// Fetches install.sh (`curl`, `wget`, else `gh`) and runs it.
const INSTALL: &str = r#"set -eu
repo=$1
url=${KN_INSTALL_SCRIPT_URL:-https://raw.githubusercontent.com/$repo/main/install.sh}
script=$(curl -fsSL "$url" 2>/dev/null || wget -qO- "$url" 2>/dev/null ||
  gh api -H 'Accept: application/vnd.github.raw' "repos/$repo/contents/install.sh")
printf '%s\n' "$script" | sh"#;

/// `0.2.0` for tag `v0.2.0`; whether it is newer than the running version.
pub(crate) fn is_newer(tag: &str, current: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        let core = v.trim_start_matches('v').split(['-', '+']).next().unwrap_or("");
        core.split('.').map(|p| p.parse().unwrap_or(0)).collect()
    };
    parse(tag) > parse(current)
}

fn latest() -> Result<String, Failure> {
    let output = Command::new("sh").args(["-c", LATEST, "sh", REPO]).output()?;
    let tag = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if tag.is_empty() {
        return Err(Failure::Runtime(format!(
            "could not find the latest release of {REPO} (needs curl, or gh logged in for a private repository)"
        )));
    }
    Ok(tag)
}

/// `kn version [--check]`.
pub(crate) fn version(rest: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    writeln!(out, "kn {VERSION} ({})", target())?;
    match rest {
        [] => Ok(()),
        [flag] if flag == "--check" => {
            let tag = latest()?;
            if is_newer(&tag, VERSION) {
                writeln!(out, "update available: {tag} (run `kn update`)")?;
            } else {
                writeln!(out, "up to date (latest release {tag})")?;
            }
            Ok(())
        }
        _ => Err(Failure::Usage("`kn version` takes only --check".to_owned())),
    }
}

/// `kn update [--check] [--force] [--version TAG]`.
pub(crate) fn update(rest: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let (mut check, mut force, mut wanted) = (false, false, None);
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check = true,
            "--force" => force = true,
            "--version" => {
                wanted = Some(
                    args.next()
                        .ok_or_else(|| Failure::Usage("--version needs a TAG".to_owned()))?,
                );
            }
            other => {
                return Err(Failure::Usage(format!(
                    "unknown option `{other}` for `kn update`"
                )))
            }
        }
    }
    if target() == "unsupported" {
        return Err(Failure::Runtime(
            "no release builds for this platform; build from source".to_owned(),
        ));
    }
    let tag = match wanted {
        Some(tag) => tag.clone(),
        None => latest()?,
    };
    if check || (wanted.is_none() && !force && !is_newer(&tag, VERSION)) {
        writeln!(out, "kn {VERSION}; latest release {tag}")?;
        if !check {
            writeln!(out, "already up to date (use --force to reinstall)")?;
        }
        return Ok(());
    }
    let dir = install_dir()?;
    writeln!(out, "updating kn {VERSION} -> {tag} in {}", dir.display())?;
    out.flush()?;
    let status = Command::new("sh")
        .args(["-c", INSTALL, "sh", REPO])
        .env("KN_VERSION", &tag)
        .env("KN_INSTALL_DIR", &dir)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Failure::Runtime(
            "update failed; the installed kn is unchanged".to_owned(),
        ))
    }
}

/// The folder of the running executable (links resolved), which the update replaces.
fn install_dir() -> Result<PathBuf, Failure> {
    let exe = std::env::current_exe()?.canonicalize()?;
    exe.parent()
        .map(PathBuf::from)
        .ok_or_else(|| Failure::Runtime("cannot tell where kn is installed".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compares_release_tags_by_number() {
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("v0.10.0", "0.9.0"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("v0.1.0-rc1", "0.1.0"));
    }
}
