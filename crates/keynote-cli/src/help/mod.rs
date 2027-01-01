//! The help text: `kn --help`, `kn help <command>`, `kn <command> --help`. Every command's
//! text is data in `read`, `convert`, `inspect` and `other`; this module lays it out.
//! `docs/cli.md` is generated from the output (`make cli-docs`; a test fails on drift).

mod convert;
mod inspect;
mod other;
mod read;

use std::fmt::Write;

/// One command's help.
pub(crate) struct CommandHelp {
    pub name: &'static str,
    /// One line for the overview and the title.
    pub summary: &'static str,
    /// Usage lines after `kn `.
    pub usage: &'static [&'static str],
    /// What it does, a few lines.
    pub about: &'static str,
    /// `(argument, meaning)`.
    pub arguments: &'static [(&'static str, &'static str)],
    /// `(option, meaning with its default)`; a meaning may span lines (`\n`).
    pub options: &'static [(&'static str, &'static str)],
    /// What is written where.
    pub output: &'static str,
    /// `(command line, what it does)`.
    pub examples: &'static [(&'static str, &'static str)],
}

/// The `FILE` argument most commands take.
pub(crate) const FILE: (&str, &str) = ("FILE", "A .key file or .key bundle folder (Keynote 1 to today)");

const HELP: (&str, &str) = ("-h, --help", "Print this help");

/// The overview's groups, in order.
const GROUPS: [(&str, &[&CommandHelp]); 4] = [
    ("Read", &[&read::TEXT, &read::TABLE, &read::MEDIA]),
    ("Convert", &[&convert::HTML, &convert::MOVIE, &convert::SERVE]),
    ("Inspect", &[&inspect::INFO, &inspect::DUMP]),
    ("Other", &[&other::VERSION, &other::UPDATE, &other::HELP]),
];

/// Every command, in overview order (for `docs/cli.md`).
pub(crate) fn commands() -> impl Iterator<Item = &'static CommandHelp> {
    GROUPS.iter().flat_map(|(_, commands)| commands.iter().copied())
}

/// The command called `name`.
pub(crate) fn find(name: &str) -> Option<&'static CommandHelp> {
    commands().find(|c| c.name == name)
}

/// `kn --help`.
pub(crate) fn overview() -> String {
    let mut out = String::from(
        "kn - read Apple Keynote presentations (Keynote 1 to today) without Keynote\n\n\
Usage: kn <command> [options] FILE\n",
    );
    let width = commands().map(|c| c.name.len()).max().unwrap_or(0);
    for (group, commands) in GROUPS {
        let rows: Vec<(&str, &str)> = commands.iter().map(|c| (c.name, c.summary)).collect();
        section(&mut out, group, &rows, width);
    }
    section(
        &mut out,
        "Options",
        &[
            HELP,
            ("-V, --version", "Print the version"),
            (
                "--password PASSWORD",
                "Open a password-protected presentation (or set KN_PASSWORD)",
            ),
        ],
        0,
    );
    let examples = [
        ("kn text --notes talk.key", "Slide text and speaker notes"),
        (
            "kn html talk.key -o talk-html",
            "A folder with index.html and media/",
        ),
        (
            "kn html --print talk.key",
            "Also print.html: Print -> Save as PDF",
        ),
        (
            "kn html --single-file talk.key",
            "One talk.html with everything inlined",
        ),
        (
            "kn table talk.key > tables.tsv",
            "Every table as tab-separated rows",
        ),
        ("kn serve ~/decks", "Browse a folder at http://127.0.0.1:8650/"),
    ];
    section(&mut out, "Examples", &examples, 0);
    out.push_str(
        "\nRun 'kn help <command>' (or 'kn <command> --help') for its options.\n\
Exit codes: 0 success, 1 the file could not be read or written, 2 wrong usage.\n",
    );
    out
}

/// `kn help <command>`.
pub(crate) fn render(help: &CommandHelp) -> String {
    let mut out = format!("kn {} - {}\n\n", help.name, help.summary);
    for (number, usage) in help.usage.iter().enumerate() {
        let lead = if number == 0 { "Usage:" } else { "      " };
        let _ = writeln!(out, "{lead} kn {usage}");
    }
    let _ = write!(out, "\n{}\n", help.about);
    if !help.arguments.is_empty() {
        section(&mut out, "Arguments", help.arguments, 0);
    }
    let options: Vec<(String, &str)> = help
        .options
        .iter()
        .chain([&HELP])
        .map(|&(flag, meaning)| (option_column(flag), meaning))
        .collect();
    section(&mut out, "Options", &options, 0);
    let _ = write!(out, "\nOutput:\n{}\n", indent(help.output));
    if !help.examples.is_empty() {
        section(&mut out, "Examples", help.examples, 0);
    }
    out
}

/// A usage error: the message, the command's usage when known, and where to find help.
pub(crate) fn usage_error(message: &str, command: Option<&str>) -> String {
    match command.and_then(find) {
        Some(help) => format!(
            "kn: {message}\n\nUsage: kn {}\nRun 'kn {} --help' for more.",
            help.usage[0], help.name
        ),
        None => format!("kn: {message}\nRun 'kn --help' for the list of commands."),
    }
}

/// A titled two-column section; continuation lines line up under the meaning.
fn section<S: AsRef<str>>(out: &mut String, title: &str, rows: &[(S, &str)], width: usize) {
    let width = rows
        .iter()
        .map(|(left, _)| left.as_ref().len())
        .fold(width, usize::max);
    let _ = writeln!(out, "\n{title}:");
    for (left, right) in rows {
        let mut lines = right.lines();
        let _ = writeln!(out, "  {:width$}  {}", left.as_ref(), lines.next().unwrap_or(""));
        for line in lines {
            let _ = writeln!(out, "  {:width$}  {line}", "");
        }
    }
}

/// Long-only options line up after the short ones (`-h, --help` / `    --notes`).
fn option_column(flag: &str) -> String {
    if flag.starts_with("--") {
        format!("    {flag}")
    } else {
        flag.to_owned()
    }
}

fn indent(text: &str) -> String {
    text.lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::{commands, find, overview, render, usage_error};

    #[test]
    fn every_command_is_in_the_overview_and_renders() {
        let text = overview();
        for command in commands() {
            assert!(text.contains(&format!("  {} ", command.name)), "{}", command.name);
            let page = render(command);
            assert!(page.starts_with(&format!("kn {} - ", command.name)));
            assert!(
                page.contains("-h, --help") && page.contains("\nOutput:\n"),
                "{page}"
            );
        }
    }

    #[test]
    fn usage_errors_show_the_usage_line() {
        let html = find("html").map(|h| h.usage[0]).unwrap();
        assert!(usage_error("bad", Some("html")).contains(&format!("Usage: kn {html}")));
        assert!(usage_error("bad", Some("nope")).contains("kn --help"));
    }
}
