use rust_db_engine::storage::page::Page;
use rust_db_engine::common::config::{PAGE_SIZE, HEADER_SIZE};
use rust_db_engine::common::types::Row;

// ─── Page Creation ────────────────────────────────────────────────────────────

#[test]
fn test_new_page_id() {
    let page = Page::new(5);
    assert_eq!(page.page_id(), 5);
}

#[test]
fn test_new_page_num_slots_zero() {
    let page = Page::new(0);
    assert_eq!(page.num_slots(), 0);
}

#[test]
fn test_new_page_free_offset_is_page_size() {
    let page = Page::new(0);
    assert_eq!(page.free_offset(), PAGE_SIZE as u16);
}

#[test]
fn test_new_page_is_4096_bytes() {
    let page = Page::new(0);
    assert_eq!(page.data.len(), PAGE_SIZE);
}

// ─── Free Space ───────────────────────────────────────────────────────────────

#[test]
fn test_fresh_page_free_space() {
    let page = Page::new(0);
    assert_eq!(page.free_space(), PAGE_SIZE - HEADER_SIZE);
}

#[test]
fn test_can_fit_small_row() {
    let page = Page::new(0);
    assert!(page.can_fit(100));
}

#[test]
fn test_cannot_fit_row_larger_than_page() {
    let page = Page::new(0);
    assert!(!page.can_fit(PAGE_SIZE));
}

// ─── Insert and Read ──────────────────────────────────────────────────────────

#[test]
fn test_insert_row_returns_slot_zero() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    let slot = page.insert_row(&row.to_bytes());
    assert_eq!(slot, Some(0));
}

#[test]
fn test_insert_multiple_rows_increments_slot() {
    let mut page = Page::new(0);
    let s1 = page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    let s2 = page.insert_row(&Row::new(2, "Alice", "a@gmail.com").to_bytes());
    assert_eq!(s1, Some(0));
    assert_eq!(s2, Some(1));
}

#[test]
fn test_read_row_after_insert() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    page.insert_row(&row.to_bytes());
    let read_bytes = page.read_row(0).unwrap();
    let restored = Row::from_bytes(read_bytes).unwrap();
    assert_eq!(restored.id, 1);
    assert_eq!(restored.name, "Saurabh");
}

#[test]
fn test_read_row_invalid_slot_returns_none() {
    let page = Page::new(0);
    assert!(page.read_row(99).is_none());
}

#[test]
fn test_num_slots_increases_after_insert() {
    let mut page = Page::new(0);
    assert_eq!(page.num_slots(), 0);
    page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    assert_eq!(page.num_slots(), 1);
}

#[test]
fn test_free_offset_decreases_after_insert() {
    let mut page = Page::new(0);
    let before = page.free_offset();
    let row_bytes = Row::new(1, "Saurabh", "s@gmail.com").to_bytes();
    let row_len = row_bytes.len() as u16;
    page.insert_row(&row_bytes);
    assert_eq!(page.free_offset(), before - row_len);
}

// ─── Delete ───────────────────────────────────────────────────────────────────

#[test]
fn test_delete_row_returns_true() {
    let mut page = Page::new(0);
    page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    assert!(page.delete_row(0));
}

#[test]
fn test_delete_nonexistent_slot_returns_false() {
    let mut page = Page::new(0);
    assert!(!page.delete_row(99));
}

#[test]
fn test_read_deleted_row_returns_none() {
    let mut page = Page::new(0);
    page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    page.delete_row(0);
    assert!(page.read_row(0).is_none());
}

#[test]
fn test_num_slots_unchanged_after_delete() {
    let mut page = Page::new(0);
    page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    page.delete_row(0);
    assert_eq!(page.num_slots(), 1); // slot stays, just marked dead
}

#[test]
fn test_other_rows_intact_after_delete() {
    let mut page = Page::new(0);
    page.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    page.insert_row(&Row::new(2, "Alice", "a@gmail.com").to_bytes());
    page.delete_row(0);
    assert!(page.read_row(0).is_none());
    let row2 = Row::from_bytes(page.read_row(1).unwrap()).unwrap();
    assert_eq!(row2.id, 2);
}

// ─── From Bytes Roundtrip ─────────────────────────────────────────────────────

#[test]
fn test_from_bytes_roundtrip() {
    let mut original = Page::new(7);
    original.insert_row(&Row::new(1, "Saurabh", "s@gmail.com").to_bytes());
    let restored = Page::from_bytes(&original.data);
    assert_eq!(restored.page_id(), 7);
    assert_eq!(restored.num_slots(), 1);
    let row = Row::from_bytes(restored.read_row(0).unwrap()).unwrap();
    assert_eq!(row.name, "Saurabh");
}
