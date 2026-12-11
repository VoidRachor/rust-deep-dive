# Rust Deep Dive

A hands-on exploration of Rust from a senior backend engineer's perspective, focusing on language semantics, memory safety, concurrency, asynchronous programming, and performance engineering.

## Objectives

- Develop a strong understanding of idiomatic Rust.
- Explore ownership, borrowing, lifetimes, and memory management.
- Understand Rust's type system and compile-time guarantees.
- Build foundations for production-grade Rust backend development.
- Investigate concurrency, asynchronous execution, and performance optimization.

## Development Environment

| Component | Technology |
|---|---|
| Language | Rust |
| Edition | 2024 |
| Toolchain | Stable |
| IDE | JetBrains RustRover |
| Build and package management | Cargo |
| Formatting | Rustfmt |
| Static analysis | Clippy |

## Examples

Each example is independently executable using Cargo.

### Language Foundations

| Example | Concepts |
|---|---|
| `mutability` | Immutable and mutable bindings |
| `shadowing` | Binding identity, type changes, and mutability |
| `lexical_scope` | Nested scopes and variable visibility |
| `type_inference` | Type annotations, inference, and explicit conversions |
| `numeric_conversions` | Casting, From, TryFrom, and data integrity |
| `integer_overflow` | Checked, wrapping, saturating, and overflowing arithmetic |

## Running the Examples

```bash
cargo run --example mutability
cargo run --example shadowing
cargo run --example lexical_scope
cargo run --example type_inference
cargo run --example numeric_conversions
cargo run --example integer_overflow
```

## Code Quality

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Project Status

Active learning and experimentation. The repository evolves progressively as new Rust concepts are explored and implemented.