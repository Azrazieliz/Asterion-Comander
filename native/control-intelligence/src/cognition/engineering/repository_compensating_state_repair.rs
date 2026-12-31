//! Original-source compensation synthesis. Reconstruct a keyed undo
//! record and its actual inverse state transition before repairing a
//! failure branch. Neither method names nor expected evaluation outcomes
//! determine the inverse. External/authorization calls are not changed.
use super::*;
use super::derived_state_coherence::{self,Receiver};
fn nodes<'a>(v:&'a Value,out:&mut Vec<&'a Value>){if v.is_object(){out.push(v);for x in v.as_object().unwrap().values(){nodes(x,out)}}else if let Some(a)=v.as_array(){for x in a{nodes(x,out)}}}
fn all(v:&Value)->Vec<&Value>{let mut r=vec![];nodes(v,&mut r);r}
fn methods(n:&Value)->impl Iterator<Item=&Value>{body(n,"body").iter().filter(|x|k(x)=="FunctionDef"&&body(x,"decorator_list").is_empty())}
fn formals(n:&Value)->Option<Vec<&str>>{let a=&n["args"];if !a["vararg"].is_null()||!a["kwarg"].is_null()||!body(a,"kwonlyargs").is_empty(){return None;}body(a,"posonlyargs").iter().chain(body(a,"args")).map(|x|x["arg"].as_str()).collect()}
fn assignment(n:&Value)->Option<(&Value,&Value)>{if k(n)=="Assign"&&body(n,"targets").len()==1{Some((&n["targets"][0],&n["value"]))}else{None}}
fn own_call<'a>(n:&'a Value,owner:&str)->Option<(&'a str,&'a str,&'a [Value])>{if k(n)!="Call"||!body(n,"keywords").is_empty(){return None;}let f=&n["func"];if k(f)!="Attribute"{return None;}Some((self_attr(&f["value"],owner)?,f["attr"].as_str()?,body(n,"args")))}
fn item<'a>(n:&'a Value,owner:&str)->Option<(&'a str,&'a Value)>{if k(n)!="Subscript"{return None;}Some((self_attr(&n["value"],owner)?,&n["slice"]))}
fn bool_return(n:&Value,v:bool)->bool{k(n)=="Return"&&k(&n["value"])=="Constant"&&n["value"]["value"].as_bool()==Some(v)}
fn null(n:&Value)->bool{k(n)=="Constant"&&n["value"]["value"].is_null()}
fn expr_call(row:&Value)->Option<&Value>{(k(row)=="Expr"&&k(&row["value"])=="Call").then_some(&row["value"])}
fn local_call<'a>(n:&'a Value,owner:&str,method:&str)->Option<(&'a str,&'a [Value])>{if k(n)!="Call"||!body(n,"keywords").is_empty()||k(&n["func"])!="Attribute"||n["func"]["attr"]!=method{return None;}Some((self_attr(&n["func"]["value"],owner)?,body(n,"args")))}
fn self_target(v:&Value,owner:&str)->Option<String>{self_attr(v,owner).map(str::to_owned).or_else(||item(v,owner).map(|(f,_)|f.to_owned()))}
fn exact_site(r:&Receiver<'_>,n:&Value)->Value{derived_state_coherence::exact_site(r.unit,n)}
#[derive(Clone,Copy,PartialEq,Eq)]enum Delta{Add,Sub}
impl Delta{fn opposite(self)->Self{match self{Self::Add=>Self::Sub,Self::Sub=>Self::Add}}fn name(self)->&'static str{match self{Self::Add=>"add",Self::Sub=>"subtract"}}}
fn delta_op(n:&Value)->Option<Delta>{match k(n){"Add"=>Some(Delta::Add),"Sub"=>Some(Delta::Sub),_=>None}}
fn same_name(a:&Value,b:&Value)->bool{name(a).is_some_and(|x|name(b)==Some(x))||k(a)=="Constant"&&k(b)=="Constant"&&a["value"]==b["value"]}
/// Accept a native source dictionary read at the identical key. A default
/// may not change the inverse because a successful forward mutation proved
/// the original key present; this is separately verified by source lineage.
fn same_member_read(n:&Value,owner:&str,field:&str,key:&Value)->bool{
 if item(n,owner).is_some_and(|(f,q)|f==field&&same_name(q,key)){return true;}
 local_call(n,owner,"get").is_some_and(|(f,args)|f==field&&(args.len()==1||args.len()==2&&k(&args[1])=="Constant")&&same_name(&args[0],key))
}
struct Mutation<'a>{field:&'a str,key:&'a str,amount:&'a str,op:Delta,site:&'a Value}
fn mutation<'a>(row:&'a Value,owner:&str)->Option<Mutation<'a>>{
 if k(row)=="AugAssign"{let(f,key)=item(&row["target"],owner)?;return Some(Mutation{field:f,key:name(key)?,amount:name(&row["value"])?,op:delta_op(&row["op"])?,site:row});}
 let(t,v)=assignment(row)?;let(f,key)=item(t,owner)?;if k(v)!="BinOp"||!same_member_read(&v["left"],owner,f,key){return None;}Some(Mutation{field:f,key:name(key)?,amount:name(&v["right"])?,op:delta_op(&v["op"])?,site:row})
}
struct Undo<'a>{field:&'a str,key:&'a str,members:Vec<&'a str>,site:&'a Value}
fn undo_record<'a>(row:&'a Value,owner:&str)->Option<Undo<'a>>{let(t,v)=assignment(row)?;let(f,key)=item(t,owner)?;if !matches!(k(v),"Tuple"|"List"){return None;}let members=body(v,"elts").iter().map(name).collect::<Option<Vec<_>>>()?;if members.is_empty()||members.iter().copied().collect::<BTreeSet<_>>().len()!=members.len(){return None;}Some(Undo{field:f,key:name(key)?,members,site:row})}
/// A local append-only source audit is an intentional observable effect,
/// not part of the numeric inverse. Other calls or state mutations are
/// outside this proposed exact compensation pattern.
fn audit_sink<'a>(row:&'a Value,owner:&str)->Option<&'a str>{let call=expr_call(row)?;let(f,args)=local_call(call,owner,"append")?;if args.len()!=1||!matches!(k(&args[0]),"Tuple"|"List"){return None;}
 if body(&args[0],"elts").iter().any(|a|!matches!(k(a),"Name"|"Constant")){return None;}Some(f)}
fn rejection_guard(row:&Value)->bool{k(row)=="If"&&body(row,"orelse").is_empty()&&body(row,"body").len()==1&&bool_return(&body(row,"body")[0],false)}
struct Forward<'a>{method:&'a Value,mutation:Mutation<'a>,undo:Undo<'a>,key_arg:usize,audit:Option<&'a str>}
fn forward<'a>(method:&'a Value)->Option<Forward<'a>>{let args=formals(method)?;let owner=*args.first()?;let rows=body(method,"body");if !bool_return(rows.last()?,true){return None;}let mut write=None;let mut record=None;let mut audit=None;let mut wrote=false;
 for row in &rows[..rows.len()-1]{
  if !wrote&&rejection_guard(row){continue;}
  if let Some(m)=mutation(row,owner){if write.is_some()||record.is_some(){return None;}write=Some(m);wrote=true;continue;}
  if let Some(r)=undo_record(row,owner){if record.is_some()||write.is_none(){return None;}record=Some(r);continue;}
  if let Some(f)=audit_sink(row,owner){if audit.replace(f).is_some(){return None;}continue;}
  return None;
 }
 let mutation=write?;let undo=record?;if mutation.field==undo.field||!undo.members.contains(&mutation.key)||!undo.members.contains(&mutation.amount)||undo.key==mutation.key||undo.key==mutation.amount||
 !args[1..].contains(&mutation.key)||!args[1..].contains(&mutation.amount){return None;}
 if audit.is_some_and(|f|f==mutation.field||f==undo.field){return None;}
 let key_arg=args.iter().position(|v|*v==undo.key)?.checked_sub(1)?;Some(Forward{method,mutation,undo,key_arg,audit})
}
struct Inverse<'a>{method:&'a Value,fetch:&'a Value,unpack:&'a Value,reverse:Mutation<'a>}
fn inverse<'a>(f:&Forward<'_>,method:&'a Value)->Option<Inverse<'a>>{
 let args=formals(method)?;let [owner,identifier]=args.as_slice()else{return None;};let rows=body(method,"body");if rows.len()<4||!bool_return(rows.last()?,true){return None;}
 let(fetch_target,fetch_call)=assignment(&rows[0])?;let local=name(fetch_target)?;let(field,values)=local_call(fetch_call,owner,"pop")?;if field!=f.undo.field||values.len()!=2||name(&values[0])!=Some(*identifier)||!null(&values[1]){return None;}
 let guard=&rows[1];if !rejection_guard(guard){return None;}let test=&guard["test"];if k(test)!="Compare"||name(&test["left"])!=Some(local)||body(test,"ops").len()!=1||k(&test["ops"][0])!="Is"||body(test,"comparators").len()!=1||!null(&test["comparators"][0]){return None;}
 let(unpack_target,unpack_value)=assignment(&rows[2])?;if !matches!(k(unpack_target),"Tuple"|"List")||name(unpack_value)!=Some(local){return None;}let recovered=body(unpack_target,"elts").iter().map(name).collect::<Option<Vec<_>>>()?;
 if recovered.len()!=f.undo.members.len()||recovered.iter().copied().collect::<BTreeSet<_>>().len()!=recovered.len(){return None;}let key=f.undo.members.iter().position(|v|*v==f.mutation.key)?;let amount=f.undo.members.iter().position(|v|*v==f.mutation.amount)?;
 let reverse=mutation(&rows[3],owner)?;if reverse.field!=f.mutation.field||reverse.op!=f.mutation.op.opposite()||reverse.key!=recovered[key]||reverse.amount!=recovered[amount]{return None;}
 let mut audit=None;for row in &rows[4..rows.len()-1]{let a=audit_sink(row,owner)?;if audit.replace(a).is_some(){return None;}}
 if audit!=f.audit{return None;}Some(Inverse{method,fetch:&rows[0],unpack:&rows[2],reverse})
}
/// Original source guard negation, not recognition of a named payment,
/// credentials or authorization method. The external guard is opaque and
/// remains exactly where the owner source put it.
fn failed_guard(row:&Value)->Option<&Value>{if k(row)!="If"||!body(row,"orelse").is_empty()||k(&row["test"])!="UnaryOp"||k(&row["test"]["op"])!="Not"||k(&row["test"]["operand"])!="Call"{return None;}Some(&row["test"]["operand"])}
fn failure_literals(row:&Value)->Vec<BTreeSet<String>>{
 // Outcome values, not the incidental field names of a returned record.
 // Keep multiword source identities intact; sharing just one word with
 // another terminal outcome cannot bind a restoration obligation.
 fn collect(n:&Value,out:&mut Vec<BTreeSet<String>>){
  match k(n){
   "Constant"=>if let Some(s)=n["value"].as_str(){let set=words(s);if !set.is_empty()&&!out.contains(&set){out.push(set);}},
   "Dict"=>for v in body(n,"values"){collect(v,out)},
   "Tuple"|"List"|"Set"=>for v in body(n,"elts"){collect(v,out)},
   "Call"=>for v in body(n,"args"){collect(v,out)},
   _=>{}
  }
 }
 let mut out=vec![];
 for n in all(row).into_iter().filter(|n|k(n)=="Return"||k(n)=="Raise"){
  collect(if k(n)=="Return"{&n["value"]}else{&n["exc"]},&mut out);
 }
 out
}
/// A source-described state-restoration obligation. Both the exact failed
/// terminal value and the affected field/receiver must be present in the
/// same original requirement scope, along with a before-state equality or
/// preservation relation. No method is selected by its name or labels.
fn original_restoration_witness(objective:&str,field:&str,member:&str,branch:&Value,contract:&Value)->Option<Value>{
 let failed=failure_literals(branch);if failed.is_empty(){return None;}let field_terms=words(field);let member_terms=words(member);let mut candidates=Vec::new();
 for(a,z)in crate::cognition::engineering::repository_probe_objective::clause_spans(objective){let raw=&objective[a..z];let w=words(raw);let lexical_failure=failed.iter().filter(|terms|terms.is_subset(&w)).flatten().cloned().collect::<BTreeSet<_>>();
  if lexical_failure.is_empty(){continue;}
  let mut offset=a;for local in raw.split_inclusive(','){let zlocal=offset+local.len();let lw=words(local);
   // Bind state equality within the actual local role clause, not a
   // nearby "same order" or unrelated before/after proposition.
   let same=lw.contains("unchanged")||lw.contains("restore")||lw.contains("restored")||lw.contains("before")&&(lw.contains("same")||lw.contains("exactly"));
   if same&&!lw.contains("not")&&!lw.contains("never")&&field_terms.is_subset(&lw)&&member_terms.is_subset(&lw){
    candidates.push(json!({"actualOriginalRestorationRequirementSpan":[a,z],"actualOriginalRestorationRequirement":raw,"actualOriginalStateEqualityScopeSpan":[offset,zlocal],"actualOriginalStateEqualityScope":local,"actualOriginalFailureOutcomeTerms":lexical_failure,"actualOriginalStateRoleTerms":field_terms,"actualOriginalReceiverTerms":member_terms,"actualStateBeforeAttemptRequired":true,"actualOriginalRequirementMeaningCandidate":true}));
   }offset=zlocal;
  }
 }
 if candidates.len()!=1{return None;}let mut witness=candidates.pop()?;
 // Consume actual shared original scope evidence when available. The
 // source equality text remains exact even if the learned dependency
 // parser has not resolved other obligations or the full proposition.
 if contract["originalObjective"]==objective&&contract["originalSha256"]==hash(objective)&&contract["externalEffectsAuthorized"]==false{
  let scope=&contract["originalStructuralScopeGraph"];let span=&witness["actualOriginalRestorationRequirementSpan"];
  let edges=scope["scopeEdges"].as_array().into_iter().flatten().filter(|e|{
   let p=&e["originalEmbeddedClausePredicate"]["originalSpan"];if !p[0].as_u64().zip(p[1].as_u64()).zip(span[0].as_u64().zip(span[1].as_u64())).is_some_and(|((x,y),(a,z))|a<=x&&y<=z){return false;}
   let predicate=e["originalEmbeddedClausePredicate"]["originalText"].as_str().unwrap_or("");let marker=e["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|m["candidateOperatorMeanings"].as_array().into_iter().flatten().any(|v|matches!(v.as_str(),Some("conditional-trigger"|"necessary-condition"))));
   marker&&failed.iter().any(|terms|!words(predicate).is_disjoint(terms))
  }).collect::<Vec<_>>();
  witness["actualOriginalNativeConditionScopeWitnesses"]=json!(edges);witness["actualOriginalNativeScopeSourceSha256"]=contract["originalSha256"].clone();witness["actualOriginalScopeNotAutomaticallyFulfilledByCandidate"]=json!(true);
 }Some(witness)
}
pub(super) fn propose(units:&[Unit],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Vec<Patch>,String>{propose_with_contract(units,objective,&Value::Null,b,c)}
// A terminating guard is a branch in the original successful trajectory,
// not an unconditional stop of reasoning. Two proven forward transactions
// on distinct directly resolved classes can coexist in the pending ledger.
fn independent_guaranteed_forward_guard(row:&Value,owner:&str,prior:&Receiver<'_>,bindings:&BTreeMap<String,Receiver<'_>>)->bool{
 let Some(call)=failed_guard(row)else{return false;};
 let Some((member,method,_))=own_call(call,owner)else{return false;};
 let Some(other)=bindings.get(member)else{return false;};
 if other.unit.path==prior.unit.path&&other.node["name"]==prior.node["name"]{return false;}
 if [prior,other].iter().any(|r|!body(r.node,"bases").is_empty()||methods(r.node).any(|m|matches!(m["name"].as_str(),Some("__new__"|"__getattribute__"|"__getattr__")))){return false;}
 if !body(row,"body").last().is_some_and(|x|matches!(k(x),"Return"|"Raise")){return false;}
 let Some(source)=derived_state_coherence::member_method(other,method)else{return false;};
 if forward(source).is_none(){return false;}
 let Some(actor)=receiver(source)else{return false;};
 // Only known receiver-local numeric/container reads may occur in the
 // success gate. Calling arbitrary user code is not independence evidence.
 body(source,"body").iter().filter(|x|rejection_guard(x)).all(|guard|all(&guard["test"]).iter().all(|n|!matches!(k(n),"NamedExpr"|"Await"|"Yield"|"YieldFrom"|"Lambda")&&(k(n)!="Call"||local_call(n,actor,"get").is_some())))
}
pub(super) fn propose_with_contract(units:&[Unit],objective:&str,contract:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Patch>,String>{
 let mut patches:Vec<(usize,Patch)>=Vec::new();for u in units{for class in body(&u.ast,"body").iter().filter(|n|k(n)=="ClassDef"){
  check(b,c)?;let bindings=derived_state_coherence::receivers(units,u,class,b,c)?;if bindings.len()<2{continue;}
  for caller in methods(class).filter(|m|m["name"]!="__init__"){check(b,c)?;let Some(owner)=receiver(caller)else{continue;};let rows=body(caller,"body");
   for(i,before)in rows.iter().enumerate(){check(b,c)?;let Some(call)=failed_guard(before)else{continue;};let Some((member,method,args))=own_call(call,owner)else{continue;};let Some(r)=bindings.get(member)else{continue;};let Some(method)=derived_state_coherence::member_method(r,method)else{continue;};let Some(f)=forward(method)else{continue;};
    if body(before,"body").is_empty()||!body(before,"body").last().is_some_and(|n|matches!(k(n),"Return"|"Raise")){continue;}
    let Some(key)=args.get(f.key_arg)else{continue;};if !matches!(k(key),"Name"|"Constant"){continue;}
    let inverses=methods(r.node).filter(|m|!sensitive(m["name"].as_str().unwrap_or(""))).filter_map(|m|inverse(&f,m)).collect::<Vec<_>>();let [reverse]=inverses.as_slice()else{continue;};let inverse_name=reverse.method["name"].as_str().unwrap_or("");
    for(j,failure)in rows.iter().enumerate().skip(i+1){check(b,c)?;let Some(guard)=failed_guard(failure)else{continue;};let Some((guard_member,_,_))=own_call(guard,owner)else{continue;};if guard_member==member{continue;}
     let failure_body=body(failure,"body");if !failure_body.last().is_some_and(|n|matches!(k(n),"Return"|"Raise")){continue;}
     let Some(requirement)=original_restoration_witness(objective,f.mutation.field,member,failure,contract)else{continue;};
     // No intervening mutation of the same receiver, key or control
     // transfer is silently assumed harmless.
     if rows[i+1..j].iter().any(|row|{
       let independent=independent_guaranteed_forward_guard(row,owner,r,&bindings);
       let reachable=if independent{&row["test"]}else{row};
       (matches!(k(row),"Return"|"Raise"|"If"|"Try"|"While"|"For")&&!independent)||all(reachable).iter().any(|n|own_call(n,owner).is_some_and(|(r,_,_)|r==member))||
       name(key).is_some_and(|v|all(reachable).iter().any(|n|name(n)==Some(v)&&matches!(k(&n["ctx"]),"Store"|"Del")))
     }){continue;}
     if all(failure).iter().any(|n|own_call(n,owner).is_some_and(|(r,_,_)|r==member)){continue;}
     // An existing successful-path removal of the same keyed record
     // distinguishes a provisional mutation from a permanent write.
     let commits=rows[j+1..].iter().filter_map(|row|{let call=expr_call(row)?;let(m,operation,args)=own_call(call,owner)?;if m!=member||args.len()!=1||!same_name(&args[0],key)||operation==inverse_name{return None;}let source=derived_state_coherence::member_method(r,operation)?;let formal=formals(source)?;let [receiver,id]=formal.as_slice()else{return None;};
      let pops=all(source).into_iter().filter(|n|local_call(n,receiver,"pop").is_some_and(|(field,args)|field==f.undo.field&&args.first().and_then(name)==Some(*id))).count();
      (pops==1).then_some((row,source))
     }).collect::<Vec<_>>();let [(commit_call,commit_method)]=commits.as_slice()else{continue;};
     let Some((a,_))=span(&u.source,&failure_body[0])else{continue;};let line=u.source[..a].rfind('\n').map_or(0,|x|x+1);let indent=&u.source[line..a];if !indent.bytes().all(|v|matches!(v,b' '|b'\t')){continue;}
     let Some((ra,rz))=span(&u.source,&call["func"]["value"])else{continue;};let Some((ka,kz))=span(&u.source,key)else{continue;};let receiver_text=&u.source[ra..rz];let key_text=&u.source[ka..kz];
     let after=format!("{receiver_text}.{inverse_name}({key_text})\n{indent}");
     let proof=json!({"actualOriginalCompensatingStateDependency":true,"actualOriginalOwnerStatePreservationRequirement":requirement,"actualOriginalReceiverClassBinding":r.allocation,
      "actualOriginalProvisionalMutation":exact_site(r,f.mutation.site),"actualOriginalUndoRecord":exact_site(r,f.undo.site),"actualOriginalForwardMethod":exact_site(r,f.method),
      "actualOriginalInverseMethod":exact_site(r,reverse.method),"actualOriginalInverseRecordRemoval":exact_site(r,reverse.fetch),"actualOriginalInverseRecordProjection":exact_site(r,reverse.unpack),"actualOriginalInverseMutation":exact_site(r,reverse.reverse.site),
      "actualOpposedSourceDeltaOperators":[f.mutation.op.name(),reverse.reverse.op.name()],"actualOriginalSourceKeyArgument":derived_state_coherence::exact_site(u,key),"actualOriginalFailureBranch":derived_state_coherence::exact_site(u,failure),"actualOriginalSuccessCommitCall":derived_state_coherence::exact_site(u,commit_call),"actualOriginalSuccessCommitMethod":exact_site(r,commit_method),
      "actualOriginalGuardNotChangedOrReexecuted":true,"actualSourceConditionalConsumerRequiresRuntimeIndependenceReview":true,"actualNoNewEffectOperationInvented":true,"actualSourceCandidateNotIndependentRuntimeProof":true,"externalEffectsAuthorized":false});
     if !patches.iter().any(|(_,p)|p.path==u.path&&p.start==a&&p.after==after){patches.push((i,Patch{path:u.path.clone(),start:a,end:a,before:String::new(),after,proof}));}
    }
   }
  }
 }}
 // Materialize a single insertion per original source location. Roll
 // back the successful trajectory in reverse order. Every member keeps
 // the independent exact source certificate that justified its inverse.
 let mut positions=BTreeMap::<(String,usize),Vec<(usize,Patch)>>::new();
 for(i,p)in patches{positions.entry((p.path.clone(),p.start)).or_default().push((i,p));}
 let mut out=Vec::new();
 for(_,mut group)in positions{
  if group.len()==1{out.push(group.pop().unwrap().1);continue;}
  group.sort_by_key(|(i,_)|std::cmp::Reverse(*i));
  if group.windows(2).any(|a|a[0].0==a[1].0){return Ok(vec![]);}
  let first=&group[0].1;
  let after=group.iter().map(|(_,p)|p.after.as_str()).collect::<String>();
  let inverses=group.iter().map(|(sequence,p)|json!({"actualOriginalSuccessfulTrajectoryOrdinal":sequence,"actualExactRequiredInverse":p.proof})).collect::<Vec<_>>();
  let proof=json!({"actualOriginalCompensatingStateDependency":true,"actualOriginalMultiTransitionUndoInReverseSourceTrajectory":inverses,"actualOriginalPendingTransitionCount":group.len(),"actualNoNewEffectOperationInvented":true,"actualOriginalGuardNotChangedOrReexecuted":true,"actualSourceCandidateNotIndependentRuntimeProof":true,"externalEffectsAuthorized":false});
  out.push(Patch{path:first.path.clone(),start:first.start,end:first.end,before:first.before.clone(),after,proof});
 }
 Ok(out)
}
