use std::collections::HashMap;
use crate::storage::buffer_pool::BufferPool;
use crate::common::error::{DbError, DbResult};
use crate::common::config::PAGE_SIZE;

// ─── Row ──────────────────────────────────────────────────────────────────────

/// A single row — hardcoded schema for Phase 2
/// Phase 4 will replace this with a dynamic ColumnValue-based row
#[derive(Debug)]
pub struct Row {
    pub id: u32,
    pub name: String,
    pub email: String,
}

impl Row {
    pub fn new(id: u32, name: &str, email: &str) -> Self {
        Row {
            id,
            name: name.to_string(),
            email: email.to_string(),
        }
    }

    /// Phase 1 — text serialization (kept for tests)
    pub fn serialize(&self) -> String {
        format!("{}|{}|{}\n", self.id, self.name, self.email)
    }

    /// Phase 1 — text deserialization (kept for tests)
    pub fn deserialize(line: &str) -> Option<Row> {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 3 {
            return None;
        }
        let id = parts[0].parse::<u32>().ok()?;
        Some(Row::new(id, parts[1], parts[2]))
    }

    /// Phase 2 — binary serialization
    /// Format: [id: 4 bytes][name_len: 2 bytes][name bytes][email_len: 2 bytes][email bytes]
    pub fn to_bytes(&self) -> Vec<u8> {
        let name_bytes = self.name.as_bytes();
        let email_bytes = self.email.as_bytes();

        let mut buf = Vec::new();
        buf.extend_from_slice(&self.id.to_le_bytes());
        buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(name_bytes);
        buf.extend_from_slice(&(email_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(email_bytes);
        buf
    }

    /// Phase 2 — binary deserialization
    pub fn from_bytes(bytes: &[u8]) -> Option<Row> {
        if bytes.len() < 8 {
            return None;
        }
        let mut pos = 0;

        let id = u32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?);
        pos += 4;

        let name_len = u16::from_le_bytes(bytes[pos..pos + 2].try_into().ok()?) as usize;
        pos += 2;
        if pos + name_len > bytes.len() { return None; }
        let name = String::from_utf8(bytes[pos..pos + name_len].to_vec()).ok()?;
        pos += name_len;

        let email_len = u16::from_le_bytes(bytes[pos..pos + 2].try_into().ok()?) as usize;
        pos += 2;
        if pos + email_len > bytes.len() { return None; }
        let email = String::from_utf8(bytes[pos..pos + email_len].to_vec()).ok()?;

        Some(Row::new(id, &name, &email))
    }

    /// Byte size of this row when serialized
    pub fn byte_size(&self) -> usize {
        4 + 2 + self.name.len() + 2 + self.email.len()
    }
}

// ─── RowId ────────────────────────────────────────────────────────────────────

/// Uniquely identifies a row across pages
#[derive(Debug, Clone, Copy)]
pub struct RowId {
    pub page_id: u32,
    pub slot_index: u16,
}

// ─── Table ────────────────────────────────────────────────────────────────────

/// Table coordinates the buffer pool and page operations
pub struct Table {
    pub pool: BufferPool,
    pub current_page_id: Option<u32>,
}

impl Table {
    pub fn new() -> Self {
        Table {
            pool: BufferPool::new(),
            current_page_id: None,
        }
    }

    /// Insert a row — finds a page with space or allocates a new one
    pub fn insert(&mut self, row: Row) -> DbResult<RowId> {
        let row_size = row.byte_size();

        // Guard — reject rows too large for any page
        let max_row_size = PAGE_SIZE - crate::common::config::HEADER_SIZE - crate::common::config::SLOT_SIZE;
        if row_size > max_row_size {
            return Err(DbError::RowTooLarge(row_size));
        }

        let row_bytes = row.to_bytes();
        let page_id = self.get_or_create_page(row_size);

        let page = self.pool.get_page_mut(page_id)
            .ok_or(DbError::Internal("Could not get page".to_string()))?;

        let slot_index = page.insert_row(&row_bytes)
            .ok_or(DbError::PageFull)?;

        Ok(RowId { page_id, slot_index })
    }

    /// Full table scan — returns all live rows sorted by id
    /// Phase 3 will replace this with B-Tree lookup
    pub fn all_rows(&mut self) -> Vec<Row> {
        let num_pages = self.pool.num_pages();
        let mut rows = Vec::new();

        for page_id in 0..num_pages {
            let num_slots = self.pool
                .get_page(page_id)
                .map(|p| p.num_slots())
                .unwrap_or(0);

            for slot in 0..num_slots {
                let row_bytes: Option<Vec<u8>> = self.pool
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

    /// Find a row by id — full table scan (Phase 3 will use B-Tree)
    pub fn get(&mut self, id: u32) -> Option<Row> {
        let num_pages = self.pool.num_pages();

        for page_id in 0..num_pages {
            let num_slots = self.pool
                .get_page(page_id)
                .map(|p| p.num_slots())
                .unwrap_or(0);

            for slot in 0..num_slots {
                let row_bytes: Option<Vec<u8>> = self.pool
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
            let num_slots = self.pool
                .get_page(page_id)
                .map(|p| p.num_slots())
                .unwrap_or(0);

            for slot in 0..num_slots {
                let found = self.pool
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

    /// Find a page with enough space or allocate a new one
    fn get_or_create_page(&mut self, row_size: usize) -> u32 {
        if let Some(pid) = self.current_page_id {
            if self.pool.get_page(pid).map(|p| p.can_fit(row_size)).unwrap_or(false) {
                return pid;
            }
        }

        for page_id in 0..self.pool.num_pages() {
            if self.pool.get_page(page_id).map(|p| p.can_fit(row_size)).unwrap_or(false) {
                self.current_page_id = Some(page_id);
                return page_id;
            }
        }

        let new_id = self.pool.new_page();
        self.current_page_id = Some(new_id);
        new_id
    }
}
