use super::{ColumnChunk, Result, StorageError};
use crate::types::Schema;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use memmap2::{Mmap, MmapOptions};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

const MAGIC_NUMBER: [u8; 4] = *b"COLR";
const VERSION: u16 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHeader {
    pub magic: [u8; 4],
    pub version: u16,
    pub metadata_offset: u64,
}

impl FileHeader {
    pub fn new(metadata_offset: u64) -> Self {
        Self {
            magic: MAGIC_NUMBER,
            version: VERSION,
            metadata_offset,
        }
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<()> {
        writer.write_all(&self.magic)?;
        writer.write_u16::<LittleEndian>(self.version)?;
        writer.write_u64::<LittleEndian>(self.metadata_offset)?;
        Ok(())
    }

    pub fn read<R: Read>(reader: &mut R) -> Result<Self> {
        let mut magic = [0u8; 4];
        reader.read_exact(&mut magic)?;
        
        if magic != MAGIC_NUMBER {
            return Err(StorageError::InvalidFormat);
        }
        
        let version = reader.read_u16::<LittleEndian>()?;
        let metadata_offset = reader.read_u64::<LittleEndian>()?;
        
        Ok(Self {
            magic,
            version,
            metadata_offset,
        })
    }

    pub fn size() -> usize {
        4 + 2 + 8 // magic + version + metadata_offset
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnMetadata {
    pub name: String,
    pub offset: u64,
    pub size: u64,
    pub num_blocks: usize,
    pub row_count: usize,
    pub null_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub schema: Schema,
    pub columns: HashMap<String, ColumnMetadata>,
    pub row_count: usize,
    pub creation_time: u64,
}

impl FileMetadata {
    pub fn new(schema: Schema) -> Self {
        Self {
            schema,
            columns: HashMap::new(),
            row_count: 0,
            creation_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn add_column(&mut self, name: String, metadata: ColumnMetadata) {
        self.columns.insert(name, metadata);
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<()> {
        let encoded = bincode::serialize(self)?;
        writer.write_u32::<LittleEndian>(encoded.len() as u32)?;
        writer.write_all(&encoded)?;
        Ok(())
    }

    pub fn read<R: Read>(reader: &mut R) -> Result<Self> {
        let size = reader.read_u32::<LittleEndian>()? as usize;
        let mut buffer = vec![0u8; size];
        reader.read_exact(&mut buffer)?;
        let metadata = bincode::deserialize(&buffer)?;
        Ok(metadata)
    }
}

pub struct StorageFile {
    file: File,
    header: FileHeader,
    metadata: FileMetadata,
    mmap: Option<Mmap>,
}

impl StorageFile {
    pub fn create<P: AsRef<Path>>(path: P, schema: Schema) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .read(true)
            .truncate(true)
            .open(path)?;
        
        let header = FileHeader::new(0);
        let metadata = FileMetadata::new(schema);
        
        Ok(Self {
            file,
            header,
            metadata,
            mmap: None,
        })
    }

    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(false)
            .open(path)?;
        
        let header = FileHeader::read(&mut file)?;
        
        file.seek(SeekFrom::Start(header.metadata_offset))?;
        let metadata = FileMetadata::read(&mut file)?;
        
        let mmap = unsafe {
            Some(MmapOptions::new().map(&file)?)
        };
        
        Ok(Self {
            file,
            header,
            metadata,
            mmap,
        })
    }

    pub fn write_column(&mut self, column_chunk: ColumnChunk) -> Result<()> {
        let column_name = column_chunk.column_name.clone();
        
        // Get current file position
        let offset = self.file.seek(SeekFrom::End(0))?;
        
        // Write column data
        let serialized = bincode::serialize(&column_chunk)?;
        self.file.write_all(&serialized)?;
        
        let size = serialized.len() as u64;
        
        // Update metadata
        let column_metadata = ColumnMetadata {
            name: column_name.clone(),
            offset,
            size,
            num_blocks: column_chunk.num_blocks(),
            row_count: column_chunk.row_count,
            null_count: column_chunk.null_count,
        };
        
        self.metadata.add_column(column_name, column_metadata);
        
        Ok(())
    }

    pub fn read_column(&self, column_name: &str) -> Result<ColumnChunk> {
        let column_meta = self.metadata.columns.get(column_name)
            .ok_or_else(|| StorageError::ColumnNotFound(column_name.to_string()))?;
        
        if let Some(mmap) = &self.mmap {
            let start = column_meta.offset as usize;
            let end = start + column_meta.size as usize;
            let data = &mmap[start..end];
            let column_chunk = bincode::deserialize(data)?;
            Ok(column_chunk)
        } else {
            let mut file = self.file.try_clone()?;
            file.seek(SeekFrom::Start(column_meta.offset))?;
            let mut buffer = vec![0u8; column_meta.size as usize];
            file.read_exact(&mut buffer)?;
            let column_chunk = bincode::deserialize(&buffer)?;
            Ok(column_chunk)
        }
    }

    pub fn finalize(&mut self) -> Result<()> {
        // Update row count
        self.metadata.row_count = self.metadata.columns.values()
            .map(|c| c.row_count)
            .max()
            .unwrap_or(0);
        
        // Write metadata at the end
        let metadata_offset = self.file.seek(SeekFrom::End(0))?;
        self.metadata.write(&mut self.file)?;
        
        // Update header with metadata offset
        self.header.metadata_offset = metadata_offset;
        
        // Write header at the beginning
        self.file.seek(SeekFrom::Start(0))?;
        self.header.write(&mut self.file)?;
        
        self.file.flush()?;
        
        Ok(())
    }

    pub fn schema(&self) -> &Schema {
        &self.metadata.schema
    }

    pub fn row_count(&self) -> usize {
        self.metadata.row_count
    }

    pub fn column_names(&self) -> Vec<String> {
        self.metadata.columns.keys().cloned().collect()
    }
}