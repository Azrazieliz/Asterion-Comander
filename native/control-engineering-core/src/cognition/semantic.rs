//! Engineering and ordinary intelligence use the same actual native graph
//! types and canonical proof implementation, compiled only once.
pub(crate) use control_semantic_core::meaning_graph;
pub use control_semantic_core::{Atom,Bindings,variables,substitute,substitute_atom,unify_atom,unify,Belief,Epistemic,Fact,Interval,Rule,ReasonState};
