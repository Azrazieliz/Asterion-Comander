//! Joint causal repair composition over actual original source-site
//! contradictions. Independently reified edits may be mutually necessary;
//! preserve exact original preimages, combine compatible source changes
//! atomically, and distinguish partial improvements from resolved known
//! behavioral requirements. No fabricated desired output or fixture labels.
use super::*;
#[derive(Clone)]
pub(super) struct Transaction{pub(super) edits:Vec<SourceEdit>,pub(super) reason:Value}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Obligation{method:String,member:Option<String>,id:String}
fn violations(study:&Study)->BTreeSet<Obligation>{
 let mut out=BTreeSet::new();for row in &study.transitions{let method=row["actualOriginalMethod"].as_str().unwrap_or("").to_owned();if method.is_empty(){continue;}
  for label in ["actualOriginalStateTransitionContractAssessments","actualOriginalSourceContractAssessments"]{
   for a in row[label].as_array().into_iter().flatten().filter(|r|r["matched"]==false&&r["actualViolationInheritedFromPreState"]!=true){
    if let Some(id)=a["contractId"].as_str(){out.insert(Obligation{method:method.clone(),member:a["member"].as_str().map(str::to_owned),id:id.into()});}
   }
  }
 }out
}
fn member_reason(edit:&SourceEdit)->Option<&str>{edit.reason["actualOriginalSourceStateMember"].as_str().or_else(||edit.reason["actualOriginalUninitializedMember"].as_str())}
fn method_reason(edit:&SourceEdit)->Option<&str>{edit.reason["actualOriginalMethod"].as_str().or_else(||edit.reason["actualOriginalAffectedMethod"].as_str())}
fn covers(edit:&SourceEdit,target:&Obligation)->bool{
 if method_reason(edit).is_some_and(|m|m!=target.method){return false;}
 if let Some(id)=edit.reason["actualIndependentStateRelation"]["id"].as_str(){return id==target.id;}
 if let Some(id)=edit.reason["actualOriginalContractId"].as_str(){return id==target.id;}
 if member_reason(edit).zip(target.member.as_deref()).is_some_and(|(a,z)|a!=z){return false;}
 method_reason(edit)==Some(target.method.as_str())
}
fn primitive(edit:&SourceEdit)->Vec<SourceEdit>{
 let Some(rows)=edit.reason["actualPrimitiveSourceInsertions"].as_array()else{return vec![edit.clone()];};
 let mut result=vec![];for row in rows{
  let(Some(a),Some(z),Some(before),Some(after))=(row["startByte"].as_u64(),row["endByte"].as_u64(),row["before"].as_str(),row["after"].as_str())else{return vec![edit.clone()];};
  let Ok(start)=usize::try_from(a)else{return vec![edit.clone()];};let Ok(end)=usize::try_from(z)else{return vec![edit.clone()];};
  let mut reason=edit.reason.clone();reason["actualInsertionPhase"]=row["actualInsertionPhase"].clone();if let Some(o)=reason.as_object_mut(){o.remove("actualPrimitiveSourceInsertions");}
  result.push(SourceEdit{path:edit.path.clone(),start,end,before:before.into(),after:after.into(),reason});
 }
 if result.is_empty(){vec![edit.clone()]}else{result}
}
fn overlap(a:&SourceEdit,z:&SourceEdit)->bool{
 if a.path!=z.path{return false;}if a.start==a.end&&z.start==z.end{return false;}
 if a.start==a.end{return z.start<a.start&&a.start<z.end;}if z.start==z.end{return a.start<z.start&&z.start<a.end;}
 a.start<z.end&&z.start<a.end
}
fn dependencies(edit:&SourceEdit)->BTreeSet<String>{edit.reason["actualOriginalPostStateDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn order_insertions(edits:&[SourceEdit])->Option<Vec<SourceEdit>>{
 let mut pending=edits.to_vec();let mut result=vec![];
 // Entry captures precede all exit writes at the same original byte.
 pending.sort_by_key(|r|(r.reason["actualInsertionPhase"].as_u64().unwrap_or(1),member_reason(r).unwrap_or("").to_owned(),r.after.clone()));
 while !pending.is_empty(){
  let phase=pending[0].reason["actualInsertionPhase"].as_u64().unwrap_or(1);
  let index=if phase==0{0}else{pending.iter().position(|r|{
   if r.reason["actualInsertionPhase"].as_u64().unwrap_or(1)!=phase{return false;}let deps=dependencies(r);
   pending.iter().filter(|other|other.after!=r.after&&other.reason["actualInsertionPhase"].as_u64().unwrap_or(1)==phase).all(|other|member_reason(other).is_none_or(|m|!deps.contains(m)))
  })?};
  result.push(pending.remove(index));
 }
 Some(result)
}
fn normalize(edits:&[SourceEdit])->Option<Transaction>{
 let mut originals=vec![];let mut primitive_rows=vec![];
 for edit in edits{originals.push(edit.reason.clone());primitive_rows.extend(primitive(edit));}
 primitive_rows.sort_by_key(|r|(r.path.clone(),r.start,r.end,r.before.clone(),r.after.clone()));
 primitive_rows.dedup_by(|a,z|a.path==z.path&&a.start==z.start&&a.end==z.end&&a.before==z.before&&a.after==z.after);
 if primitive_rows.iter().enumerate().any(|(i,a)|primitive_rows.iter().skip(i+1).any(|z|overlap(a,z))){return None;}
 let mut final_edits=vec![];let mut groups=BTreeMap::<(String,usize),Vec<SourceEdit>>::new();
 for edit in primitive_rows{if edit.start==edit.end{groups.entry((edit.path.clone(),edit.start)).or_default().push(edit);}else{final_edits.push(edit);}}
 for((path,at),rows)in groups{
  let ordered=order_insertions(&rows)?;let mut text=String::new();for row in &ordered{text.push_str(&row.after);}
  let reason=json!({"kind":"original-joint-independent-source-site-insertions","actualOriginalSourceInsertionEvidence":ordered.iter().map(|r|&r.reason).collect::<Vec<_>>(),"actualOriginalSamePositionDependencyOrderPreserved":true});
  final_edits.push(SourceEdit{path,start:at,end:at,before:String::new(),after:text,reason});
 }
 // For each path, apply replacement before insertion at its original start;
 // all original coordinates remain valid when applying from the end back.
 final_edits.sort_by_key(|r|(r.path.clone(),std::cmp::Reverse(r.start),std::cmp::Reverse(r.end)));
 if final_edits.is_empty(){return None;}
 let methods=edits.iter().filter_map(method_reason).collect::<BTreeSet<_>>();
 let resource=edits.iter().any(|r|r.reason["actualOriginalResourceCodecMismatchObserved"]==true);
 let reason=json!({"kind":if edits.len()>1{"original-joint-causal-multi-site-repair"}else{"original-exact-source-repair"},"actualIndependentSourceRepairConstituents":originals,"actualOriginalMethodsAffected":methods,"actualOriginalSourcePathsAffected":final_edits.iter().map(|r|r.path.clone()).collect::<BTreeSet<_>>(),"actualOriginalPrimitiveSourceEdits":final_edits.len(),"actualOriginalResourceCodecMismatchObserved":resource,"actualCausalStateRepairComposition":edits.len()>1,"actualAllOriginalSourcePreimagesRequired":true});
 Some(Transaction{edits:final_edits,reason})
}
fn fingerprint(t:&Transaction)->String{json!(t.edits.iter().map(|e|json!([e.path,e.start,e.end,e.after])).collect::<Vec<_>>()).to_string()}
pub(super) fn candidates(edits:&[SourceEdit],study:&Study,b:&mut Budget,c:&AtomicBool)->R<Vec<Transaction>>{
 let mut obligations=violations(study);
 for edit in edits{if let(Some(method),Some(member))=(method_reason(edit),edit.reason["actualOriginalUninitializedMember"].as_str()){
  if study.transitions.iter().any(|r|r["actualOriginalMethod"]==method&&r["actualOriginalNativeSourceStateOperationSucceeded"]==false&&r.get("actualOriginalSourceException").is_none()&&r["actualOriginalPreState"].get(member).is_none()){
   obligations.insert(Obligation{method:method.into(),member:Some(member.into()),id:format!("actual-missing-receiver-member:{method}:{member}")});
  }
 }}
 let mut result=vec![];let mut seen=BTreeSet::new();
 // Prefer actual joint coverage of distinct independently contradicted
 // method/member relations before searching isolated alternatives.
 let domains=obligations.iter().map(|o|edits.iter().enumerate().filter(|(_,e)|covers(e,o)).map(|(i,_)|i).collect::<Vec<_>>()).collect::<Vec<_>>();
 let coverable=domains.iter().enumerate().filter(|(_,r)|!r.is_empty()).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let cover=edits.iter().map(|e|obligations.iter().enumerate().filter(|(_,o)|covers(e,o)).map(|(i,_)|i).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
 if coverable.len()>1{
  let mut agenda=BTreeSet::from([(coverable.len(),0usize,Vec::<usize>::new())]);let mut visited=BTreeSet::new();
  while let Some((_,_,choice))=agenda.pop_first(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint original source repair composition".into());}
   if b.spend(1,1).is_err(){break;}if !visited.insert(choice.clone()){continue;}
   let acquired=choice.iter().flat_map(|i|cover[*i].iter().copied()).collect::<BTreeSet<_>>();let remaining=coverable.difference(&acquired).copied().collect::<Vec<_>>();
   if remaining.is_empty(){if choice.len()>1{let group=choice.iter().map(|i|edits[*i].clone()).collect::<Vec<_>>();if let Some(mut t)=normalize(&group){t.reason["actualOriginalIndependentContradictionRolesProposedCovered"]=json!(acquired.len());if seen.insert(fingerprint(&t)){result.push(t);}}}continue;}
   let Some(next)=remaining.iter().min_by_key(|i|domains[**i].len()).copied()else{continue;};
   for &i in &domains[next]{if choice.contains(&i){continue;}let mut trial=choice.clone();trial.push(i);trial.sort_unstable();
    let group=trial.iter().map(|i|edits[*i].clone()).collect::<Vec<_>>();
    if normalize(&group).is_none(){continue;}let coverage=trial.iter().flat_map(|i|cover[*i].iter().copied()).collect::<BTreeSet<_>>();let left=coverable.difference(&coverage).count();let cost=trial.iter().map(|i|edit_distance(&edits[*i].before,&edits[*i].after)).sum::<usize>();
    agenda.insert((left,cost,trial));
   }
   if b.memory(&json!({"sourceRepairPendingChoices":agenda,"sourceRepairVisitedChoices":visited})).is_err(){break;}
  }
 }
 for edit in edits{if let Some(t)=normalize(&[edit.clone()]){if seen.insert(fingerprint(&t)){result.push(t);}}}
 result.sort_by_key(|t|(std::cmp::Reverse(t.reason["actualOriginalIndependentContradictionRolesProposedCovered"].as_u64().unwrap_or(0)),t.edits.iter().map(|e|edit_distance(&e.before,&e.after)).sum::<usize>(),t.edits.len()));
 Ok(result)
}
pub(super) fn apply(snapshot:&Value,t:&Transaction)->R<Value>{
 let mut revised=snapshot.clone();let mut files=BTreeMap::<String,Vec<&SourceEdit>>::new();for edit in &t.edits{files.entry(edit.path.clone()).or_default().push(edit);}
 for(path,mut rows)in files{
  let row=revised["files"].as_array_mut().ok_or("E_SCOPE: original joint repair file inventory")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original joint source repair path missing")?;
  let mut text=row["source"].as_str().ok_or("E_SCOPE: original joint source bytes")?.to_owned();
  // Check all preimages on immutable original source before any change.
  for e in &rows{if text.get(e.start..e.end)!=Some(e.before.as_str()){return Err("E_INTEGRITY: original joint source repair preimage changed".into());}}
  rows.sort_by_key(|e|(std::cmp::Reverse(e.start),std::cmp::Reverse(e.end)));
  for e in rows{text.replace_range(e.start..e.end,&e.after);}
  row["source"]=json!(text);if row.get("sha256").is_some(){row["sha256"]=json!(sha(&text));}
  if let Some(o)=row.as_object_mut(){o.remove("syntax");o.remove("ast");}
 }
 let manifest=revised["files"].as_array().into_iter().flatten().map(|r|json!([r["path"],r["source"].as_str().map(sha)])).collect::<Vec<_>>();
 revised["revision"]=json!(format!("isolated-original-joint-source-repair:{}",digest("control.original.joint-object-source-transaction",&json!(manifest))?));Ok(revised)
}
fn same_transition(a:&Value,z:&Value)->bool{a["actualOriginalMethod"]==z["actualOriginalMethod"]&&a["actualOriginalPreState"]==z["actualOriginalPreState"]&&a["actualMethodArguments"]==z["actualSourceArguments"]}
pub(super) fn coverage(study:&Study,observed:&[Value],fresh:&[Value],t:&Transaction)->Value{
 let mut resolved=vec![];let mut unresolved=vec![];let mut recovered=vec![];
 for row in &study.transitions{
  let candidate=observed.iter().find(|x|same_transition(row,x));
  for (old_key,new_key)in [("actualOriginalStateTransitionContractAssessments","actualCandidateStateTransitionContractAssessments"),("actualOriginalSourceContractAssessments","actualCandidateSourceContractAssessments")]{
   for old in row[old_key].as_array().into_iter().flatten().filter(|r|r["matched"]==false&&r["actualViolationInheritedFromPreState"]!=true){
    let matched=candidate.is_some_and(|x|x[new_key].as_array().into_iter().flatten().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let evidence=json!({"actualOriginalMethod":row["actualOriginalMethod"],"actualOriginalPreState":row["actualOriginalPreState"],"actualOriginalArguments":row["actualMethodArguments"],"contractId":old["contractId"],"actualOriginalContract":old});
    if matched{resolved.push(evidence);}else{unresolved.push(evidence);}
   }
  }
  // An explicit intentional source exception is not a defect solely
  // because execution did not return normally. A diagnosed missing source
  // member is a separate actual causal failure obligation.
  if row["actualOriginalNativeSourceStateOperationSucceeded"]==false&&row.get("actualOriginalSourceException").is_none(){
   let members=t.reason["actualIndependentSourceRepairConstituents"].as_array().into_iter().flatten().filter(|e|e["actualOriginalAffectedMethod"]==row["actualOriginalMethod"]).filter_map(|e|e["actualOriginalUninitializedMember"].as_str()).filter(|m|row["actualOriginalPreState"].get(*m).is_none()).collect::<Vec<_>>();
   if !members.is_empty(){let evidence=json!({"actualOriginalMethod":row["actualOriginalMethod"],"actualOriginalMissingReceiverMembers":members,"actualOriginalNativeSourceFailure":row["actualOriginalNativeSourceFailure"]});
    if candidate.is_some_and(|r|r["actualReopenedOriginalCandidateSourceOutput"]["exception"].is_null()&&r["actualReopenedOriginalCandidateSourceOutput"]["state"].is_object()){recovered.push(evidence);}else{unresolved.push(evidence);}
   }
  }
 }
 let mut fresh_unresolved=vec![];for r in fresh{let row=&r["actualFreshSourceTrajectory"];for key in ["actualOriginalSourceContractAssessments","actualOriginalStateTransitionContractAssessments"]{for a in row[key].as_array().into_iter().flatten().filter(|a|a["matched"]==false){fresh_unresolved.push(json!({"actualFreshMethod":row["actualOriginalMethod"],"actualFreshOriginalRequirement":a}));}}}
 json!({"actualOriginalIndependentContradictionInstancesResolved":resolved,"actualOriginalIndependentContradictionInstancesUnresolved":unresolved,"actualDiagnosedOriginalMissingSourceMemberFailuresRecovered":recovered,"actualFreshOriginalRequirementContradictions":fresh_unresolved,"actualAllObservedIndependentSourceContradictionsResolved":unresolved.is_empty()&&fresh_unresolved.is_empty()&&(!resolved.is_empty()||!recovered.is_empty()),"actualOriginalCompleteOwnerIntentEstablished":false})
}
