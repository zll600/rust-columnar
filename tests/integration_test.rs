use columnar::{Table, TableWriter, TableReader};
use columnar::types::{Column, DataType, Schema};
use tempfile::tempdir;

#[test]
fn test_write_and_read_table() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("test.col");
    
    // Create schema
    let schema = Schema::new(vec![
        Column::new("id", DataType::Int32, false),
        Column::new("value", DataType::Int64, false),
    ]);
    
    // Write data
    let mut table = Table::new("test", schema.clone());
    table.create_file(&file_path).unwrap();
    
    let mut writer = TableWriter::new(table);
    
    for i in 0..100 {
        writer.write_i32("id", i).unwrap();
        writer.write_i64("value", i as i64 * 10).unwrap();
    }
    
    let _table = writer.finish().unwrap();
    
    // Read data back
    let mut table = Table::new("test", Schema::empty());
    table.open_file(&file_path).unwrap();
    
    let mut reader = TableReader::new(table).unwrap();
    
    // Verify data
    for i in 0..100 {
        let id = reader.read_i32("id").unwrap().unwrap();
        let value = reader.read_i64("value").unwrap().unwrap();
        
        assert_eq!(id, i);
        assert_eq!(value, i as i64 * 10);
    }
    
    // Should return None at the end
    assert_eq!(reader.read_i32("id").unwrap(), None);
    assert_eq!(reader.read_i64("value").unwrap(), None);
}

#[test]
fn test_large_dataset() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("large.col");
    
    let schema = Schema::new(vec![
        Column::new("key", DataType::Int64, false),
        Column::new("value", DataType::Int64, false),
    ]);
    
    let mut table = Table::new("large", schema);
    table.create_file(&file_path).unwrap();
    
    let mut writer = TableWriter::new(table);
    
    // Write 100k rows
    for i in 0..100_000i64 {
        writer.write_i64("key", i).unwrap();
        writer.write_i64("value", i * i).unwrap();
    }
    
    let _table = writer.finish().unwrap();
    
    // Read and verify a sample
    let mut table = Table::new("large", Schema::empty());
    table.open_file(&file_path).unwrap();
    
    let mut reader = TableReader::new(table).unwrap();
    
    // Verify first 1000 rows
    for i in 0..1000i64 {
        let key = reader.read_i64("key").unwrap().unwrap();
        let value = reader.read_i64("value").unwrap().unwrap();
        
        assert_eq!(key, i);
        assert_eq!(value, i * i);
    }
}