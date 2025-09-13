use crate::types::{DataType, Value};
use super::{Block, Result, StorageError};
use bytes::BytesMut;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnChunk {
    pub column_name: String,
    pub data_type: DataType,
    pub blocks: Vec<Block>,
    pub row_count: usize,
    pub null_count: usize,
    pub min_value: Option<Value>,
    pub max_value: Option<Value>,
}

impl ColumnChunk {
    pub fn new(column_name: String, data_type: DataType) -> Self {
        Self {
            column_name,
            data_type,
            blocks: Vec::new(),
            row_count: 0,
            null_count: 0,
            min_value: None,
            max_value: None,
        }
    }

    pub fn add_block(&mut self, block: Block) {
        self.row_count += block.num_values() as usize;
        self.blocks.push(block);
    }

    pub fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    pub fn total_size(&self) -> usize {
        self.blocks.iter().map(|b| b.compressed_size()).sum()
    }
}

pub struct ColumnWriter {
    column_name: String,
    data_type: DataType,
    current_block: BytesMut,
    values_in_block: usize,
    blocks: Vec<Block>,
    block_size: usize,
}

impl ColumnWriter {
    const DEFAULT_BLOCK_SIZE: usize = 65536; // 64KB

    pub fn new(column_name: String, data_type: DataType) -> Self {
        Self {
            column_name,
            data_type,
            current_block: BytesMut::with_capacity(Self::DEFAULT_BLOCK_SIZE),
            values_in_block: 0,
            blocks: Vec::new(),
            block_size: Self::DEFAULT_BLOCK_SIZE,
        }
    }

    pub fn write_i32(&mut self, value: i32) -> Result<()> {
        if self.data_type != DataType::Int32 {
            return Err(StorageError::UnsupportedDataType(
                format!("Expected Int32, got {:?}", self.data_type)
            ));
        }

        self.current_block.extend_from_slice(&value.to_le_bytes());
        self.values_in_block += 1;

        if self.current_block.len() >= self.block_size {
            self.flush_block()?;
        }

        Ok(())
    }

    pub fn write_i64(&mut self, value: i64) -> Result<()> {
        if self.data_type != DataType::Int64 {
            return Err(StorageError::UnsupportedDataType(
                format!("Expected Int64, got {:?}", self.data_type)
            ));
        }

        self.current_block.extend_from_slice(&value.to_le_bytes());
        self.values_in_block += 1;

        if self.current_block.len() >= self.block_size {
            self.flush_block()?;
        }

        Ok(())
    }

    fn flush_block(&mut self) -> Result<()> {
        if self.values_in_block == 0 {
            return Ok(());
        }

        let data = self.current_block.split().freeze();
        let block = Block::new(
            self.values_in_block as u32,
            data,
            self.data_type,
        );

        self.blocks.push(block);
        self.values_in_block = 0;
        self.current_block.clear();

        Ok(())
    }

    pub fn finish(mut self) -> Result<ColumnChunk> {
        self.flush_block()?;

        let mut chunk = ColumnChunk::new(self.column_name, self.data_type);
        for block in self.blocks {
            chunk.add_block(block);
        }

        Ok(chunk)
    }
}

pub struct ColumnReader {
    column_chunk: ColumnChunk,
    current_block_idx: usize,
    current_value_idx: usize,
}

impl ColumnReader {
    pub fn new(column_chunk: ColumnChunk) -> Self {
        Self {
            column_chunk,
            current_block_idx: 0,
            current_value_idx: 0,
        }
    }

    pub fn read_i32(&mut self) -> Result<Option<i32>> {
        if self.column_chunk.data_type != DataType::Int32 {
            return Err(StorageError::UnsupportedDataType(
                format!("Expected Int32, got {:?}", self.column_chunk.data_type)
            ));
        }

        if self.current_block_idx >= self.column_chunk.blocks.len() {
            return Ok(None);
        }

        let block = &self.column_chunk.blocks[self.current_block_idx];
        let data = block.data();
        
        let offset = self.current_value_idx * 4;
        if offset + 4 > data.len() {
            self.current_block_idx += 1;
            self.current_value_idx = 0;
            return self.read_i32();
        }

        let bytes = &data[offset..offset + 4];
        let value = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        
        self.current_value_idx += 1;
        if self.current_value_idx >= block.num_values() as usize {
            self.current_block_idx += 1;
            self.current_value_idx = 0;
        }

        Ok(Some(value))
    }

    pub fn read_i64(&mut self) -> Result<Option<i64>> {
        if self.column_chunk.data_type != DataType::Int64 {
            return Err(StorageError::UnsupportedDataType(
                format!("Expected Int64, got {:?}", self.column_chunk.data_type)
            ));
        }

        if self.current_block_idx >= self.column_chunk.blocks.len() {
            return Ok(None);
        }

        let block = &self.column_chunk.blocks[self.current_block_idx];
        let data = block.data();
        
        let offset = self.current_value_idx * 8;
        if offset + 8 > data.len() {
            self.current_block_idx += 1;
            self.current_value_idx = 0;
            return self.read_i64();
        }

        let bytes = &data[offset..offset + 8];
        let value = i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        
        self.current_value_idx += 1;
        if self.current_value_idx >= block.num_values() as usize {
            self.current_block_idx += 1;
            self.current_value_idx = 0;
        }

        Ok(Some(value))
    }

    pub fn reset(&mut self) {
        self.current_block_idx = 0;
        self.current_value_idx = 0;
    }
}