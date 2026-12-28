//! Demand-directed traversal over original scoped observations. Edges are
//! exact witnessed shared identities/reference values, not learned causal
//! assertions. Intermediate records need not repeat words from the goal.
use super::*;
use std::collections::VecDeque;
type Candidate=(i64,u64,u64,Value);
fn ref_value(r:&Record)->Option<String>{r.value.as_str().map(|s|s.trim().to_lowercase()).filter(|s|!s.is_empty())}
fn identity(r:&Record)->String{r.subject.trim().to_lowercase()}
fn neighbors(i:usize,records:&[Record],subjects:&BTreeMap<String,Vec<usize>>,incoming:&BTreeMap<String,Vec<usize>>)->Vec<(usize,&'static str)>{
 let r=&records[i];let id=identity(r);let mut out=BTreeSet::new();
 for &j in subjects.get(&id).into_iter().flatten(){if j!=i&&records[j].predicate!=r.predicate{out.insert((j,"shared-exact-original-subject"));}}
 if let Some(v)=ref_value(r){for &j in subjects.get(&v).into_iter().flatten(){if j!=i{out.insert((j,"original-value-refers-to-next-subject"));}}}
 for &j in incoming.get(&id).into_iter().flatten(){if j!=i{out.insert((j,"next-original-value-refers-to-current-subject"));}}
 out.into_iter().collect()
}
pub(super) fn best(records:&[Record],goals:&[Goal],dismissed:&BTreeSet<&str>,remaining:&mut u64,c:&AtomicBool)->Result<Option<Candidate>,String>{
 let mut best:Option<Candidate>=None;
 let mut by_scope=BTreeMap::<(&str,&str),Vec<usize>>::new();
 for (i,r)in records.iter().enumerate(){if useful_epistemic(r)&&scal(&r.value){by_scope.entry((&r.project,&r.scope)).or_default().push(i);}}
 for goal in goals{
  check(c)?;if *remaining==0{break;}
  let Some(rows)=by_scope.get(&(goal.project.as_str(),goal.scope.as_str()))else{continue;};
  let goal_terms=significant_terms(&goal.text);
  if goal_terms.is_empty(){continue;}
  let mut subjects=BTreeMap::<String,Vec<usize>>::new();let mut incoming=BTreeMap::<String,Vec<usize>>::new();
  let mut matched=BTreeMap::<usize,BTreeSet<String>>::new();
  for &i in rows{if *remaining==0{break;}*remaining-=1;let r=&records[i];subjects.entry(identity(r)).or_default().push(i);if let Some(v)=ref_value(r){incoming.entry(v).or_default().push(i);}let overlap=words(r).intersection(&goal_terms).cloned().collect::<BTreeSet<_>>();if !overlap.is_empty(){matched.insert(i,overlap);}}
  for (&start,terms) in &matched{
   check(c)?;if *remaining==0{break;}
   let mut pending=VecDeque::from([start]);let mut parents=BTreeMap::<usize,(usize,&'static str)>::new();let mut seen=BTreeSet::from([start]);
   while let Some(at)=pending.pop_front(){check(c)?;if *remaining==0{break;}*remaining-=1;
    for (next,edge) in neighbors(at,records,&subjects,&incoming){if *remaining==0{break;}*remaining-=1;if !seen.insert(next){continue;}parents.insert(next,(at,edge));pending.push_back(next);
     let Some(other)=matched.get(&next)else{continue;};let combined=terms.union(other).cloned().collect::<BTreeSet<_>>();if combined.len()<2||combined.len()==terms.len().max(other.len()){continue;}
     let mut path=vec![next];let mut chain=Vec::new();let mut current=next;
     while current!=start{let Some(&(previous,kind))=parents.get(&current)else{break;};chain.push(json!({"fromSourceRecordId":records[previous].id,"toSourceRecordId":records[current].id,"originalReferenceKind":kind}));current=previous;path.push(current);}
     if current!=start||path.len()<3{continue;}path.reverse();chain.reverse();
     let original_source_roots=path.iter().flat_map(|&i|records[i].source_ids.iter().cloned()).collect::<BTreeSet<_>>();
     if original_source_roots.len()<2{continue;}
     let path_digests=path.iter().map(|&i|&records[i].digest).collect::<Vec<_>>();
     let chain_pin=asterion_store::persistence::hash(serde_json::to_string(&json!([path_digests,chain])).map_err(|e|e.to_string())?.as_bytes());
     let pair=format!("{}:{}",chain_pin,goal.digest);
     if dismissed.contains(pair.as_str()){continue;}
     let witnesses=path.iter().map(|&i|witness(&records[i])).collect::<Vec<_>>();let now=path.iter().map(|&i|records[i].observed_ms).max().unwrap_or(0);
     let earliest=path.iter().map(|&i|records[i].observed_ms).min().unwrap_or(now);
     let score=(combined.len()as u64).saturating_mul(64).saturating_add(original_source_roots.len()as u64).saturating_sub(path.len()as u64);
     let proposal=json!({"kind":"review-goal-connected-source-observations","pairPin":pair,"project":goal.project,"scope":goal.scope,"subject":records[start].subject,"predicate":records[start].predicate,
      "witnesses":witnesses,"linkedGoal":{"id":goal.id,"digest":goal.digest,"sharedTerms":combined.len()},
      "actualReferenceConnection":{"relation":"original-scoped-multi-record-reference-path","referenceEdges":chain,"exactOriginalSourceRoots":original_source_roots,"originalGoalTerms":combined,"sourceRelationDoesNotEstablishCausalityOrNewFact":true},
      "question":format!("I found {} connected observations that may help with your current objective. Would you like to examine how they fit together?",path.len()),"reviewOnly":true,"contradictionEstablished":false,"actualTimeDifferenceMs":now.saturating_sub(earliest)});
     let candidate=(goal.priority,score,now,proposal);if best.as_ref().is_none_or(|old|(candidate.0,candidate.1,candidate.2)>(old.0,old.1,old.2)){best=Some(candidate);}
    }
   }
  }
 }Ok(best)
}
