//! Text fitting lives in tui-core now (shared by every TUI package);
//! this module re-exports it so existing `crate::text_fit::` call sites
//! keep working unchanged.

pub use tui_core::text::*;
