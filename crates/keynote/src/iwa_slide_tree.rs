//! Slide order of Keynote 6+ files (facts: `docs/format/keynote-iwa.md`).

use std::collections::{HashMap, HashSet};

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::SlideRef;

const DOCUMENT_TYPE: u32 = 1;
const SHOW_TYPE: u32 = 2;
const SLIDE_NODE_TYPE: u32 = 4;
const SLIDE_TYPE: u32 = 5;
const DOCUMENT_SHOW_FIELD: u32 = 2;
const SHOW_THEME_FIELD: u32 = 2;
const SHOW_SIZE_FIELD: u32 = 4;
const SHOW_SLIDE_TREE_FIELD: u32 = 3;
const THEME_TYPE: u32 = 10;
const THEME_MASTER_NODES_FIELD: u32 = 2;
const TREE_ROOT_NODE_FIELD: u32 = 1;
const TREE_NODE_LIST_FIELD: u32 = 2;
const NODE_CHILD_FIELD: u32 = 1;
const NODE_SLIDE_FIELD: u32 = 2;
const NODE_SKIPPED_FIELD: u32 = 4;
const NODE_THUMBNAIL_FIELD: u32 = 16;
/// Outline level, 1 at the top (newer files; ADR 0044).
const NODE_LEVEL_FIELD: u32 = 21;
const MAX_TREE_DEPTH: i64 = 64;

/// The slides in presentation order: document -> show -> slide tree. Newer files list the
/// slide nodes flat (tree field 2); Keynote 6 nests them under one root node (tree field 1,
/// children in node field 1), read depth first.
pub(crate) fn slide_order(store: &ObjectStore) -> Vec<SlideRef> {
    walk_slides(store).slides
}

/// Per slide: whether it is skipped (slide node field 4 is 1), the data id of its
/// thumbnail (slide node field 16 -> data reference) and its outline level (node field
/// 21 minus 1 in newer files; Keynote 6 nests the nodes instead).
pub(crate) type SlideFlags = (HashSet<u64>, HashMap<u64, u64>, HashMap<u64, u32>);

pub(crate) fn slide_flags(store: &ObjectStore) -> SlideFlags {
    let walk = walk_slides(store);
    (walk.skipped, walk.thumbnails, walk.depths)
}

fn walk_slides(store: &ObjectStore) -> Walk<'_> {
    let Some(tree) = slide_tree(store) else {
        return Walk::new(store);
    };
    let mut walk = Walk::new(store);
    let flat = tree
        .repeated_messages(TREE_NODE_LIST_FIELD)
        .filter_map(|r| r.varint(1))
        .collect::<Vec<_>>();
    // Keynote 6's root node holds no slide: its children are the top level.
    let nested = flat.is_empty();
    let roots = if nested {
        tree.message(TREE_ROOT_NODE_FIELD)
            .and_then(|r| r.varint(1))
            .into_iter()
            .collect()
    } else {
        flat
    };
    for node in roots {
        walk.node(node, if nested { -1 } else { 0 });
    }
    walk
}

/// The master slides: show field 2 -> theme (type 10) -> repeated field 2 -> slide nodes.
pub(crate) fn master_order(store: &ObjectStore) -> Vec<SlideRef> {
    let theme = show(store)
        .and_then(|show| show.message(SHOW_THEME_FIELD)?.varint(1))
        .and_then(|id| {
            store
                .get(id)
                .filter(|o| o.type_id() == Some(THEME_TYPE))?
                .message(0)
        });
    let Some(theme) = theme else {
        return Vec::new();
    };
    let mut walk = Walk::new(store);
    let nodes: Vec<u64> = theme
        .repeated_messages(THEME_MASTER_NODES_FIELD)
        .filter_map(|r| r.varint(1))
        .collect();
    for node in nodes {
        walk.node(node, 0);
    }
    walk.slides
}

/// Show field 4: `{1: width, 2: height}` as floats.
pub(crate) fn slide_size(store: &ObjectStore) -> Option<crate::Size> {
    let size = show(store)?.message(SHOW_SIZE_FIELD)?;
    crate::Size::checked(f64::from(size.float(1)?), f64::from(size.float(2)?))
}

pub(crate) fn show(store: &ObjectStore) -> Option<Message<'_>> {
    let document = store
        .get(1)
        .filter(|o| o.type_id() == Some(DOCUMENT_TYPE))?
        .message(0)?;
    let show_id = document.message(DOCUMENT_SHOW_FIELD)?.varint(1)?;
    store
        .get(show_id)
        .filter(|o| o.type_id() == Some(SHOW_TYPE))?
        .message(0)
}

fn slide_tree(store: &ObjectStore) -> Option<Message<'_>> {
    show(store)?.message(SHOW_SLIDE_TREE_FIELD)
}

struct Walk<'s> {
    store: &'s ObjectStore,
    seen: HashSet<u64>,
    slides: Vec<SlideRef>,
    skipped: HashSet<u64>,
    thumbnails: HashMap<u64, u64>,
    depths: HashMap<u64, u32>,
}

impl<'s> Walk<'s> {
    fn new(store: &'s ObjectStore) -> Self {
        Self {
            store,
            seen: HashSet::new(),
            slides: Vec::new(),
            skipped: HashSet::new(),
            thumbnails: HashMap::new(),
            depths: HashMap::new(),
        }
    }

    /// `depth` is the outline level the nesting gives (-1 for Keynote 6's root node).
    fn node(&mut self, id: u64, depth: i64) {
        if depth > MAX_TREE_DEPTH || !self.seen.insert(id) {
            return;
        }
        let Some(node) = self
            .store
            .get(id)
            .filter(|o| o.type_id() == Some(SLIDE_NODE_TYPE))
        else {
            return;
        };
        let Some(node) = node.message(0) else {
            return;
        };
        if let Some(slide) = node.message(NODE_SLIDE_FIELD).and_then(|r| r.varint(1)) {
            if self
                .store
                .get(slide)
                .is_some_and(|o| o.type_id() == Some(SLIDE_TYPE))
            {
                self.slides.push(SlideRef::Object(slide));
                if node.varint(NODE_SKIPPED_FIELD) == Some(1) {
                    self.skipped.insert(slide);
                }
                if let Some(data) = node.message(NODE_THUMBNAIL_FIELD).and_then(|r| r.varint(1)) {
                    self.thumbnails.insert(slide, data);
                }
                let level = node.varint(NODE_LEVEL_FIELD).and_then(|l| i64::try_from(l).ok());
                let outline = level.map_or(depth, |l| l - 1).clamp(0, MAX_TREE_DEPTH);
                self.depths.insert(slide, u32::try_from(outline).unwrap_or(0));
            }
        }
        let children: Vec<u64> = node
            .repeated_messages(NODE_CHILD_FIELD)
            .filter_map(|r| r.varint(1))
            .collect();
        for child in children {
            self.node(child, depth + 1);
        }
    }
}
