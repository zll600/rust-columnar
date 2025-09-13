use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use byteorder::{LittleEndian, ReadBytesExt};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open("test_table.col")?;
    
    // Read header
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    println!("Magic: {:?}", magic);
    
    let version = file.read_u16::<LittleEndian>()?;
    println!("Version: {}", version);
    
    let metadata_offset = file.read_u64::<LittleEndian>()?;
    println!("Metadata offset: {} (0x{:x})", metadata_offset, metadata_offset);
    
    // Get file size
    let file_size = file.seek(SeekFrom::End(0))?;
    println!("File size: {}", file_size);
    
    // Try to read metadata size
    file.seek(SeekFrom::Start(metadata_offset))?;
    let remaining = file_size - metadata_offset;
    println!("Remaining bytes for metadata: {}", remaining);
    
    if remaining >= 4 {
        let metadata_size = file.read_u32::<LittleEndian>()?;
        println!("Metadata size field: {}", metadata_size);
        
        if metadata_size as u64 + 4 > remaining {
            println!("ERROR: Metadata size {} + 4 exceeds remaining bytes {}", metadata_size, remaining);
        }
    } else {
        println!("ERROR: Not enough bytes to read metadata size");
    }
    
    Ok(())
}