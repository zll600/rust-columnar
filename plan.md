# Columnar Database Implementation Plan

## Project Overview
Build a production-grade columnar OLAP database in Rust, inspired by ClickHouse and Snowflake architectures. This project will help you learn the internals of analytical databases, from low-level storage optimizations to distributed query execution.

## Architecture Overview
```
┌─────────────────────────────────────────────────┐
│                  SQL Interface                   │
├─────────────────────────────────────────────────┤
│              Query Coordinator                   │
│         (Parser, Planner, Optimizer)            │
├─────────────────────────────────────────────────┤
│           Execution Engine                       │
│    (Vectorized, Parallel, Distributed)          │
├─────────────────────────────────────────────────┤
│             Storage Engine                       │
│  (Columnar Format, Compression, Indexing)       │
├─────────────────────────────────────────────────┤
│           Metadata & Catalog                     │
└─────────────────────────────────────────────────┘
```

## Implementation Phases

## Phase 1: Foundation & Storage Layer (Weeks 1-3)

### 1.1 Project Setup and Structure
```
columnar/
├── Cargo.toml
├── src/
│   ├── main.rs           # CLI entry point
│   ├── lib.rs            # Library root
│   ├── storage/          # Storage engine
│   │   ├── mod.rs
│   │   ├── column.rs     # Column abstraction
│   │   ├── block.rs      # Block management
│   │   ├── file.rs       # File format
│   │   └── page.rs       # Page structure
│   ├── types/            # Type system
│   │   ├── mod.rs
│   │   ├── primitive.rs  # Basic types
│   │   └── schema.rs     # Schema definition
│   ├── compression/      # Compression algorithms
│   ├── encoding/         # Encoding schemes
│   ├── query/            # Query engine
│   ├── catalog/          # Metadata management
│   └── network/          # Distributed components
```

### 1.2 Columnar Storage Format Design
**File Structure:**
```
[File Header]
  - Magic number (4 bytes)
  - Version (2 bytes)
  - Metadata offset (8 bytes)
  
[Column Chunks]
  - Column 1: [Block 1][Block 2]...[Block N]
  - Column 2: [Block 1][Block 2]...[Block N]
  
[Metadata Footer]
  - Schema information
  - Column statistics
  - Block offsets
  - Compression info
```

**Block Structure (64KB default):**
```
[Block Header]
  - Num values (4 bytes)
  - Compression type (1 byte)
  - Encoding type (1 byte)
  - Uncompressed size (4 bytes)
  - Compressed size (4 bytes)
  
[Block Data]
  - Encoded and compressed column values
```

### 1.3 Initial Implementation Tasks
- [ ] Create basic column reader/writer
- [ ] Implement memory-mapped file access
- [ ] Add basic integer column support
- [ ] Create simple table structure
- [ ] Implement row group management (100K rows per group)

## Phase 2: Compression & Encoding (Weeks 4-5)

### 2.1 Encoding Schemes
**Dictionary Encoding:**
- Build dictionary of unique values
- Store indices instead of actual values
- Optimal for low-cardinality columns

**Run-Length Encoding (RLE):**
- Store value + count pairs
- Efficient for repeated values
- Good for sorted or clustered data

**Delta Encoding:**
- Store first value + deltas
- Excellent for timestamps and sequences
- Reduces storage for monotonic data

**Bit-Packing:**
- Pack integers using minimum bits
- Reduce storage for bounded integers
- Combine with other encodings

### 2.2 Compression Integration
```rust
pub trait CompressionCodec {
    fn compress(&self, data: &[u8]) -> Result<Vec<u8>>;
    fn decompress(&self, data: &[u8]) -> Result<Vec<u8>>;
    fn compression_level(&self) -> CompressionLevel;
}

// Implementations for LZ4, Snappy, Zstandard
```

## Phase 3: Query Engine Foundation (Weeks 6-9)

### 3.1 SQL Support
**Initial SQL Features:**
```sql
-- Basic SELECT
SELECT col1, col2 FROM table WHERE col3 > 100;

-- Aggregations
SELECT col1, COUNT(*), SUM(col2) 
FROM table 
GROUP BY col1;

-- Sorting
SELECT * FROM table ORDER BY col1 DESC LIMIT 10;

-- Simple Joins
SELECT t1.col1, t2.col2 
FROM table1 t1 
JOIN table2 t2 ON t1.id = t2.id;
```

### 3.2 Query Planning
**Logical Plan Nodes:**
```rust
pub enum LogicalPlan {
    Scan { table: String, columns: Vec<String> },
    Filter { predicate: Expression, input: Box<LogicalPlan> },
    Project { expressions: Vec<Expression>, input: Box<LogicalPlan> },
    Aggregate { group_by: Vec<Expression>, aggregates: Vec<AggregateExpr>, input: Box<LogicalPlan> },
    Sort { order_by: Vec<SortExpr>, input: Box<LogicalPlan> },
    Join { left: Box<LogicalPlan>, right: Box<LogicalPlan>, on: Expression },
    Limit { limit: usize, input: Box<LogicalPlan> },
}
```

### 3.3 Physical Execution
**Volcano-Style Iterator Model:**
```rust
pub trait PhysicalOperator: Send + Sync {
    fn next(&mut self) -> Result<Option<RecordBatch>>;
    fn schema(&self) -> SchemaRef;
}
```

## Phase 4: Vectorized Execution (Weeks 10-12)

### 4.1 Batch Processing
**Columnar Batch Structure:**
```rust
pub struct ColumnBatch {
    schema: Schema,
    columns: Vec<ArrayRef>,
    row_count: usize,
}

const BATCH_SIZE: usize = 1024;  // Process 1024 rows at a time
```

### 4.2 SIMD Optimizations
**Vectorized Operations:**
```rust
// Example: Vectorized filter using SIMD
pub fn filter_gt_i32_simd(column: &[i32], threshold: i32) -> BitVec {
    // Use packed_simd or std::simd for operations
}

// Vectorized aggregations
pub fn sum_i32_simd(column: &[i32]) -> i64 {
    // SIMD-accelerated sum
}
```

### 4.3 Optimization Techniques
- **Predicate Pushdown:** Push filters close to data source
- **Projection Pushdown:** Only read required columns
- **Late Materialization:** Delay row reconstruction
- **Adaptive Execution:** Runtime optimization based on statistics

## Phase 5: Indexing & Statistics (Weeks 13-14)

### 5.1 Zone Maps
```rust
pub struct ZoneMap {
    min_value: Value,
    max_value: Value,
    null_count: u32,
    row_count: u32,
}

// Skip blocks that don't match predicates
fn can_skip_block(zone_map: &ZoneMap, predicate: &Predicate) -> bool {
    // Check if predicate can be satisfied by zone map
}
```

### 5.2 Bloom Filters
```rust
pub struct BloomFilter {
    bits: BitVec,
    hash_functions: Vec<HashFunction>,
}

// Probabilistic membership testing
impl BloomFilter {
    pub fn might_contain(&self, value: &[u8]) -> bool;
    pub fn insert(&mut self, value: &[u8]);
}
```

### 5.3 Statistics Collection
- Row counts per block/partition
- Distinct value counts
- Null value counts
- Min/max values
- Histogram for value distribution

## Phase 6: Advanced Features (Weeks 15-17)

### 6.1 Partitioning Strategy
**Range Partitioning:**
```rust
pub struct RangePartition {
    column: String,
    ranges: Vec<(Value, Value)>,
}

// Partition by date for time-series data
// Partition by customer_id for multi-tenant data
```

### 6.2 Transaction Support (MVCC)
```rust
pub struct Transaction {
    id: TransactionId,
    snapshot: Snapshot,
    read_set: HashSet<RowId>,
    write_set: HashMap<RowId, RowVersion>,
}

// Snapshot isolation for consistent reads
pub struct Snapshot {
    min_tx_id: TransactionId,
    max_tx_id: TransactionId,
    active_txs: Vec<TransactionId>,
}
```

### 6.3 Write-Ahead Log (WAL)
```rust
pub struct WALEntry {
    lsn: LogSequenceNumber,
    transaction_id: TransactionId,
    operation: Operation,
    data: Vec<u8>,
}

// Ensure durability and crash recovery
```

## Phase 7: Distributed Architecture (Weeks 18-20)

### 7.1 Cluster Architecture
```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│ Coordinator │────▶│   Worker 1   │────▶│   Worker 2   │
└─────────────┘     └─────────────┘     └─────────────┘
       │                    │                    │
       ▼                    ▼                    ▼
  ┌─────────┐         ┌─────────┐         ┌─────────┐
  │Metadata │         │Storage 1│         │Storage 2│
  └─────────┘         └─────────┘         └─────────┘
```

### 7.2 Data Distribution
**Consistent Hashing:**
```rust
pub struct ConsistentHash {
    ring: BTreeMap<u64, NodeId>,
    replicas: usize,
}

// Determine which node owns a partition
impl ConsistentHash {
    pub fn get_node(&self, key: &[u8]) -> NodeId;
    pub fn add_node(&mut self, node: NodeId);
    pub fn remove_node(&mut self, node: NodeId);
}
```

### 7.3 Distributed Query Execution
**Query Stages:**
1. **Parse & Plan:** Coordinator parses SQL and creates logical plan
2. **Distribute:** Split plan into fragments for workers
3. **Execute:** Workers execute fragments in parallel
4. **Shuffle:** Exchange data between workers if needed
5. **Merge:** Coordinator merges results

**Network Protocol (gRPC):**
```proto
service QueryService {
    rpc ExecuteQuery(QueryRequest) returns (stream QueryResponse);
    rpc ExecuteFragment(FragmentRequest) returns (stream DataBatch);
}
```

## Key Dependencies and Libraries

```toml
[dependencies]
# Core Runtime
tokio = { version = "1.40", features = ["full"] }
async-trait = "0.1"

# Error Handling
thiserror = "1.0"
anyhow = "1.0"

# Data Structures
bytes = "1.7"
bit-vec = "0.6"
dashmap = "6.0"

# Storage
arrow = "53.0"
parquet = "53.0"
memmap2 = "0.9"

# Compression
lz4 = "1.28"
snap = "1.1"
zstd = "0.13"

# Encoding
bincode = "1.3"
byteorder = "1.5"

# SQL Parsing
sqlparser = "0.51"

# Metadata Storage
rocksdb = "0.22"
sled = "0.34"  # Alternative

# Networking
tonic = "0.12"
prost = "0.13"
arrow-flight = "53.0"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Utilities
log = "0.4"
env_logger = "0.11"
clap = { version = "4.5", features = ["derive"] }
criterion = "0.5"  # Benchmarking

# SIMD (optional)
packed_simd_2 = "0.3"
```

## Testing Strategy

### Unit Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_column_write_read() {
        // Test basic column operations
    }
    
    #[test]
    fn test_compression_roundtrip() {
        // Test compression/decompression
    }
    
    #[test]
    fn test_query_execution() {
        // Test query engine
    }
}
```

### Integration Tests
```rust
// tests/integration.rs
#[test]
fn test_end_to_end_query() {
    // Create table, insert data, query, verify results
}
```

### Benchmarks
```rust
// benches/storage_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_column_scan(c: &mut Criterion) {
    c.bench_function("scan_1m_integers", |b| {
        b.iter(|| scan_column(black_box(&column)))
    });
}
```

### Fuzz Testing
```rust
// fuzz/fuzz_targets/parser.rs
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = parse_sql(s);
    }
});
```

## Performance Goals

### Storage
- Compression ratio: 5-10x for typical data
- Write throughput: 100MB/s per core
- Read throughput: 1GB/s per core

### Query Execution
- Scan speed: 1 billion rows/second
- Aggregation: 100M rows/second
- Join: 10M rows/second

### Scalability
- Support tables with billions of rows
- Handle 100+ concurrent queries
- Scale to 100+ nodes in cluster

## Development Milestones

### Milestone 1: Basic Storage (Week 1)
- [x] Create columnar storage for integers
- [x] Implement table scan
- [x] Support `SELECT * FROM table`
- [x] Add unit tests

### Milestone 2: Query Engine (Week 3)
- [ ] Add WHERE clause support
- [ ] Implement basic aggregations
- [ ] Add GROUP BY support
- [ ] Performance benchmarks

### Milestone 3: Optimizations (Week 6)
- [ ] Add compression support
- [ ] Implement zone maps
- [ ] Add vectorized execution
- [ ] Query optimization rules

### Milestone 4: Production Features (Week 10)
- [ ] Transaction support
- [ ] Crash recovery
- [ ] Monitoring and metrics
- [ ] Documentation

### Milestone 5: Distribution (Week 15)
- [ ] Multi-node support
- [ ] Distributed queries
- [ ] Replication
- [ ] Fault tolerance

## Learning Resources

### Books
- "Database Internals" by Alex Petrov
- "Designing Data-Intensive Applications" by Martin Kleppmann
- "The Art of PostgreSQL" by Dimitri Fontaine

### Papers
- "C-Store: A Column-oriented DBMS" (Stonebraker et al.)
- "The Vertica Analytic Database" (Lamb et al.)
- "Dremel: Interactive Analysis of Web-Scale Datasets" (Google)
- "Photon: A Fast Query Engine for Lakehouse Systems" (Databricks)

### Open Source References
- DuckDB: Embedded analytical database
- ClickHouse: Column-oriented DBMS
- Apache Arrow: Columnar memory format
- DataFusion: Query engine library

### Rust Resources
- "Rust for Rustaceans" by Jon Gjengset
- Tokio documentation for async programming
- Arrow-rs documentation for columnar processing

## Next Steps

1. **Start Small:** Begin with Phase 1.1 - basic columnar storage
2. **Iterate:** Add features incrementally, always maintaining working code
3. **Test Early:** Write tests alongside implementation
4. **Benchmark:** Measure performance at each step
5. **Document:** Keep documentation updated as you build

## Success Criteria

- **Correctness:** All queries return correct results
- **Performance:** Meet or exceed performance goals
- **Reliability:** Handle crashes gracefully with recovery
- **Scalability:** Support large datasets and concurrent users
- **Maintainability:** Clean, documented, tested code

## Potential Extensions

- **SQL Compatibility:** Support more SQL features (CTEs, window functions)
- **Data Formats:** Support Parquet, ORC, CSV import/export
- **Streaming:** Add support for streaming data ingestion
- **ML Integration:** Built-in ML functions and model serving
- **Time Series:** Specialized support for time-series workloads
- **Full-Text Search:** Add text indexing and search capabilities