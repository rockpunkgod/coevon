//! What the window for Linux knows and no toolkit decides: the map as it reads it, the words in the person's language, what
//! the window remembers, and how the graph is laid out and drawn. CoevonCore is the same for macOS, in Swift: a change here is
//! made there too, and `examples/trace.rs` shows whether both still say and draw the same.

pub mod json;
pub mod model;
pub mod tr;

pub use fluent_bundle;
pub mod command;
pub mod drill;
pub mod graph;
pub mod paint;
pub mod sample;
pub mod text;
