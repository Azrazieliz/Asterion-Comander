//! Owned compilation boundary for the same Control native language,
//! semantic inference, planning and static artifact understanding. The
//! authenticated root still owns the Interaction, cancellation and effects.
#![recursion_limit = "512"]
pub mod cognition;
pub use control_voice_core::voice;
pub mod foundation {pub const WP09_REVISION:&str="0fdb60ae13975f1c1f4b2d9d5e711a82123082fe";}
pub mod wire_extent;
pub mod shared_services;
pub mod source_activity_lifecycle;
