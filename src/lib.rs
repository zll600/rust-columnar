pub mod storage;
pub mod types;

use storage::{ColumnWriter, ColumnReader, StorageFile, StorageError};
use types::Schema;
use std::collections::HashMap;
use std::path::Path;

pub struct Table {
    name: String,
    schema: Schema,
    storage_file: Option<StorageFile>,
}

impl Table {
    pub fn new(name: impl Into<String>, schema: Schema) -> Self {
        Self {
            name: name.into(),
            schema,
            storage_file: None,
        }
    }

    pub fn create_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), StorageError> {
        self.storage_file = Some(StorageFile::create(path, self.schema.clone())?);
        Ok(())
    }

    pub fn open_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), StorageError> {
        self.storage_file = Some(StorageFile::open(path)?);
        self.schema = self.storage_file.as_ref().unwrap().schema().clone();
        Ok(())
    }

    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

pub struct TableWriter {
    table: Table,
    column_writers: HashMap<String, ColumnWriter>,
}

impl TableWriter {
    pub fn new(table: Table) -> Self {
        let mut column_writers = HashMap::new();
        
        for column in table.schema().columns() {
            let writer = ColumnWriter::new(
                column.name.clone(),
                column.data_type,
            );
            column_writers.insert(column.name.clone(), writer);
        }
        
        Self {
            table,
            column_writers,
        }
    }

    pub fn write_i32(&mut self, column_name: &str, value: i32) -> Result<(), StorageError> {
        let writer = self.column_writers.get_mut(column_name)
            .ok_or_else(|| StorageError::ColumnNotFound(column_name.to_string()))?;
        writer.write_i32(value)
    }

    pub fn write_i64(&mut self, column_name: &str, value: i64) -> Result<(), StorageError> {
        let writer = self.column_writers.get_mut(column_name)
            .ok_or_else(|| StorageError::ColumnNotFound(column_name.to_string()))?;
        writer.write_i64(value)
    }

    pub fn finish(mut self) -> Result<Table, StorageError> {
        if let Some(storage_file) = &mut self.table.storage_file {
            for (_, writer) in self.column_writers {
                let column_chunk = writer.finish()?;
                storage_file.write_column(column_chunk)?;
            }
            storage_file.finalize()?;
        }
        
        Ok(self.table)
    }
}

pub struct TableReader {
    table: Table,
    column_readers: HashMap<String, ColumnReader>,
}

impl TableReader {
    pub fn new(table: Table) -> Result<Self, StorageError> {
        let mut column_readers = HashMap::new();
        
        if let Some(storage_file) = &table.storage_file {
            for column_name in storage_file.column_names() {
                let column_chunk = storage_file.read_column(&column_name)?;
                let reader = ColumnReader::new(column_chunk);
                column_readers.insert(column_name, reader);
            }
        }
        
        Ok(Self {
            table,
            column_readers,
        })
    }

    pub fn read_i32(&mut self, column_name: &str) -> Result<Option<i32>, StorageError> {
        let reader = self.column_readers.get_mut(column_name)
            .ok_or_else(|| StorageError::ColumnNotFound(column_name.to_string()))?;
        reader.read_i32()
    }

    pub fn read_i64(&mut self, column_name: &str) -> Result<Option<i64>, StorageError> {
        let reader = self.column_readers.get_mut(column_name)
            .ok_or_else(|| StorageError::ColumnNotFound(column_name.to_string()))?;
        reader.read_i64()
    }

    pub fn reset(&mut self) {
        for reader in self.column_readers.values_mut() {
            reader.reset();
        }
    }

    pub fn schema(&self) -> &Schema {
        self.table.schema()
    }
}