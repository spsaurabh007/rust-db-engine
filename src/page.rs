///sample page structure
///
///┌─────────────────────────────────────────┐  ← byte 0
///│  HEADER (16 bytes)                      │
///├─────────────────────────────────────────┤  ← byte 16
///│  Slot 0: (offset=4070, length=26)       │  slot array
///│  Slot 1: (offset=4040, length=30)       │  grows DOWN ↓
///│  Slot 2: ...                            │
///├─────────────────────────────────────────┤
///│                                         │
///│           FREE SPACE                    │  ← free_offset points here
///│                                         │
///├─────────────────────────────────────────┤
///│  Row 1 bytes                            │  row data
///│  Row 0 bytes                            │  grows UP ↑
///└─────────────────────────────────────────┘  ← byte 4095
/// data_offset => byte position inside the page where this row's bytes start
/// data_length => how many bytes this row occupies

///Constant page size as 4KB statndard page size used in postgreSQL or SQLite
pub const PAGE_SIZE: usize = 4096;

///Header size as 16 bytes at start of every page. Header contains:
///[page_id: u32][num_slots: u16][free_offset: u16][padding: 8 bytes]
pub const HEADER_SIZE: usize = 16;

///A slot is a 4 byte directory entry that records where a specific row lives inside the page:
/// Each slot in the slot directory = 4 bytes
/// [data_offset: u16][data_length: u16]
pub const SLOT_SIZE: usize = 4;

/// A Page is a fixed 4096 byte block — the unit of storage
/// Layout: [header 16 bytes][slot array grows ↓][free space][row data grows ↑]
/// fixed size array
/// u8   = unsigned 8-bit integer = one byte = value 0 to 255
pub struct Page {
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    ///creating new page
    pub fn new(page_id: u32) -> Self {
        let mut page = Page {
            data: [0u8; PAGE_SIZE],
        };

        page.set_page_id(page_id);
        page.set_num_slots(0);
        //free offset on new page start from bottom of the page
        page.set_free_offset(PAGE_SIZE as u16);

        page
    }

    /// Create a page from raw bytes read from disk
    pub fn from_bytes(bytes: &[u8; PAGE_SIZE]) -> Self {
        Page { data: *bytes }
    }

    // ─── Header Getters / Setters ─────────────────────────────────────────

    ///get page id
    pub fn page_id(&self) -> u32 {
        u32::from_le_bytes(self.data[0..4].try_into().unwrap())
    }

    ///sets page_id to first 4 bytes refer top for page structure
    ///converts it to a byte array in little-endian order
    pub fn set_page_id(&mut self, id: u32) {
        self.data[0..4].copy_from_slice(&id.to_le_bytes());
    }
    ///get number slots
    pub fn num_slots(&self) -> u16 {
        u16::from_le_bytes(self.data[4..6].try_into().unwrap())
    }

    ///set number slots from self
    pub fn set_num_slots(&mut self, n: u16) {
        self.data[4..6].copy_from_slice(&n.to_le_bytes());
    }

    ///get free_offset
    pub fn free_offset(&self) -> u16 {
        u16::from_le_bytes(self.data[6..8].try_into().unwrap())
    }

    pub fn set_free_offset(&mut self, offset: u16) {
        self.data[6..8].copy_from_slice(&offset.to_le_bytes());
    }

    // ─── Slot Directory ───────────────────────────────────────────────────

    /// Get the byte offset where slot N stored in header area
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
    pub fn write_slot(&mut self, slot_index: u16, data_offset: u16, data_length: u16) {
        let pos = Self::slot_position(slot_index);
        self.data[pos..pos + 2].copy_from_slice(&data_offset.to_le_bytes());
        self.data[pos + 2..pos + 4].copy_from_slice(&data_length.to_le_bytes());
    }

    // free space check

    ///how many bytes of free space is remaning in this page?
    pub fn free_space(&self) -> usize {
        let slot_area_end = HEADER_SIZE + (self.num_slots() as usize * SLOT_SIZE);
        let data_area_start = self.free_offset() as usize;
        if data_area_start > slot_area_end {
            data_area_start - slot_area_end
        } else {
            0
        }
    }

    ///can we fit 'size' bytes in remaning area with one extra slot is this page?
    pub fn can_fit(&self, size: usize) -> bool {
        self.free_space() >= size + SLOT_SIZE
    }

    //row insert and read

    ///insert raw bytes into this page
    /// returns slot index assignes to this row or none if page is full
    pub fn insert_row(&mut self, row_bytes: &[u8]) -> Option<u16> {
        let length = row_bytes.len();

        if !self.can_fit(length) {
            return None;
        }
        // Row data grows from end of page upward
        let new_offset = self.free_offset() as usize - length;
        self.data[new_offset..new_offset + length].copy_from_slice(row_bytes);

        //record the slot
        let slot_index = self.num_slots();
        self.write_slot(slot_index, new_offset as u16, length as u16);

        //update header
        self.set_free_offset(new_offset as u16);
        self.set_num_slots(slot_index + 1);

        Some(slot_index)
    }

    ///read raw bytes for the row at slot index
    pub fn read_row(&self, slot_index: u16) -> Option<&[u8]> {
        if slot_index >= self.num_slots() {
            return None;
        }

        let (offset, length) = self.read_slot(slot_index);
        if length == 0 {
            return None;
        }

        Some(&self.data[offset as usize..offset as usize + length as usize])
    }

    ///mark a slot as deleted
    pub fn delete_row(&mut self, slot_index: u16) -> bool {
        if slot_index >= self.num_slots() {
            return false;
        }
        let pos = Self::slot_position(slot_index);
        //set length to. 0 to mark as deleted
        self.data[pos + 2..pos + 4].copy_from_slice(&0u16.to_le_bytes());
        true
    }
}
