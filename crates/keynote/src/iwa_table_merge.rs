//! Merged cells of a Keynote 6+ table (facts: `docs/format/keynote-iwa.md`, "Merged
//! cells"): model field 47 holds the merges as formulas, one per merged range; each
//! formula's range node (field 40) names the columns (3) and rows (4) as `{1: first,
//! 2: last}`, `last` left out when it equals `first`.

use iwork_core::protobuf::Message;

/// The merged ranges of `model` as (row, column, row span, column span).
pub(crate) fn merges(model: &Message<'_>) -> Vec<(usize, usize, u32, u32)> {
    let formulas = model
        .message(47)
        .and_then(|owner| owner.message(2))
        .into_iter()
        .flat_map(|list| list.repeated_messages(3).collect::<Vec<_>>());
    let mut out = Vec::new();
    for entry in formulas {
        let nodes = entry
            .message(2)
            .and_then(|f| f.message(1))
            .into_iter()
            .flat_map(|tokens| tokens.repeated_messages(1).collect::<Vec<_>>());
        for node in nodes {
            if let Some(range) = node.message(40).and_then(|r| range(&r)) {
                out.push(range);
            }
        }
    }
    out
}

fn range(node: &Message<'_>) -> Option<(usize, usize, u32, u32)> {
    let bounds = |field: u32| -> Option<(usize, u32)> {
        let span = node.message(field)?;
        let first = span.varint(1)?;
        let last = span.varint(2).unwrap_or(first);
        let count = last.checked_sub(first)?.checked_add(1)?;
        Some((usize::try_from(first).ok()?, u32::try_from(count).ok()?))
    };
    let (column, column_span) = bounds(3)?;
    let (row, row_span) = bounds(4)?;
    Some((row, column, row_span, column_span))
}

#[cfg(test)]
mod tests {
    use iwork_core::protobuf::Message;
    use iwork_testkit::ProtoWriter;

    use super::merges;

    /// First index and optional last index of a column or row range.
    type Span = (u64, Option<u64>);

    /// Model field 47 with merges given as (column span, row span).
    fn model(ranges: &[(Span, Span)]) -> Vec<u8> {
        let mut list = ProtoWriter::new();
        list.varint(2, ranges.len() as u64);
        for (index, ((c0, c1), (r0, r1))) in ranges.iter().enumerate() {
            let span = |first: u64, last: Option<u64>| {
                let mut s = ProtoWriter::new();
                s.varint(1, first);
                if let Some(last) = last {
                    s.varint(2, last);
                }
                s
            };
            let mut node = ProtoWriter::new();
            node.varint(1, 67).message(
                40,
                ProtoWriter::new()
                    .message(3, &span(*c0, *c1))
                    .message(4, &span(*r0, *r1)),
            );
            let mut end = ProtoWriter::new();
            end.varint(1, 16);
            let mut tokens = ProtoWriter::new();
            tokens.message(1, &node).message(1, &end);
            let mut entry = ProtoWriter::new();
            entry
                .varint(1, index as u64)
                .message(2, ProtoWriter::new().message(1, &tokens));
            list.message(3, &entry);
        }
        ProtoWriter::new()
            .message(47, ProtoWriter::new().message(2, &list))
            .finish()
    }

    #[test]
    fn ranges_give_anchor_and_spans() {
        // As in the cupertino-files fixture `iwork-mcp-v14.5-earnings.numbers` (columns 0-3
        // of row 0) and `numbers-parser-v26.0-issue102.numbers` (rows 2-5 of column 0).
        let bytes = model(&[((0, Some(3)), (0, None)), ((0, None), (2, Some(5)))]);
        let model = Message::parse(&bytes).unwrap();
        assert_eq!(merges(&model), vec![(0, 0, 1, 4), (2, 0, 4, 1)]);
        let backwards = model_bytes_backwards();
        assert_eq!(
            merges(&Message::parse(&backwards).unwrap()),
            vec![],
            "last before first"
        );
    }

    fn model_bytes_backwards() -> Vec<u8> {
        model(&[((3, Some(1)), (0, None))])
    }
}
