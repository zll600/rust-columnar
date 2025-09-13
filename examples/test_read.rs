use columnar::types::Schema;
use columnar::{Table, TableReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Try to open and read the file
    let mut table = Table::new("test_table", Schema::empty());
    
    match table.open_file("test_table.col") {
        Ok(_) => {
            println!("File opened successfully");
            println!("Schema: {:?}", table.schema());
            
            match TableReader::new(table) {
                Ok(mut reader) => {
                    println!("Reader created successfully");
                    
                    // Try reading some data
                    for i in 0..5 {
                        match (reader.read_i32("id"), reader.read_i64("value")) {
                            (Ok(Some(id)), Ok(Some(value))) => {
                                println!("Row {}: id={}, value={}", i, id, value);
                            }
                            (Ok(None), _) | (_, Ok(None)) => {
                                println!("End of data at row {}", i);
                                break;
                            }
                            (Err(e), _) | (_, Err(e)) => {
                                println!("Error reading row {}: {}", i, e);
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("Failed to create reader: {}", e);
                }
            }
        }
        Err(e) => {
            println!("Failed to open file: {}", e);
        }
    }
    
    Ok(())
}