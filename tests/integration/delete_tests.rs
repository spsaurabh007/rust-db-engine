use rust_db_engine::common::types::{Row, Table};
use rust_db_engine::storage::buffer_pool::BufferPool;
use rust_db_engine::storage::disk_manager::DiskManager;
use std::fs;

fn make_table(name: &str) -> Table {
    let path = format!("/tmp/rustdb_del_{}.db", name);
    let _ = fs::remove_file(&path);
    Table {
        pool: BufferPool::with_disk(DiskManager::with_file(&path)),
        current_page_id: None,
    }
}

fn cleanup(name: &str) {
    let _ = fs::remove_file(format!("/tmp/rustdb_del_{}.db", name));
}

#[test]
fn test_delete_existing_row() {
    let mut table = make_table("delete_existing");
    table.insert(Row::new(1, "Saurabh", "s@gmail.com")).unwrap();
    assert!(table.delete(1));
    assert!(table.get(1).is_none());
    cleanup("delete_existing");
}

#[test]
fn test_delete_nonexistent_returns_false() {
    let mut table = make_table("delete_nonexistent");
    assert!(!table.delete(999));
    cleanup("delete_nonexistent");
}

#[test]
fn test_delete_leaves_other_rows_intact() {
    let mut table = make_table("delete_others");
    table.insert(Row::new(1, "Saurabh", "s@gmail.com")).unwrap();
    table.insert(Row::new(2, "Alice", "a@gmail.com")).unwrap();
    table.delete(1);

    assert!(table.get(1).is_none());
    assert!(table.get(2).is_some());
    assert_eq!(table.count(), 1);
    cleanup("delete_others");
}

#[test]
fn test_count_decreases_after_delete() {
    let mut table = make_table("count_delete");
    table.insert(Row::new(1, "Saurabh", "s@gmail.com")).unwrap();
    table.insert(Row::new(2, "Alice", "a@gmail.com")).unwrap();
    assert_eq!(table.count(), 2);
    table.delete(1);
    assert_eq!(table.count(), 1);
    cleanup("count_delete");
}

#[test]
fn test_delete_all_rows() {
    let mut table = make_table("delete_all");
    table.insert(Row::new(1, "Saurabh", "s@gmail.com")).unwrap();
    table.insert(Row::new(2, "Alice", "a@gmail.com")).unwrap();
    table.delete(1);
    table.delete(2);
    assert_eq!(table.count(), 0);
    assert!(table.all_rows().is_empty());
    cleanup("delete_all");
}
