use std::fmt;
use std::io;

/// Unified RustDB error type
/// All modules return this instead of scattered io::Error or String errors
#[derive(Debug)]
pub enum DbError {
    /// Disk I/O failure
    Io(io::Error),
    /// Row or page not found
    NotFound(String),
    /// Duplicate primary key
    DuplicateKey(u32),
    /// Row too large to fit in a page
    RowTooLarge(usize),
    /// Page is full
    PageFull,
    /// Corrupt data — failed to deserialize
    CorruptData(String),
    /// Generic internal error
    Internal(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Io(e) => write!(f, "I/O error: {}", e),
            DbError::NotFound(msg) => write!(f, "Not found: {}", msg),
            DbError::DuplicateKey(id) => write!(f, "Duplicate key: id={}", id),
            DbError::RowTooLarge(size) => write!(f, "Row too large: {} bytes", size),
            DbError::PageFull => write!(f, "Page is full"),
            DbError::CorruptData(msg) => write!(f, "Corrupt data: {}", msg),
            DbError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl From<io::Error> for DbError {
    fn from(e: io::Error) -> Self {
        DbError::Io(e)
    }
}

/// Convenience type alias used throughout the codebase
pub type DbResult<T> = Result<T, DbError>;
