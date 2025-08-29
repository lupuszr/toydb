# Agent Guidelines for ToyDB

## Build/Test Commands
- **Build**: `cargo build` (workspace), `cargo build -p <crate-name>` (specific crate)
- **Test**: `cargo test` (all), `cargo test -p <crate-name>` (specific crate), `cargo test <test-name>` (single test)  
- **Bench**: `cargo bench -p storage-manager` (run benchmarks)
- **Format**: `cargo fmt` (format code)
- **Check**: `cargo check` (fast compile check)

## Code Style Guidelines
- **Edition**: Rust 2024, workspace-based project structure
- **Imports**: Use `use crate::` for internal modules, group std/external/local imports
- **Types**: Use transparent newtypes (`#[repr(transparent)]`), explicit visibility (`pub`)
- **Naming**: snake_case functions/variables, PascalCase types, SCREAMING_SNAKE_CASE constants
- **Error Handling**: Use `thiserror` for custom errors, `Result<T, E>` for fallible functions
- **Dependencies**: Prefer workspace dependencies, use `serde` for serialization, `bytemuck` for zero-copy
- **Testing**: Use `#[cfg(test)]` modules, descriptive test names, `criterion` for benchmarks
- **Documentation**: Use `///` for public APIs, explain complex algorithms
- **Memory**: Prefer stack allocation, use fixed-size arrays where possible (e.g., `[u8; 4096]`)
- **Traits**: Define clear trait boundaries, use associated types over generics when appropriate

## Architecture
- Workspace with 3 crates: `toydb-core`, `toydb-server`, `storage-manager`
- Storage manager handles tuple-oriented storage with pages, slots, and schemas
- Page size fixed at 4096 bytes, use type-safe wrappers for IDs/indices