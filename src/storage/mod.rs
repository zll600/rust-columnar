pub mod block;
pub mod column;
pub mod file;
pub mod page;

pub use block::{Block, BlockHeader};
pub use column::{ColumnChunk, ColumnReader, ColumnWriter};
pub use file::{FileHeader, FileMetadata, StorageFile};
pub use page::{Page, PageHeader};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] bincode::Error),
    
    #[error("Invalid file format")]
    InvalidFormat,
    
    #[error("Unsupported data type: {0}")]
    UnsupportedDataType(String),
    
    #[error("Column not found: {0}")]
    ColumnNotFound(String),
    
    #[error("Block corruption detected")]
    BlockCorruption,
}

pub type Result<T> = std::result::Result<T, StorageError>;