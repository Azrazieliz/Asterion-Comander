//! Typed source-to-source role alignment for differential repository repair.
//! Construct exact executable value adapters from original declarations;
//! compare separately authored target assertions without exposing reference
//! held observations or copying any donor implementation into the repair.
use super::*;
use super::super::{mechanism_linker,program};
use control_source_compiler::value_projection::implies;
#[derive(Clone,Debug,Eq,PartialEq)]enum Adapter{Identity,Array(Box<Adapter>),Record(Vec<Field>)}
#[derive(Clone,Debug,Eq,PartialEq)]struct Field{from:String,to:String,map:Adapter,optional:bool,inverse_optional:bool}
#[derive(Clone)]struct Ranked{map:Adapter,score:u64}
#[derive(Clone)]pub(super) struct Aligned{pub original:Port,pub native:Port,input:Adapter,output:Adapter,report:Value}
fn label_score(a:&str,z:&str)->u64{if a==z{return 1000;}let x=super::super::repository_autodiscovery::words(a);let y=super::super::repository_autodiscovery::words(z);let shared=x.intersection(&y).count()as u64;if shared==0{0}else{100+100*shared/(x.union(&y).count().max(1)as u64)}}
fn candidates(a:&Value,z:&Value,narrow_output:bool,b:&mut Budget,c:&AtomicBool)->Result<Vec<Ranked>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original reference typed role alignment".into());}b.spend(1,1)?;
 if implies(a,z)?{return Ok(vec![Ranked{map:Adapter::Identity,score:if a==z{1000}else{500}}]);}
 if a["kind"]=="array"&&z["kind"]=="array"&&(z.get("length").is_none()||a["length"]==z["length"]){return Ok(candidates(&a["items"],&z["items"],narrow_output,b,c)?.into_iter().map(|r|Ranked{map:Adapter::Array(Box::new(r.map)),score:r.score}).collect());}
 if a["kind"]=="record"&&z["kind"]=="record"&&a["additional"]==false&&z["additional"]==false{
  let af=a["fields"].as_object().ok_or("E_SCOPE: original typed reference record input")?;let zf=z["fields"].as_object().ok_or("E_SCOPE: original typed target record input")?;if af.len()!=zf.len(){return Ok(vec![]);}
  let mut domains=Vec::<Vec<(Field,u64)>>::new();for(to,t)in zf{let mut choices=vec![];for(from,s)in af{let optional=source_projection::record_field_optional(a,from);let inverse_optional=source_projection::record_field_optional(z,to);if optional&&!inverse_optional{continue;}for r in candidates(s,t,narrow_output,b,c)?{choices.push((Field{from:from.clone(),to:to.clone(),map:r.map,optional,inverse_optional},label_score(from,to).saturating_add(r.score)));}}
   if choices.is_empty(){return Ok(vec![]);}choices.sort_by_key(|(f,score)|(std::cmp::Reverse(*score),f.from.clone()));domains.push(choices);}
  domains.sort_by_key(Vec::len);let mut out=vec![];let mut stack=vec![(0usize,Vec::<Field>::new(),BTreeSet::<String>::new(),0u64)];while let Some((i,selected,used,score))=stack.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original typed argument permutation".into());}b.spend(1,1)?;if i==domains.len(){let mut fields=selected;fields.sort_by_key(|f|f.to.clone());out.push(Ranked{map:Adapter::Record(fields),score});continue;}
   for(f,s)in domains[i].iter().rev().filter(|(f,_)|!used.contains(&f.from)){let mut next=selected.clone();next.push(f.clone());let mut consumed=used.clone();consumed.insert(f.from.clone());stack.push((i+1,next,consumed,score.saturating_add(*s)));}
   // Retained structural alternatives are governed by the actual source
   // work/memory grant rather than a fixed role permutation arity.
   b.memory(&json!({"actualPendingAssignmentCount":stack.len(),"actualPendingAssignments":stack.iter().map(|(i,f,u,s)|json!([i,f.iter().map(field_report).collect::<Vec<_>>(),u,s])).collect::<Vec<_>>(),"actualCompletedAssignments":out.iter().map(|r|adapter_report(&r.map)).collect::<Vec<_>>()}))?;
  }return Ok(out);
 }
 if narrow_output&&(a["kind"]==z["kind"]||a["kind"]=="any")&&implies(z,a)?{return Ok(vec![Ranked{map:Adapter::Identity,score:0}]);}Ok(vec![])
}
fn inverse(a:&Adapter)->Adapter{match a{Adapter::Identity=>Adapter::Identity,Adapter::Array(x)=>Adapter::Array(Box::new(inverse(x))),Adapter::Record(fields)=>Adapter::Record(fields.iter().map(|f|Field{from:f.to.clone(),to:f.from.clone(),map:inverse(&f.map),optional:f.inverse_optional,inverse_optional:f.optional}).collect())}}
fn convert(a:&Adapter,v:&Value)->Option<Value>{Some(match a{Adapter::Identity=>v.clone(),Adapter::Array(x)=>Value::Array(v.as_array()?.iter().map(|v|convert(x,v)).collect::<Option<Vec<_>>>()?),Adapter::Record(f)=>{let mut out=serde_json::Map::new();for row in f{let Some(x)=v.get(&row.from)else{if row.optional{continue;}return None;};out.insert(row.to.clone(),convert(&row.map,x)?);}Value::Object(out)}})}
fn path(s:&str)->String{format!("/{}",s.replace('~',"~0").replace('/',"~1"))}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn get(v:Value,p:&str)->Value{json!({"op":"get","value":v,"path":p})}
fn node(a:&Adapter,base:Value,serial:&mut usize)->Value{match a{Adapter::Identity=>base,Adapter::Array(x)=>{*serial+=1;let name=format!("reference_aligned_item_{serial}");json!({"op":"map","value":base,"itemName":name,"indexName":format!("reference_aligned_index_{serial}"),"body":node(x,var(&name),serial)})},Adapter::Record(rows)=>{*serial+=1;let name=format!("reference_aligned_record_{serial}");let mut pieces=vec![json!({"op":"record","fields":{}})];for f in rows{let field=node(&f.map,get(var(&name),&path(&f.from)),serial);let record=json!({"op":"record","fields":{(f.to.clone()):field}});pieces.push(if f.optional{json!({"op":"if","condition":{"op":"compare","operator":"in","args":[{"op":"const","value":f.from},{"op":"keys","value":var(&name)}]},"then":record,"else":{"op":"record","fields":{}}})}else{record});}json!({"op":"let","bindings":[{"name":name,"value":base}],"body":{"op":"merge","replace":false,"args":pieces}})}}}
fn field_report(f:&Field)->Value{json!({"actualOriginalFromRole":f.from,"actualOriginalToRole":f.to,"sourceOptional":f.optional,"targetOptional":f.inverse_optional,"actualNestedTypedAdapter":adapter_report(&f.map)})}
fn adapter_report(a:&Adapter)->Value{match a{Adapter::Identity=>json!({"kind":"identity"}),Adapter::Array(x)=>json!({"kind":"elementwise","item":adapter_report(x)}),Adapter::Record(f)=>json!({"kind":"exact-typed-record-role-map","fields":f.iter().map(field_report).collect::<Vec<_>>()})}}
fn wrapper(target:&Port,reference:&Port,input:&Adapter,output:&Adapter)->Result<Port,String>{let mut p=reference.clone();let (defs,entry)=mechanism_linker::link(&reference.program,&format!("original-reference-role-adapter:{}:{}",reference.declaration.name,target.declaration.name))?;let mut serial=0;let argument=node(input,json!({"op":"input","path":""}),&mut serial);let result=json!({"op":"call","name":entry,"args":[argument]});p.program=program(node(output,result,&mut serial),&defs);analysis::pure_closed(&p.program)?;p.signature=target.signature.clone();Ok(p)}
impl Aligned{
 /// The shared neutral argument record can be projected into an exact
 /// independently linked source declaration without name guessing.
 pub(super) fn neutral_input_to_original(&self,value:&Value)->Option<Value>{convert(&self.input,value)}
 /// Restore the original declared result roles from a neutral source
 /// result; callers still verify the actual target output projection.
 pub(super) fn neutral_output_to_original(&self,value:&Value)->Option<Value>{convert(&inverse(&self.output),value)}
 /// Construct a genuinely executable cross-language transfer mechanism:
 /// target raw input -> neutral roles -> source donor -> neutral result ->
 /// target result. The target's own original implementation remains the
 /// fallback outside the common admitted typed contract.
 pub(super) fn guarded_transfer_from(&self,reference:&Aligned,common_input:&Value,target_output:&Value)->Result<Value,String>{
  let mut serial=0;
  let neutral=node(&inverse(&self.input),json!({"op":"input","path":""}),&mut serial);
  let (mut functions,target_entry)=mechanism_linker::link(&self.original.program,&format!("neutral-contract-original:{}",self.original.declaration.name))?;
  let (source_functions,source_entry)=mechanism_linker::link(&reference.native.program,&format!("neutral-contract-donor:{}",reference.original.declaration.name))?;
  for (name,f) in source_functions{if functions.insert(name,f).is_some(){return Err("E_INTEGRITY: neutral source-transfer callable collision".into());}}
  let fallback=json!({"op":"call","name":target_entry,"args":[{"op":"input","path":""}]});
  let neutral_name="neutral_transfer_arguments";
  let result_name="neutral_transfer_reference_result";
  let result=node(&inverse(&self.output),json!({"op":"call","name":source_entry,"args":[var(neutral_name)]}),&mut serial);
  let guard=super::super::repository_system_invention::repository_observed_port_guard::condition_for_shape(common_input,var(neutral_name),"neutral_transfer_input")?;
  let output_guard=super::super::repository_system_invention::repository_observed_port_guard::condition_for_shape(target_output,var(result_name),"neutral_transfer_output")?;
  let transfer=json!({"op":"let","bindings":[{"name":result_name,"value":result}],"body":{"op":"if","condition":output_guard,"then":var(result_name),"else":fallback}});
  let body=json!({"op":"let","bindings":[{"name":neutral_name,"value":neutral}],"body":{"op":"if","condition":guard,"then":transfer,"else":fallback}});
  let p=program(body,&functions);analysis::pure_closed(&p)?;Ok(p)
 }
 pub(super) fn adapt_reference_input(&self,v:&Value)->Option<Value>{convert(&inverse(&self.input),v)}
 pub(super) fn observe_evidence(&self,v:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{let Some(args)=convert(&self.input,v)else{return Ok(None);};let Some(raw)=super::observed_execution(&self.original,&args,b,c)?else{return Ok(None);};let Some(expected)=convert(&self.output,&raw["output"])else{return Ok(None);};if !source_projection::matches_value_shape(&self.native.signature["returnProjection"]["shape"],&expected)?{return Ok(None);}let Some(actual)=super::observed_execution(&self.native,v,b,c)?else{return Err("E_INTEGRITY: adapted native reference did not execute on separately observed original source value".into());};if actual["output"]!=expected{return Err("E_INTEGRITY: adapted native reference disagreed with separately executed exact original source".into());}Ok(Some(json!({"output":expected,"actualOriginalReferenceExecutionReceipt":raw["receipt"],"actualNativeReferenceAdapterExecutionReceipt":actual["receipt"],"actualOriginalReferenceArgumentsDigest":digest("control.reference-original-arguments",&args)?,"actualOriginalReferenceProgramDigest":self.report["actualOriginalReferenceProgramDigest"],"actualReferenceSourceObservationOnly":true})))}
 pub(super) fn observe(&self,v:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{Ok(self.observe_evidence(v,b,c)?.map(|r|r["output"].clone()))}

}
#[derive(Clone)]struct Edge{reference:String,aligned:Aligned,score:u64}
pub(super) fn align(target:&BTreeMap<String,Port>,reference:BTreeMap<String,Port>,assertions:&BTreeMap<String,Vec<Value>>,b:&mut Budget,c:&AtomicBool)->Result<(BTreeMap<String,Aligned>,Vec<Value>),String>{
 let mut domains=Vec::<(String,Vec<Edge>)>::new();for(n,p)in target{let known=assertions.get(n).map(Vec::as_slice).unwrap_or(&[]);let mut edges=vec![];
  for(k,r)in &reference{if p.program["numericPolicy"]!=r.program["numericPolicy"]{continue;}let symbol_score=if n==k{10000}else{label_score(p.entry["symbol"].as_str().unwrap_or(""),r.entry["symbol"].as_str().unwrap_or(""))};if symbol_score==0&&known.is_empty(){continue;}
   let input=candidates(&p.signature["inputProjection"]["shape"],&r.signature["inputProjection"]["shape"],false,b,c)?;let output=candidates(&r.signature["returnProjection"]["shape"],&p.signature["returnProjection"]["shape"],true,b,c)?;
   for a in &input{for z in &output{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original reference behavior alignment".into());}b.spend(1,1)?;let native=wrapper(p,r,&a.map,&z.map)?;let mut aligned=Aligned{original:r.clone(),native,input:a.map.clone(),output:z.map.clone(),report:Value::Null};let mut evidence=vec![];let mut contradicted=false;
    for row in known{let e=&row["evidence"];let input=&e["input"];let expected=&e["expected"]["value"];if aligned.observe(input,b,c)?.as_ref()!=Some(expected){contradicted=true;break;}evidence.push(json!({"actualOriginalSourceAssertionEvidenceDigest":digest("control.reference-role-original-assertion-evidence",row)?,"actualOriginalTargetAssertionInputDigest":digest("control.reference-role-target-assertion-input",input)?,"actualOriginalTargetAssertionExpectedDigest":digest("control.reference-role-target-assertion-output",expected)?,"actualSeparatelyExecutedOriginalReferenceMatched":true}));}
    if contradicted{continue;}let score=symbol_score.saturating_mul(100).saturating_add(a.score).saturating_add(z.score);aligned.report=json!({"targetPublicPort":n,"referencePort":k,"targetLanguage":p.declaration.language,"referenceLanguage":r.declaration.language,"actualExactNativeInputRoleAdapter":adapter_report(&a.map),"actualExactNativeOutputRoleAdapter":adapter_report(&z.map),"actualOriginalReferenceProgramDigest":digest("control.target-source-program",&r.program)?,"actualNativeReferenceAdapterProgramDigest":digest("control.target-source-program",&aligned.native.program)?,"actualOriginalTargetAuthoredAlignmentWitnesses":evidence,"actualReferenceSourceAuthoredHeldOutcomesOpened":false,"actualOriginalCallableRoleSemanticProof":false,"referenceSourceTextReusedInTargetRepair":false});edges.push(Edge{reference:k.clone(),aligned,score});
   }}
  }
  if edges.is_empty(){return Err(format!("E_SCOPE: no independently sourced executable typed role correspondence for {n}"));}edges.sort_by_key(|e|(std::cmp::Reverse(e.score),e.reference.clone()));domains.push((n.clone(),edges));b.memory(&json!(domains.iter().flat_map(|(_,edges)|edges.iter()).map(|e|json!({"actualNativeAdapter":e.aligned.native.program,"originalReference":e.aligned.original.program,"evidence":e.aligned.report})).collect::<Vec<_>>()))?;
 }
 domains.sort_by_key(|(_,edges)|edges.len());let mut frontier=vec![(0usize,Vec::<usize>::new(),BTreeSet::<String>::new(),0u64)];let upper=domains.iter().map(|(_,e)|e[0].score).collect::<Vec<_>>();let mut best=None::<(u64,Vec<usize>)>;let mut ambiguous=false;
 while let Some((i,selected,used,score))=frontier.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: global independently sourced reference role alignment".into());}b.spend(1,1)?;let bound=score.saturating_add(upper[i..].iter().copied().fold(0u64,u64::saturating_add));if best.as_ref().is_some_and(|(s,_)|bound<*s){continue;}if i==domains.len(){match &best{None=>{best=Some((score,selected));ambiguous=false;},Some((s,_))if score>*s=>{best=Some((score,selected));ambiguous=false;},Some((s,_))if score==*s=>ambiguous=true,_=>{}}continue;}
  for(j,edge)in domains[i].1.iter().enumerate().rev().filter(|(_,r)|!used.contains(&r.reference)){let mut next=selected.clone();next.push(j);let mut occupied=used.clone();occupied.insert(edge.reference.clone());frontier.push((i+1,next,occupied,score.saturating_add(edge.score)));}b.memory(&json!({"frontier":frontier,"actualSourceRoleCandidateCount":domains.iter().map(|d|d.1.len()).sum::<usize>()}))?;
 }
 let Some((score,selected))=best else{return Err("E_SCOPE: no complete one-to-one original source role correspondence".into());};if ambiguous{return Err("E_SCOPE: competing complete original source reference role maps remain equally supported".into());}
 let mut result=BTreeMap::new();let mut reports=vec![];for((target,edges),choice)in domains.into_iter().zip(selected){let mut edge=edges.into_iter().nth(choice).ok_or("E_INTEGRITY: selected original reference role disappeared")?;edge.aligned.report["actualGlobalOriginalReferenceRoleAssignmentScore"]=json!(score);reports.push(edge.aligned.report.clone());result.insert(target,edge.aligned);}Ok((result,reports))
}
