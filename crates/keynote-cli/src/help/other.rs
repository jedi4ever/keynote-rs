//! Help for `version`, `update` and `help`.

use super::CommandHelp;

pub(crate) const VERSION: CommandHelp = CommandHelp {
    name: "version",
    summary: "Version and build; --check looks for a newer release",
    usage: &["version [--check]"],
    about: "Prints the version and the release build it came from. With --check it also asks\n\
GitHub for the latest release (needs curl, or the GitHub CLI `gh` logged in for a\n\
private repository).",
    arguments: &[],
    options: &[(
        "--check",
        "Also report whether a newer release exists (default: off)",
    )],
    output: "`kn VERSION (TARGET)`, and with --check one more line, on standard output.",
    examples: &[("kn version --check", "Installed and latest version")],
};

pub(crate) const UPDATE: CommandHelp = CommandHelp {
    name: "update",
    summary: "Replace this kn with the latest release",
    usage: &["update [--check] [--force] [--version TAG]"],
    about: "Finds the latest release on GitHub and, when it is newer, runs the same install.sh\n\
as a first install with the folder of this kn as target: the download is checked\n\
against the release's SHA256SUMS before it replaces the binary. Needs curl (or wget);\n\
for a private repository the GitHub CLI `gh`, logged in.",
    arguments: &[],
    options: &[
        (
            "--check",
            "Only report the installed and the latest version (default: off)",
        ),
        ("--force", "Reinstall even when already up to date (default: off)"),
        (
            "--version TAG",
            "Install this release, e.g. v1.0.0, also an older one (default: latest)",
        ),
    ],
    output: "Progress on standard output; the binary next to this kn is replaced.",
    examples: &[
        ("kn update", "Update when a newer release exists"),
        ("kn update --version v1.0.0", "Install a given release"),
    ],
};

pub(crate) const HELP: CommandHelp = CommandHelp {
    name: "help",
    summary: "Help for one command",
    usage: &["help [COMMAND]"],
    about: "Prints the help of COMMAND (the same as `kn COMMAND --help`), or without one the\n\
list of commands (`kn --help`).",
    arguments: &[("COMMAND", "One of the commands above")],
    options: &[],
    output: "The help on standard output.",
    examples: &[("kn help html", "Options of `kn html`")],
};
