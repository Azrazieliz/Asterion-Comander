//! Shared representation for organizing evidence already selected by a native
//! verifier. Propositional content, support/contradiction and rhetorical
//! adjacency are distinct fields. No implicit causation, truth or execution
//! authority is acquired by making a coherent paragraph. Sources remain the
//! upstream verifier's responsibility.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone)]struct Clause{index:usize,predicate:String,arguments:Vec<String>,negative:bool,direct:bool,conflict:bool}
impl Clause{
 fn read(i:usize,row:&Value)->Option<Self>{if row["text"].as_str().is_none_or(|v|v.is_empty()||v.len()>4096){return None;}let a=&row["atom"];let predicate=a["predicate"].as_str()?.to_owned();if predicate.is_empty()||predicate.len()>128{return None;}let args=a["arguments"].as_array()?;if args.is_empty()||args.len()>8{return None;}
 let arguments=args.iter().enumerate().filter_map(|(i,x)|{if predicate=="be"&&i==1{None}else{x.as_str().map(str::to_owned)}}).filter(|v|!matches!(v.as_str(),"i"|"me"|"you"|"we"|"us")&&!v.is_empty()&&v.len()<=512).collect();
 let conflict=row["contraryEvidence"].as_array().is_some_and(|x|!x.is_empty())||row["status"]=="inconsistent";
 Some(Self{index:i,predicate,arguments,negative:a["negative"].as_bool()?,direct:row["direct"].as_bool().unwrap_or(true),conflict})
 }
 fn head(&self)->Option<&str>{self.arguments.first().map(String::as_str)}
 fn linked(&self,other:&Self)->usize{self.arguments.iter().collect::<BTreeSet<_>>().intersection(&other.arguments.iter().collect()).count()}
}
fn link(a:&Clause,b:&Clause)->Option<(&'static str,i32)>{
 if a.direct!=b.direct||a.conflict||b.conflict{return None;}let same=a.linked(b);if same==0{return None;}
 let shared_subject=a.head().is_some()&&a.head()==b.head();let role_continuity=a.arguments.last().is_some_and(|v|Some(v.as_str())==b.head());let parallel=a.predicate==b.predicate;
 let (kind,weight)=if a.negative!=b.negative&&a.predicate==b.predicate&&a.arguments==b.arguments{("opposing-proposition-polarity",34)}else if shared_subject{("shared-source-subject",16)}else if role_continuity{("source-object-to-subject-continuity",12)}else if parallel{("parallel-source-relation",9)}else{("shared-source-participant",6)};
 Some((kind,weight+same.min(4)as i32*2))
}
fn relevance(a:&Clause,topic:Option<&str>)->i32{let focus=topic.is_some_and(|v|a.arguments.iter().any(|t|t==v));let subject=topic.is_some()&&a.head()==topic;3*(focus as i32)+3*(subject as i32)+if a.predicate=="be"{2}else{0}}
/// Construct a complete content plan even when the optional rhetorical
/// search runs out of work. The original source order is the fallback;
/// the grant limits candidate comparisons, never proposition coverage.
pub fn plan_with_work(rows:&[Value],topic:Option<&str>,work:u64)->Option<Value>{
 if rows.is_empty(){return None;}let c=rows.iter().enumerate().map(|(i,r)|Clause::read(i,r)).collect::<Option<Vec<_>>>()?;
 let mut postings=BTreeMap::<(bool,String),BTreeSet<usize>>::new();
 for clause in &c{if !clause.conflict{for identity in &clause.arguments{postings.entry((clause.direct,identity.clone())).or_default().insert(clause.index);}}}
 let mut groups=vec![];let mut edges=vec![];let mut used=0u64;
 for direct in [true,false]{
  let mut remaining=c.iter().filter(|v|v.direct==direct).map(|v|v.index).collect::<BTreeSet<_>>();
  let mut starts=remaining.iter().copied().collect::<Vec<_>>();starts.sort_by_key(|&i|(std::cmp::Reverse(relevance(&c[i],topic)),i));let mut position=0usize;
  while !remaining.is_empty(){
   while position<starts.len()&&!remaining.contains(&starts[position]){position+=1;}
   let first=*starts.get(position)?;remaining.remove(&first);
   let mut row=vec![first];let mut paths=vec![];
   let mut last=first;
   while used<work&&!c[last].conflict{
    let mut best:Option<(i32,usize,&'static str)>=None;let mut compared=BTreeSet::new();
    'roles:for arg in &c[last].arguments{if let Some(items)=postings.get(&(direct,arg.clone())){for &j in items{
     if used>=work{break 'roles;}used+=1;
     if !remaining.contains(&j)||!compared.insert(j){continue;}
     if let Some((kind,weight))=link(&c[last],&c[j]){if best.is_none_or(|(w,i,_)|weight>w||weight==w&&j<i){best=Some((weight,j,kind));}}
    }}}
    let Some((weight,j,kind))=best else{break;};remaining.remove(&j);row.push(j);paths.push(json!({"between":[last,j],"kind":kind}));
    edges.push(json!({"from":last,"to":j,"kind":kind,"presentationPreference":weight,"worldCausationAsserted":false}));last=j;
   }
   groups.push(json!({"direct":direct,"sourceClauseIndices":row,"rhetoricalTransitions":paths,"containsOriginalConflictQualifier":row.iter().any(|&j|c[j].conflict),"canAttemptVerifiedSurfaceComposition":row.iter().all(|&j|!c[j].conflict)}));
  }
 }
 let found=groups.iter().flat_map(|g|g["sourceClauseIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<Vec<_>>();if found.len()!=rows.len()||found.iter().collect::<BTreeSet<_>>().len()!=rows.len(){return None;}
 Some(json!({"schema":"asterion.control.proof-grounded-discourse-content-plan/1","originalClauseCount":rows.len(),"groups":groups,"sourceParticipantAdjacency":edges,"actualAdjacencyComparisons":used,"actualOptionalOrderingBudgetExhausted":used>=work,"actualAdjacencyPathsNotExhaustive":true,"allOriginalClausesExactlyOnce":true,"sourceTruthInheritedFromCallerNotEstablishedHere":true,"newWorldRelationCreated":false,"probabilisticRhetoricModelAdopted":false,"externalEffectsAuthorized":false}))
}
pub fn plan(rows:&[Value],topic:Option<&str>)->Option<Value>{plan_with_work(rows,topic,(rows.len()as u64).saturating_mul(64))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn connected_discourse_retains_every_witness_and_qualifier(){let rows=vec![
  json!({"atom":{"predicate":"repair","arguments":["vera","nova"],"negative":false},"text":"Vera repairs Nova.","sources":["r1"],"direct":true}),
  json!({"atom":{"predicate":"serve","arguments":["lyra","paris"],"negative":false},"text":"Lyra serves Paris.","sources":["r2"],"direct":false}),
  json!({"atom":{"predicate":"test","arguments":["nova","module"],"negative":false},"text":"Nova tests the module.","sources":["r3"],"direct":true}),
  json!({"atom":{"predicate":"host","arguments":["paris","site"],"negative":false},"text":"Paris hosts the site.","sources":["r4"],"direct":false}),
  json!({"atom":{"predicate":"trust","arguments":["nova","vera"],"negative":false},"text":"Conflicting evidence concerns Nova's trust.","sources":["r5"],"direct":true,"contraryEvidence":[{"sources":["r6"]}]})
 ];let p=plan(&rows,Some("vera")).unwrap();let gs=p["groups"].as_array().unwrap();assert_eq!(gs.len(),3);assert_eq!(gs[0]["sourceClauseIndices"],json!([0,2]));assert_eq!(gs[1]["sourceClauseIndices"],json!([4]));assert_eq!(gs[2]["sourceClauseIndices"],json!([1,3]));assert!(gs[1]["containsOriginalConflictQualifier"]==true&&gs[1]["canAttemptVerifiedSurfaceComposition"]==false);assert!(p["allOriginalClausesExactlyOnce"]==true&&p["newWorldRelationCreated"]==false);}
}
