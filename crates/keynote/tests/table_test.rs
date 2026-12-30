use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, open_bytes_with, CellValue, Limits, Table};

fn deck(slide_body: &str) -> Vec<u8> {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
        <key:page><sf:layers><sf:layer><sf:drawables>{slide_body}</sf:drawables></sf:layer></sf:layers></key:page>
        </key:slide></key:slide-list></key:presentation>"#
    );
    zip_package(&[("index.apxl", xml.as_bytes())], false)
}

fn only_table(bytes: Vec<u8>) -> Table {
    let deck = open_bytes(bytes).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(slide.tables.len(), 1);
    slide.tables[0].clone()
}

#[test]
fn keynote_5_compact_cells_step_through_the_grid() {
    // ct = step from the previous cell, as row * 256 + column; no ct = next column.
    let table = only_table(deck(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="3" sf:numcols="3"><sf:datasource>
        <sf:n sf:v="123" sf:col-span="2" sf:ct="0"/><sf:s sf:ho="1"/>
        <sf:f sf:row-span="2"><sf:fo sf:fs="=TRUE()"/><sf:r><sf:rb sf:v="1"/></sf:r></sf:f>
        <sf:t sf:ct="254"><sf:ct sfa:s="hello"/></sf:t>
        <sf:t><sf:ct><sf:so><sf:text-body><sf:p>two<sf:br/></sf:p><sf:p>lines</sf:p></sf:text-body></sf:so></sf:ct></sf:t>
        <sf:s sf:vo="1"/>
        <sf:d sf:cell-date="-172800" sf:ct="254"/><sf:du sf:du="36000"/>
        <sf:f><sf:r><sf:rb/></sf:r></sf:f>
        </sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>"#,
    ));
    assert_eq!((table.rows, table.columns), (3, 3));
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(
        (cell.value.clone(), cell.column_span, cell.row_span),
        (CellValue::Number(123.0), 2, 1)
    );
    assert_eq!(table.cell(0, 1).unwrap().value, CellValue::Covered);
    assert_eq!(table.cell(0, 2).unwrap().value, CellValue::Bool(true));
    assert_eq!(table.cell(0, 2).unwrap().row_span, 2);
    assert_eq!(table.cell(1, 0).unwrap().value, CellValue::Text("hello".into()));
    assert_eq!(
        table.cell(1, 1).unwrap().value,
        CellValue::Text("two\nlines".into())
    );
    assert_eq!(table.cell(1, 2).unwrap().value, CellValue::Covered);
    assert_eq!(table.cell(2, 0).unwrap().value, CellValue::Date(-172_800.0));
    assert_eq!(table.cell(2, 1).unwrap().value, CellValue::Duration(36_000.0));
    assert_eq!(
        table.cell(2, 2).unwrap().value,
        CellValue::Bool(false),
        "a boolean without a value is false"
    );
}

#[test]
fn keynote_4_cells_carry_their_column_and_row() {
    let table = only_table(deck(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="2" sf:numcols="2"><sf:datasource>
        <sf:number-cell sf:value="0.5" sf:col="1" sf:row="0"/>
        <sf:date-cell sf:cell-date="2010-01-01T00:00:00+0000" sf:col="0" sf:row="1"/>
        <sf:text-cell sf:col="1" sf:row="1"><sf:cell-text sfa:string="B2"/></sf:text-cell>
        <sf:formula-cell sf:col="0" sf:row="0"><sf:result-cell><sf:result-number-cell sf:value="3"/></sf:result-cell></sf:formula-cell>
        </sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>"#,
    ));
    assert_eq!(table.cell(0, 0).unwrap().value, CellValue::Number(3.0));
    assert_eq!(table.cell(0, 1).unwrap().value, CellValue::Number(0.5));
    assert_eq!(table.cell(1, 0).unwrap().value, CellValue::Date(283_996_800.0));
    assert_eq!(table.cell(1, 1).unwrap().value, CellValue::Text("B2".into()));
}

#[test]
fn keynote_2_and_3_cells_are_placed_by_their_side_vectors() {
    // Two columns (x = 0, 50, 100) and two rows (y = 0, 20, 40); the first cell spans both rows.
    let vectors = r#"<sf:table-vector sfa:ID="x0" sf:tableVectorAxis="1" sf:tableVectorAlong="0"/>
        <sf:table-vector sfa:ID="x1" sf:tableVectorAxis="1" sf:tableVectorAlong="50"/>
        <sf:table-vector sfa:ID="x2" sf:tableVectorAxis="1" sf:tableVectorAlong="100"/>
        <sf:table-vector sfa:ID="y0" sf:tableVectorAxis="0" sf:tableVectorAlong="0"/>
        <sf:table-vector sfa:ID="y1" sf:tableVectorAxis="0" sf:tableVectorAlong="20"/>
        <sf:table-vector sfa:ID="y2" sf:tableVectorAxis="0" sf:tableVectorAlong="40"/>"#;
    let cell = |id: &str, x0: &str, x1: &str, y0: &str, y1: &str, text: &str| {
        format!(
            r#"<sf:table-cell sfa:ID="{id}"><sf:tableCellMinXSide-ref sfa:IDREF="{x0}"/>
            <sf:tableCellMaxXSide-ref sfa:IDREF="{x1}"/><sf:tableCellMinYSide-ref sfa:IDREF="{y0}"/>
            <sf:tableCellMaxYSide-ref sfa:IDREF="{y1}"/><sf:tableCellContent><sf:text-storage><sf:text-body>
            <sf:p>{text}</sf:p></sf:text-body></sf:text-storage></sf:tableCellContent></sf:table-cell>"#
        )
    };
    let formula = cell("c", "x1", "x2", "y1", "y2", "TRUE").replace(
        "</sf:table-cell>",
        r#"<sf:tableCellValue><sf:number sfa:number="1"/></sf:tableCellValue></sf:table-cell>"#,
    );
    let cells = [
        cell("a", "x0", "x1", "y0", "y2", "tall"),
        cell("b", "x1", "x2", "y0", "y1", "B1"),
        formula,
    ];
    let body = format!(
        "<sf:table-info><sf:tableInfoTable>{vectors}{}</sf:tableInfoTable></sf:table-info>",
        cells.concat()
    );
    let table = only_table(deck(&body));
    assert_eq!((table.rows, table.columns), (2, 2));
    assert_eq!(table.cell(0, 0).unwrap().value, CellValue::Text("tall".into()));
    assert_eq!(table.cell(0, 0).unwrap().row_span, 2);
    assert_eq!(table.cell(1, 0).unwrap().value, CellValue::Covered);
    assert_eq!(table.cell(0, 1).unwrap().value, CellValue::Text("B1".into()));
    assert_eq!(
        table.cell(1, 1).unwrap().value,
        CellValue::Number(1.0),
        "the stored value wins over the display text"
    );
}

#[test]
fn a_cell_outside_the_grid_drops_the_table() {
    let bytes = deck(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1"><sf:datasource>
        <sf:g sf:ct="0"/><sf:g/></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>"#,
    );
    assert_eq!(open_bytes(bytes).unwrap().slides()[0].tables, Vec::<Table>::new());
}

#[test]
fn tables_above_the_cell_limit_are_refused() {
    let bytes = deck(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="1000" sf:numcols="1000">
        <sf:datasource/></sf:grid></sf:tabular-model></sf:tabular-info>"#,
    );
    let limits = Limits {
        max_table_cells: 10_000,
        ..Limits::default()
    };
    assert!(open_bytes_with(bytes, &limits).is_err());
}

#[test]
fn iwa_tables_read_cells_from_tile_records() {
    let reference = |id: u64| {
        let mut r = ProtoWriter::new();
        r.varint(1, id);
        r
    };
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 6000, ProtoWriter::new().message(2, &reference(21)));
    // Data store: tiles (3) -> {tile id 0, tile 22}; string table (4) -> 23.
    let mut tile_ref = ProtoWriter::new();
    tile_ref.varint(1, 0).message(2, &reference(22));
    let mut data = ProtoWriter::new();
    data.message(3, ProtoWriter::new().message(1, &tile_ref))
        .message(4, &reference(23));
    add(
        21,
        6001,
        ProtoWriter::new().message(4, &data).varint(6, 2).varint(7, 2),
    );
    // Row 1: column 0 none, column 1 a text record with string id 7.
    let mut record = vec![5, 3, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0];
    record.extend(7u32.to_le_bytes());
    let mut row = ProtoWriter::new();
    row.varint(1, 1).bytes(6, &record).bytes(7, &[0xff, 0xff, 0, 0]);
    add(22, 6002, ProtoWriter::new().message(5, &row));
    let mut entry = ProtoWriter::new();
    entry.varint(1, 7).varint(2, 1).string(3, "B2");
    add(23, 6005, ProtoWriter::new().message(3, &entry));
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    let deck = open_bytes(bytes).unwrap();
    let table = &deck.slides()[0].tables[0];
    assert_eq!((table.rows, table.columns), (2, 2));
    assert_eq!(table.cell(1, 1).unwrap().value, CellValue::Text("B2".into()));
    assert_eq!(table.cell(0, 0).unwrap().value, CellValue::Empty);
}
