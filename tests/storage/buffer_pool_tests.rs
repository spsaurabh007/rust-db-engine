use rust_db_engine::storage::buffer_pool::BufferPool;
use rust_db_engine::storage::disk_manager::DiskManager;
use rust_db_engine::common::types::Row;
use std::fs;

fn temp_disk(name: &str) -> DiskManager {
    let path = format!("/tmp/rustdb_bp_test_{}.db", name);
    let _ = fs::remove_file(&path);
    DiskManager::with_file(&path)
}

fn cleanup(name: &str) {
    let _ = fs::remove_file(format!("/tmp/rustdb_bp_test_{}.db", name));
}

#[test]
fn test_new_pool_has_zero_pages() {
    let pool = BufferPool::with_disk(temp_disk("zero_pages"));
    assert_eq!(pool.num_pages(), 0);
    cleanup("zero_pages");
}

#[test]
fn test_new_page_increments_count() {
    let mut pool = BufferPool::with_disk(temp_disk("increment"));
    pool.new_page();
    assert_eq!(pool.num_pages(), 1);
    pool.new_page();
    assert_eq!(pool.num_pages(), 2);
    cleanup("increment");
}

#[test]
fn test_get_page_after_new_page() {
    let mut pool = BufferPool::with_disk(temp_disk("get_page"));
    let page_id = pool.new_page();
    assert!(pool.get_page(page_id).is_some());
    cleanup("get_page");
}

#[test]
fn test_insert_row_into_page() {
    let mut pool = BufferPool::with_disk(temp_disk("insert_row"));
    let page_id = pool.new_page();
    let row_bytes = Row::new(1, "Saurabh", "s@gmail.com").to_bytes();

    let slot = pool.get_page_mut(page_id)
        .unwrap()
        .insert_row(&row_bytes);
    assert_eq!(slot, Some(0));
    cleanup("insert_row");
}

#[test]
fn test_flush_and_reload() {
    let disk = temp_disk("flush_reload");
    let path = disk.db_file.clone();

    // Insert and flush
    {
        let mut pool = BufferPool::with_disk(DiskManager::with_file(&path));
        let page_id = pool.new_page();
        let row_bytes = Row::new(1, "Saurabh", "s@gmail.com").to_bytes();
        pool.get_page_mut(page_id).unwrap().insert_row(&row_bytes);
        pool.flush_all();
    }

    // Reload from disk
    {
        let mut pool = BufferPool::with_disk(DiskManager::with_file(&path));
        assert_eq!(pool.num_pages(), 1);
        let page = pool.get_page(0).unwrap();
        let row = rust_db_engine::common::types::Row::from_bytes(
            page.read_row(0).unwrap()
        ).unwrap();
        assert_eq!(row.id, 1);
        assert_eq!(row.name, "Saurabh");
    }

    let _ = fs::remove_file(&path);
}
