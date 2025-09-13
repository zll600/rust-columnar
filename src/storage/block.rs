use crate::types::DataType;
use bytes::Bytes;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub num_values: u32,
    pub compression_type: CompressionType,
    pub encoding_type: EncodingType,
    pub uncompressed_size: u32,
    pub compressed_size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompressionType {
    None,
    Lz4,
    Snappy,
    Zstd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EncodingType {
    Plain,
    Dictionary,
    RunLength,
    Delta,
    BitPacked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    header: BlockHeader,
    data: Bytes,
    data_type: DataType,
}

impl Block {
    pub fn new(num_values: u32, data: Bytes, data_type: DataType) -> Self {
        let header = BlockHeader {
            num_values,
            compression_type: CompressionType::None,
            encoding_type: EncodingType::Plain,
            uncompressed_size: data.len() as u32,
            compressed_size: data.len() as u32,
        };

        Self {
            header,
            data,
            data_type,
        }
    }

    pub fn new_compressed(
        num_values: u32,
        data: Bytes,
        data_type: DataType,
        compression_type: CompressionType,
        uncompressed_size: u32,
    ) -> Self {
        let header = BlockHeader {
            num_values,
            compression_type,
            encoding_type: EncodingType::Plain,
            uncompressed_size,
            compressed_size: data.len() as u32,
        };

        Self {
            header,
            data,
            data_type,
        }
    }

    pub fn header(&self) -> &BlockHeader {
        &self.header
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn num_values(&self) -> u32 {
        self.header.num_values
    }

    pub fn compressed_size(&self) -> usize {
        self.header.compressed_size as usize
    }

    pub fn uncompressed_size(&self) -> usize {
        self.header.uncompressed_size as usize
    }

    pub fn compression_type(&self) -> CompressionType {
        self.header.compression_type
    }

    pub fn encoding_type(&self) -> EncodingType {
        self.header.encoding_type
    }

    pub fn data_type(&self) -> DataType {
        self.data_type
    }

    pub fn is_compressed(&self) -> bool {
        self.header.compression_type != CompressionType::None
    }

    pub fn into_data(self) -> Bytes {
        self.data
    }
}