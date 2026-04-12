use crate::buffer_pool::BufferPool;
use crate::row::Row;

/// RowId uniquely identifies a row across pages
#[derive(Debug, Clone, Copy)]
pub struct RowId {
    pub page_id: u32,
    pub slot_index: u16,
}

pub struct Table {
    pub pool: BufferPool,
    pub current_page_id: Option<u32>, // page we are currently inserting into
}

impl Table {
    pub fn new() -> Self {
        let pool = BufferPool::new();
        Table {
            pool,
            current_page_id: None,
        }
    }

    /// Insert a row — finds a page with space or allocates a new one
    pub fn insert(&mut self, row: Row) -> Option<RowId> {
        let row_bytes = row.to_bytes();

        // Use current page if it has space, otherwise allocate new one
        let page_id = self.get_or_create_page(row_bytes.len());

        let page = self.pool.get_page_mut(page_id)?;
        let slot_index = page.insert_row(&row_bytes)?;

        Some(RowId { page_id, slot_index })
    }

    /// Scan all pages and return all rows
    pub fn all_rows(&mut self) -> Vec<Row> {
        let num_pages = self.pool.num_pages();
        let mut rows = Vec::new();

        for page_id in 0..num_pages {
            let num_slots = {
                if let Some(page) = self.pool.get_page(page_id) {
                    page.num_slots()
                } else {
                    continue;
                }
            };

            for slot in 0..num_slots {
                // Read row bytes from page
                let row_bytes: Option<Vec<u8>> = self
                    .pool
                    .get_page(page_id)
                    .and_then(|p| p.read_row(slot))
                    .map(|b| b.to_vec());

                if let Some(bytes) = row_bytes {
                    if let Some(row) = Row::from_bytes(&bytes) {
                        rows.push(row);
                    }
                }
            }
        }

        rows.sort_by_key(|r| r.id);
        rows
    }

    /// Find a row by id — full table scan (Phase 3 will use B-Tree index)
    pub fn get(&mut self, id: u32) -> Option<Row> {
        let num_pages = self.pool.num_pages();

        for page_id in 0..num_pages {
            let num_slots = self
                .pool
                .get_page(page_id)
                .map(|p| p.num_slots())
                .unwrap_or(0);

            for slot in 0..num_slots {
                let row_bytes: Option<Vec<u8>> = self
                    .pool
                    .get_page(page_id)
                    .and_then(|p| p.read_row(slot))
                    .map(|b| b.to_vec());

                if let Some(bytes) = row_bytes {
                    if let Some(row) = Row::from_bytes(&bytes) {
                        if row.id == id {
                            return Some(row);
                        }
                    }
                }
            }
        }
        None
    }

    /// Delete a row by id — marks its slot as deleted
    pub fn delete(&mut self, id: u32) -> bool {
        let num_pages = self.pool.num_pages();

        for page_id in 0..num_pages {
            let num_slots = self
                .pool
                .get_page(page_id)
                .map(|p| p.num_slots())
                .unwrap_or(0);

            for slot in 0..num_slots {
                let found: bool = self
                    .pool
                    .get_page(page_id)
                    .and_then(|p| p.read_row(slot))
                    .and_then(|b| Row::from_bytes(b))
                    .map(|r| r.id == id)
                    .unwrap_or(false);

                if found {
                    if let Some(page) = self.pool.get_page_mut(page_id) {
                        page.delete_row(slot);
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn count(&mut self) -> usize {
        self.all_rows().len()
    }

    /// Flush all dirty pages to disk
    pub fn flush(&mut self) {
        self.pool.flush_all();
    }

    /// Find a page with enough space or create a new one
    fn get_or_create_page(&mut self, row_size: usize) -> u32 {
        // Try current page first
        if let Some(pid) = self.current_page_id {
            if self.pool.get_page(pid).map(|p| p.can_fit(row_size)).unwrap_or(false) {
                return pid;
            }
        }

        // Scan existing pages for one with space
        for page_id in 0..self.pool.num_pages() {
            if self.pool.get_page(page_id).map(|p| p.can_fit(row_size)).unwrap_or(false) {
                self.current_page_id = Some(page_id);
                return page_id;
            }
        }

        // No space anywhere — allocate new page
        let new_id = self.pool.new_page();
        self.current_page_id = Some(new_id);
        new_id
    }
}