//! An owned compiler partition of the single Control native runtime.
//! The canonical voice sources and their exact host validation are unchanged.
//! No audio device access, new provider, or independent intelligence resides here.
#![recursion_limit = "512"]
#[path="../../control-intelligence/src/voice/mod.rs"]
pub mod voice;

/// Internal link-time provenance: an old independently cached voice rlib
/// must not be used by a newly built root with a different source tree.
pub fn exact_control_build_identity(revision:&str,tree:&str,inputs:&str)->bool{
 revision==env!("CONTROL_BUILD_REVISION")&&tree==env!("CONTROL_BUILD_TREE")&&inputs==env!("CONTROL_BUILD_INPUTS_SHA256")
}
