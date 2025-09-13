use bytes::Bytes;
use serde::{Deserialize, Serialize};

pub const PAGE_SIZE: usize = 4096; // 4KB pages

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageHeader {
    pub page_type: PageType,
    pub offset: u64,
    pub size: u32,
    pub checksum: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageType {
    Data,
    Index,
    Metadata,
}

pub struct Page {
    header: PageHeader,
    data: Bytes,
}

impl Page {
    pub fn new(page_type: PageType, offset: u64, data: Bytes) -> Self {
        let header = PageHeader {
            page_type,
            offset,
            size: data.len() as u32,
            checksum: Self::calculate_checksum(&data),
        };

        Self { header, data }
    }

    pub fn header(&self) -> &PageHeader {
        &self.header
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn size(&self) -> usize {
        self.header.size as usize
    }

    pub fn offset(&self) -> u64 {
        self.header.offset
    }

    pub fn verify_checksum(&self) -> bool {
        self.header.checksum == Self::calculate_checksum(&self.data)
    }

    fn calculate_checksum(data: &[u8]) -> u32 {
        // Simple CRC32 or similar checksum
        // For now, just a placeholder
        data.iter().fold(0u32, |acc, &byte| {
            acc.wrapping_add(byte as u32)
        })
    }
}