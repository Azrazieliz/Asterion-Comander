//! Task continuity projects actual independently admitted source semantics,
//! not re-parsed task titles or generated candidate text. Conditions,
//! desires, alternatives and hypothetical constituents remain distinguishable;
//! their current factual assessment never establishes task completion.
use super::*;
use crate::cognition::semantic::meaning_graph::{Expression,Qualification,ScopeMode,SpeechForce,Admission};
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Context{role:String,anchor:String,qualified_component:bool,negative:bool}
pub(super) fn acquire(s:&Interaction,task_kind:&str,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8)>memory{return Ok((vec![],Value::Null));}
 let Some((graph,roots))=super::super::super::meaning_context::accepted_query_projection(s)?else{return Ok((vec![],Value::Null));};
 let scope=super::scope_dag::acquire(s,&graph,&roots,grant,c)?;
 let mut pending=Vec::new();for root in roots{if graph.alternatives.iter().any(|a|a.expression==root&&a.admission==Admission::CompetingCompleteReading){continue;}pending.push((root.clone(),Context{role:if task_kind=="goal"{"desired-goal-condition".into()}else{"original-task-declaration".into()},anchor:root,qualified_component:false,negative:false}));}
 let mut visited=BTreeSet::new();let mut result=vec![];let mut extent=0u64;
 while let Some((id,context))=pending.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source objective semantic projection".into());}if !visited.insert((id.clone(),context.clone())){continue;}
  let Some(node)=graph.expressions.get(&id)else{continue;};
  if matches!(node.qualification,Qualification::CompetingInterpretation|Qualification::Unresolved)||node.scope.mode==ScopeMode::Unresolved{continue;}
  let related=|role:&str,qualified:bool,negative:bool|Context{role:role.into(),anchor:id.clone(),qualified_component:context.qualified_component||qualified,negative};
  match &node.expression{
   Expression::Atom{atom,..}=>{
    let pins=node.source_pins.iter().filter_map(|p|graph.sources.get(p).map(|v|json!({"actualSourcePinIdentity":p,"actualSourcePin":v}))).collect::<Vec<_>>();
    if !pins.iter().any(|p|p["actualSourcePin"]["root"]==s.source){continue;}
    let mut a=atom.clone();if context.negative&&!context.qualified_component{a.negative=!a.negative;}
    if a.validate(true).is_err(){continue;}let roots=pins.iter().filter_map(|p|p["actualSourcePin"]["root"].as_str()).collect::<BTreeSet<_>>();
    let source=json!({"source":s.source,"sourceRoots":roots,"actualOriginalOwnerScope":node.scope,"actualSourcePinReceipts":pins,"actualOriginalExpressionId":id,"actualOriginalNativeExpression":node.expression,"actualOriginalQualification":node.qualification,"actualOriginalSemanticRole":context.role,"actualSourceScopeAnchor":context.anchor,"actualSourceScopeAnchorExpression":graph.expressions.get(&context.anchor).map(|v|&v.expression),"actualConstituentUnderComplexScope":context.qualified_component,"actualOuterNegativeScope":context.negative,"actualSourceConditionNotObserved":true,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes())});
    if let Some(row)=super::condition(s,a,&context.role,source,c){extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));if extent>memory/4{return Err("E_RESOURCE: native source task condition projection memory".into());}result.push(row);}
   }
   Expression::Goal{desired,conditions,constraints}=>{pending.push((desired.clone(),related("desired-goal-condition",false,false)));for child in conditions{pending.push((child.clone(),related("original-goal-prerequisite",false,false)));}for child in constraints{pending.push((child.clone(),related("original-goal-constraint",false,false)));}}
   Expression::Speech{force,content,..}=>{if matches!(force,SpeechForce::Goal|SpeechForce::Plan|SpeechForce::Assert|SpeechForce::Correct|SpeechForce::Report){pending.push((content.clone(),context.clone()));}}
   Expression::All{children}=>{for child in children{pending.push((child.clone(),context.clone()));}}
   Expression::Any{children}=>{for child in children{pending.push((child.clone(),related("original-task-alternative-constituent",true,false)));}}
   Expression::Conditional{guard,consequence,..}=>{pending.push((guard.clone(),related("original-task-conditional-guard",true,false)));pending.push((consequence.clone(),related("original-task-conditional-consequence",true,false)));}
   Expression::Modal{content,condition,..}=>{pending.push((content.clone(),related("original-task-modal-constituent",true,false)));if let Some(x)=condition{pending.push((x.clone(),related("original-task-modal-condition",true,false)));}}
   Expression::Hypothetical{assumptions,retract,..}=>{if let Some(x)=assumptions{pending.push((x.clone(),related("original-task-hypothetical-assumption",true,false)));}if let Some(x)=retract{pending.push((x.clone(),related("original-task-hypothetical-retraction",true,false)));}}
   Expression::Quantified{restriction,conclusion,..}=>{pending.push((restriction.clone(),related("original-task-quantified-restriction",true,false)));pending.push((conclusion.clone(),related("original-task-quantified-conclusion",true,false)));}
   Expression::Not{child}=>{let atomic=graph.expressions.get(child).is_some_and(|p|matches!(&p.expression,Expression::Atom{..}));pending.push((child.clone(),related(&context.role,!atomic,!context.negative)));}
   Expression::Attributed{content,..}=>{pending.push((content.clone(),related("original-task-attributed-constituent",true,false)));}
   Expression::Temporal{left,right,..}=>{pending.push((left.clone(),related("original-task-temporal-left",true,false)));pending.push((right.clone(),related("original-task-temporal-right",true,false)));}
   Expression::Causal{causes,result:effect,..}=>{for child in causes{pending.push((child.clone(),related("original-task-causal-prerequisite",true,false)));}pending.push((effect.clone(),related("original-task-causal-consequence",true,false)));}
   // Query outcomes, source alternatives and lexical equivalence do not
   // introduce new task conditions; they retain their separate graph scope.
   _=>{}
  }
 }Ok((result,scope))
}
