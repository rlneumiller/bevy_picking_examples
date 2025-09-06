//! # Bevy Picking Examples
//!
//! A Bevy game engine example demonstrating custom ray-triangle intersection and bevy built-in picking systems.
//!
//! This library provides components, systems, and utilities for implementing both custom
//! raycasting and built-in picking in Bevy applications.

pub mod components;
pub mod systems;
pub mod resources;
pub mod utils;

// Re-export commonly used items for easier access
pub use components::*;
pub use resources::*;
pub use systems::*;
pub use utils::*;
