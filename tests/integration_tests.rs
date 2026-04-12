use rust_db_engine::row::Row;
use rust_db_engine::table::Table;
use rust_db_engine::page::Page;

// ─── Full Workflow Tests ──────────────────────────────────────────────────────

#[test]
fn test_insert_then_retrieve() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "saurabh@gmail.com"));
    let row = table.get(1).unwrap();
    assert_eq!(row.id, 1);
    assert_eq!(row.name, "Saurabh");
    assert_eq!(row.email, "saurabh@gmail.com");
}

#[test]
fn test_insert_multiple_select_all_sorted() {
    let mut table = Table::new();
    table.insert(Row::new(3, "Charlie", "c@gmail.com"));
    table.insert(Row::new(1, "Alice", "a@gmail.com"));
    table.insert(Row::new(2, "Bob", "b@gmail.com"));

    let rows = table.all_rows();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].id, 1);
    assert_eq!(rows[1].id, 2);
    assert_eq!(rows[2].id, 3);
}

#[test]
fn test_insert_delete_then_select() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    table.insert(Row::new(2, "Alice", "a@gmail.com"));
    table.delete(1);

    assert!(table.get(1).is_none());
    assert!(table.get(2).is_some());
    assert_eq!(table.count(), 1);
}

#[test]
fn test_empty_table_returns_no_rows() {
    let mut table = Table::new();
    assert!(table.all_rows().is_empty());
    assert_eq!(table.count(), 0);
}

#[test]
fn test_delete_nonexistent_row() {
    let mut table = Table::new();
    assert!(!table.delete(999));
}

// ─── Binary Row Roundtrip ─────────────────────────────────────────────────────

#[test]
fn test_row_binary_roundtrip_preserves_all_fields() {
    let original = Row::new(99, "TestUser", "test@example.com");
    let bytes = original.to_bytes();
    let restored = Row::from_bytes(&bytes).unwrap();
    assert_eq!(restored.id, 99);
    assert_eq!(restored.name, "TestUser");
    assert_eq!(restored.email, "test@example.com");
}

// ─── Page Level Integration ───────────────────────────────────────────────────

#[test]
fn test_page_holds_multiple_rows() {
    let mut page = Page::new(0);
    let r1 = Row::new(1, "Saurabh", "s@gmail.com");
    let r2 = Row::new(2, "Alice", "a@gmail.com");
    let r3 = Row::new(3, "Bob", "b@gmail.com");

    assert!(page.insert_row(&r1.to_bytes()).is_some());
    assert!(page.insert_row(&r2.to_bytes()).is_some());
    assert!(page.insert_row(&r3.to_bytes()).is_some());

    assert_eq!(page.num_slots(), 3);

    let row1 = Row::from_bytes(page.read_row(0).unwrap()).unwrap();
    let row2 = Row::from_bytes(page.read_row(1).unwrap()).unwrap();
    let row3 = Row::from_bytes(page.read_row(2).unwrap()).unwrap();

    assert_eq!(row1.id, 1);
    assert_eq!(row2.id, 2);
    assert_eq!(row3.id, 3);
}

#[test]
fn test_page_delete_leaves_other_rows_intact() {
    let mut page = Page::new(0);
    let r1 = Row::new(1, "Saurabh", "s@gmail.com");
    let r2 = Row::new(2, "Alice", "a@gmail.com");

    page.insert_row(&r1.to_bytes());
    page.insert_row(&r2.to_bytes());
    page.delete_row(0);  // delete row 1

    assert!(page.read_row(0).is_none());   // row 1 gone
    let row2 = Row::from_bytes(page.read_row(1).unwrap()).unwrap();
    assert_eq!(row2.id, 2);               // row 2 intact
}

#[test]
fn test_page_from_bytes_full_roundtrip() {
    let mut original = Page::new(3);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    original.insert_row(&row.to_bytes());

    // Simulate disk write → read
    let restored = Page::from_bytes(&original.data);
    assert_eq!(restored.page_id(), 3);
    assert_eq!(restored.num_slots(), 1);

    let bytes = restored.read_row(0).unwrap();
    let restored_row = Row::from_bytes(bytes).unwrap();
    assert_eq!(restored_row.name, "Saurabh");
}
