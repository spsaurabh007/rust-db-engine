use crate::common::config::{PAGE_SIZE, HEADER_SIZE, SLOT_SIZE};

/// A Page is a fixed 4096 byte block — the unit of storage
/// Layout:
///   [header 16 bytes][slot array grows ↓][free space][row data grows ↑]
pub struct Page {
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    /// Create a brand new empty page
    pub fn new(page_id: u32) -> Self {
        let mut page = Page {
            data: [0u8; PAGE_SIZE],
        };
        page.set_page_id(page_id);
        page.set_num_slots(0);
        page.set_free_offset(PAGE_SIZE as u16);
        page
    }

    /// Restore a page from raw bytes read from disk
    pub fn from_bytes(bytes: &[u8; PAGE_SIZE]) -> Self {
        Page { data: *bytes }
    }

    // ─── Header Getters / Setters ─────────────────────────────────────────

    pub fn page_id(&self) -> u32 {
        u32::from_le_bytes(self.data[0..4].try_into().unwrap())
    }

    fn set_page_id(&mut self, id: u32) {
        self.data[0..4].copy_from_slice(&id.to_le_bytes());
    }

    pub fn num_slots(&self) -> u16 {
        u16::from_le_bytes(self.data[4..6].try_into().unwrap())
    }

    fn set_num_slots(&mut self, n: u16) {
        self.data[4..6].copy_from_slice(&n.to_le_bytes());
    }

    pub fn free_offset(&self) -> u16 {
        u16::from_le_bytes(self.data[6..8].try_into().unwrap())
    }

    fn set_free_offset(&mut self, offset: u16) {
        self.data[6..8].copy_from_slice(&offset.to_le_bytes());
    }

    // ─── Slot Directory ───────────────────────────────────────────────────

    /// Byte position of slot N inside the page
    fn slot_position(slot_index: u16) -> usize {
        HEADER_SIZE + (slot_index as usize * SLOT_SIZE)
    }

    /// Read slot N → (data_offset, data_length)
    pub fn read_slot(&self, slot_index: u16) -> (u16, u16) {
        let pos = Self::slot_position(slot_index);
        let offset = u16::from_le_bytes(self.data[pos..pos + 2].try_into().unwrap());
        let length = u16::from_le_bytes(self.data[pos + 2..pos + 4].try_into().unwrap());
        (offset, length)
    }

    /// Write slot N with (data_offset, data_length)
    fn write_slot(&mut self, slot_index: u16, data_offset: u16, data_length: u16) {
        let pos = Self::slot_position(slot_index);
        self.data[pos..pos + 2].copy_from_slice(&data_offset.to_le_bytes());
        self.data[pos + 2..pos + 4].copy_from_slice(&data_length.to_le_bytes());
    }

    // ─── Free Space ───────────────────────────────────────────────────────

    /// How many bytes of free space remain?
    pub fn free_space(&self) -> usize {
        let slot_area_end = HEADER_SIZE + (self.num_slots() as usize * SLOT_SIZE);
        let data_area_start = self.free_offset() as usize;
        if data_area_start > slot_area_end {
            data_area_start - slot_area_end
        } else {
            0
        }
    }

    /// Can this page fit `size` bytes + one new slot?
    pub fn can_fit(&self, size: usize) -> bool {
        self.free_space() >= size + SLOT_SIZE
    }

    // ─── Row Insert / Read / Delete ───────────────────────────────────────

    /// Insert raw row bytes — returns slot index or None if page is full
    pub fn insert_row(&mut self, row_bytes: &[u8]) -> Option<u16> {
        let length = row_bytes.len();
        if !self.can_fit(length) {
            return None;
        }

        let new_offset = self.free_offset() as usize - length;
        self.data[new_offset..new_offset + length].copy_from_slice(row_bytes);

        let slot_index = self.num_slots();
        self.write_slot(slot_index, new_offset as u16, length as u16);
        self.set_free_offset(new_offset as u16);
        self.set_num_slots(slot_index + 1);

        Some(slot_index)
    }

    /// Read raw bytes for slot N — returns None if deleted or out of range
    pub fn read_row(&self, slot_index: u16) -> Option<&[u8]> {
        if slot_index >= self.num_slots() {
            return None;
        }
        let (offset, length) = self.read_slot(slot_index);
        if length == 0 {
            return None; // deleted slot
        }
        Some(&self.data[offset as usize..offset as usize + length as usize])
    }

    /// Mark a slot as deleted (set length to 0)
    /// Space is not reclaimed until VACUUM (Phase 3+)
    pub fn delete_row(&mut self, slot_index: u16) -> bool {
        if slot_index >= self.num_slots() {
            return false;
        }
        let pos = Self::slot_position(slot_index);
        self.data[pos + 2..pos + 4].copy_from_slice(&0u16.to_le_bytes());
        true
    }
}
