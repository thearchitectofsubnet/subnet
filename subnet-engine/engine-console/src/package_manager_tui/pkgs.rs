//! Thin adapter: the package read model lives in core
//! `package-manager` (`entry::pkg_read_model`) since the dedupe phase;
//! this module re-exports it so every `pkgs::` call site stays put.

pub use crate::_tui::::entry::pkg_read_model::*;
