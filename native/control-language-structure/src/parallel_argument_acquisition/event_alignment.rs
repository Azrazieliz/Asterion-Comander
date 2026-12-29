//! Open-valency event alignment: recover the unique largest assignment of
//! independently anchored original participants, even when original sentences
//! use different grammatical voices, argument order, or numbers of expressed
//! participants. Source relation/case labels are outputs, never matching cues.
use super::*;
type Slots=Vec<(usize,String)>;
fn slot_label(word:&Word,s:&Sentence,at:usize)->String{let mut cases=s.words.iter().filter(|w|w.head==at+1&&w.relation=="case").map(|w|norm(&w.lemma)).filter(|v|!v.is_empty()&&v!="_").collect::<Vec<_>>();cases.sort();if cases.is_empty(){word.relation.clone()}else{format!("{}[{}]",word.relation,cases.join("+"))}}
fn events(s:&Sentence)->Vec<(usize,Slots)>{
 let mut out=vec![];for (i,w)in s.words.iter().enumerate(){if pos(w)!="VERB"{continue;}let slots=s.words.iter().enumerate().filter(|(k,x)|{
  x.head==i+1&&matches!(x.relation.split(':').next(),Some("nsubj"|"csubj"|"obj"|"iobj"|"obl"|"xcomp"|"ccomp"))&&matches!(pos(x),"NOUN"|"PROPN"|"NUM"|"PRON"|"VERB")&&!s.words.iter().any(|z|z.head==*k+1&&z.relation=="conj")
 }).map(|(k,x)|(k,slot_label(x,s,k))).collect::<Vec<_>>();if slots.len()>=2{out.push((i,slots));}}
 out
}
pub(super) fn document_tokens(s:&Sentence)->BTreeSet<usize>{events(s).into_iter().flat_map(|(i,slots)|std::iter::once(i).chain(slots.into_iter().map(|(j,_)|j))).collect()}
/// Maximum-cardinality bipartite matching via augmenting paths. A
/// complete uniqueness proof removes each chosen edge and checks whether
/// an equal-size alternative exists. Unlike factorial enumeration this
/// accepts arbitrary observed valency within its physical source grant.
fn maximum(matrix:&[Vec<bool>],ban:Option<(usize,usize)>,c:&AtomicBool)->Result<Vec<(usize,usize)>>{
 let n=matrix.len();let m=matrix.first().map_or(0,Vec::len);let mut left=vec![None::<usize>;n];let mut right=vec![None::<usize>;m];
 loop{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native participant matching".into());}
  let mut seen_left=vec![false;n];let mut seen_right=vec![false;m];let mut parent=vec![None::<usize>;m];let mut queue=std::collections::VecDeque::new();
  for i in 0..n{if left[i].is_none(){seen_left[i]=true;queue.push_back(i);}}
  let mut endpoint=None;
  'search:while let Some(i)=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native participant matching".into());}
   for j in 0..m{if !matrix[i][j]||ban==Some((i,j))||left[i]==Some(j)||seen_right[j]{continue;}seen_right[j]=true;parent[j]=Some(i);
    if let Some(next)=right[j]{if !seen_left[next]{seen_left[next]=true;queue.push_back(next);}}else{endpoint=Some(j);break 'search;}
   }
  }
  let Some(mut j)=endpoint else{break;};
  loop{let i=parent[j].ok_or("E_INTEGRITY: original participant augmenting path")?;let prior=left[i];left[i]=Some(j);right[j]=Some(i);if let Some(old)=prior{j=old;}else{break;}}
 }
 Ok(left.into_iter().enumerate().filter_map(|(i,j)|j.map(|j|(i,j))).collect())
}
pub(super) fn unique_partial(matrix:&[Vec<bool>],c:&AtomicBool)->Result<Option<Vec<(usize,usize)>>>{
 if matrix.is_empty()||matrix[0].is_empty()||matrix.iter().any(|r|r.len()!=matrix[0].len()){return Ok(None);}
 let best=maximum(matrix,None,c)?;if best.len()<2{return Ok(None);}
 for &edge in &best{if maximum(matrix,Some(edge),c)?.len()==best.len(){return Ok(None);}}
 Ok(Some(best))
}
pub(super) fn align(foreign:&str,s:&Sentence,t:&Sentence,doc:&str,bank:&mut Sources,memory:u64,c:&AtomicBool)->Result<Vec<Value>>{
 let (a,b)=(events(s),events(t));let mut pairs=vec![];
 for (i,x)in &a{for(j,y)in &b{
  // The existing independently anchored binary study contributes its
  // exact witnesses directly to the shared induction below. Do not repeat
  // the same expensive dictionary/identity search on those pairs.
  if x.len()==2&&y.len()==2&&x.iter().chain(y).all(|(_,r)|matches!(r.as_str(),"nsubj"|"obj"|"nsubj:pass"|"obl:agent")){continue;}
  if (x.len()as u64).saturating_mul(y.len()as u64).saturating_mul(384)>memory{return Err("E_RESOURCE: original event-role matching matrix needs renewed physical memory".into());}
  let Some(predicate)=bank.anchor(foreign,&s.words[*i],&t.words[*j],c)?else{continue;};let mut evidence=vec![];
  for(l,_)in x{let mut row=vec![];for(r,_)in y{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original event-role assignment".into());}row.push(bank.anchor(foreign,&s.words[*l],&t.words[*r],c)?);}evidence.push(row);}
  let matrix=evidence.iter().map(|r|r.iter().map(Option::is_some).collect()).collect::<Vec<_>>();let Some(solution)=unique_partial(&matrix,c)?else{continue;};
  let mapped=solution.iter().map(|&(u,v)|json!({"sourceToken":x[u].0+1,"targetToken":y[v].0+1,"sourceRole":x[u].1,"targetRole":y[v].1,"independentIdentityWitness":evidence[u][v]})).collect::<Vec<_>>();
  let su=solution.iter().map(|(u,_)|*u).collect::<BTreeSet<_>>();let tu=solution.iter().map(|(_,v)|*v).collect::<BTreeSet<_>>();
  let omitted_source=x.iter().enumerate().filter(|(idx,_)|!su.contains(idx)).map(|(_,slot)|json!({"token":slot.0+1,"role":slot.1})).collect::<Vec<_>>();let omitted_target=y.iter().enumerate().filter(|(idx,_)|!tu.contains(idx)).map(|(_,slot)|json!({"token":slot.0+1,"role":slot.1})).collect::<Vec<_>>();
  let row=json!({"document":doc,"sentence":s.source,"sourceTextSha256":sha(s.text.as_bytes()),"targetTextSha256":sha(t.text.as_bytes()),"sourcePredicate":s.words[*i].lemma,"targetPredicate":t.words[*j].lemma,"sourcePredicateToken":i+1,"targetPredicateToken":j+1,"predicateWitness":predicate,"sourceArgumentCount":x.len(),"targetArgumentCount":y.len(),"sourceArgumentRoles":x.iter().map(|(_,r)|r).collect::<Vec<_>>(),"targetArgumentRoles":y.iter().map(|(_,r)|r).collect::<Vec<_>>(),"independentlyAlignedSlots":mapped,"unmatchedSourceParticipants":omitted_source,"unmatchedTargetParticipants":omitted_target,"fullProjection":su.len()==x.len()&&tu.len()==y.len()});
  pairs.push((*i,*j,solution.len(),row));
 }}
 let mut out=vec![];for(i,j,n,r)in &pairs{if pairs.iter().any(|(a,b,m,_)|(i!=a||j!=b)&&(i==a||j==b)&&m>=n){continue;}out.push(r.clone());}Ok(out)
}
/// Lift the existing actual binary anchor observations into the same
/// generalized relation representation, rather than invent or re-evaluate
/// a participant correspondence.
pub(super) fn binary_program_witness(row:&Value)->Option<Value>{
 let source=row["sourceRolePattern"].as_str()?.split('|').collect::<Vec<_>>();let target=row["targetRolePattern"].as_str()?.split('|').collect::<Vec<_>>();
 if source.len()!=2||target.len()!=2{return None;}let perm=row["permutation"].as_array()?;let anchors=row["participantIdentityWitnesses"].as_array()?;if perm.len()!=2||anchors.len()!=2{return None;}
 let mut mapped=Vec::new();for i in 0..2{let j=usize::try_from(perm[i].as_u64()?).ok()?;let role=*target.get(j)?;let anchor=anchors.get(i)?;if !anchor["independentAnchor"].is_object(){return None;}mapped.push(json!({"sourceToken":anchor["sourceToken"],"targetToken":anchor["targetToken"],"sourceRole":source[i],"targetRole":role,"independentIdentityWitness":anchor["independentAnchor"]}));}
 Some(json!({"document":row["document"],"sentence":row["sentence"],"sourceTextSha256":row["sourceTextSha256"],"targetTextSha256":row["targetTextSha256"],"sourcePredicate":row["sourcePredicate"],"targetPredicate":row["targetPredicate"],"sourcePredicateToken":row["sourcePredicateToken"],"targetPredicateToken":row["targetPredicateToken"],"predicateWitness":row["predicateWitness"],"sourceArgumentCount":2,"targetArgumentCount":2,"sourceArgumentRoles":source,"targetArgumentRoles":target,"independentlyAlignedSlots":mapped,"unmatchedSourceParticipants":[],"unmatchedTargetParticipants":[],"fullProjection":true,"actualExistingBinaryWitnessReused":true}))
}
mod role_programs;
pub(super) fn assessment(rows:Vec<Value>,binary:&[Value],cancel:&AtomicBool)->Result<Value>{
 let open_count=rows.len();let mut original=rows;original.extend(binary.iter().filter_map(binary_program_witness));let programs=role_programs::induce(&original,cancel)?;
 let compositional_count=original.len();original.truncate(open_count);let rows=original;

 let held=|x:&Value|Sha256::digest(x["document"].as_str().unwrap_or("").as_bytes())[0]%5==0;
 let count=|test:bool,k:&str|rows.iter().filter(|r|held(r)==test).filter(|r|match k{"arity3"=>r["sourceArgumentCount"].as_u64().unwrap_or(0)>2||r["targetArgumentCount"].as_u64().unwrap_or(0)>2,"aligned3"=>r["independentlyAlignedSlots"].as_array().is_some_and(|s|s.len()>2),"different"=>r["sourceArgumentCount"]!=r["targetArgumentCount"],"partial"=>r["fullProjection"]==false,_=>true}).count();
 let summary=|test|json!({"uniqueOriginalEvents":count(test,"all"),"withAtLeastThreeSlots":count(test,"arity3"),"atLeastThreeDoubleAnchors":count(test,"aligned3"),"differentSourceTargetValency":count(test,"different"),"partialCoverageExplicit":count(test,"partial")});
 Ok(json!({"schema":"asterion.control.open-valency-parallel-event-assignments/1","fitOriginalDocuments":summary(false),"heldOriginalDocuments":summary(true),"originalWitnesses":rows,"actualIndependentlyComparedRolePrograms":programs,"actualCombinedOriginalRoleProgramObservationCount":compositional_count,"actualIndependentBinaryAnchorWitnessesReused":compositional_count-open_count,"actualPolynomialUniqueMaximumParticipantMatching":true,"unmatchedDoesNotMeanAbsent":true,"generalEventUnderstandingQualified":false}))
}
