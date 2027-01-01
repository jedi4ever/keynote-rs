//! Style chains of Keynote 6+ charts (facts: `docs/format/charts.md`, Keynote 6+): a style
//! holds its properties in extension field 10000 and names its parent in field 1 -> 3.
//! Text properties are indices into a list of paragraph styles: the chart's own list
//! (chart field 20) for the chart's own styles, the theme's list (preset 5020 field 6) for
//! theme styles.

use iwork_core::protobuf::{Message, WireValue};
use iwork_core::ObjectStore;

use crate::CharStyle;

const BAG_FIELD: u32 = 10_000;
const PRESET_TYPE: u32 = 5020;
const MAX_PARENTS: usize = 32;

/// One style of a chain: its property bag and whether it is the chart's own style.
pub(crate) struct Link<'a> {
    pub bag: Message<'a>,
    pub own: bool,
}

/// Style `id` of `type_id`, then its parents. The first is the chart's own when it has a
/// parent (theme styles have none).
pub(crate) fn chain(store: &ObjectStore, id: Option<u64>, type_id: u32) -> Vec<Link<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    while let Some(id) = next.filter(|_| out.len() < MAX_PARENTS) {
        let Some(style) = store
            .get(id)
            .filter(|o| o.type_id() == Some(type_id))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        next = style
            .message(1)
            .and_then(|b| b.message(3))
            .and_then(|r| r.varint(1));
        let Some(bag) = style.message(BAG_FIELD) else {
            continue;
        };
        out.push(Link {
            bag,
            own: out.is_empty() && next.is_some(),
        });
    }
    out
}

/// The first value of `field` along the chain.
pub(crate) fn varint(chain: &[Link<'_>], field: u32) -> Option<u64> {
    chain.iter().find_map(|l| l.bag.varint(field))
}

/// The first message in `field` along the chain.
pub(crate) fn message<'a>(chain: &[Link<'a>], field: u32) -> Option<Message<'a>> {
    chain.iter().find_map(|l| l.bag.message(field))
}

/// A double stored as `{1: double}`.
pub(crate) fn double(message: &Message<'_>) -> Option<f64> {
    message.fields().iter().rev().find_map(|f| match f.value {
        WireValue::Fixed64(bits) if f.number == 1 => Some(f64::from_bits(bits)).filter(|v| v.is_finite()),
        _ => None,
    })
}

/// The two paragraph style lists a chart's text indices point into.
pub(crate) struct Texts<'a> {
    store: &'a ObjectStore,
    own: Vec<u64>,
    theme: Vec<u64>,
}

impl<'a> Texts<'a> {
    /// The lists of chart `body`: its field 20 and its preset's (field 4) field 6.
    pub(crate) fn of(store: &'a ObjectStore, body: &Message<'_>) -> Self {
        let refs = |m: &Message<'_>, field| m.repeated_messages(field).filter_map(|r| r.varint(1)).collect();
        let theme = body
            .message(4)
            .and_then(|r| r.varint(1))
            .and_then(|id| store.get(id).filter(|o| o.type_id() == Some(PRESET_TYPE)))
            .and_then(|o| o.message(0))
            .map(|preset| refs(&preset, 6))
            .unwrap_or_default();
        Self {
            store,
            own: refs(body, 20),
            theme,
        }
    }

    /// The text style the first of `fields` found along the chain names (earlier fields win
    /// over later ones wherever they are set).
    pub(crate) fn style(&self, chain: &[Link<'_>], fields: &[u32]) -> Option<CharStyle> {
        let (link, index) = fields
            .iter()
            .find_map(|&f| chain.iter().find_map(|l| Some((l, l.bag.varint(f)?))))?;
        let list = if link.own || self.theme.is_empty() {
            &self.own
        } else {
            &self.theme
        };
        let id = *list.get(usize::try_from(index).ok()?)?;
        Some(crate::iwa_text_style::paragraph_style(self.store, Some(id)).0)
    }
}
