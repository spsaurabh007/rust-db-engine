use rust_db_engine::common::types::{Row, Table};
use rust_db_engine::storage::buffer_pool::BufferPool;
use rust_db_engine::storage::disk_manager::DiskManager;
use std::fs;

fn make_table(name: &str) -> Table {
    let path = format!("/tmp/rustdb_int_{}.db", name);
    let _ = fs::remove_file(&path);
    Table {
        pool: BufferPool::with_disk(DiskManager::with_file(&path)),
        current_page_id: None,
    }
}

fn cleanup(name: &str) {
    let _ = fs::remove_file(format!("/tmp/rustdb_int_{}.db", name));
}

#[test]
fn test_insert_then_retrieve() {
    let mut table = make_table("insert_retrieve");
    table.insert(Row::new(1, "Saurabh", "saurabh@gmail.com")).unwrap();
    let row = table.get(1).unwrap();
    assert_eq!(row.id, 1);
    assert_eq!(row.name, "Saurabh");
    assert_eq!(row.email, "saurabh@gmail.com");
    cleanup("insert_retrieve");
}

#[test]
fn test_insert_multiple_select_all_sorted() {
    let mut table = make_table("multi_sorted");
    table.insert(Row::new(3, "Charlie", "c@gmail.com")).unwrap();
    table.insert(Row::new(1, "Alice", "a@gmail.com")).unwrap();
    table.insert(Row::new(2, "Bob", "b@gmail.com")).unwrap();

    let rows = table.all_rows();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].id, 1);
    assert_eq!(rows[1].id, 2);
    assert_eq!(rows[2].id, 3);
    cleanup("multi_sorted");
}

#[test]
fn test_get_nonexistent_returns_none() {
    let mut table = make_table("get_nonexistent");
    assert!(table.get(99).is_none());
    cleanup("get_nonexistent");
}

#[test]
fn test_empty_table_has_no_rows() {
    let mut table = make_table("empty");
    assert!(table.all_rows().is_empty());
    assert_eq!(table.count(), 0);
    cleanup("empty");
}

#[test]
fn test_count_after_inserts() {
    let mut table = make_table("count");
    table.insert(Row::new(1, "Saurabh", "s@gmail.com")).unwrap();
    table.insert(Row::new(2, "Alice", "a@gmail.com")).unwrap();
    assert_eq!(table.count(), 2);
    cleanup("count");
}
