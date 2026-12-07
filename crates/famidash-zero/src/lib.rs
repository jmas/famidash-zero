//! Famidash, as the NES game it is.
//!
//! The native tilemap port was a reconstruction and never became 1:1. This
//! app runs the actual Famidash ROM in a NES core, so the menu, the levels,
//! the portals, the music and the physics are the game's own.

mod app;
mod audio;
pub mod core;
mod palette;

pub use app::FamidashZero;
