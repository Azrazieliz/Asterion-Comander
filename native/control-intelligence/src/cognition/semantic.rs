//! Native semantic working cognition over WP09 values. These are Control-specific
//! working-state contracts, not another package format or source of authority.
pub(crate) use control_semantic_core::{terms,reason,base_index,meaning_graph};
#[path="semantic/learning.rs"] #[cfg(test)] mod learning;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::learning;
#[path="semantic/context_template.rs"] #[cfg(test)] pub(in crate::cognition) mod context_template;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::context_template;
#[path="semantic/causal.rs"] #[cfg(test)] mod causal;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::causal;
#[path="semantic/hypothetical.rs"] mod hypothetical;
#[path="semantic/relational_induction.rs"] #[cfg(test)] mod relational_induction;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::relational_induction;
#[path="semantic/relational_context_identity.rs"] #[cfg(test)] pub(in crate::cognition) mod relational_context_identity;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::relational_context_identity;
#[path="semantic/conditional_formula.rs"] #[cfg(test)] pub(in crate::cognition) mod conditional_formula;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::conditional_formula;
#[path="semantic/rule_program.rs"] #[cfg(test)] pub(in crate::cognition) mod rule_program;
#[cfg(not(test))] pub(in crate::cognition) use control_cognitive_execution_core::cognition::semantic::rule_program;
pub(in crate::cognition) use relational_induction::{freeze_original as freeze_relational_hypotheses,assess_original as assess_relational_hypotheses,predict_conditional as predict_conditional_relational_hypothesis,predict_conditional_measured as predict_conditional_relational_hypothesis_measured,original_relational_input_pin};
pub(crate) use base_index::BaseFactIndex;
pub(crate) use learning::project_relation;
pub use terms::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
pub(crate) use terms::{exact_term_posting_key,exact_atom_posting_key};
pub(crate) use terms::variable;
pub(crate) use reason::validate_rule;
pub use reason::{Belief,Epistemic,Fact,Interval,Rule,ReasonState};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().ok_or("E_TYPE: semantic operation")?{
        "cognition.semantic.reason"|"cognition.semantic.query"|"cognition.semantic.revise"|"cognition.semantic.verify"=>reason::execute(q,cancel),
        "cognition.semantic.unify"=>{let mut b=q.get("bindings").map(|v|serde_json::from_value(v.clone()).map_err(|e|e.to_string())).transpose()?.unwrap_or_default();
            let matches=unify(&q["left"],&q["right"],&mut b)?;Ok(json!({"matches":matches,"bindings":b,"epistemic":"structural-computation"}))},
        "cognition.semantic.generalize"=>{let e=q["examples"].as_array().ok_or("E_TYPE: examples")?;Ok(json!({"pattern":anti_unify(e)?,"epistemic":"hypothesis","independentValidationRequired":true}))},
        "cognition.semantic.acquire"=>if q.get("relationalSources").is_some(){relational_induction::acquire(q,cancel)}else{learning::acquire(q)},
        "cognition.semantic.analogy"=>learning::analogy(q),
        "cognition.semantic.abduce"=>learning::abduce(q,cancel),
        "cognition.semantic.causal"=>causal::execute(q,cancel),
        "cognition.semantic.hypothetical"=>hypothetical::execute(q,cancel),
        _=>Err("E_UNSUPPORTED: semantic operation".into()),
    }
}
#[path="semantic/regression_tests.rs"] #[cfg(test)]mod regression_tests;
