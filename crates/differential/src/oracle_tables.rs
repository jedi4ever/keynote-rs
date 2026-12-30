//! Tables libetonyek produced, per slide, from the `.raw` trace.

use std::path::Path;

/// One cell: its text (paragraphs joined by spaces) or covered, and its spans.
pub(crate) struct OracleCell {
    pub text: String,
    pub covered: bool,
    pub column_span: u32,
    pub row_span: u32,
}

pub(crate) type OracleTable = Vec<Vec<OracleCell>>;

fn spanned(command: &str, what: &str) -> u32 {
    let key = format!("table:number-{what}-spanned: ");
    command
        .find(&key)
        .and_then(|at| command[at + key.len()..].split([',', ')']).next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(1)
}

/// Tables per slide; `None` without a trace.
pub(crate) fn oracle_tables(path: &Path) -> Option<Vec<Vec<OracleTable>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<OracleTable>> = Vec::new();
    let mut in_slide = false;
    let mut in_table = false;
    for line in trace.lines() {
        let command = line.trim_start();
        let command = command.strip_prefix("RawPainter::").unwrap_or(command);
        let name = command.split(['(', ' ']).next().unwrap_or("");
        let table = slides.last_mut().and_then(|s| s.last_mut()).filter(|_| in_table);
        match name {
            "startSlide" => {
                slides.push(Vec::new());
                in_slide = true;
            }
            "endSlide" => in_slide = false,
            "startTableObject" if in_slide => {
                slides.last_mut()?.push(Vec::new());
                in_table = true;
            }
            "endTableObject" => in_table = false,
            "openTableRow" => table?.push(Vec::new()),
            "openTableCell" => {
                let cell = OracleCell {
                    text: String::new(),
                    covered: false,
                    column_span: spanned(command, "columns"),
                    row_span: spanned(command, "rows"),
                };
                table?.last_mut()?.push(cell);
            }
            "insertCoveredTableCell" => {
                let cell = OracleCell {
                    text: String::new(),
                    covered: true,
                    column_span: 1,
                    row_span: 1,
                };
                table?.last_mut()?.push(cell);
            }
            "insertText" | "insertSpace" | "insertTab" | "insertLineBreak" | "closeParagraph" => {
                let Some(cell) = table.and_then(|t| t.last_mut()).and_then(|r| r.last_mut()) else {
                    continue;
                };
                match name {
                    "insertText" => {
                        let text = command
                            .strip_prefix("insertText(")
                            .and_then(|t| t.strip_suffix(')'))
                            .unwrap_or("");
                        cell.text.push_str(text);
                    }
                    _ => cell.text.push(' '),
                }
            }
            _ => {}
        }
    }
    Some(slides)
}
