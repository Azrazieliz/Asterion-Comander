//! The engineering architecture proof uses the canonical native source graph
//! types and proof rules, not a second or externally supplied semantic model.
#[path="../../../control-intelligence/src/cognition/semantic/terms.rs"] mod terms;
#[path="../../../control-intelligence/src/cognition/semantic/reason.rs"] mod reason;
#[path="../../../control-intelligence/src/cognition/semantic/proof.rs"] mod proof;
#[path="../../../control-intelligence/src/cognition/semantic/delta_join.rs"] mod delta_join;
#[path="../../../control-intelligence/src/cognition/semantic/demand.rs"] mod demand;
#[path="../../../control-intelligence/src/cognition/semantic/base_index.rs"] mod base_index;
#[path="../../../control-intelligence/src/cognition/semantic/meaning_graph.rs"] pub(crate) mod meaning_graph;
pub use terms::{Atom,Bindings,variables,substitute,substitute_atom,unify_atom,unify};
pub use reason::{Belief,Epistemic,Fact,Interval,Rule,ReasonState};
