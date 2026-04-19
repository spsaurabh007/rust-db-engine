use rust_db_engine::common::types::{Row, Table};
use rust_db_engine::storage::buffer_pool::BufferPool;
use rust_db_engine::storage::disk_manager::DiskManager;
use std::fs;

fn make_table(name: &str) -> Table {
    let path = format!("/tmp/rustdb_mp_{}.db", name);
    let _ = fs::remove_file(&path);
    Table {
        pool: BufferPool::with_disk(DiskManager::with_file(&path)),
        current_page_id: None,
    }
}

fn cleanup(name: &str) {
    let _ = fs::remove_file(format!("/tmp/rustdb_mp_{}.db", name));
}

#[test]
fn test_insert_many_rows_all_retrievable() {
    let mut table = make_table("many_rows");

    for i in 1..=50 {
        let name = format!("user{}", i);
        let email = format!("user{}@gmail.com", i);
        table.insert(Row::new(i, &name, &email)).unwrap();
    }

    assert_eq!(table.count(), 50);

    for i in 1..=50 {
        let row = table.get(i).unwrap();
        assert_eq!(row.id, i);
        assert_eq!(row.name, format!("user{}", i));
    }

    cleanup("many_rows");
}

#[test]
fn test_all_rows_sorted_across_pages() {
    let mut table = make_table("sorted_pages");

    // Insert out of order
    for i in [10u32, 3, 7, 1, 5, 9, 2, 8, 4, 6] {
        let name = format!("user{}", i);
        let email = format!("u{}@gmail.com", i);
        table.insert(Row::new(i, &name, &email)).unwrap();
    }

    let rows = table.all_rows();
    assert_eq!(rows.len(), 10);

    // Should be sorted by id
    for i in 0..rows.len() - 1 {
        assert!(rows[i].id < rows[i + 1].id);
    }

    cleanup("sorted_pages");
}

#[test]
fn test_delete_across_pages() {
    let mut table = make_table("delete_pages");

    for i in 1..=20 {
        let name = format!("user{}", i);
        let email = format!("u{}@gmail.com", i);
        table.insert(Row::new(i, &name, &email)).unwrap();
    }

    // Delete every other row
    for i in (1..=20).step_by(2) {
        assert!(table.delete(i));
    }

    assert_eq!(table.count(), 10);

    // Even rows should still exist
    for i in (2..=20).step_by(2) {
        assert!(table.get(i).is_some());
    }

    // Odd rows should be gone
    for i in (1..=20).step_by(2) {
        assert!(table.get(i).is_none());
    }

    cleanup("delete_pages");
}
