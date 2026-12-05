//! Putting a new project together from modules of existing repositories, or reworking one module in place. The new
//! project's map is the plan: each step says where it comes from and how it is used (as it is, reworked, or only as a
//! reference); Coevon works out what each takes along, writes one order for any agent listing only that code, and
//! checks what landed.
//!
//! - `take`: what a step takes along when it moves (the code its functions reach, up to other steps' functions,
//!   which are dependencies);
//! - `license`: which license a source repository is under, and whether it asks derived work to be shared alike;
//! - `plan`: the new project's map as the plan (`sources`, a step's `from` and `plan`), in fields older versions keep;
//! - `order`: the assembly order for any agent, listing only what each module takes along.
pub mod license;
pub mod order;
pub mod plan;
pub mod take;
