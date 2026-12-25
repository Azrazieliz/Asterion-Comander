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
#[derive(Clone)]struct Path{order:Vec<usize>,mask:u32,weight:i32}
fn ordered(c:&[Clause],members:&[usize],topic:Option<&str>)->Vec<usize>{
 if members.len()<2{return members.to_vec();}let mut beam=members.iter().enumerate().map(|(i,&j)|Path{order:vec![j],mask:1<<i,weight:relevance(&c[j],topic)}).collect::<Vec<_>>();
 // Bounded content-order beam. Interest is participant continuity across
 // already-established propositions, not lexical claims added to the proof.
 for _ in 1..members.len(){let mut next=BTreeMap::<(u32,usize),Path>::new();for p in &beam{let last=*p.order.last().unwrap();for(i,&j)in members.iter().enumerate(){if p.mask&(1<<i)!=0{continue;}let mut q=p.clone();q.mask|=1<<i;q.order.push(j);q.weight+=link(&c[last],&c[j]).map(|x|x.1).unwrap_or(-10);let key=(q.mask,j);if next.get(&key).is_none_or(|old|q.weight>old.weight||q.weight==old.weight&&q.order<old.order){next.insert(key,q);}}}
  beam=next.into_values().collect();beam.sort_by(|a,b|b.weight.cmp(&a.weight).then(a.order.cmp(&b.order)));beam.truncate(96);
 }
 beam.into_iter().next().map(|p|p.order).unwrap_or_else(||members.to_vec())
}
pub fn plan(rows:&[Value],topic:Option<&str>)->Option<Value>{
 if rows.is_empty()||rows.len()>24{return None;}let c=rows.iter().enumerate().map(|(i,r)|Clause::read(i,r)).collect::<Option<Vec<_>>>()?;
 let mut groups=vec![];let mut edges=vec![];let mut assigned=BTreeSet::new();
 for i in 0..c.len(){for j in 0..c.len(){if i==j{continue;}if let Some((kind,weight))=link(&c[i],&c[j]){edges.push(json!({"from":c[i].index,"to":c[j].index,"kind":kind,"presentationPreference":weight,"worldCausationAsserted":false}));}}}
 // Keep the intended answer's own focus ahead of related context. A
 // contrary-evidence qualifier stays with its original proposition.
 for direct in [true,false]{for i in 0..c.len(){if c[i].direct!=direct||!assigned.insert(i){continue;}let mut members=vec![i];let mut k=0;while k<members.len(){let j=members[k];for n in 0..c.len(){if !assigned.contains(&n)&&link(&c[j],&c[n]).is_some(){assigned.insert(n);members.push(n);}}k+=1;}
  let order=ordered(&c,&members,topic);let mut runs=Vec::<Vec<usize>>::new();for j in order{if runs.last().and_then(|v|v.last()).is_some_and(|&last|link(&c[last],&c[j]).is_some()){runs.last_mut().unwrap().push(j);}else{runs.push(vec![j]);}}
  for row in runs{let paths=row.windows(2).filter_map(|p|link(&c[p[0]],&c[p[1]]).map(|(kind,_)|json!({"between":[p[0],p[1]],"kind":kind}))).collect::<Vec<_>>();groups.push(json!({"direct":direct,"sourceClauseIndices":row,"rhetoricalTransitions":paths,"containsOriginalConflictQualifier":row.iter().any(|&j|c[j].conflict),"canAttemptVerifiedSurfaceComposition":row.iter().all(|&j|!c[j].conflict)}));}
 }}
 let found=groups.iter().flat_map(|g|g["sourceClauseIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<Vec<_>>();if found.len()!=rows.len()||found.iter().collect::<BTreeSet<_>>().len()!=rows.len(){return None;}
 Some(json!({"schema":"asterion.control.proof-grounded-discourse-content-plan/1","originalClauseCount":rows.len(),"groups":groups,"sourceParticipantAdjacency":edges,"allOriginalClausesExactlyOnce":true,"sourceTruthInheritedFromCallerNotEstablishedHere":true,"newWorldRelationCreated":false,"probabilisticRhetoricModelAdopted":false,"externalEffectsAuthorized":false}))
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn connected_discourse_retains_every_witness_and_qualifier(){let rows=vec![
  json!({"atom":{"predicate":"repair","arguments":["vera","nova"],"negative":false},"text":"Vera repairs Nova.","sources":["r1"],"direct":true}),
  json!({"atom":{"predicate":"serve","arguments":["lyra","paris"],"negative":false},"text":"Lyra serves Paris.","sources":["r2"],"direct":false}),
  json!({"atom":{"predicate":"test","arguments":["nova","module"],"negative":false},"text":"Nova tests the module.","sources":["r3"],"direct":true}),
  json!({"atom":{"predicate":"host","arguments":["paris","site"],"negative":false},"text":"Paris hosts the site.","sources":["r4"],"direct":false}),
  json!({"atom":{"predicate":"trust","arguments":["nova","vera"],"negative":false},"text":"Conflicting evidence concerns Nova's trust.","sources":["r5"],"direct":true,"contraryEvidence":[{"sources":["r6"]}]})
 ];let p=plan(&rows,Some("vera")).unwrap();let gs=p["groups"].as_array().unwrap();assert_eq!(gs.len(),3);assert_eq!(gs[0]["sourceClauseIndices"],json!([0,2]));assert_eq!(gs[1]["sourceClauseIndices"],json!([4]));assert_eq!(gs[2]["sourceClauseIndices"],json!([1,3]));assert!(gs[1]["containsOriginalConflictQualifier"]==true&&gs[1]["canAttemptVerifiedSurfaceComposition"]==false);assert!(p["allOriginalClausesExactlyOnce"]==true&&p["newWorldRelationCreated"]==false);}
}
