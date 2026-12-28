//! A Rust lib to convert E57 point cloud files to LAS format.

#![forbid(unsafe_code)]
#![deny(
    clippy::panic,
    clippy::expect_used,
    clippy::large_stack_arrays,
    clippy::large_types_passed_by_value
)]
#![warn(clippy::unwrap_used)]

mod convert_file;
mod convert_point;
mod convert_pointcloud;
mod error;
mod las_file;
mod las_transform;
mod las_version;
mod stations;
#[cfg(test)]
mod test_utils;

pub use self::convert_file::{Options, Summary, convert, convert_file};
pub use self::convert_point::convert_point;
pub use self::convert_pointcloud::convert_pointcloud;
pub use error::{Error, Result};
pub use las_version::LasVersion;

/// Compiles the README examples along with the doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
