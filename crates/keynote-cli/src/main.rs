//! `kn`: inspect and convert Apple Keynote presentations.

mod browser;
mod dump;
mod export_zip;
mod help;
mod html;
mod info;
mod info_show;
mod media;
mod movie;
mod movie_tools;
mod password;
mod pdf;
mod pptx;
mod serve;
mod styles;
mod table;
mod text;
mod update;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = io::stdout().lock();
    let result = run(&args, &mut out);
    let command = args.first().map(String::as_str);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Io(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(Failure::Io(e)) => fail(1, &e.to_string()),
        Err(Failure::Usage(message)) => {
            eprintln!("{}", help::usage_error(&message, command));
            ExitCode::from(2)
        }
        Err(Failure::Runtime(message)) => fail(1, &message),
    }
}

fn fail(code: u8, message: &str) -> ExitCode {
    eprintln!("kn: {message}");
    ExitCode::from(code)
}

/// What went wrong, mapped to exit codes 1 (runtime) and 2 (usage).
pub(crate) enum Failure {
    Io(io::Error),
    Usage(String),
    Runtime(String),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let args = password::take(args)?;
    let Some(command) = args.first().map(String::as_str) else {
        return Err(Failure::Usage("no command given".to_owned()));
    };
    let rest = &args[1..];
    if rest.iter().any(|a| a == "--help" || a == "-h") {
        return command_help(command, out);
    }
    match command {
        "--help" | "-h" => Ok(out.write_all(help::overview().as_bytes())?),
        "help" => match rest {
            [] => Ok(out.write_all(help::overview().as_bytes())?),
            [name] => command_help(name, out),
            _ => Err(Failure::Usage("`kn help` takes one COMMAND".to_owned())),
        },
        "--version" | "-V" => Ok(writeln!(out, "kn {}", env!("CARGO_PKG_VERSION"))?),
        "version" => update::version(rest, out),
        "update" => update::update(rest, out),
        "info" => info::run(single_path(command, rest)?, out),
        "dump" => dump::run(rest, out),
        "text" => text::run(rest, out),
        "table" => table::run(rest, out),
        "media" => media::run(rest, out),
        "html" => html::run(rest, out),
        "movie" => movie::run(rest, out),
        "pdf" => pdf::run(rest, out),
        "pptx" => pptx::run(rest, out),
        "serve" => serve::run(rest, out),
        other => Err(Failure::Usage(format!("unknown command `{other}`"))),
    }
}

fn command_help(name: &str, out: &mut dyn Write) -> Result<(), Failure> {
    let help = help::find(name).ok_or_else(|| Failure::Usage(format!("no help for `{name}`")))?;
    Ok(out.write_all(help::render(help).as_bytes())?)
}

pub(crate) fn single_path<'a>(command: &str, rest: &'a [String]) -> Result<&'a Path, Failure> {
    match rest {
        [path] if !path.starts_with('-') => Ok(Path::new(path)),
        _ => Err(Failure::Usage(format!("`kn {command}` takes one FILE"))),
    }
}

pub(crate) fn open(path: &Path) -> Result<keynote::Presentation, Failure> {
    password::open_deck(path).map_err(|e| Failure::Runtime(password::message(path, &e)))
}
