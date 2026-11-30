# Agent Guidelines

## Code style

Follow the following conventions for module and import organization:

1. **Top-of-file order**:
   1. Crate-level attributes (`#![...]`) and module doc comments (`//! ...`).
   2. Module declarations (`pub mod`, `pub(crate) mod`, `mod`).
   3. Re-exports (`pub use`).
   4. `use` imports.
2. **Import (`use`) grouping** — separate each non-empty group with a single blank line:
   1. `std` (`std::`, `core::`, `alloc::`)
   2. External crates
   3. Same-repo workspace crates
   4. `crate::`
   5. `super::` / `self::`
3. **Avoid leading `::` in `use` paths**: If a workspace crate name is shadowed by a local `mod` (e.g., `queue` in `crates/ui`), alias the dependency in `Cargo.toml` (e.g., `playback_queue = { package = "queue", path = "../queue" }`) instead of writing `use ::queue::...`.
