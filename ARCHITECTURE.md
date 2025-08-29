# ToyDB System Architecture

## Overview
ToyDB is a simple relational database management system (RDBMS) implemented in Rust. It follows a modular, layered architecture with clear separation of concerns between storage, query processing, and client interaction layers.

## High-Level System Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                          Client Applications                         │
└─────────────────────────────┬───────────────────────────────────────┘
                              │ SQL Queries / Results
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        ToyDB Server Layer                           │
│  ┌─────────────────────┐  ┌─────────────────────┐  ┌──────────────┐ │
│  │   Query Interface   │  │  Connection Manager │  │   Protocol   │ │
│  │   - SQL Parser      │  │  - Session Mgmt     │  │   Handler    │ │
│  │   - Query Planner   │  │  - Authentication   │  │   (TCP/HTTP) │ │
│  │   - Query Executor  │  │  - Concurrency Ctrl │  │              │ │
│  └─────────────────────┘  └─────────────────────┘  └──────────────┘ │
└─────────────────────────────┬───────────────────────────────────────┘
                              │ Execution Plans / Tuple Operations
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                         ToyDB Core Layer                            │
│  ┌─────────────────────┐  ┌─────────────────────┐  ┌──────────────┐ │
│  │  Catalog Manager    │  │  Transaction Mgr    │  │   Lock Mgr   │ │
│  │  - Schema Metadata  │  │  - ACID Properties  │  │   - 2PL      │ │
│  │  - Statistics       │  │  - Logging          │  │   - Deadlock │ │
│  │  - Index Metadata   │  │  - Recovery         │  │   - Detection│ │
│  └─────────────────────┘  └─────────────────────┘  └──────────────┘ │
└─────────────────────────────┬───────────────────────────────────────┘
                              │ Page Requests / Tuple Access
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                       Storage Manager Layer                         │
│  ┌─────────────────────┐  ┌─────────────────────┐  ┌──────────────┐ │
│  │  Buffer Pool Mgr    │  │  Tuple-Oriented     │  │   Index Mgr  │ │
│  │  - Page Caching     │  │  Storage            │  │   - B+ Trees │ │
│  │  - LRU Replacement  │  │  - Page Layout      │  │   - Hash Idx │ │
│  │  - Dirty Page Mgmt  │  │  - Slot Management  │  │   - Bitmap   │ │
│  └─────────────────────┘  └─────────────────────┘  └──────────────┘ │
└─────────────────────────────┬───────────────────────────────────────┘
                              │ File I/O Operations
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                          File System Layer                          │
│  ┌─────────────────────┐  ┌─────────────────────┐  ┌──────────────┐ │
│  │    Heap Files       │  │    Log Files        │  │  Index Files │ │
│  │    - Table Data     │  │    - WAL Logging    │  │  - B+ Tree   │ │
│  │    - Page Storage   │  │    - Recovery Log   │  │  - Hash Files│ │
│  └─────────────────────┘  └─────────────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────────────────┘
```

## Current Implementation Status

### ✅ Implemented Components

#### Storage Manager (`storage-manager` crate)
- **Tuple-Oriented Storage**: Complete page layout with header, slot directory, and tuple data
- **Page Management**: 8KB fixed-size pages with proper alignment and header structure
- **Slot Management**: Line pointer array for tuple addressing with slot flags
- **Page Header**: Metadata including LSN, flags, lower/upper pointers
- **Schema Abstraction**: Column types (fixed/variable), nullability, alignment
- **Error Handling**: Comprehensive error types for storage operations

#### Core Infrastructure
- **Workspace Configuration**: Multi-crate workspace with shared dependencies
- **Type Safety**: Extensive use of transparent newtypes and bytemuck for zero-copy operations
- **Memory Layout**: C-compatible structs with proper alignment for performance

### 🚧 Partially Implemented

#### Buffer Pool Manager
- Basic structure defined but needs full implementation
- Missing: LRU replacement policy, dirty page tracking, I/O operations

### ⏳ Planned Components

#### ToyDB Core Layer
- **Transaction Manager**: ACID properties, logging, recovery
- **Catalog Manager**: Schema metadata, statistics, index metadata
- **Lock Manager**: Two-phase locking, deadlock detection
- **Query Engine**: SQL parser, query planner, execution engine

#### ToyDB Server Layer
- **Protocol Handler**: TCP/HTTP interface for client connections
- **Connection Manager**: Session management, authentication, concurrency control
- **Query Interface**: SQL parsing, optimization, execution

## Data Layout Specifications

### Page Layout (8KB)
```
Byte Offset | Component              | Size    | Description
------------|------------------------|---------|------------------
0-127       | Page Header            | 128B    | Metadata, LSN, flags
128-X       | Line Pointer Array     | 4B each | Slot directory (grows up)
X-Y         | Free Space             | Variable| Available space
Y-8191      | Tuple Data             | Variable| Tuples (grows down)
```

### Page Header Structure
```rust
struct PageHeader {
    log_sequence_number: u64,  // WAL sequence number
    header_flags: HeaderFlags, // Page type and status flags
    lower: u16,               // End of line pointer array
    upper: u16,               // Start of tuple data
    special: u16,             // Special space pointer
    page_size_id: u16,        // Page size identifier
}
```

### Slot Structure (Line Pointer)
```rust
struct Slot {
    offset: u16,    // Byte offset to tuple data
    length: u16,    // Tuple length in bytes
    flags: SlotFlags, // Slot status flags
}
```

## Storage Engine Features

### Page Management
- **Fixed Page Size**: 8KB pages for predictable I/O and memory usage
- **Alignment**: 8-byte alignment for optimal CPU access patterns
- **Header Flags**: Support for data/index pages, dirty marking, compression
- **Free Space Management**: Efficient space tracking with lower/upper pointers

### Tuple Storage
- **Slotted Page Layout**: Industry-standard design for variable-length tuples
- **Zero-Copy Operations**: Direct memory access using bytemuck for performance
- **Schema-Aware**: Support for fixed and variable-length columns
- **NULL Handling**: Bitmap-based NULL value representation

### Buffer Pool (Planned)
- **LRU Replacement**: Least Recently Used page eviction policy
- **Pin/Unpin Mechanism**: Reference counting for active pages
- **Dirty Page Tracking**: Efficient write-back to disk
- **Clock Sweep**: Alternative replacement algorithm option

## Concurrency and Recovery (Planned)

### Transaction Management
- **ACID Properties**: Full transaction support with isolation levels
- **Write-Ahead Logging (WAL)**: Durability and crash recovery
- **Checkpoint Mechanism**: Periodic consistency points
- **Multi-Version Concurrency Control (MVCC)**: Reader-writer isolation

### Locking
- **Two-Phase Locking (2PL)**: Standard locking protocol
- **Lock Granularity**: Row, page, and table-level locking
- **Deadlock Detection**: Cycle detection in wait-for graph
- **Lock Escalation**: Automatic granularity adjustment

## Query Processing Architecture (Planned)

### SQL Parser
- **Recursive Descent Parser**: Hand-written parser for SQL statements
- **AST Generation**: Abstract syntax tree for query representation
- **Semantic Analysis**: Type checking and name resolution

### Query Optimizer
- **Rule-Based Optimization**: Standard transformation rules
- **Cost-Based Optimization**: Statistics-driven plan selection
- **Join Algorithms**: Nested loop, hash, and sort-merge joins
- **Index Selection**: Automatic index usage determination

### Execution Engine
- **Volcano Model**: Iterator-based execution framework
- **Operator Pipeline**: Streaming tuple processing
- **Memory Management**: Spill-to-disk for large operations
- **Parallel Execution**: Multi-threaded query processing

## File Organization

### Heap Files
- **Unordered Storage**: Insert tuples in any available space
- **Page Directory**: Fast page location via directory structure
- **Free Space Tracking**: Efficient space management
- **File Growth**: Dynamic file extension as needed

### Index Files (Planned)
- **B+ Tree Indexes**: Clustered and non-clustered indexes
- **Hash Indexes**: Fast equality lookups
- **Bitmap Indexes**: Efficient range queries on low-cardinality data
- **Index Maintenance**: Automatic updates on data changes

## Performance Considerations

### Memory Management
- **Zero-Copy Operations**: Minimize data copying with transparent wrappers
- **Cache-Friendly Layout**: Structures optimized for CPU cache behavior
- **Memory Pools**: Reduce allocation overhead for frequently used objects
- **NUMA Awareness**: Optimize for multi-socket systems

### I/O Optimization
- **Sequential Access**: Minimize random I/O through clustering
- **Prefetching**: Predictive page loading for scan operations
- **Asynchronous I/O**: Non-blocking disk operations where possible
- **Compression**: Reduce storage space and I/O bandwidth

## Development Roadmap

### Phase 1: Core Storage ✅
- [x] Page layout and management
- [x] Tuple-oriented storage
- [x] Basic slot management
- [x] Schema abstraction

### Phase 2: Buffer Management 🚧
- [ ] Buffer pool implementation
- [ ] LRU replacement policy
- [ ] Dirty page management
- [ ] I/O layer integration

### Phase 3: Transaction Support
- [ ] Transaction manager
- [ ] Write-ahead logging
- [ ] Lock manager
- [ ] Recovery mechanisms

### Phase 4: Query Engine
- [ ] SQL parser
- [ ] Query optimizer
- [ ] Execution engine
- [ ] Index support

### Phase 5: Server Interface
- [ ] Network protocol
- [ ] Connection management
- [ ] Client drivers
- [ ] Administration tools

## Quality and Testing

### Testing Strategy
- **Unit Tests**: Component-level testing with high coverage
- **Integration Tests**: End-to-end transaction and query testing
- **Performance Benchmarks**: Regular performance regression testing
- **Property Testing**: Randomized testing for edge cases

### Error Handling
- **Comprehensive Error Types**: Detailed error information using thiserror
- **Recovery Procedures**: Graceful handling of corruption and failures
- **Monitoring**: Extensive logging and metrics collection
- **Debugging Support**: Debug builds with additional checks

This architecture provides a solid foundation for a production-quality database system while maintaining simplicity and educational value.