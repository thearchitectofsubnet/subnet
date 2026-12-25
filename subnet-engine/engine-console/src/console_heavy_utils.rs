#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "_heavy_utils__endian")]
pub mod endian;
#[cfg(feature = "_heavy_utils__merge")]
pub mod merge;
#[cfg(feature = "_heavy_utils__yaml")]
pub mod yaml;

#[cfg(test)]
#[allow(unused_imports)]
#[macro_use]
extern crate _test_support;

#[cfg(test)]
use crate::_heavy_utils::_test_support::harness::main;
