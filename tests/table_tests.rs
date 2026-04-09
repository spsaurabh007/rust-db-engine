use rust_db_engine::row::Row;
use rust_db_engine::table::Table;

#[test]
fn test_insert_and_get() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "saurabh@gmail.com"));
    let row = table.get(1).unwrap();
    assert_eq!(row.name, "Saurabh");
    assert_eq!(row.email, "saurabh@gmail.com");
}

#[test]
fn test_insert_duplicate_returns_false() {
    let mut table = Table::new();
    let first = table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    let second = table.insert(Row::new(1, "Alice", "a@gmail.com"));
    assert!(first);
    assert!(!second);
}

#[test]
fn test_get_nonexistent_returns_none() {
    let table = Table::new();
    assert!(table.get(99).is_none());
}

#[test]
fn test_delete_existing_row() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    let deleted = table.delete(1);
    assert!(deleted);
    assert!(table.get(1).is_none());
}

#[test]
fn test_delete_nonexistent_returns_false() {
    let mut table = Table::new();
    let result = table.delete(99);
    assert!(!result);
}

#[test]
fn test_all_rows_sorted_by_id() {
    let mut table = Table::new();
    table.insert(Row::new(3, "Charlie", "c@gmail.com"));
    table.insert(Row::new(1, "Alice", "a@gmail.com"));
    table.insert(Row::new(2, "Bob", "b@gmail.com"));
    let rows = table.all_rows();
    assert_eq!(rows[0].id, 1);
    assert_eq!(rows[1].id, 2);
    assert_eq!(rows[2].id, 3);
}

#[test]
fn test_count_empty_table() {
    let table = Table::new();
    assert_eq!(table.count(), 0);
}

#[test]
fn test_count_after_inserts() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    table.insert(Row::new(2, "Alice", "a@gmail.com"));
    assert_eq!(table.count(), 2);
}

#[test]
fn test_count_after_delete() {
    let mut table = Table::new();
    table.insert(Row::new(1, "Saurabh", "s@gmail.com"));
    table.delete(1);
    assert_eq!(table.count(), 0);
}
