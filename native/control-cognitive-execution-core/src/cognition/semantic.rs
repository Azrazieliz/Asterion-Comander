//! Shared exact semantic types and canonical inference code.
pub use control_semantic_core::{terms,reason,base_index,meaning_graph,Atom,Bindings,Fact,Interval,Rule,Epistemic,ReasonState,unify,unify_atom,substitute,substitute_atom,variables};
pub use control_semantic_core::terms::{anti_unify,variable,exact_term_posting_key,exact_atom_posting_key};
pub use control_semantic_core::reason::validate_rule;
pub use control_semantic_core::base_index::BaseFactIndex;
#[path="../../../control-intelligence/src/cognition/semantic/learning.rs"] pub mod learning;
#[path="../../../control-intelligence/src/cognition/semantic/causal.rs"] pub mod causal;
#[path="../../../control-intelligence/src/cognition/semantic/relational_induction.rs"] pub mod relational_induction;
#[path="../../../control-intelligence/src/cognition/semantic/context_template.rs"] pub mod context_template;
#[path="../../../control-intelligence/src/cognition/semantic/relational_context_identity.rs"] pub mod relational_context_identity;
#[path="../../../control-intelligence/src/cognition/semantic/conditional_formula.rs"] pub mod conditional_formula;
#[path="../../../control-intelligence/src/cognition/semantic/rule_program.rs"] pub mod rule_program;

pub fn execute_cancelable(q:&serde_json::Value,c:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{crate::shared_services::semantic_dispatch(q,c)}

pub use learning::project_relation;
pub use relational_induction::{freeze_original as freeze_relational_hypotheses,assess_original as assess_relational_hypotheses,predict_conditional as predict_conditional_relational_hypothesis,predict_conditional_measured as predict_conditional_relational_hypothesis_measured,original_relational_input_pin};
