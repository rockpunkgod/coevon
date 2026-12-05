//! A repo group: several repositories that make one system (firmware and its desktop tool, a service and its front end)
//! or that someone wants to look through together. Each keeps its own map; the group says which belong together and
//! where they are on this computer.
//!
//! - `file`: the group as it can be shared (names, short names, colours, Git addresses; never this computer's paths),
//!   and where each repository is here, kept apart in the program's data folder;
//! - `git`: the repositories through the person's own Git: finding them in a folder, cloning, fetching, how far behind,
//!   pulling only when it is a fast-forward of a clean checkout;
//! - `links`: how the repositories connect, matching the names their code offers and uses (routes, topics, channels);
//! - `system`: the system map, the group's maps as one read-only map with those connections;
//! - `library`: the module library, every stage, step and interface of the group's maps, searched with no model.
pub mod compare;
pub mod file;
pub mod git;
pub mod library;
pub mod links;
pub mod system;
