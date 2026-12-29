//! Typed role alternatives are neither interchangeable names nor independent
//! source programs. Preserve every exact public/producer hypothesis, share
//! computation synthesis for identical type interpretations, then instantiate
//! only jointly coherent original source origin graphs.
use super::*;
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub(super) struct Identity{pub node:usize,pub mechanism:String,pub root:String}
#[derive(Clone)]
pub(super) struct Origin{pub producer:Identity,pub path:String,pub lineage:BTreeMap<usize,Identity>}
#[derive(Clone)]
pub(super) struct Role{pub row:Value,pub origin:Option<Origin>}
pub(super) type Pool=BTreeMap<String,Vec<Role>>;
#[derive(Clone)]
pub(super) struct TypeChoice{pub role:Value,pub shape:Value}
pub(super) struct BindingChoice{pub public:BTreeMap<String,Value>,pub derived:BTreeMap<String,Value>,pub lineage:BTreeMap<usize,Identity>}
pub(super) fn projected(shape:&Value,path:&str)->Option<Value>{
 let mut current=shape.clone();if path.is_empty(){return Some(current);}for part in path.strip_prefix('/')?.split('/'){let k=part.replace("~1","/").replace("~0","~");current=control_source_compiler::value_projection::guaranteed_fields(&current).ok()?.remove(&k)?;}Some(current)
}
fn selected_origin<'a>(nodes:&'a[Node],id:usize,digest:&str,root:Option<&str>)->Option<&'a Mechanism>{let mut options=nodes.get(id)?.options.iter().filter(|m|m.identity==digest&&root.is_none_or(|r|m.root==r));let first=options.next()?;options.all(|m|m.root==first.root&&m.program==first.program&&m.output==first.output&&m.source["actualPinnedJointRoleInputOrigins"]==first.source["actualPinnedJointRoleInputOrigins"]).then_some(first)}
/// A newly derived consumer can depend on an already compositional source
/// role. Reopen its complete exact producer lineage, not merely one stage
/// index. An incompatible upstream role selection cannot produce an
/// executable joint architecture and cycles do not prove source meaning.
pub(super) fn lineage(nodes:&[Node],producer:usize,m:&Mechanism,consumer:usize,b:&mut Budget,c:&AtomicBool)->Result<Option<BTreeMap<usize,Identity>>,String>{
 if producer==consumer{return Ok(None);}let mut table=BTreeMap::<usize,Identity>::new();let mut active=BTreeSet::<usize>::new();let mut agenda=vec![(producer,m,false)];
 while let Some((id,current,exit))=agenda.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native requirement source role lineage".into());}b.spend(1,1)?;
  if exit{active.remove(&id);continue;}if id==consumer||active.contains(&id){return Ok(None);}
  let identity=Identity{node:id,mechanism:current.identity.clone(),root:current.root.clone()};
  if let Some(prior)=table.get(&id){if prior!=&identity{return Ok(None);}continue;}
  table.insert(id,identity);active.insert(id);agenda.push((id,current,true));
  for(_,pin)in current.source["actualPinnedJointRoleInputOrigins"].as_object().into_iter().flatten(){let Some(source)=pin["producerNode"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Ok(None);};let Some(digest)=pin["programDigest"].as_str()else{return Ok(None);};let Some(source_m)=selected_origin(nodes,source,digest,pin["actualOriginalProducerRoot"].as_str())else{return Ok(None);};let Some(path)=pin["outputPath"].as_str()else{return Ok(None);};if projected(&source_m.output,path).as_ref()!=Some(&pin["outputShape"]){return Ok(None);}agenda.push((source,source_m,false));}
 }
 Ok(Some(table))
}
fn exact_name(text:&str,name:&str)->bool{
 let words=text.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|s|!s.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();let name=name.to_lowercase();if words.iter().any(|w|w==&name){return true;}let parts=name.split('_').filter(|s|!s.is_empty()).collect::<Vec<_>>();!parts.is_empty()&&words.windows(parts.len()).any(|w|w.iter().zip(&parts).all(|(a,z)|a==*z))
}
/// Type hypotheses are distinct from source origins. The same typed
/// computation need not be synthesized or replayed separately for five
/// competing mechanisms exposing the same original named result role.
pub(super) fn types(pool:&Pool,text:&str)->Vec<(String,Vec<TypeChoice>)>{
 let mut result=vec![];for(name,roles)in pool{if !exact_name(text,name){continue;}let mut grouped=BTreeMap::<String,(Value,Vec<Value>)>::new();for role in roles{let shape=&role.row["shape"];let slot=grouped.entry(shape.to_string()).or_insert_with(||(shape.clone(),vec![]));slot.1.push(role.row.clone());}if !grouped.is_empty(){result.push((name.clone(),grouped.into_values().map(|(shape,origins)|TypeChoice{role:json!({"role":name,"shape":shape,"actualOriginalCompetingTypedSourceRoleOrigins":origins}),shape}).collect()));}}
 result
}
pub(super) fn type_rows(types:&[(String,Vec<TypeChoice>)],positions:&[usize])->Vec<Value>{types.iter().zip(positions).map(|((_,choices),i)|choices[*i].role.clone()).collect()}
pub(super) fn type_pin(types:&[(String,Vec<TypeChoice>)],positions:&[usize])->Result<String,String>{digest("control.original-common-requirement-typed-role-interpretation",&json!(types.iter().zip(positions).map(|((name,choices),i)|json!({"role":name,"shape":choices[*i].shape})).collect::<Vec<_>>()))}
pub(super) fn advance(types:&[(String,Vec<TypeChoice>)],positions:&mut[usize])->bool{for i in(0..types.len()).rev(){positions[i]+=1;if positions[i]<types[i].1.len(){return true;}positions[i]=0;}false}
fn merge_lineage(a:&BTreeMap<usize,Identity>,z:&BTreeMap<usize,Identity>)->Option<BTreeMap<usize,Identity>>{let mut result=a.clone();for(i,identity)in z{if result.get(i).is_some_and(|prior|prior!=identity){return None;}result.insert(*i,identity.clone());}Some(result)}
/// Instantiate source origin variants only for the formals actually used
/// by the acquired executable program. All direct and inherited source
/// pins must coexist in one original dependency graph.
pub(super) fn bindings(mechanism:&Mechanism,pool:&Pool,graph:&Value,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<(Vec<BindingChoice>,bool),String>{
 let Some(fields)=root_input(&mechanism.input)else{return Ok((vec![],true));};let mut slots=vec![];for(name,shape)in fields{
  let options=pool.get(name).into_iter().flatten().filter(|r|r.row["shape"]==*shape).collect::<Vec<_>>();if options.is_empty(){return Ok((vec![],true));}slots.push((name,shape,options));
 }
 slots.sort_by_key(|(_,_,options)|options.len());let mut frontier=vec![(0usize,BindingChoice{public:BTreeMap::new(),derived:BTreeMap::new(),lineage:BTreeMap::new()})];let mut candidates=vec![];let mut resident=0u64;let mut complete=true;
 let estimate=|x:&BindingChoice|x.public.values().chain(x.derived.values()).map(|v|v.to_string().len()as u64).sum::<u64>().saturating_mul(4).saturating_add((x.lineage.len()as u64).saturating_mul(256)).saturating_add(384);
 while let Some((at,choice))=frontier.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original role origin assignment".into());}
  resident=resident.saturating_sub(estimate(&choice));if b.remaining_steps()==0||b.remaining_primitive()==0{complete=false;break;}b.spend(1,1)?;
  if at==slots.len(){resident=resident.saturating_add(estimate(&choice));candidates.push(choice);continue;}
  let(name,shape,origins)=&slots[at];if b.remaining_steps()==0||(origins.len()as u64)>b.remaining_primitive(){complete=false;break;}b.spend(1,origins.len()as u64)?;let mut next=vec![];
  for role in origins.iter().rev(){
   let mut public=choice.public.clone();let mut derived=choice.derived.clone();let lineage=if let Some(origin)=&role.origin{
    let Some(lineage)=merge_lineage(&choice.lineage,&origin.lineage)else{continue;};
    derived.insert((*name).clone(),json!({"producerNode":origin.producer.node,"programDigest":origin.producer.mechanism,"actualOriginalProducerRoot":origin.producer.root,"outputPath":origin.path,"outputShape":shape,"actualOriginalNestedProducerRoleEvidence":role.row}));lineage
   }else{public.insert((*name).clone(),json!({"publicRole":name,"originalDeclaredShape":shape,"actualOriginalSourceRoleHypothesis":role.row,"originalRequirementGraphDigest":graph["digest"],"originalObjectiveSha256":hash(objective)}));choice.lineage.clone()};
   next.push((at+1,BindingChoice{public,derived,lineage}));
  }
  let bytes=next.iter().map(|(_,x)|estimate(x)).sum::<u64>();if resident.saturating_add(bytes)>b.memory_limit()/8{complete=false;break;}resident=resident.saturating_add(bytes);frontier.extend(next);
 }
 Ok((candidates,complete))
}
pub(super) fn report_lineage(choice:&BindingChoice)->Value{json!(choice.lineage.values().map(|x|json!({"actualOriginalProducerStage":x.node,"actualOriginalProducerProgramDigest":x.mechanism,"actualOriginalProducerRoot":x.root})).collect::<Vec<_>>())}
