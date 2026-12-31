//! Report titles of the paragraph layout and document facts (ADR 0039) and of locked
//! objects (ADR 0041) and comment places (ADR 0043).

/// (report name, report title, what is compared).
pub(crate) const REPORTS: [(&str, &str, &str); 10] = [
    (
        "indents",
        "Paragraph indents vs libetonyek",
        "Per slide (masters, notes, comments and tables excluded) every paragraph's left, first-line and right indent as libetonyek prints them (`fo:margin-left`, `fo:text-indent`, `fo:margin-right`: the stored values, the first-line indent measured from the box edge like the left one); absent counts as zero.",
    ),
    (
        "paragraph-spacing",
        "Space before and after paragraphs vs libetonyek",
        "Per slide every paragraph's space before and after (`fo:margin-top`, `fo:margin-bottom`); absent counts as zero.",
    ),
    (
        "line-height",
        "Line spacing vs libetonyek",
        "Per slide every paragraph's relative line spacing (`fo:line-height` in percent); absent counts as 100 %.",
    ),
    (
        "tab-stops",
        "Tab stops vs libetonyek",
        "Files where either side has tab stops; per slide every paragraph's own stops (`librevenge:tab-stops`: position and kind).",
    ),
    (
        "breaks",
        "Tabs, line breaks and spaces vs libetonyek",
        "Files where either side has one; per slide every paragraph's tabs, line breaks and runs of two or more spaces, in order (`insertTab`, `insertLineBreak`, `insertSpace`).",
    ),
    (
        "metadata",
        "Document facts vs libetonyek",
        "Keynote 2-5 files: title, authors, keywords and comment (`setDocumentMetaData`: `dc:subject`, `meta:initial-creator`, `meta:keyword`, `librevenge:comments`).",
    ),
    (
        "header-rows",
        "Table header rows vs libetonyek",
        "Files with tables; per slide each table's number of header rows (`librevenge:is-header-row` rows).",
    ),
    (
        "locks",
        "Locked objects vs libetonyek",
        "Files with a locked object on a slide on either side; per slide the number of locked shapes and pictures (`style:protect: position size`; ADR 0041).",
    ),
    (
        "comment-frames",
        "Comment places vs libetonyek",
        "Files whose trace gives a comment a frame (libetonyek does so for Keynote 4-5 notes only); per slide the position and size of each free note (`startComment`: `svg:x`, `svg:y`, `svg:width`, `svg:height`), order ignored (ADR 0043).",
    ),
    (
        "text-boxes",
        "Text box layout vs libetonyek",
        "Files where libetonyek prints a text object's layout; per slide every text object's vertical alignment, shrink-to-fit and auto-growing height (`draw:textarea-vertical-align`, `style:shrink-to-fit`, `draw:auto-grow-height`), each where printed, matched to one of ours by frame (ADR 0045).",
    ),
];

/// (report name, title in the README table, unit) for the parity counts.
pub(crate) const PARITY: [(&str, &str, &str); 10] = [
    ("indents", "Paragraph indents", "files"),
    ("paragraph-spacing", "Paragraph spacing", "files"),
    ("line-height", "Line spacing", "files"),
    ("tab-stops", "Tab stops", "files"),
    ("breaks", "Tabs and line breaks", "files"),
    ("metadata", "Document facts", "files"),
    ("header-rows", "Table header rows", "files"),
    ("locks", "Locked objects", "files"),
    ("comment-frames", "Comment places", "files"),
    ("text-boxes", "Text box layout", "files"),
];
