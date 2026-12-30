//! Reversible, value-free representation adapters for acquired native
//! computations. A source interface is not synonymous with a spelling or
//! storage layout. Build an executable two-way structural transport, check
//! actual original historical and current fitting obligations separately,
//! and let the existing whole-source learner compare the new computation.
//! A representation change is never authority to replace its donor.
use super::{engineering,native_skill,inverse_lift,esc,sha,stop,seal,R};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
enum Plan{
 Identity,
 Product(Vec<Cell>),
 Sequence(Box<Plan>),
 Wrap(String,Box<Plan>),
 Unwrap(String,Box<Plan>),
 RowsToColumns(Vec<Cell>),
 ColumnsToRows(Vec<Cell>),
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
struct Cell{from:String,to:String,inner:Plan}
impl Plan{
 fn inverse(&self)->Self{let swap=|cells:&[Cell]|cells.iter().map(|c|Cell{from:c.to.clone(),to:c.from.clone(),inner:c.inner.inverse()}).collect();match self{
  Self::Identity=>Self::Identity,Self::Wrap(k,p)=>Self::Unwrap(k.clone(),Box::new(p.inverse())),Self::Unwrap(k,p)=>Self::Wrap(k.clone(),Box::new(p.inverse())),Self::Sequence(p)=>Self::Sequence(Box::new(p.inverse())),Self::Product(c)=>Self::Product(swap(c)),Self::RowsToColumns(c)=>Self::ColumnsToRows(swap(c)),Self::ColumnsToRows(c)=>Self::RowsToColumns(swap(c)),
 }}
 fn changes_carrier(&self)->bool{match self{Self::RowsToColumns(_)|Self::ColumnsToRows(_)=>true,Self::Product(c)=>c.iter().any(|c|c.inner.changes_carrier()),Self::Sequence(p)|Self::Wrap(_,p)|Self::Unwrap(_,p)=>p.changes_carrier(),Self::Identity=>false}}
 fn exact(&self)->bool{match self{Self::Identity=>true,Self::Product(c)=>c.iter().all(|c|c.from==c.to&&c.inner.exact()),Self::Sequence(p)=>p.exact(),_=>false}}
 // Host structural projection is intentionally not an execution of the
 // retained candidate. It reads no outcome labels and never supplies a
 // favorable replacement for native evaluation.
 fn project(&self,v:&Value)->Option<Value>{match self{
  Self::Identity=>Some(v.clone()),
  Self::Product(c)=>{let r=v.as_object()?;if r.len()!=c.len(){return None;}Some(json!(c.iter().map(|c|Some((c.to.clone(),c.inner.project(r.get(&c.from)?)?))).collect::<Option<BTreeMap<_,_>>>()?))},
  Self::Sequence(p)=>Some(json!(v.as_array()?.iter().map(|v|p.project(v)).collect::<Option<Vec<_>>>()?)),
  Self::Wrap(k,p)=>Some(json!({(k):p.project(v)?})),Self::Unwrap(k,p)=>{if v.as_object()?.len()!=1{return None;}p.project(v.get(k)?)},
  Self::RowsToColumns(c)=>{let a=v.as_array()?;if a.iter().any(|r|r.as_object().is_none_or(|m|m.len()!=c.len())){return None;}Some(json!(c.iter().map(|c|Some((c.to.clone(),a.iter().map(|r|c.inner.project(r.get(&c.from)?)).collect::<Option<Vec<_>>>()?))).collect::<Option<BTreeMap<_,_>>>()?))},
  Self::ColumnsToRows(c)=>{let r=v.as_object()?;if r.len()!=c.len(){return None;}let n=r.get(&c.first()?.from)?.as_array()?.len();if c.iter().any(|c|r.get(&c.from).and_then(Value::as_array).is_none_or(|a|a.len()!=n)){return None;}
   Some(json!((0..n).map(|i|c.iter().map(|c|Some((c.to.clone(),c.inner.project(r.get(&c.from)?.get(i)?)?))).collect::<Option<BTreeMap<_,_>>>()).collect::<Option<Vec<_>>>()?))
  },
 }}
 fn checked(&self,v:&Value)->Option<Value>{let mapped=self.project(v)?;(self.inverse().project(&mapped)?==*v).then_some(mapped)}
}
fn record(s:&Value)->Option<&serde_json::Map<String,Value>>{if s["kind"]!="record"||s["optional"]==true||s["nullable"]==true{return None;}s["fields"].as_object().filter(|m|!m.is_empty()&&m.values().all(|v|v["optional"]!=true))}
fn array(s:&Value)->Option<&Value>{(s["kind"]=="array"&&s["optional"]!=true&&s["nullable"]!=true&&s["item"]["kind"].is_string()&&s["item"]["kind"]!="unobserved").then_some(&s["item"])}
/// Role hypotheses are derived from complete typed products, not a held
/// target. Exact names can anchor compatible roles; otherwise require a
/// unique full bijection. Ambiguous correspondences remain unresolved.
fn match_cells(a:Vec<(&str,&Value)>,b:Vec<(&str,&Value)>,c:&AtomicBool)->R<Option<Vec<Cell>>>{
 if a.len()!=b.len()||a.is_empty(){return Ok(None);}
 let mut edges=Vec::new();for (name,shape) in &a{stop(c)?;let mut candidates=Vec::new();for(i,(other,t))in b.iter().enumerate(){if let Some(inner)=derive(shape,t,c)?{candidates.push((i,inner));}}if let Some(i)=candidates.iter().position(|(i,_)|b[*i].0==*name){candidates=vec![candidates.swap_remove(i)];}if candidates.is_empty(){return Ok(None);}edges.push(candidates);}
 // A perfect matching and uniqueness by each selected edge deletion:
 // polynomial actual source role search, no fixed role cardinality.
 fn assignment(edges:&[Vec<(usize,Plan)>],skip:Option<(usize,usize)>,c:&AtomicBool)->R<Option<Vec<usize>>>{
  fn visit(i:usize,edges:&[Vec<(usize,Plan)>],owner:&mut[Option<usize>],seen:&mut[bool],skip:Option<(usize,usize)>,c:&AtomicBool)->R<bool>{
   stop(c)?;for (j,_)in &edges[i]{if seen[*j]||skip==Some((i,*j)){continue;}seen[*j]=true;if let Some(other)=owner[*j]{if !visit(other,edges,owner,seen,skip,c)?{continue;}}owner[*j]=Some(i);return Ok(true);}Ok(false)
  }
  let mut owner=vec![None;edges.len()];for i in 0..edges.len(){if !visit(i,edges,&mut owner,&mut vec![false;edges.len()],skip,c)?{return Ok(None);}}let mut result=vec![0;edges.len()];for(j,i)in owner.into_iter().enumerate(){let Some(i)=i else{return Ok(None)};result[i]=j;}Ok(Some(result))
 }
 let Some(chosen)=assignment(&edges,None,c)?else{return Ok(None);};for(i,j)in chosen.iter().enumerate(){if assignment(&edges,Some((i,*j)),c)?.is_some(){return Ok(None);}}
 Ok(Some(chosen.iter().enumerate().map(|(i,j)|Cell{from:a[i].0.into(),to:b[*j].0.into(),inner:edges[i].iter().find(|(k,_)|k==j).unwrap().1.clone()}).collect()))
}
fn fields(m:&serde_json::Map<String,Value>)->Vec<(&str,&Value)>{m.iter().map(|(k,v)|(k.as_str(),v)).collect()}
fn columns(m:&serde_json::Map<String,Value>)->Option<Vec<(&str,&Value)>>{m.iter().map(|(k,v)|Some((k.as_str(),array(v)?))).collect()}
fn derive(a:&Value,b:&Value,c:&AtomicBool)->R<Option<Plan>>{
 stop(c)?;
 if let (Some(a),Some(b))=(record(a),record(b)){if let Some(cells)=match_cells(fields(a),fields(b),c)?{return Ok(Some(Plan::Product(cells)));}}
 if let (Some(a),Some(b))=(array(a),array(b)){return Ok(derive(a,b,c)?.map(|p|Plan::Sequence(Box::new(p))));}
 if let (Some(a),Some(b))=(array(a).and_then(record),record(b)){if let Some(cols)=columns(b){return Ok(match_cells(fields(a),cols,c)?.map(Plan::RowsToColumns));}}
 if let (Some(a),Some(b))=(record(a),array(b).and_then(record)){if let Some(cols)=columns(a){return Ok(match_cells(cols,fields(b),c)?.map(Plan::ColumnsToRows));}}
 let mut alternatives=vec![];
 if let Some(fields)=record(a).filter(|m|m.len()==1){let (k,v)=fields.iter().next().unwrap();if let Some(p)=derive(v,b,c)?{alternatives.push(Plan::Unwrap(k.clone(),Box::new(p)));}}
 if let Some(fields)=record(b).filter(|m|m.len()==1){let (k,v)=fields.iter().next().unwrap();if let Some(p)=derive(a,v,c)?{alternatives.push(Plan::Wrap(k.clone(),Box::new(p)));}}
 if let [only]=alternatives.as_slice(){return Ok(Some(only.clone()));}
 if a["kind"].is_string()&&matches!(a["kind"].as_str(),Some("integer"|"number"|"boolean"|"string"|"null"))&&a==b{return Ok(Some(Plan::Identity));}
 Ok(None)
}
fn get(v:Value,k:&str)->Value{json!({"op":"get","value":v,"path":format!("/{}",esc(k))})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn cn(v:Value)->Value{json!({"op":"const","value":v})}
fn eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,b]})}
fn letv(n:&str,v:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":v}],"body":body})}
fn map(v:Value,item:&str,index:&str,b:Value)->Value{json!({"op":"map","value":v,"itemName":item,"indexName":index,"body":b})}
fn assert(test:Value,v:Value)->Value{json!({"op":"assert","condition":test,"code":"E_SOURCE_REPRESENTATION_TRANSPORT_NOT_LOSSLESS","value":v})}
fn len(v:Value)->Value{json!({"op":"length","value":v})}
fn compile(p:&Plan,v:Value,scope:&str)->Value{
 if let Plan::Identity=p{return v;}
 let n=format!("carrier_{}",&sha(scope)[..20]);let i=format!("{n}_item");let j=format!("{n}_index");let x=var(&n);
 let body=match p{
  Plan::Identity=>unreachable!(),
  Plan::Product(c)=>json!({"op":"record","fields":c.iter().enumerate().map(|(k,r)|(r.to.clone(),compile(&r.inner,get(x.clone(),&r.from),&format!("{scope}/product/{k}")))).collect::<BTreeMap<_,_>>()}),
  Plan::Sequence(p)=>map(x.clone(),&i,&j,compile(p,var(&i),&format!("{scope}/sequence"))),
  Plan::Wrap(k,p)=>json!({"op":"record","fields":{(k):compile(p,x.clone(),&format!("{scope}/wrap"))}}),
  Plan::Unwrap(k,p)=>compile(p,get(x.clone(),k),&format!("{scope}/unwrap")),
  Plan::RowsToColumns(c)=>json!({"op":"record","fields":c.iter().enumerate().map(|(k,r)|(r.to.clone(),map(x.clone(),&i,&j,compile(&r.inner,get(var(&i),&r.from),&format!("{scope}/row/{k}"))))).collect::<BTreeMap<_,_>>()}),
  Plan::ColumnsToRows(c)=>{let first=get(x.clone(),&c[0].from);let checks=c.iter().skip(1).map(|r|eq(len(first.clone()),len(get(x.clone(),&r.from)))).collect::<Vec<_>>();let row=json!({"op":"record","fields":c.iter().enumerate().map(|(k,r)|(r.to.clone(),compile(&r.inner,json!({"op":"at","value":get(x.clone(),&r.from),"key":var(&j)}),&format!("{scope}/column/{k}")))).collect::<BTreeMap<_,_>>()});let result=map(first,&i,&j,row);if checks.is_empty(){result}else{assert(json!({"op":"and","items":checks}),result)}},
 };letv(&n,v,body)
}
fn guarded(p:&Plan,v:Value,scope:&str)->Value{
 if p.exact(){return v;}
 let source=format!("transport_source_{}",&sha(scope)[..20]);let target=format!("transport_target_{}",&sha(scope)[..20]);
 letv(&source,v,letv(&target,compile(p,var(&source),&format!("{scope}/forward")),assert(eq(compile(&p.inverse(),var(&target),&format!("{scope}/reverse")),var(&source)),var(&target))))
}
fn input_shape(mapping:&Value)->Value{json!({"kind":"record","fields":mapping["inputRoles"].as_array().into_iter().flatten().filter_map(|r|Some((r["role"].as_str()?.to_owned(),r["shape"].clone()))).collect::<BTreeMap<_,_>>()})}
fn original_stage<'a>(q:&'a Value,row:&Value)->Option<(&'a Value,&'a Value)>{
 let cap=&q["skills"][row["actualOriginalCapabilityId"].as_str()?];let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
 if cap["digest"]!=row["actualOriginalCapabilityDigest"]||stage["programDigest"]!=row["actualOriginalStageProgramDigest"]||!inverse_lift::complete_forward_qualified(cap){return None;}Some((cap,stage))
}
fn program(stage:&Value,input:&Plan,output:&Plan,role:&str,identity:&str)->R<Value>{
 let (functions,entry)=engineering::link_pure_mechanism(&stage["program"],&format!("source-layout-transfer:{identity}"))?;
 let arg=guarded(input,json!({"op":"input","path":""}),&format!("{identity}/input"));
 let result=get(engineering::guard_original_native_stage_call(stage,&entry,arg)?,role);
 let p=engineering::program(guarded(output,result,&format!("{identity}/output")),&functions);engineering::validate_owned_execution(&p)?;Ok(p)
}
fn layout_basis(row:&Value,stage:&Value,input:&Plan,output:&Plan,role:&str,current:&Value,mapping:&Value)->Value{
 json!({"schema":"asterion.control.reversible-source-layout-transport/1","actualOriginalCapabilityId":row["actualOriginalCapabilityId"],"actualOriginalCapabilityDigest":row["actualOriginalCapabilityDigest"],"actualOriginalStageProgramDigest":stage["programDigest"],"actualOriginalIndependentInterfaceDigest":stage["actualIndependentObservedInterfaceExpansion"]["digest"],"actualOriginalHistoricalBehavioralObligationsDigest":sha(&stage["sourceExamples"].to_string()),"actualOriginalSourceEvidenceLineage":row["sourceLineage"],"actualOriginalSourceContentLineage":row["sourceContentLineage"],"actualOriginalSourceStageInputShape":stage["inputShape"],"actualOriginalSourceStageOutputShape":stage["outputShape"]["fields"][role],"actualOriginalSourceOutputRole":role,"actualCurrentOriginalInputShape":current,"actualCurrentOriginalOutputShape":mapping["outputShape"],"actualCurrentOriginalMappingDigest":mapping["mappingDigest"],"actualForwardInputCarrier":input,"actualOutputCarrier":output,"actualHistoricalOutcomeValuesUsedToChooseCarrier":false,"actualIndependentCurrentOutcomeRead":false,"actualDistinctPriorCarrierRemainsRecoverable":true,"activationAuthorized":false,"externalEffectsAuthorized":false})
}
/// Build only complete reversible structural proposals from actual admitted
/// source corpus and current fit interface. Past examples constrain whether
/// the layout covers the original known input/output obligations, not which
/// destination result wins. Every proposed body contains its own roundtrip
/// guards; native whole-fit and independent evaluation remain mandatory.
pub(super) fn proposals(q:&Value,mapping:&Value,fit:&Value,corpus:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let Some(rows)=fit.as_array().filter(|a|a.len()>=2&&a.iter().all(|r|r["partition"]=="fit"))else{return Ok(json!([]));};let current=input_shape(mapping);
 let current_pins=super::mapping_tables(mapping,false).into_iter().chain(super::mapping_tables(mapping,true)).flat_map(super::witness_pins).collect::<BTreeSet<_>>();
 let mut out=vec![];let mut memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){stop(c)?;if !inverse_lift::complete_forward_qualified(cap){continue;}let Some([stage])=cap["body"]["stages"].as_array().map(Vec::as_slice)else{continue;};
  let root=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);let Some(source)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==root&&r["program"]==stage["program"])else{continue;};
  let source_pins=source["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if source_pins.is_empty()||!source_pins.is_disjoint(&current_pins){continue;}
  let Some(input)=derive(&current,&stage["inputShape"],c)?else{continue;};
  let output_roles=stage["outputShape"]["fields"].as_object().into_iter().flatten().filter_map(|(role,s)|match derive(s,&mapping["outputShape"],c){Ok(Some(p))=>Some(Ok((role,p))),Ok(None)=>None,Err(e)=>Some(Err(e))}).collect::<R<Vec<_>>>()?;
  let Some((role,output))=output_roles.iter().find(|(role,_)|role.as_str()==mapping["fieldRole"].as_str().unwrap_or("")).or_else(||if let [one]=output_roles.as_slice(){Some(one)}else{None})else{continue;};
  if !input.changes_carrier()&&!output.changes_carrier(){continue;}
  if rows.iter().any(|r|input.checked(&r["input"]).is_none_or(|x|native_skill::validate_observed_value(&x,&stage["inputShape"],"layout-fit-input").is_err())||output.inverse().checked(&r["output"]).is_none()){continue;}
  let old=stage["sourceExamples"].as_array().ok_or("E_INTEGRITY: acquired layout original obligations")?;
  if old.len()<2||old.iter().any(|r|input.inverse().checked(&r["input"]).is_none()||r["output"].get(role.as_str()).is_none_or(|v|output.checked(v).is_none())){continue;}
  let basis_source=json!({"actualOriginalCapabilityId":name,"actualOriginalCapabilityDigest":cap["digest"],"sourceLineage":source["sourceLineage"],"sourceContentLineage":source["sourceContentLineage"]});
  let body=layout_basis(&basis_source,stage,&input,output,role,&current,mapping);let identity=sha(&body.to_string());let p=match program(stage,&input,output,role,&identity){Ok(p)=>p,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
  let candidate=json!({"body":body,"digest":identity,"program":p,"programDigest":engineering::digest("control.engineering.source",&p)?,"productionId":format!("source-layout-transfer-{}",&identity[..32]),"actualHistoricalOriginalObligationCount":old.len(),"actualCurrentFitCarrierRoundtripCount":rows.len(),"actualNativeDonorSourceRoot":root,"actualWholeNativeProgramFitOrQualificationEstablished":false});
  let bytes=engineering::resident_bytes(&candidate)?.saturating_mul(3);if bytes<=memory{memory-=bytes;out.push(candidate);}
 }Ok(json!(out))
}
pub(super) fn augment(grammar:&Value,proposals:&Value,mapping:&Value)->R<Value>{
 let mut out=grammar.clone();let mut additions=vec![];
 for row in proposals.as_array().into_iter().flatten(){let body=&row["body"];if row["digest"]!=sha(&body.to_string())||body["actualCurrentOriginalMappingDigest"]!=mapping["mappingDigest"]||row["programDigest"]!=engineering::digest("control.engineering.source",&row["program"])?{return Err("E_INTEGRITY: frozen native representation transfer changed".into());}
  for(k,v)in row["program"]["functions"].as_object().into_iter().flatten(){if out["functions"].get(k).is_some_and(|prior|prior!=v){return Err("E_INTEGRITY: native representation callable collision".into());}out["functions"][k]=v.clone();}
  let mut roots=body["actualOriginalSourceEvidenceLineage"].as_array().cloned().unwrap_or_default();roots.push(row["actualNativeDonorSourceRoot"].clone());
  additions.push(json!({"id":row["productionId"],"resultType":mapping["outputType"],"template":row["program"]["body"],"requires":{},"sourceRoots":roots}));
 }
 if !additions.is_empty(){let production=out["productions"].as_array_mut().ok_or("E_TYPE: native representation grammar productions")?;additions.append(production);*production=additions;}Ok(out)
}
/// Protected independently supplied current inputs can only disqualify an
/// already frozen candidate. No held outcomes are read and no different
/// adapter can be chosen from this check. Historical source stage input
/// identities are compared after reversible actual representation conversion.
pub(super) fn selected(q:&Value,proposals:&Value,candidate:&Value,fit:&[Value],held:&[Value],c:&AtomicBool)->R<Value>{
 let uses=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)
 .chain(candidate["actualFieldFitConstructionReceipts"].as_array().into_iter().flatten().filter(|r|r["actualOriginalFieldFitMatched"]==true).flat_map(|r|r["actualSourceProductionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)))
 .chain(candidate["actualTransitionSourceCandidate"]["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();let mut proof=vec![];
 for row in proposals.as_array().into_iter().flatten().filter(|r|r["productionId"].as_str().is_some_and(|id|uses.contains(id))){
  stop(c)?;let b=&row["body"];let (cap,stage)=original_stage(q,b).ok_or("E_SCOPE: original representation donor retired")?;native_skill::validate_capsule(cap)?;
  let input:Plan=serde_json::from_value(b["actualForwardInputCarrier"].clone()).map_err(|_|"E_INTEGRITY: frozen original representation input".to_owned())?;let output:Plan=serde_json::from_value(b["actualOutputCarrier"].clone()).map_err(|_|"E_INTEGRITY: frozen original representation output".to_owned())?;
  let identity=sha(&b.to_string());let rebuilt=program(stage,&input,&output,b["actualOriginalSourceOutputRole"].as_str().ok_or("E_INTEGRITY: frozen original output role")?,&identity)?;
  if row["digest"]!=identity||rebuilt!=row["program"]||b["actualOriginalHistoricalBehavioralObligationsDigest"]!=sha(&stage["sourceExamples"].to_string())||b["actualOriginalIndependentInterfaceDigest"]!=stage["actualIndependentObservedInterfaceExpansion"]["digest"]{return Err("E_INTEGRITY: frozen original layout source program changed".into());}
  let history=native_skill::stage_observed_input_pins(stage)?;
  let collect=|rows:&[Value]|->R<Option<BTreeSet<String>>>{let mut pins=BTreeSet::new();for r in rows{stop(c)?;let Some(x)=input.checked(&r["input"])else{return Ok(None);};if native_skill::validate_observed_value(&x,&stage["inputShape"],"layout-protected-original-input").is_err(){return Ok(None);}pins.insert(native_skill::stage_input_witness_digest(&x)?);}Ok(Some(pins))};
  let f=collect(fit)?;let h=collect(held)?;let fresh=f.as_ref().zip(h.as_ref()).is_some_and(|(f,h)|h.len()>=2&&f.is_disjoint(h)&&h.is_disjoint(&history));
  proof.push(seal(&json!({"actualFrozenSourceLayoutTransportDigest":identity,"actualRetainedOriginalCapsuleDigest":cap["digest"],"actualRetainedOriginalStageProgramDigest":stage["programDigest"],"actualFrozenCandidateProgramDigest":candidate["programDigest"],"actualProtectedCurrentMappedInputIdentityPins":h,"actualCurrentFitMappedInputIdentityPins":f,"actualIndependentDestinationInputsNovelAfterLosslessCarrierTransfer":fresh,"actualIndependentOutcomeLabelsRead":false,"actualPriorReplacementAuthorized":false,"externalEffectsAuthorized":false})));
 }Ok(json!({"actualSelectedOriginalRepresentationTransferProofs":proof,"actualAllSelectedTransfersIndependentlyNovel":proof.iter().all(|r|r["body"]["actualIndependentDestinationInputsNovelAfterLosslessCarrierTransfer"]==true)}))
}
pub(super) fn independently_used(study:&Value,candidate:&Value,assessment:&Value)->Value{
 if assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]||study["actualAllSelectedTransfersIndependentlyNovel"]!=true{return Value::Null;}
 let rows=study["actualSelectedOriginalRepresentationTransferProofs"].as_array().cloned().unwrap_or_default();
 if rows.is_empty()||rows.iter().any(|r|r["digest"]!=sha(&r["body"].to_string())||r["body"]["actualFrozenCandidateProgramDigest"]!=assessment["programDigest"]){return Value::Null;}
 seal(&json!({"actualSelectedLosslessOriginalRepresentationTransfers":rows,"actualIndependentWholeProgramResultDigest":assessment["resultDigest"],"actualIndependentWholeProgramEvidenceDigest":assessment["evidenceDigest"],"actualIndependentDestinationWholeOutcomePassed":true,"actualStandaloneUniversalRepresentationCompetenceEstablished":false,"actualOriginalDonorRetainedUnchanged":true,"actualPriorReplacementAuthorized":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// A new architecture competes against a genuine already-qualified
/// computation adapted to its original carrier, not a straw-man direct
/// call on incompatible data. This never makes the old interface a
/// replacement target; only its fresh comparable outcome is measured.
pub(super) fn competing(q:&Value,proposals:&Value,fit:&[Value],held:&[Value],candidate:&Value,seen:&BTreeSet<String>,history:&BTreeMap<String,Value>,c:&AtomicBool)->R<Vec<Value>>{
 let mut out=vec![];for row in proposals.as_array().into_iter().flatten(){stop(c)?;let b=&row["body"];let Some(name)=b["actualOriginalCapabilityId"].as_str()else{continue;};if !name.starts_with("project:")&&!name.starts_with("transient-study:")||seen.contains(&b["actualOriginalCapabilityDigest"].to_string()){continue;}
  let synthetic=json!({"productionDerivation":[row["productionId"]],"programDigest":row["programDigest"]});
  let check=selected(q,&json!([row]),&synthetic,fit,held,c)?;
  if check["actualAllSelectedTransfersIndependentlyNovel"]!=true||check["actualSelectedOriginalRepresentationTransferProofs"].as_array().is_none_or(|a|a.len()!=1){continue;}
  out.push(json!({"retainedSkillName":name,"retainedCapsuleDigest":b["actualOriginalCapabilityDigest"],"retainedStageProgramDigest":b["actualOriginalStageProgramDigest"],"actualDirectInputRoleProjection":false,"actualFrozenRepresentationTransport":row,
  "actualProtectedRepresentationTransportInputProof":check["actualSelectedOriginalRepresentationTransferProofs"][0],"programDigest":row["programDigest"],"programContentSha256":sha(&row["program"].to_string()),"trainingRoots":b["actualOriginalSourceEvidenceLineage"],"originalSourceContentPins":b["actualOriginalSourceContentLineage"],
  "actualFrozenInputCorrespondence":b["actualForwardInputCarrier"],"actualFrozenOutputCorrespondence":b["actualOriginalSourceOutputRole"],"exactSameExternalRoleContract":false,"comparableDirectNativeProgram":false,
  "identicalCandidateProgramContent":row["program"]==candidate["program"],"actualHistoricalCompetenceCoverage":history.get(b["actualOriginalCapabilityDigest"].as_str().unwrap_or("")).cloned().unwrap_or(Value::Null),"independentLabelsUsedToSelectCorrespondence":false,"actualCrossRepresentationComparisonNotReplacementAuthority":true,"externalEffectsAuthorized":false}));
 }Ok(out)
}
pub(super) fn reopen_competitor(q:&Value,old:&Value)->R<Value>{
 let row=&old["actualFrozenRepresentationTransport"];let b=&row["body"];let (cap,stage)=original_stage(q,b).ok_or("E_SCOPE: original cross-representation incumbent retired")?;native_skill::validate_capsule(cap)?;
 let input:Plan=serde_json::from_value(b["actualForwardInputCarrier"].clone()).map_err(|_|"E_INTEGRITY: original transport incumbent input plan".to_owned())?;let output:Plan=serde_json::from_value(b["actualOutputCarrier"].clone()).map_err(|_|"E_INTEGRITY: original transport incumbent output plan".to_owned())?;
 let identity=sha(&b.to_string());let p=program(stage,&input,&output,b["actualOriginalSourceOutputRole"].as_str().ok_or("E_INTEGRITY: frozen original transport incumbent output")?,&identity)?;
 let proof=&old["actualProtectedRepresentationTransportInputProof"];
 if row["digest"]!=identity||p!=row["program"]||old["programDigest"]!=engineering::digest("control.engineering.source",&p)?||old["programContentSha256"]!=sha(&p.to_string())||old["retainedCapsuleDigest"]!=cap["digest"]||old["exactSameExternalRoleContract"]!=false||
 proof["digest"]!=sha(&proof["body"].to_string())||proof["body"]["actualFrozenSourceLayoutTransportDigest"]!=identity||proof["body"]["actualIndependentDestinationInputsNovelAfterLosslessCarrierTransfer"]!=true{return Err("E_INTEGRITY: original frozen cross-representation incumbent changed".into());}Ok(p)
}
