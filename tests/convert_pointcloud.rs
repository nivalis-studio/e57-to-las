//! Runs in its own process, because rayon's global pool is process-wide.

// `build_global` is how the test sees whether the global pool is still free.
#![allow(clippy::expect_used, clippy::disallowed_methods)]

use std::path::Path;

use e57_to_las::{Error, LasVersion, convert_pointcloud};

const BUNNY: &str = "examples/bunnyDouble.e57";

#[test]
fn leaves_the_global_rayon_pool_to_the_caller_and_returns_typed_errors() {
    let pointcloud = e57::E57Reader::from_file(BUNNY)
        .expect("Run `git lfs pull` to retrieve the test fixture")
        .pointclouds()
        .remove(0);
    let dir = tempfile::tempdir().expect("temp dir");
    let convert = |input: &str| {
        convert_pointcloud(
            0,
            &pointcloud,
            Path::new(input),
            dir.path(),
            &LasVersion::default(),
        )
    };

    convert(BUNNY).expect("conversion failed");
    assert!(dir.path().join("las").join("0.las").is_file());

    let err = convert("missing.e57").expect_err("missing input should fail");
    let typed = err.downcast_ref::<Error>().is_some();
    let pool = rayon::ThreadPoolBuilder::new().build_global();
    assert!(
        typed && pool.is_ok(),
        "typed error: {typed}, global pool: {pool:?}"
    );
}
