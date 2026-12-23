//! Source-aligned original semantic frame candidate; no automatic meaning
//! acceptance, facts, or external effects. Frames remain applicable only
//! where their original evidence is retained in the current owned model.
use crate::{StructureModel,Result,meaning::{self,Bank}};
use std::sync::OnceLock;
pub const FRAME_REVISION:&str="b7c374f0fbcfb1b293572d904af23bd99574334ee1db47e0ef9167a99ebfcee2";
static FRAME:OnceLock<Result<Bank>>=OnceLock::new();
pub fn bank(structure:&StructureModel)->Result<&'static Bank>{
    let record=FRAME.get_or_init(||{let value:Bank=serde_json::from_str(include_str!("../assets/project-semantic-frame-bank.json")).map_err(|e|format!("E_SEMANTIC_FRAME: {e}"))?;
        meaning::validate_bank(structure,&value)?;if value.revision!=FRAME_REVISION{return Err("E_SCOPE: embedded original frame bank changed".into());}Ok(value)});
    record.as_ref().map_err(Clone::clone)
}
