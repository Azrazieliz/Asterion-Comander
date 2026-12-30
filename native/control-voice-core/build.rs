//! Compute the same immutable all-Control source identity as the root native
//! crate. The shared build script recognizes this package and does not add
//! Android accelerator linker directives to this pure audio partition.
include!("../control-intelligence/build.rs");
