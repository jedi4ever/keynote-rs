//! Every picture and movie of a deck on one page, with the slides that show it.

use std::fmt::Write;

use keynote::{mime_type, Media, MediaKind, Presentation};

use crate::escape::escape;

struct Item<'d> {
    media: &'d Media,
    entry: &'d str,
    slides: Vec<usize>,
    master: bool,
}

/// A `div.media-page` of cards; `url` maps entries, `slide_link` slide numbers (from 1).
#[must_use]
pub fn media_page_html(
    deck: &Presentation,
    url: &dyn Fn(&str) -> String,
    slide_link: &dyn Fn(usize) -> String,
) -> String {
    let mut items: Vec<Item<'_>> = Vec::new();
    for (index, slide) in deck.slides().iter().enumerate() {
        let master = slide.master.and_then(|m| deck.masters().get(m));
        let own = slide.media.iter().map(|m| (m, false));
        let inherited = master.into_iter().flat_map(|m| m.media.iter()).map(|m| (m, true));
        for (media, from_master) in own.chain(inherited) {
            let Some(entry) = media.entry.as_deref().or(media.poster.as_deref()) else {
                continue;
            };
            match items.iter_mut().find(|i| i.entry == entry) {
                Some(item) => {
                    if !item.slides.contains(&(index + 1)) {
                        item.slides.push(index + 1);
                    }
                }
                None => items.push(Item {
                    media,
                    entry,
                    slides: vec![index + 1],
                    master: from_master,
                }),
            }
        }
    }
    let movies = items.iter().filter(|i| i.media.kind == MediaKind::Movie).count();
    let mut out = format!(
        "<div class=\"media-page\"><p class=\"media-count\">{} pictures, {movies} movies</p>",
        items.len() - movies
    );
    for item in &items {
        let link = escape(&url(item.entry));
        let name = escape(item.entry.rsplit('/').next().unwrap_or(item.entry));
        out.push_str("<figure class=\"media-card\">");
        if item.media.kind == MediaKind::Movie && item.media.entry.is_some() {
            let poster = item
                .media
                .poster
                .as_deref()
                .map(|p| format!(" poster=\"{}\"", escape(&url(p))))
                .unwrap_or_default();
            let _ = write!(
                out,
                "<video controls preload=\"none\"{poster} src=\"{link}\"></video>"
            );
        } else {
            let _ = write!(out, "<img alt=\"\" loading=\"lazy\" src=\"{link}\">");
        }
        let kind = match (item.media.kind, item.media.entry.is_some()) {
            (MediaKind::Movie, true) => "movie",
            (MediaKind::Movie, false) => "movie poster (movie linked)",
            (MediaKind::Image, _) => "picture",
        };
        let master = if item.master { ", master" } else { "" };
        let slides: Vec<String> = item
            .slides
            .iter()
            .map(|n| format!("<a href=\"{}\">{n}</a>", escape(&slide_link(*n))))
            .collect();
        let _ = write!(
            out,
            "<figcaption><b>{name}</b><br>{kind}{master} · {}<br>slides {}<br>\
<a href=\"{link}\" target=\"_blank\" rel=\"noopener\">open</a> · <a href=\"{link}\" download=\"{name}\">download</a></figcaption></figure>",
            mime_type(item.entry),
            slides.join(", ")
        );
    }
    out.push_str("</div>");
    out
}
