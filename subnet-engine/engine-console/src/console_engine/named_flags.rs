//! Re-exports signature-aware named flag helpers from `-protocol`.
//!
//! Kept as a thin module so existing `crate::_engine::named_flags::…` call sites stay stable.

pub use crate::_engine::_protocol::engine::named_flags::*;
