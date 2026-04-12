use rust_db_engine::page::{Page, PAGE_SIZE, HEADER_SIZE, SLOT_SIZE};
use rust_db_engine::row::Row;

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
    // Total - header = 4096 - 16 = 4080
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
fn test_insert_row_returns_slot_index() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    let slot = page.insert_row(&row.to_bytes());
    assert_eq!(slot, Some(0));
}

#[test]
fn test_insert_multiple_rows_increments_slot() {
    let mut page = Page::new(0);
    let r1 = Row::new(1, "Saurabh", "s@gmail.com");
    let r2 = Row::new(2, "Alice", "a@gmail.com");
    let s1 = page.insert_row(&r1.to_bytes());
    let s2 = page.insert_row(&r2.to_bytes());
    assert_eq!(s1, Some(0));
    assert_eq!(s2, Some(1));
}

#[test]
fn test_read_row_after_insert() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    let bytes = row.to_bytes();
    page.insert_row(&bytes);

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
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    page.insert_row(&row.to_bytes());
    assert_eq!(page.num_slots(), 1);
}

#[test]
fn test_free_offset_decreases_after_insert() {
    let mut page = Page::new(0);
    let before = page.free_offset();
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    let row_bytes = row.to_bytes();
    let row_len = row_bytes.len() as u16;
    page.insert_row(&row_bytes);
    assert_eq!(page.free_offset(), before - row_len);
}

// ─── Delete ───────────────────────────────────────────────────────────────────

#[test]
fn test_delete_row_returns_true() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    page.insert_row(&row.to_bytes());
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
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    page.insert_row(&row.to_bytes());
    page.delete_row(0);
    assert!(page.read_row(0).is_none());
}

#[test]
fn test_num_slots_unchanged_after_delete() {
    let mut page = Page::new(0);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    page.insert_row(&row.to_bytes());
    page.delete_row(0);
    // slot count stays same — slot is just marked dead
    assert_eq!(page.num_slots(), 1);
}

// ─── From Bytes ───────────────────────────────────────────────────────────────

#[test]
fn test_from_bytes_roundtrip() {
    let mut original = Page::new(7);
    let row = Row::new(1, "Saurabh", "s@gmail.com");
    original.insert_row(&row.to_bytes());

    // Simulate disk write + read
    let restored = Page::from_bytes(&original.data);
    assert_eq!(restored.page_id(), 7);
    assert_eq!(restored.num_slots(), 1);

    let read_bytes = restored.read_row(0).unwrap();
    let restored_row = Row::from_bytes(read_bytes).unwrap();
    assert_eq!(restored_row.id, 1);
    assert_eq!(restored_row.name, "Saurabh");
}
