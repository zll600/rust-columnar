use columnar::{Table, TableWriter, TableReader};
use columnar::types::{Column, DataType, Schema};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    // Create a schema
    let schema = Schema::new(vec![
        Column::new("id", DataType::Int32, false),
        Column::new("value", DataType::Int64, false),
    ]);
    
    // Create a table and write data
    let mut table = Table::new("test_table", schema);
    table.create_file("test_table.col")?;
    
    let mut writer = TableWriter::new(table);
    
    // Write some test data
    for i in 0..1000 {
        writer.write_i32("id", i)?;
        writer.write_i64("value", i as i64 * 100)?;
    }
    
    let _table = writer.finish()?;
    println!("Wrote 1000 rows to test_table.col");
    
    // Read the data back
    let mut table = Table::new("test_table", Schema::empty());
    table.open_file("test_table.col")?;
    
    let mut reader = TableReader::new(table)?;
    
    println!("\nReading first 10 rows:");
    for i in 0..10 {
        let id = reader.read_i32("id")?;
        let value = reader.read_i64("value")?;
        
        match (id, value) {
            (Some(id), Some(value)) => {
                println!("Row {}: id={}, value={}", i, id, value);
            }
            _ => break,
        }
    }
    
    Ok(())
}
