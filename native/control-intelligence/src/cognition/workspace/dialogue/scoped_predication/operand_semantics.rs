//! Renewable original-source operand equivalence and containment. A typed
//! nominal role is not a language-specific string: its grammatical scope,
//! independently qualified lexical concept, identity, and modifier trees
//! are compared together. The same agenda serves ordinary questions,
//! coordinated participant groups, and exact owner correction alignment.
use super::*;
#[derive(Clone,Copy,Serialize,Deserialize,PartialEq,Eq)]
pub(super) enum Mode{Query,Correction}
#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="kind")]
enum Task{
 Pair{source:Value,requested:Value},
 Members{source:Vec<Value>,requested:Vec<Value>,position:usize,used:BTreeSet<usize>,next:usize},
 Qualifiers{join:nested_query::Join,proof:Value}
}
#[derive(Clone,Serialize,Deserialize)]
struct Branch{tasks:Vec<Task>,bindings:Bindings,identity_unresolved:bool,scope_unresolved:bool,proofs:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Join{mode:Mode,frontier:Vec<Branch>}
pub(super) enum Progress{Pending,Absent,Proved{bindings:Bindings,identity_unresolved:bool,scope_unresolved:bool,proofs:Vec<Value>}}
fn mode(v:&Value)->&str{v["mode"].as_str().unwrap_or("")}
fn entity(v:&Value)->bool{matches!(mode(v),"named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal")&&matches!(v["term"],Value::String(_)|Value::Number(_)|Value::Bool(_))}
fn description(v:&Value)->bool{matches!(mode(v),"existential-description"|"definite-description"|"source-bare-description")}
fn same_entity(a:&Value,b:&Value)->bool{entity(a)&&entity(b)&&a["term"]==b["term"]&&(mode(a)=="source-literal")==(mode(b)=="source-literal")&&(!a["grammaticalNumber"].is_string()||!b["grammaticalNumber"].is_string()||a["grammaticalNumber"]==b["grammaticalNumber"])}
fn canonical(v:&Value)->Value{let mut x=v.clone();if let Some(row)=x.as_object_mut(){row.remove("display");row.remove("actualNominalHeadPartOfSpeech");if matches!(row.get("mode").and_then(Value::as_str),Some("named-entity"|"source-resolved-entity"|"exact-entity")){row.insert("mode".into(),json!("exact-entity"));}}x}
fn qualifiers(source:&Value,requested:&Value)->Option<nested_query::Join>{let a=source["constraints"].as_array()?;let b=requested["constraints"].as_array()?;if a.len()!=b.len(){return None;}nested_query::start(&json!({"mandatorySourceModifiers":a}),&json!({"mandatorySourceModifiers":b}),true)}
impl Join{
 pub(super) fn start(source:&Value,requested:&Value,bindings:&Bindings,mode:Mode)->Self{Self{mode,frontier:vec![Branch{tasks:vec![Task::Pair{source:source.clone(),requested:requested.clone()}],bindings:bindings.clone(),identity_unresolved:false,scope_unresolved:false,proofs:vec![]}]}}
 pub(super) fn step(&mut self,banks:&mut concept_projection::Banks,c:&AtomicBool)->Result<Progress,String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source operand alignment".into());}let Some(mut branch)=self.frontier.pop()else{return Ok(Progress::Absent);};let Some(task)=branch.tasks.pop()else{return Ok(Progress::Proved{bindings:branch.bindings,identity_unresolved:branch.identity_unresolved,scope_unresolved:branch.scope_unresolved,proofs:branch.proofs});};
  match task{
   Task::Pair{source,requested}=>{
    match(nominal_coordination::group(&source),nominal_coordination::group(&requested)){
     (Some(a),Some(b))=>{let Some((left,right))=a["members"].as_array().zip(b["members"].as_array())else{return Ok(Progress::Pending);};if a["operator"]!=b["operator"]||left.len()!=right.len()||left.is_empty(){return Ok(Progress::Pending);}branch.proofs.push(json!({"actualOriginalNominalGroupOperator":a["operator"],"actualWholeGroupMemberCount":left.len(),"actualNoPredicateDistributionInferred":true}));if a["operator"]=="source-attachment-unresolved"{if a["originalAttachmentSequence"]!=b["originalAttachmentSequence"]{return Ok(Progress::Pending);}branch.scope_unresolved=true;for (x,y) in left.iter().zip(right).rev(){branch.tasks.push(Task::Pair{source:x.clone(),requested:y.clone()});}}else{branch.tasks.push(Task::Members{source:left.clone(),requested:right.clone(),position:0,used:BTreeSet::new(),next:0});}self.frontier.push(branch);return Ok(Progress::Pending);},
     (None,Some(_))=>return Ok(Progress::Pending),_=>{}
    }
    if self.mode==Mode::Query{if let Some(uncertain)=evaluation::operand_match(&source,&requested,&mut branch.bindings)?{branch.identity_unresolved|=uncertain;branch.proofs.push(json!({"actualOriginalOperandAlignment":"exact-native-identity-or-constraint-containment","actualOriginalRoleScopePreserved":true}));self.frontier.push(branch);return Ok(Progress::Pending);}}
    else if canonical(&source)==canonical(&requested){branch.identity_unresolved|=mode(&source)=="definite-description";branch.proofs.push(json!({"actualOriginalCanonicalOperandEqual":true}));self.frontier.push(branch);return Ok(Progress::Pending);}
    // No target interpretation may be selected based on an answer or on a
    // word's distributional proximity. Qualify every original lexical sense
    // of each source identity, or keep the relation unresolved.
    let mut proof=if same_entity(&source,&requested){json!({"actualExactSameSourceResolvedEntity":source["term"],"actualNamedAndResolvedRoleRepresentationsEquivalent":true})}
    else if description(&source)&&(mode(&source)==mode(&requested)||self.mode==Mode::Query&&mode(&requested)=="query-variable")&&source["grammaticalNumber"]==requested["grammaticalNumber"]&&source["actualNominalHeadPartOfSpeech"]==requested["actualNominalHeadPartOfSpeech"]{
     let Some(part)=source["actualNominalHeadPartOfSpeech"].as_str()else{return Ok(Progress::Pending);};let head=match banks.exact_tree_lexical(&source["head"],&requested["head"],part,c){Ok(v)=>v,Err(e)=>{branch.tasks.push(Task::Pair{source,requested});self.frontier.push(branch);return Err(e);}};let head=if let Some(head)=head{head}else if self.mode==Mode::Query&&part=="NOUN"{match banks.conditional_nominal_identity(&source["head"],&requested["head"],c){Ok(Some(head))=>{branch.scope_unresolved=true;head},Ok(None)=>return Ok(Progress::Pending),Err(e)=>{branch.tasks.push(Task::Pair{source,requested});self.frontier.push(branch);return Err(e);}}}else{return Ok(Progress::Pending);};branch.identity_unresolved|=mode(&source)=="definite-description";if branch.scope_unresolved{json!({"actualConditionalOriginalDescriptionConcept":head,"actualDescriptionScopeUnchangedNotEntityIdentity":true})}else{json!({"actualExactOriginalDescriptionConcept":head,"actualDescriptionScopeUnchangedNotEntityIdentity":true})}
    }else{return Ok(Progress::Pending);};
    if self.mode==Mode::Query&&mode(&requested)=="query-variable"&&!semantic::unify(&requested["term"],&source["term"],&mut branch.bindings)?{return Ok(Progress::Pending);}
    if source["constraints"]==requested["constraints"]{proof["actualExactOriginalQualifierScope"]=json!(true);branch.proofs.push(proof);self.frontier.push(branch);}
    else if let Some(join)=qualifiers(&source,&requested){branch.tasks.push(Task::Qualifiers{join,proof});self.frontier.push(branch);}
   },
   Task::Qualifiers{mut join,proof}=>match join.step(banks,c){
    Ok(nested_query::Progress::Pending)=>{branch.tasks.push(Task::Qualifiers{join,proof});self.frontier.push(branch);},
    Ok(nested_query::Progress::Complete)=>{},
    Ok(nested_query::Progress::Binding{bindings,unresolved,proofs})=>{
     let mut continuation=branch.clone();continuation.tasks.push(Task::Qualifiers{join,proof:proof.clone()});self.frontier.push(continuation);
     let mut compatible=true;for(name,value)in bindings{if !semantic::unify(&json!({"var":name}),&value,&mut branch.bindings)?{compatible=false;break;}}if compatible&&!(self.mode==Mode::Correction&&unresolved){branch.identity_unresolved|=unresolved;let mut proof=proof;proof["actualCompleteDescriptionQualifierEquivalence"]=json!(proofs);branch.proofs.push(proof);self.frontier.push(branch);}
    },Err(e)=>{branch.tasks.push(Task::Qualifiers{join,proof});self.frontier.push(branch);return Err(e);}
   },
   Task::Members{source,requested,position,used,next}=>{if position==requested.len(){if used.len()==source.len(){self.frontier.push(branch);}}else if next<source.len(){let mut later=branch.clone();later.tasks.push(Task::Members{source:source.clone(),requested:requested.clone(),position,used:used.clone(),next:next+1});self.frontier.push(later);if !used.contains(&next)&&!(0..next).any(|i|!used.contains(&i)&&source[i]==source[next]){let mut used=used;used.insert(next);branch.tasks.push(Task::Members{source:source.clone(),requested:requested.clone(),position:position+1,used,next:0});branch.tasks.push(Task::Pair{source:source[next].clone(),requested:requested[position].clone()});self.frontier.push(branch);}}}
  }Ok(Progress::Pending)
 }
}
