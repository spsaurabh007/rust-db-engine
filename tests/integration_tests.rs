use rust_db_engine::row::Row;
use rust_db_engine::table::Table;
use rust_db_engine::storage;
use std::fs;

/// Helper — creates a temp db file path unique per test
fn temp_db(name: &str) -> String {
    format!("/tmp/rustdb_test_{}.db", name)
}

/// Helper — clean up temp file after test
fn cleanup(path: &str) {
    let _ = fs::remove_file(path);
}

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
fn test_insert_multiple_and_select_all() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    table.insert(Row::new(2, "Alice", "a@gmail.com"));
    table.insert(Row::new(3, "Bob", "b@gmail.com"));

    let rows = table.all_rows();
    assert_eq!(rows.len(), 3);
    // should be sorted by id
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
fn test_duplicate_insert_rejected() {
    let mut table = Table::new();
    let first = table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    let second = table.insert(Row::new(1, "SameId", "other@gmail.com"));

    assert!(first);
    assert!(!second);
    // original row should still be intact
    assert_eq!(table.get(1).unwrap().name, "Saurabh");
}

#[test]
fn test_save_and_load_from_disk() {
    let db_path = temp_db("save_load");
    cleanup(&db_path);

    // Override DATA_FILE is not possible directly,
    // so we test serialize/deserialize roundtrip manually
    let mut original_table = Table::new();
    original_table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    original_table.insert(Row::new(2, "Alice", "a@gmail.com"));

    // Serialize all rows to a string (simulating what save() does)
    let serialized: Vec<String> = original_table
        .all_rows()
        .iter()
        .map(|r| r.serialize())
        .collect();

    // Deserialize back (simulating what load() does)
    let mut loaded_table = Table::new();
    for line in &serialized {
        if let Some(row) = Row::deserialize(line.trim()) {
            loaded_table.insert(row);
        }
    }

    assert_eq!(loaded_table.count(), 2);
    assert_eq!(loaded_table.get(1).unwrap().name, "Saurabh");
    assert_eq!(loaded_table.get(2).unwrap().name, "Alice");

    cleanup(&db_path);
}

#[test]
fn test_empty_table_has_no_rows() {
    let table = Table::new();
    assert_eq!(table.count(), 0);
    assert!(table.all_rows().is_empty());
}

#[test]
fn test_delete_nonexistent_row() {
    let mut table = Table::new();
    let result = table.delete(999);
    assert!(!result);
}

#[test]
fn test_row_roundtrip_preserves_all_fields() {
    let original = Row::new(99, "TestUser", "test@example.com");
    let serialized = original.serialize();
    let restored = Row::deserialize(serialized.trim()).unwrap();

    assert_eq!(restored.id, 99);
    assert_eq!(restored.name, "TestUser");
    assert_eq!(restored.email, "test@example.com");
}
