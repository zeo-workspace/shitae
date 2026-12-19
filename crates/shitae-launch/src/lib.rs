//! `shitae-launch`: Shitae with a project's Rust components linked and hot-patched. It
//! writes a launcher crate into the project's workspace and runs it under
//! `dx serve --hot-patch`; see docs/spikes/M5-CROSS-CRATE.md for why it is shaped this way.

pub mod launch;
pub mod scan;
pub mod write;
