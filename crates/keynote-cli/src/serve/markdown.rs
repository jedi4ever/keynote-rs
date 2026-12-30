//! The viewer's Markdown view.

use keynote::Presentation;
use keynote_render::deck_markdown;

use super::http::encode;
use super::page::escape;

/// The Markdown of a deck as rendered HTML (`Preview`) or as text (`Source`), with a switch
/// and a download link. Raw HTML in slide text is shown as text, never as markup.
pub(crate) fn markdown_view(deck: &Presentation, path: &str, encoded: &str, source: bool) -> String {
    let markdown = deck_markdown(deck, path, &|entry| {
        format!("/media/{encoded}?e={}", encode(entry))
    });
    let tab = |on: bool, query: &str, label: &str| {
        let class = if on { " class=\"on\"" } else { "" };
        format!("<a{class} href=\"/deck/{encoded}?view=markdown{query}\">{label}</a>")
    };
    let body =
        if source {
            format!("<pre>{}</pre>", escape(&markdown))
        } else {
            let events = pulldown_cmark::Parser::new_ext(&markdown, pulldown_cmark::Options::ENABLE_TABLES)
                .map(|event| match event {
                    pulldown_cmark::Event::Html(html) | pulldown_cmark::Event::InlineHtml(html) => {
                        pulldown_cmark::Event::Text(html)
                    }
                    other => other,
                });
            let mut html = String::new();
            pulldown_cmark::html::push_html(&mut html, events);
            format!("<article class=\"md-preview\">{html}</article>")
        };
    format!(
        "<div class=\"markdown-view\"><div class=\"md-bar\"><span class=\"views\">{}{}</span> \
<a href=\"/deck/{encoded}?view=markdown&amp;download=1\">Download Markdown</a></div>{body}</div>",
        tab(!source, "", "Preview"),
        tab(source, "&amp;mode=source", "Source"),
    )
}
