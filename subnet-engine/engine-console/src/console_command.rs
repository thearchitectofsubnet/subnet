#![cfg_attr(not(feature = "_command__os"), allow(unused))]
mod roles;
mod bytes;
mod charting;
mod conversions;
mod date;
mod debug;
mod default_context;
mod env;
mod experimental;
#[cfg(feature = "_command__os")]
mod filesystem;
mod filters;
mod generators;
mod hash;
mod help;
mod math;
mod matrix;
mod misc;
mod network;
mod path;
#[cfg(feature = "_command__os")]
mod platform;
mod progress_bar;
#[cfg(feature = "rand")]
mod random;
mod record;
mod semver;
mod shells;
mod sort_utils;
#[cfg(feature = "_command__sqlite")]
mod stor;
mod strings;
#[cfg(feature = "_command__os")]
mod system;
mod viewers;

pub(crate) mod formats;

pub use bytes::*;
pub use charting::*;
pub use conversions::*;
pub use date::*;
pub use debug::*;
pub use default_context::*;
pub use env::*;
pub use experimental::*;
#[cfg(feature = "_command__os")]
pub use filesystem::*;
pub use filters::*;
pub use formats::*;
pub use generators::*;
pub use hash::*;
pub use help::*;
pub use math::*;
pub use matrix::*;
pub use misc::*;
pub use network::*;
pub use path::*;
#[cfg(feature = "_command__os")]
pub use platform::*;
#[cfg(feature = "rand")]
pub use random::*;
pub use record::*;
pub use semver::*;
pub use shells::*;
pub use sort_utils::*;
#[cfg(feature = "_command__sqlite")]
pub use stor::*;
pub use strings::*;
#[cfg(feature = "_command__os")]
pub use system::*;
pub use viewers::*;

#[cfg(feature = "_command__sqlite")]
mod database;

#[cfg(feature = "_command__sqlite")]
pub use database::*;

#[cfg(test)]
#[macro_use]
extern crate _test_support;

#[cfg(test)]
use crate::_command::_test_support::harness::main;
