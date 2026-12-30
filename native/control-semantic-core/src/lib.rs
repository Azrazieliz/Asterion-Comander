//! Single owned native semantic evidence, proof and MeaningGraph kernel shared
//! by Control ordinary intelligence and native engineering. The canonical
//! source files are compiled here once; no model, world state or authority
//! originates at this compilation boundary.
#![recursion_limit = "512"]
#[path="../../control-intelligence/src/cognition/semantic/terms.rs"] pub mod terms;
#[path="../../control-intelligence/src/cognition/semantic/reason.rs"] pub mod reason;
#[path="../../control-intelligence/src/cognition/semantic/proof.rs"] mod proof;
#[path="../../control-intelligence/src/cognition/semantic/delta_join.rs"] mod delta_join;
#[path="../../control-intelligence/src/cognition/semantic/demand.rs"] mod demand;
#[path="../../control-intelligence/src/cognition/semantic/base_index.rs"] pub mod base_index;
#[path="../../control-intelligence/src/cognition/semantic/meaning_graph.rs"] pub mod meaning_graph;
pub mod source_dependency;
pub mod source_activity_lifecycle;
pub use terms::{Atom,Bindings,variables,substitute,substitute_atom,unify_atom,unify};
pub use reason::{Belief,Epistemic,Fact,Interval,Rule,ReasonState};
