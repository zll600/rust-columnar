use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use byteorder::{LittleEndian, ReadBytesExt};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open("test_table.col")?;
    
    // Skip header (14 bytes)
    file.seek(SeekFrom::Start(14))?;
    
    // Read first 100 bytes after header  
    let mut buffer = vec![0u8; 100];
    file.read(&mut buffer)?;
    
    println!("First 100 bytes after header:");
    for i in 0..10 {
        print!("{:02x} ", buffer[i]);
    }
    println!("\n...");
    
    // The column data starts after the header
    // Let's try to read the size of the first serialized chunk
    file.seek(SeekFrom::Start(14))?;
    
    // Bincode typically starts with the size for variable-length fields
    // Let's see what's there
    println!("\nTrying to interpret as bincode:");
    
    // Read what should be the column name length
    let name_len = file.read_u64::<LittleEndian>()?;
    println!("Name length field: {}", name_len);
    
    if name_len < 100 {
        let mut name_bytes = vec![0u8; name_len as usize];
        file.read_exact(&mut name_bytes)?;
        let name = String::from_utf8_lossy(&name_bytes);
        println!("Name: {}", name);
    }
    
    Ok(())
}