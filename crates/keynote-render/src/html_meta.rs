//! The hidden per-slide notes and info that the viewer shows in its panes.

use std::fmt::Write;

use keynote::{mime_type, MediaKind, Presentation, Slide};

use crate::escape::escape;

pub(crate) fn notes_html(slide: &Slide, out: &mut String) {
    out.push_str("<div class=\"slide-notes\">");
    for paragraph in &slide.notes {
        let _ = write!(out, "<p>{}</p>", escape(paragraph));
    }
    out.push_str("</div>");
}

fn file_name(entry: &str) -> &str {
    entry.rsplit('/').next().unwrap_or(entry)
}

pub(crate) fn meta_html(deck: &Presentation, index: usize, url: &dyn Fn(&str) -> String, out: &mut String) {
    let Some(slide) = deck.slides().get(index) else {
        return;
    };
    let master = slide.master.and_then(|m| deck.masters().get(m));
    let thumbnail = slide.thumbnail.as_deref().map(|e| escape(&url(e)));
    let _ = write!(
        out,
        "<div class=\"slide-meta\"><h3>Slide {} of {}{}</h3><dl>",
        index + 1,
        deck.slides().len(),
        if slide.skipped { " (skipped)" } else { "" }
    );
    out.push_str("</dl>");
    if let Some(src) = &thumbnail {
        let _ = write!(out, "<figure class=\"keynote-thumb\"><img alt=\"\" loading=\"lazy\" src=\"{src}\"><figcaption>Keynote's thumbnail</figcaption></figure>");
    }
    out.push_str("<dl>");
    if let Some(name) = master.and_then(|m| m.name.as_deref()) {
        let _ = write!(out, "<dt>Master</dt><dd>{}</dd>", escape(name));
    }
    if let Some(size) = deck.slide_size() {
        let _ = write!(out, "<dt>Size</dt><dd>{} × {} pt</dd>", size.width, size.height);
    }
    document_html(deck.info(), out);
    crate::html_show::meta_rows(deck, index, out);
    let _ = write!(
        out,
        "<dt>Text objects</dt><dd>{}</dd><dt>Tables</dt><dd>{}</dd>",
        slide.text.len(),
        slide.tables.len()
    );
    crate::animation_text::meta_html(slide, out);
    out.push_str("</dl>");
    crate::html_comment::list_html(slide, out);
    out.push_str("<h3>Pictures and movies</h3><ul class=\"media-list\">");
    let inherited = master.map(|m| m.media.as_slice()).unwrap_or_default();
    let items = slide
        .media
        .iter()
        .map(|m| (m, false))
        .chain(inherited.iter().map(|m| (m, true)));
    let mut any = false;
    for (media, from_master) in items {
        let entries = media.playable().into_iter().map(|e| (e, false));
        let entries = entries.chain(media.poster.as_deref().into_iter().map(|e| (e, true)));
        for (entry, poster) in entries {
            any = true;
            let kind = match (media.kind, poster) {
                (MediaKind::Movie, false) => "movie",
                (MediaKind::Movie, true) => "poster",
                (MediaKind::Image, _) => "picture",
            };
            let source = if from_master { " (master)" } else { "" };
            let (name, link) = (escape(file_name(entry)), escape(&url(entry)));
            let _ = write!(
                out,
                "<li>{}<span class=\"kind\">{kind}{source}</span> {name} <small>{}</small><br>\
<a href=\"{link}\" target=\"_blank\" rel=\"noopener\">open</a> · <a href=\"{link}\" download=\"{name}\">download</a></li>",
                preview(media, poster, &link, url),
                mime_type(entry)
            );
        }
        if media.kind == MediaKind::Movie && media.entry.is_none() {
            any = true;
            out.push_str("<li><span class=\"kind\">movie</span> not stored in the file (linked)</li>");
        }
    }
    if !any {
        out.push_str("<li>none</li>");
    }
    out.push_str("</ul></div>");
}

/// The document's own facts (title, authors, keywords, comment), where stored.
fn document_html(info: &keynote::DocumentInfo, out: &mut String) {
    let facts = [
        ("Document title", &info.title),
        ("Authors", &info.authors),
        ("Keywords", &info.keywords),
        ("Comment", &info.comment),
    ];
    for (label, value) in facts {
        if let Some(value) = value {
            let _ = write!(out, "<dt>{label}</dt><dd>{}</dd>", escape(value));
        }
    }
}

/// A small picture, or a playable movie with its poster.
fn preview(media: &keynote::Media, poster: bool, link: &str, url: &dyn Fn(&str) -> String) -> String {
    if media.kind == MediaKind::Movie && !poster {
        let poster = media
            .poster
            .as_deref()
            .map(|p| format!(" poster=\"{}\"", escape(&url(p))))
            .unwrap_or_default();
        return format!("<video class=\"preview\" controls preload=\"none\"{poster} src=\"{link}\"></video>");
    }
    format!("<img class=\"preview\" alt=\"\" loading=\"lazy\" src=\"{link}\">")
}
