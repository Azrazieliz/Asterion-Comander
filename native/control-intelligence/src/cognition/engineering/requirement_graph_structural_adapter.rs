//! Native architectural interface construction from original declared shapes.
//! Exact source field identity anchors projections; richer records may be
//! reconstructed across different source owners. No arbitrary scalar alias,
//! guessed value, inferred unit conversion, or optional-to-required promotion.
use super::*;
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]pub(in super::super) enum Convert{Identity,Record(BTreeMap<String,Convert>),Array(Box<Convert>)}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]pub(in super::super) enum Plan{Source{producer:usize,path:String,conversion:Convert},Record(BTreeMap<String,Plan>)}
#[derive(Clone)]struct Port{producer:usize,name:String,path:String,shape:Value}
#[derive(Clone)]pub(super) enum Resolution{None,Unique(Plan),Ambiguous(Vec<Value>)}
fn conversion(a:&Value,b:&Value,depth:usize)->Option<Convert>{
 if depth>256||a["kind"]=="any"{return None;}
 use control_source_compiler::value_projection::{implies,guaranteed_fields};
 if implies(a,b).ok()?{return Some(Convert::Identity);}
 if a["kind"]=="union"{let mut options=a["options"].as_array()?.iter();let first=conversion(options.next()?,b,depth+1)?;return options.all(|v|conversion(v,b,depth+1).as_ref()==Some(&first)).then_some(first);}
 if b["kind"]=="union"{let mut options=b["options"].as_array()?.iter().filter_map(|v|conversion(a,v,depth+1));let first=options.next()?;return options.all(|v|v==first).then_some(first);}
 if b["kind"]=="record"{let source=guaranteed_fields(a).ok()?;let target=b["fields"].as_object()?;if target.is_empty(){return None;}let mut p=BTreeMap::new();
  for(k,t)in target{if source_projection::record_field_optional(b,k){if source.contains_key(k){p.insert(k.clone(),conversion(&source[k],t,depth+1)?);}else if a["kind"]!="record"||a["additional"]==true||a["fields"].get(k).is_some(){return None;}continue;}p.insert(k.clone(),conversion(source.get(k)?,t,depth+1)?);}
  return Some(Convert::Record(p));}
 if a["kind"]=="array"&&b["kind"]=="array"{if b.get("length").is_some()&&a["length"]!=b["length"]{return None;}let p=conversion(&a["items"],&b["items"],depth+1)?;return Some(if p==Convert::Identity{Convert::Identity}else{Convert::Array(Box::new(p))});}
 None
}
fn project(producer:usize,shape:&Value,name:&str,path:&str,out:&mut Vec<Port>,depth:usize){if depth>256{return;}out.push(Port{producer,name:name.into(),path:path.into(),shape:shape.clone()});if let Ok(fields)=control_source_compiler::value_projection::guaranteed_fields(shape){for(k,v)in fields{project(producer,&v,&k,&format!("{path}/{}",esc(&k)),out,depth+1);}}}
fn convert_report(p:&Convert)->Value{match p{Convert::Identity=>json!({"kind":"identity"}),Convert::Record(f)=>json!({"kind":"exact-named-record-reconstruction","fields":f.iter().map(|(k,v)|(k,convert_report(v))).collect::<BTreeMap<_,_>>() }),Convert::Array(p)=>json!({"kind":"elementwise-structural-projection","item":convert_report(p)})}}
pub(in super::super) fn report(p:&Plan)->Value{match p{Plan::Source{producer,path,conversion}=>json!({"priorRequirementStage":producer,"actualTypedProjection":path,"inventedInterfaceConversion":convert_report(conversion)}),Plan::Record(f)=>json!({"inventedRecordAssemblyFromActualProducers":f.iter().map(|(k,v)|(k,report(v))).collect::<BTreeMap<_,_>>() })}}
pub(in super::super) fn dependencies(p:&Plan,out:&mut BTreeSet<usize>){match p{Plan::Source{producer,..}=>{out.insert(*producer);},Plan::Record(f)=>for v in f.values(){dependencies(v,out)}}}
fn plans(ports:&[Port],name:&str,target:&Value,depth:usize)->Resolution{if depth>256{return Resolution::None;}let mut exact=vec![];for p in ports.iter().filter(|p|p.name==name){if let Some(conversion)=conversion(&p.shape,target,0){exact.push(Plan::Source{producer:p.producer,path:p.path.clone(),conversion});}}if exact.len()==1{return Resolution::Unique(exact.remove(0));}if !exact.is_empty(){return Resolution::Ambiguous(exact.iter().map(report).collect());}
 // If the consumer expects a rich named record, exact internal field roles
 // can establish its structural correspondence even without a matching outer
 // port name. Prefer a single complete producer over scattered projections.
 if target["kind"]=="record"{let Some(fields)=target["fields"].as_object()else{return Resolution::None;};if fields.len()<2||fields.keys().any(|k|source_projection::record_field_optional(target,k)){return Resolution::None;}
  let mut complete=vec![];for p in ports.iter().filter(|p|p.shape["kind"]=="record"){if let Some(conversion)=conversion(&p.shape,target,0){complete.push(Plan::Source{producer:p.producer,path:p.path.clone(),conversion});}}if complete.len()==1{return Resolution::Unique(complete.remove(0));}if !complete.is_empty(){return Resolution::Ambiguous(complete.iter().map(report).collect());}
  let mut assembled=BTreeMap::new();for(k,v)in fields{match plans(ports,k,v,depth+1){Resolution::Unique(p)=>{assembled.insert(k.clone(),p);},Resolution::Ambiguous(a)=>return Resolution::Ambiguous(a),Resolution::None=>return Resolution::None}}
  let p=Plan::Record(assembled);let mut owners=BTreeSet::new();dependencies(&p,&mut owners);if !owners.is_empty(){return Resolution::Unique(p);}
 }Resolution::None}
pub(super) fn resolve(sources:&[(usize,&Value)],name:&str,target:&Value)->Resolution{let mut ports=vec![];for (i,shape) in sources{project(*i,shape,"","",&mut ports,0);}plans(&ports,name,target,0)}
fn get(base:Value,path:&str)->Value{if path.is_empty(){base}else{json!({"op":"get","value":base,"path":path})}}
fn convert_expression(p:&Convert,base:Value,depth:usize)->Value{match p{Convert::Identity=>base,Convert::Record(f)=>json!({"op":"record","fields":f.iter().map(|(k,v)|(k,convert_expression(v,get(base.clone(),&format!("/{}",esc(k))),depth+1))).collect::<BTreeMap<_,_>>() }),Convert::Array(p)=>{let item=format!("graph_interface_item_{depth}");json!({"op":"map","value":base,"itemName":item,"indexName":format!("graph_interface_index_{depth}"),"body":convert_expression(p,json!({"op":"var","name":item}),depth+1)})}}}
pub(in super::super) fn expression(p:&Plan)->Value{match p{Plan::Source{producer,path,conversion}=>convert_expression(conversion,get(json!({"op":"var","name":format!("graph_stage_{producer}")}),path),0),Plan::Record(f)=>json!({"op":"record","fields":f.iter().map(|(k,v)|(k,expression(v))).collect::<BTreeMap<_,_>>() })}}
fn convert_value(p:&Convert,v:&Value)->Option<Value>{match p{Convert::Identity=>Some(v.clone()),Convert::Record(f)=>Some(Value::Object(f.iter().map(|(k,p)|Some((k.clone(),convert_value(p,v.get(k)?)?))).collect::<Option<serde_json::Map<String,Value>>>()?)),Convert::Array(p)=>Some(Value::Array(v.as_array()?.iter().map(|v|convert_value(p,v)).collect::<Option<Vec<_>>>()?))}}
pub(in super::super) fn value(p:&Plan,values:&BTreeMap<usize,Value>)->Option<Value>{match p{Plan::Source{producer,path,conversion}=>convert_value(conversion,values.get(producer)?.pointer(path)?),Plan::Record(f)=>Some(Value::Object(f.iter().map(|(k,p)|Some((k.clone(),value(p,values)?))).collect::<Option<serde_json::Map<String,Value>>>()?))}}

/// Re-index original source producer identities into a dense execution DAG
/// without changing any structural conversion or original typed projection.
pub(in super::super) fn remap(plan:&Plan,indices:&BTreeMap<usize,usize>)->Option<Plan>{Some(match plan{Plan::Source{producer,path,conversion}=>Plan::Source{producer:*indices.get(producer)?,path:path.clone(),conversion:conversion.clone()},Plan::Record(f)=>Plan::Record(f.iter().map(|(k,p)|Some((k.clone(),remap(p,indices)?))).collect::<Option<BTreeMap<_,_>>>()?)})}

/// Reopen every exact structural binding plan, including alternative nested
/// record assemblies. The ordinary unique resolver is unchanged; this is a
/// separate productive architecture search under the caller's native grant.
fn competing_plans(ports:&[Port],name:&str,target:&Value,depth:usize,b:&mut Budget,c:&AtomicBool)->Result<Vec<Plan>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native structural interface alternatives".into());}if depth>256{return Err("E_RESOURCE: native structural interface nesting requires renewed representation grant".into());}
 let mut exact=vec![];for p in ports.iter().filter(|p|p.name==name){b.spend(1,1)?;if let Some(conversion)=conversion(&p.shape,target,0){exact.push(Plan::Source{producer:p.producer,path:p.path.clone(),conversion});}}if !exact.is_empty(){return Ok(exact);}
 if target["kind"]!="record"{return Ok(vec![]);}let Some(fields)=target["fields"].as_object()else{return Ok(vec![]);};if fields.len()<2||fields.keys().any(|k|source_projection::record_field_optional(target,k)){return Ok(vec![]);}
 let mut whole=vec![];for p in ports.iter().filter(|p|p.shape["kind"]=="record"){b.spend(1,1)?;if let Some(conversion)=conversion(&p.shape,target,0){whole.push(Plan::Source{producer:p.producer,path:p.path.clone(),conversion});}}if !whole.is_empty(){return Ok(whole);}
 let mut partial=vec![BTreeMap::new()];for(k,shape)in fields{let alternatives=competing_plans(ports,k,shape,depth+1,b,c)?;if alternatives.is_empty(){return Ok(vec![]);}let work=(partial.len()as u64).saturating_mul(alternatives.len()as u64);b.spend(work,work)?;let mut next=vec![];let mut resident=0u64;for prior in &partial{for candidate in &alternatives{if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint named interface composition".into());}let mut combined=prior.clone();combined.insert(k.clone(),candidate.clone());let bytes=(report(&Plan::Record(combined.clone())).to_string().len()as u64).saturating_mul(4).saturating_add(128);resident=resident.saturating_add(bytes);if resident>b.memory_limit()/8{return Err("E_RESOURCE: competing structural interface products need renewed memory".into());}next.push(combined);}}partial=next;}
 Ok(partial.into_iter().map(Plan::Record).collect())
}
pub(super) fn alternatives(sources:&[(usize,&Value)],name:&str,target:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Plan>,String>{let mut ports=vec![];for(i,shape)in sources{project(*i,shape,"","",&mut ports,0);}let mut rows=competing_plans(&ports,name,target,0,b,c)?;let mut seen=BTreeSet::new();rows.retain(|p|seen.insert(report(p).to_string()));b.memory(&json!(rows.iter().map(report).collect::<Vec<_>>()))?;Ok(rows)}

/// Search every exact source-role projection and constructive record
/// assembly, including mixed-origin records. Unlike the conservative
/// ordinary resolver, this is a competing executable architecture search:
/// a complete direct projection never conceals a differently assembled
/// record which the original objective may require.
fn productive(ports:&[Port],name:&str,target:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Plan>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native mixed-origin structural interface search".into());}
 let mut choices=vec![];let mut resident=0u64;let mut seen=BTreeSet::new();
 fn retain(choices:&mut Vec<Plan>,seen:&mut BTreeSet<String>,resident:&mut u64,p:Plan,b:&Budget)->Result<(),String>{let identity=expression(&p).to_string();if !seen.insert(identity.clone()){return Ok(());}let bytes=(identity.len()as u64).saturating_add(report(&p).to_string().len()as u64).saturating_mul(4).saturating_add(128);*resident=resident.saturating_add(bytes);if *resident>b.memory_limit()/8{return Err("E_RESOURCE: native mixed-origin structural alternatives require renewed memory".into());}choices.push(p);Ok(())}
 let fields=target["fields"].as_object().filter(|f|target["kind"]=="record"&&f.len()>=2&&f.keys().all(|k|!source_projection::record_field_optional(target,k)));
 for p in ports{
  b.spend(1,1)?;if p.name!=name&&!(fields.is_some()&&p.shape["kind"]=="record"){continue;}
  if let Some(conversion)=conversion(&p.shape,target,0){retain(&mut choices,&mut seen,&mut resident,Plan::Source{producer:p.producer,path:p.path.clone(),conversion},b)?;}
 }
 if let Some(fields)=fields{
  let mut partial=vec![BTreeMap::<String,Plan>::new()];
  for(k,t)in fields{
   let options=productive(ports,k,t,b,c)?;if options.is_empty(){partial.clear();break;}
   let extent=(partial.len()as u64).saturating_mul(options.len()as u64);b.spend(extent,extent)?;
   let mut next=vec![];let mut partial_memory=0u64;
   for previous in &partial{for option in &options{if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact mixed-origin component record construction".into());}let mut candidate=previous.clone();candidate.insert(k.clone(),option.clone());partial_memory=partial_memory.saturating_add((report(&Plan::Record(candidate.clone())).to_string().len()as u64).saturating_mul(4).saturating_add(128));if partial_memory.saturating_add(resident)>b.memory_limit()/8{return Err("E_RESOURCE: exact mixed-origin record composition requires renewed memory".into());}next.push(candidate);}}
   partial=next;
  }
  for f in partial{retain(&mut choices,&mut seen,&mut resident,Plan::Record(f),b)?;}
 }
 Ok(choices)
}
fn normalize_complete_record(plan:Plan,target:&Value,sources:&[(usize,&Value)])->Plan{
 let Plan::Record(fields)=plan else{return plan;};
 let normalized=fields.into_iter().map(|(k,p)|{let t=&target["fields"][&k];(k,normalize_complete_record(p,t,sources))}).collect::<BTreeMap<_,_>>();
 // The identity of a fully closed record and rebuilding precisely those
 // same mandatory fields from one source object are the same computation.
 // Keep distinct alternatives for open records (whose extra fields may
 // survive a direct projection) and genuinely mixed sources.
 if target["kind"]=="record"&&target["additional"]==false{
  let mut origin=None;let mut valid=true;for(k,p)in &normalized{let Plan::Source{producer,path,..}=p else{valid=false;break;};let suffix=format!("/{}",esc(k));let Some(parent)=path.strip_suffix(&suffix)else{valid=false;break;};
   let reference=(*producer,parent.to_owned());if origin.as_ref().is_some_and(|prior|prior!=&reference){valid=false;break;}origin=Some(reference);
  }
  if valid{if let Some((producer,path))=origin{if let Some((_,source))=sources.iter().find(|(i,_)|*i==producer){
   let mut current=(**source).clone();let mut known=true;if !path.is_empty(){for part in path.trim_start_matches('/').split('/'){let k=part.replace("~1","/").replace("~0","~");let Some(value)=control_source_compiler::value_projection::guaranteed_fields(&current).ok().and_then(|mut f|f.remove(&k))else{known=false;break;};current=value;}}
   if known&&current["kind"]=="record"{if let Some(conversion)=conversion(&current,target,0){return Plan::Source{producer,path,conversion};}}
  }}}
 }
 Plan::Record(normalized)
}
pub(super) fn productive_alternatives(sources:&[(usize,&Value)],name:&str,target:&Value,required_origin:usize,b:&mut Budget,c:&AtomicBool)->Result<Vec<Plan>,String>{
 let mut ports=vec![];for(i,shape)in sources{project(*i,shape,"","",&mut ports,0);}
 let mut seen=BTreeSet::new();let rows=productive(&ports,name,target,b,c)?.into_iter().filter(|p|{let mut owners=BTreeSet::new();dependencies(p,&mut owners);owners.contains(&required_origin)}).map(|p|normalize_complete_record(p,target,sources)).filter(|p|seen.insert(expression(p).to_string())).collect::<Vec<_>>();Ok(rows)
}
/// Reopen an exact typed structural plan against the current source
/// contracts. Every field projection must be guaranteed by its producer;
/// neither optional fields nor guessed positional aliases become evidence.
pub(super) fn reopen(plan:&Plan,sources:&[(usize,&Value)],name:&str,target:&Value)->bool{
 match plan{
  Plan::Source{producer,path,conversion:expected}=>{
   let Some((_,shape))=sources.iter().find(|(i,_)|i==producer)else{return false;};let mut current=(**shape).clone();let mut last=String::new();
   if !path.is_empty(){let Some(rest)=path.strip_prefix('/')else{return false;};for part in rest.split('/'){let k=part.replace("~1","/").replace("~0","~");let Ok(mut fields)=control_source_compiler::value_projection::guaranteed_fields(&current)else{return false;};let Some(t)=fields.remove(&k)else{return false;};current=t;last=k;}}
   let complete_record=target["kind"]=="record"&&target["fields"].as_object().is_some_and(|f|f.len()>=2&&f.keys().all(|k|!source_projection::record_field_optional(target,k)))&&current["kind"]=="record";
   (last==name||complete_record)&&conversion(&current,target,0).as_ref()==Some(expected)
  },
  Plan::Record(f)=>target["kind"]=="record"&&target["fields"].as_object().is_some_and(|fields|fields.len()>=2&&fields.len()==f.len()&&fields.iter().all(|(k,t)|!source_projection::record_field_optional(target,k)&&f.get(k).is_some_and(|v|reopen(v,sources,k,t)))),
 }
}
