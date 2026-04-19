pub mod buffer_pool;
pub mod disk_manager;
pub mod page;

use crate::common::error::DbResult;
use crate::common::types::Table;

/// Flush all dirty pages from buffer pool to disk
pub fn save(table: &mut Table) -> DbResult<()> {
    table.flush();
    Ok(())
}

/// In Phase 2, loading is lazy — BufferPool loads pages on demand
pub fn load(_table: &mut Table) -> DbResult<()> {
    Ok(())
}
