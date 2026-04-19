/// Size of each page in bytes — 4KB, same as SQLite default
pub const PAGE_SIZE: usize = 4096;

/// Header size at the start of every page (bytes)
/// [page_id: u32][num_slots: u16][free_offset: u16][padding: 8 bytes]
pub const HEADER_SIZE: usize = 16;

/// Each slot in the slot directory = 4 bytes
/// [data_offset: u16][data_length: u16]
pub const SLOT_SIZE: usize = 4;

/// Number of frames in the Buffer Pool
pub const POOL_SIZE: usize = 8;

/// Default database file name
pub const DB_FILE: &str = "data.db";
