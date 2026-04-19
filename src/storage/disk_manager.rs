use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use crate::common::config::{PAGE_SIZE, DB_FILE};
use crate::common::error::DbResult;

/// DiskManager handles all raw file I/O
/// Only this module touches the actual data.db file
/// Like Oracle's OS layer — abstracts physical disk access
pub struct DiskManager {
    pub db_file: String,
}

impl DiskManager {
    pub fn new() -> Self {
        DiskManager {
            db_file: DB_FILE.to_string(),
        }
    }

    pub fn with_file(path: &str) -> Self {
        DiskManager {
            db_file: path.to_string(),
        }
    }

    /// Read a single page from disk into buf
    pub fn read_page(&self, page_id: u32, buf: &mut [u8; PAGE_SIZE]) -> DbResult<()> {
        let mut file = File::open(&self.db_file)?;
        let offset = page_id as u64 * PAGE_SIZE as u64;
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(buf)?;
        Ok(())
    }

    /// Write a single page to disk at the correct offset
    pub fn write_page(&self, page_id: u32, data: &[u8; PAGE_SIZE]) -> DbResult<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .open(&self.db_file)?;
        let offset = page_id as u64 * PAGE_SIZE as u64;
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(data)?;
        Ok(())
    }

    /// How many pages currently exist on disk?
    pub fn page_count(&self) -> u32 {
        if let Ok(meta) = std::fs::metadata(&self.db_file) {
            (meta.len() / PAGE_SIZE as u64) as u32
        } else {
            0
        }
    }
}
