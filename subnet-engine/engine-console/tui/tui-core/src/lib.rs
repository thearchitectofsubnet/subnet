//! Shared building blocks for every console TUI package.
//!
//! Each package keeps only its own screens and state; the elements they
//! are drawn from (popup geometry here, boxes/widgets as they are
//! extracted) live in this crate, so updating an element here updates
//! every TUI at once.

pub mod geometry;
pub mod text;

pub use geometry::{
    centered_rect_fixed, centered_rect_percent, centered_rect_percent_min,
};
