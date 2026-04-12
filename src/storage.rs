use std::io;
use crate::table::Table;

/// Flush all dirty pages from buffer pool to disk
pub fn save(table: &mut Table) -> io::Result<()> {
    table.flush();
    Ok(())
}

/// In Phase 2, loading happens automatically inside BufferPool
/// when pages are first accessed — nothing to do here explicitly
pub fn load(_table: &mut Table) -> io::Result<()> {
    Ok(())
}