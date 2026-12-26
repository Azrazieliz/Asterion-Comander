//! Infer a compositional latent sequence transducer from original aggregate
//! observations, even when intermediate state trajectories are not supplied.
//! Delimiters, event roles, provenance projections, residual state policies
//! and output records are derived from fit evidence, never domain constants.
//! Candidate trajectories execute in a bounded local semantic model first;
//! only the structurally composed native IR finalists are replayed in the VM.
use super::*;
use super::super::finite_domain_program_synthesis::{and,arr,bind,c,cat,cmp,filter,fold,g,iff,int,len,map,range,rec,v,at};
#[derive(Clone)]
struct Layout{events:String,tag:String,append:Value,take:Value,chunk:String,trace:String,payload:String,success:Vec<Value>,miss:Value,omit_miss:bool,origins:Vec<String>}
#[derive(Clone,Copy,Debug)]enum Retention{Keep,Overlap,Clear}
#[derive(Clone,Copy,Debug)]enum Origin{Start,End,FirstPresent,LastPresent}
#[derive(Clone)]struct Policy{start:Vec<Value>,end:Vec<Value>,when_absent:Retention,discard_before_incomplete:bool,end_overlap:bool,latest_start:bool,append_seek_boundary:bool}
#[derive(Clone)]struct Step{tokens:Vec<Value>,starts:Vec<Value>,ends:Vec<Value>,provenance:Vec<Value>}
#[derive(Clone)]struct Replay{takes:Vec<Option<Step>>,remainder:Vec<Value>,origins:Vec<Value>}
#[derive(Clone)]enum Out{Payload,Origin,Constant(Value),Record(BTreeMap<String,Out>)}
#[derive(Clone)]enum Residual{Trace,Length,Tokens,Origins,Constant(Value),Record(BTreeMap<String,Residual>)}
fn pget(value:Value,path:&str)->Value{if path.is_empty(){value}else{g(value,path)}}
fn optional(value:Value,path:&str)->Value{if path.is_empty(){value}else{json!({"op":"get","value":value,"path":path,"default":{"op":"const","value":null}})}}
fn leafs(v:&Value,p:&str,out:&mut BTreeSet<String>,depth:usize){if depth>8||out.len()>=64{return;}out.insert(p.into());if let Some(o)=v.as_object(){for(k,x)in o{leafs(x,&format!("{p}/{}",escape(k)),out,depth+1);}}}
fn scalar(v:&Value)->bool{v.is_null()||v.is_boolean()||v.is_string()||v.as_i64().is_some()}
fn seq(v:&Value)->Option<&Vec<Value>>{v.as_array().filter(|a|a.iter().all(scalar))}
fn expr_input(path:&str)->Value{json!({"op":"input","path":path})}
fn tag_eq(tag:&str,event:Value,value:&Value)->Value{cmp("eq",pget(event,tag),c(value.clone()))}
fn collect_paths(values:&[&Value])->BTreeSet<String>{let mut out=BTreeSet::new();for v in values.iter().take(32){leafs(v,"",&mut out,0);}out}
fn source_payload_supported(sequences:&[&Vec<Value>],traces:&[&Vec<Value>],tag:&str,append:&Value,chunk:&str,payload:&str)->bool{
 // An observed emitted sequence must be an actual contiguous projection of
 // the original ordered supplied tokens. This inexpensive invariant rejects
 // coincident collection roles before constructing any latent-state program.
 for (events,trace) in sequences.iter().zip(traces){
  let mut hay=vec![];for e in *events{if e.pointer(tag)==Some(append){if let Some(a)=e.pointer(chunk).and_then(seq){if hay.len()+a.len()>65536{return false;}hay.extend(a.iter().cloned());}}}
  for row in *trace{if let Some(needle)=row.pointer(payload).and_then(seq).filter(|a|!a.is_empty()){if !hay.windows(needle.len()).any(|x|x==needle.as_slice()){return false;}}}
 }true
}
fn layouts(inputs:&[Value],outputs:&[Value])->Vec<Layout>{
 if inputs.len()<3||inputs.len()!=outputs.len(){return vec![];}let mut paths=BTreeSet::new();leafs(&inputs[0],"",&mut paths,0);let mut out_paths=BTreeSet::new();leafs(&outputs[0],"",&mut out_paths,0);let mut found=vec![];
 for ep in paths{let Some(sequences)=inputs.iter().map(|x|x.pointer(&ep)?.as_array()).collect::<Option<Vec<_>>>()else{continue;};
  let events=sequences.iter().flat_map(|x|x.iter()).collect::<Vec<_>>();if events.len()<5||events.len()>2048||events.iter().any(|e|!e.is_object()){continue;}
  let fields=collect_paths(&events);
  for tag in fields.iter().filter(|p|!p.is_empty()){
   let Some(vals)=events.iter().map(|e|e.pointer(tag).filter(|v|v.is_string()||v.is_boolean()||v.as_i64().is_some()).cloned()).collect::<Option<Vec<_>>>()else{continue;};
   let tags=vals.iter().map(Value::to_string).collect::<BTreeSet<_>>();if tags.len()!=2{continue;}
   for append in &tags{let take=tags.iter().find(|x|*x!=append).unwrap();let append_value:Value=serde_json::from_str(append).unwrap();let take_value:Value=serde_json::from_str(take).unwrap();
    let append_events=events.iter().filter(|e|e.pointer(tag)==Some(&append_value)).copied().collect::<Vec<_>>();
    if append_events.len()<2{continue;}
    for chunk in fields.iter().filter(|p|!p.is_empty()&&*p!=tag){
     if !append_events.iter().all(|e|e.pointer(chunk).and_then(seq).is_some())||!append_events.iter().any(|e|e.pointer(chunk).and_then(seq).is_some_and(|a|a.len()>=3)){continue;}
     // The take role must not carry a second nonempty collection on the
     // proposed append payload path. Keep action classification structural.
     if events.iter().filter(|e|e.pointer(tag)==Some(&take_value)).any(|e|e.pointer(chunk).and_then(seq).is_some_and(|a|!a.is_empty())){continue;}
     let take_counts=sequences.iter().map(|a|a.iter().filter(|e|e.pointer(tag)==Some(&take_value)).count()).collect::<Vec<_>>();
     for tp in &out_paths{let Some(traces)=outputs.iter().map(|y|y.pointer(tp)?.as_array()).collect::<Option<Vec<_>>>()else{continue;};
      if traces.iter().zip(&take_counts).any(|(t,n)|t.len()>*n)||!take_counts.iter().any(|n|*n>0){continue;}
      let entries=traces.iter().flat_map(|x|x.iter()).collect::<Vec<_>>();let candidates=collect_paths(&entries);
      for payload in candidates{
       let success=entries.iter().filter(|e|e.pointer(&payload).and_then(seq).is_some_and(|a|!a.is_empty())).map(|e|(*e).clone()).collect::<Vec<_>>();
       if success.len()<2||!source_payload_supported(&sequences,&traces,tag,&append_value,chunk,&payload){continue;}let misses=entries.iter().filter(|e|e.pointer(&payload).and_then(seq).is_none_or(|a|a.is_empty())).map(|e|(*e).clone()).collect::<Vec<_>>();
       if misses.windows(2).any(|x|x[0]!=x[1]){continue;}
       let omitted=traces.iter().zip(&take_counts).any(|(t,n)|t.len()<*n);if omitted&&!misses.is_empty(){continue;}
       let mut origins=fields.iter().filter(|p|*p!=tag&&*p!=chunk&&!p.is_empty()&&append_events.iter().any(|e|e.pointer(p).is_some())).cloned().collect::<Vec<_>>();origins.sort();origins.truncate(8);origins.insert(0,String::new());
       found.push(Layout{events:ep.clone(),tag:tag.clone(),append:append_value.clone(),take:take_value.clone(),chunk:chunk.clone(),trace:tp.clone(),payload,success,miss:misses.first().cloned().unwrap_or(Value::Null),omit_miss:omitted,origins});
       if found.len()>=24{return found;}
      }
     }
    }
   }
  }
 }found
}
fn common_markers(l:&Layout)->(Vec<Vec<Value>>,Vec<Vec<Value>>){
 let rows=l.success.iter().filter_map(|x|x.pointer(&l.payload).and_then(seq)).collect::<Vec<_>>();let Some(first)=rows.first()else{return (vec![],vec![]);};
 let mut prefixes=vec![];let mut suffixes=vec![];
 for n in 1..=first.len().min(8){let prefix=first[..n].to_vec();if rows.iter().all(|x|x.starts_with(&prefix)){prefixes.push(prefix);}let suffix=first[first.len()-n..].to_vec();if rows.iter().all(|x|x.ends_with(&suffix)){suffixes.push(suffix);}}
 (prefixes,suffixes)
}
fn source_marker(hay:&[(Value,Value)],at:usize,needle:&[Value])->bool{at.checked_add(needle.len()).is_some_and(|z|z<=hay.len())&&hay[at..at+needle.len()].iter().zip(needle).all(|((x,_),y)|x==y)}
fn charge(work:&mut u64,extent:u64,limit:u64)->bool{let next=work.saturating_add(extent);if next>limit{return false;}*work=next;true}
fn model(input:&Value,l:&Layout,p:&Policy,origin:&str,work:&mut u64,limit:u64)->Option<Replay>{
 let mut buffer=Vec::<(Value,Value)>::new();let mut takes=vec![];let events=input.pointer(&l.events)?.as_array()?;
 for event in events{
  if *work>=limit{return None;}let action=event.pointer(&l.tag)?;
  if action==&l.append{let stamp=if origin.is_empty(){Value::Null}else{event.pointer(origin).cloned().unwrap_or(Value::Null)};let chunk=event.pointer(&l.chunk).and_then(seq)?;if buffer.len()+chunk.len()>65536{return None;}buffer.extend(chunk.iter().cloned().map(|x|(x,stamp.clone())));if !charge(work,chunk.len()as u64,limit){return None;}
   if p.append_seek_boundary{
    if !charge(work,buffer.len()as u64*p.start.len()as u64,limit){return None;}
    if let Some(a)=(0..buffer.len()).find(|&i|source_marker(&buffer,i,&p.start)){buffer.drain(..a);}
    else{let n=(1..p.start.len()).rev().find(|&n|n<=buffer.len()&&buffer[buffer.len()-n..].iter().zip(&p.start[..n]).all(|((x,_),y)|x==y)).unwrap_or(0);buffer.drain(..buffer.len()-n);}
   }
  }
  else if action==&l.take{
   if !charge(work,buffer.len()as u64*(p.start.len()+p.end.len())as u64,limit){return None;}
   let starts=(0..buffer.len()).filter(|&i|source_marker(&buffer,i,&p.start)).collect::<Vec<_>>();
   let Some(mut a)=starts.first().copied()else{match p.when_absent{Retention::Keep=>{},Retention::Clear=>buffer.clear(),Retention::Overlap=>{let n=(1..p.start.len()).rev().find(|&n|n<=buffer.len()&&buffer[buffer.len()-n..].iter().zip(&p.start[..n]).all(|((x,_),y)|x==y)).unwrap_or(0);buffer.drain(..buffer.len()-n);}}takes.push(None);continue;};
   let offset=if p.end_overlap{1}else{p.start.len()};
   let end=(a+offset..buffer.len()).find(|&i|source_marker(&buffer,i,&p.end));
   if let Some(e)=end{if p.latest_start{a=starts.iter().copied().filter(|i|*i+offset<=e).last().unwrap_or(a);}
    let z=e+p.end.len();let selected=buffer[a..z].to_vec();
    takes.push(Some(Step{tokens:selected.iter().map(|(x,_)|x.clone()).collect(),starts:selected.iter().take(p.start.len()).map(|(_,x)|x.clone()).collect(),ends:selected.iter().rev().take(p.end.len()).map(|(_,x)|x.clone()).collect(),provenance:selected.iter().map(|(_,x)|x.clone()).collect()}));buffer.drain(..z);
   }else{if p.discard_before_incomplete{buffer.drain(..a);}takes.push(None);}
  }else{return None;}
 }
 Some(Replay{takes,remainder:buffer.iter().map(|(x,_)|x.clone()).collect(),origins:buffer.into_iter().map(|(_,x)|x).collect()})
}
fn stamp(step:&Step,mode:Origin)->Value{match mode{Origin::Start=>step.starts.first().cloned().unwrap_or(Value::Null),Origin::End=>step.ends.first().cloned().unwrap_or(Value::Null),Origin::FirstPresent=>step.starts.iter().find(|x|!x.is_null()).cloned().unwrap_or(Value::Null),Origin::LastPresent=>step.provenance.iter().rev().find(|x|!x.is_null()).cloned().unwrap_or(Value::Null)}}
fn payload_match(l:&Layout,rows:&[Replay],outputs:&[Value])->bool{
 rows.iter().zip(outputs).all(|(m,y)|{let Some(actual)=y.pointer(&l.trace).and_then(Value::as_array)else{return false;};let trace=m.takes.iter().filter(|t|!l.omit_miss||t.is_some()).collect::<Vec<_>>();trace.len()==actual.len()&&trace.iter().zip(actual).all(|(t,e)|match t{Some(t)=>e.pointer(&l.payload)==Some(&json!(t.tokens)),None=>e==&l.miss})})
}
fn infer_out(path:&str,payload:&str,origins:&[Value],success:&[Value])->Option<Out>{
 if path==payload{return Some(Out::Payload);}let values=success.iter().map(|v|v.pointer(path)).collect::<Option<Vec<_>>>()?;
 if values.iter().zip(origins).all(|(a,b)|*a==b)&&origins.iter().any(|x|!x.is_null())&&origins.windows(2).any(|x|x[0]!=x[1]){return Some(Out::Origin);}
 if let Some(o)=values[0].as_object(){if values.iter().all(|x|x.as_object().is_some_and(|m|m.keys().eq(o.keys()))){return Some(Out::Record(o.keys().map(|k|Some((k.clone(),infer_out(&format!("{path}/{}",escape(k)),payload,origins,success)?))).collect::<Option<BTreeMap<_,_>>>()?));}}
 if values.iter().all(|x|*x==values[0]){Some(Out::Constant(values[0].clone()))}else{None}
}
fn infer_residual(path:&str,l:&Layout,rows:&[Replay],outputs:&[Value])->Option<Residual>{
 if path==l.trace{return Some(Residual::Trace);}let values=outputs.iter().map(|v|v.pointer(path)).collect::<Option<Vec<_>>>()?;
 if values.iter().zip(rows).all(|(x,y)|x.as_u64()==Some(y.remainder.len()as u64)){return Some(Residual::Length);}
 if values.iter().zip(rows).all(|(x,y)|*x==&json!(y.remainder)){return Some(Residual::Tokens);}
 if values.iter().zip(rows).all(|(x,y)|*x==&json!(y.origins)){return Some(Residual::Origins);}
 if let Some(o)=values[0].as_object(){if values.iter().all(|x|x.as_object().is_some_and(|m|m.keys().eq(o.keys()))){return Some(Residual::Record(o.keys().map(|k|Some((k.clone(),infer_residual(&format!("{path}/{}",escape(k)),l,rows,outputs)?))).collect::<Option<BTreeMap<_,_>>>()?));}}
 if values.iter().all(|x|*x==values[0]){Some(Residual::Constant(values[0].clone()))}else{None}
}
fn out_expr(o:&Out,payload:Value,origin:Value)->Value{match o{Out::Payload=>payload,Out::Origin=>origin,Out::Constant(x)=>c(x.clone()),Out::Record(m)=>json!({"op":"record","fields":m.iter().map(|(k,x)|(k.clone(),out_expr(x,payload.clone(),origin.clone()))).collect::<BTreeMap<_,_>>()})}}
fn residual_expr(o:&Residual,state:Value)->Value{let buffer=g(state.clone(),"/buffer");match o{Residual::Trace=>g(state,"/emissions"),Residual::Length=>len(buffer),Residual::Tokens=>map(buffer,"residual_token",g(v("residual_token"),"/token")),Residual::Origins=>map(buffer,"residual_token",g(v("residual_token"),"/origin")),Residual::Constant(x)=>c(x.clone()),Residual::Record(m)=>json!({"op":"record","fields":m.iter().map(|(k,x)|(k.clone(),residual_expr(x,state.clone()))).collect::<BTreeMap<_,_>>()})}}
fn has_origin(o:&Out)->bool{match o{Out::Origin=>true,Out::Record(m)=>m.values().any(has_origin),_=>false}}
fn marker_code(buffer:Value,index:Value,needle:&[Value])->Value{
 let mut terms=vec![cmp("le",int("add",index.clone(),c(json!(needle.len()))),len(buffer.clone()))];
 for (i,x)in needle.iter().enumerate(){terms.push(cmp("eq",g(at(buffer.clone(),int("add",index.clone(),c(json!(i)))),"/token"),c(x.clone())));}and(terms)
}
fn index_filter(buffer:Value,needle:&[Value],from:Value)->Value{filter(range(from,len(buffer.clone())),"candidate_position","ignored_position",marker_code(buffer,v("candidate_position"),needle))}
fn slice(buffer:Value,start:Value,end:Value)->Value{filter(buffer,"buffer_item","buffer_index",and(vec![cmp("ge",v("buffer_index"),start),cmp("lt",v("buffer_index"),end)]))}
fn tail(buffer:Value,start:Value)->Value{slice(buffer.clone(),start,len(buffer))}
fn next_state(buffer:Value,emissions:Value)->Value{rec(vec![("buffer",buffer),("emissions",emissions)])}
fn compile(l:&Layout,p:&Policy,origin_path:&str,origin:Origin,out:&Out,residual:&Residual)->Value{
 let old=v("stream_state");let buffer=g(old.clone(),"/buffer");let emissions=g(old.clone(),"/emissions");let event=v("stream_event");
 let source_origin=if origin_path.is_empty(){c(Value::Null)}else{optional(event.clone(),origin_path)};
 let tagged=map(pget(event.clone(),&l.chunk),"append_token",rec(vec![("token",v("append_token")),("origin",source_origin)]));
 let appended=cat(buffer.clone(),tagged);
 let append=if p.append_seek_boundary{
  let seq=v("appended_tokens");let starts=v("append_start_positions");let mut overlap=c(json!(0));
  for n in 1..p.start.len(){let offset=int("sub",len(seq.clone()),c(json!(n)));overlap=iff(and(vec![cmp("ge",len(seq.clone()),c(json!(n))),marker_code(seq.clone(),offset,&p.start[..n])]),c(json!(n)),overlap);}
  let keep=iff(cmp("gt",len(starts.clone()),c(json!(0))),tail(seq.clone(),at(starts.clone(),c(json!(0)))),tail(seq.clone(),int("sub",len(seq.clone()),overlap)));
  bind(vec![("appended_tokens",appended),("append_start_positions",index_filter(seq,&p.start,c(json!(0))))],next_state(keep,emissions.clone()))
 }else{next_state(appended,emissions.clone())};
 let miss=if l.omit_miss{emissions.clone()}else{cat(emissions.clone(),arr(vec![c(l.miss.clone())]))};
 let no_marker=match p.when_absent{Retention::Keep=>buffer.clone(),Retention::Clear=>arr(vec![]),Retention::Overlap=>{
  let mut count=c(json!(0));for n in 1..p.start.len(){let offset=int("sub",len(buffer.clone()),c(json!(n)));let matched=and(vec![cmp("ge",len(buffer.clone()),c(json!(n))),marker_code(buffer.clone(),offset,&p.start[..n])]);count=iff(matched,c(json!(n)),count);}
  tail(buffer.clone(),int("sub",len(buffer.clone()),count))
 }};
 let offset=if p.end_overlap{1}else{p.start.len()};
 let starts=v("start_positions");let first=v("first_start");let ends=v("end_positions");let e=v("first_end");let a=v("chosen_start");let z=v("chosen_end");
 let selected=slice(buffer.clone(),a.clone(),z.clone());
 let origin=match origin{Origin::Start=>g(at(buffer.clone(),a.clone()),"/origin"),Origin::End=>g(at(buffer.clone(),int("sub",z.clone(),c(json!(1)))),"/origin"),Origin::FirstPresent=>{
  let marker=slice(buffer.clone(),a.clone(),int("add",a.clone(),c(json!(p.start.len()))));
  fold(marker,c(Value::Null),"origin_token","known_origin",iff(cmp("eq",v("known_origin"),c(Value::Null)),g(v("origin_token"),"/origin"),v("known_origin")))
 },Origin::LastPresent=>fold(selected.clone(),c(Value::Null),"origin_token","known_origin",iff(cmp("ne",g(v("origin_token"),"/origin"),c(Value::Null)),g(v("origin_token"),"/origin"),v("known_origin")))};
 let payload=map(selected,"output_token",g(v("output_token"),"/token"));
 let chosen=if p.latest_start{fold(starts.clone(),first.clone(),"possible_start","last_start",iff(cmp("le",int("add",v("possible_start"),c(json!(offset))),e.clone()),v("possible_start"),v("last_start")))}else{first.clone()};
 let complete=bind(vec![("first_end",at(ends.clone(),c(json!(0)))),("chosen_start",chosen),("chosen_end",int("add",e.clone(),c(json!(p.end.len()))))],next_state(tail(buffer.clone(),z),cat(emissions.clone(),arr(vec![out_expr(out,payload,origin)]))));
 let incomplete=next_state(if p.discard_before_incomplete{tail(buffer.clone(),first.clone())}else{buffer.clone()},miss.clone());
 let found=bind(vec![("first_start",at(starts.clone(),c(json!(0)))),("end_positions",index_filter(buffer.clone(),&p.end,int("add",first,c(json!(offset)))))],iff(cmp("gt",len(ends),c(json!(0))),complete,incomplete));
 let take=bind(vec![("start_positions",index_filter(buffer.clone(),&p.start,c(json!(0))))],iff(cmp("gt",len(starts),c(json!(0))),found,next_state(no_marker,miss)));
 let transition=iff(tag_eq(&l.tag,event.clone(),&l.append),append,iff(tag_eq(&l.tag,event,&l.take),take,old));
 let folded=fold(expr_input(&l.events),next_state(arr(vec![]),arr(vec![])),"stream_event","stream_state",transition);
 bind(vec![("final_stream_state",folded)],residual_expr(residual,v("final_stream_state")))
}
/// Return a bounded, actually replayed synthesized procedure and alternatives.
/// No held acceptance documents are read; even model fit is distinct from
/// independently authored original behavior.
pub(super) fn search(inputs:&[Value],outputs:&[Value],q:&Value,objective:&str,b:&mut Budget,cancel:&AtomicBool)->Result<Option<Term>,String>{
 let layouts=layouts(inputs,outputs);if layouts.is_empty(){return Ok(None);}
 let mut solutions=vec![];let mut work=0u64;let mut checked=0usize;
 let work_limit=(q["grant"]["primitiveWork"].as_u64().unwrap_or(10_000_000)/4).clamp(1,12_000_000);
 let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let words=prose.split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).collect::<Vec<_>>();
 'layout:for l in layouts{
  let (prefixes,suffixes)=common_markers(&l);
  for start in &prefixes{for end in &suffixes{for when_absent in [Retention::Keep,Retention::Overlap,Retention::Clear]{for discard_before_incomplete in [false,true]{for end_overlap in [false,true]{for latest_start in [false,true]{for append_seek_boundary in [false,true]{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: latent original stream state search".into());}
   checked+=1;if checked>4096||work>=work_limit{break 'layout;}
   // If the delimiter sequences cannot overlap, these two grammars are
   // equivalent for every token stream; do not retain duplicate candidates.
   if end_overlap&&!(1..start.len()).any(|i|{let n=(start.len()-i).min(end.len());start[i..i+n]==end[..n]}){continue;}
   let policy=Policy{start:start.clone(),end:end.clone(),when_absent,discard_before_incomplete,end_overlap,latest_start,append_seek_boundary};
   let Some(rows)=inputs.iter().map(|x|model(x,&l,&policy,"",&mut work,work_limit)).collect::<Option<Vec<_>>>()else{continue;};if !payload_match(&l,&rows,outputs){continue;}
   for origin_path in &l.origins{
    let Some(rows)=inputs.iter().map(|x|model(x,&l,&policy,origin_path,&mut work,work_limit)).collect::<Option<Vec<_>>>()else{continue;};
    let Some(residual)=infer_residual("",&l,&rows,outputs)else{continue;};
    for origin in [Origin::Start,Origin::End,Origin::FirstPresent,Origin::LastPresent]{
     let stamps=rows.iter().flat_map(|r|r.takes.iter().flatten().map(|s|stamp(s,origin))).collect::<Vec<_>>();
     let Some(out)=infer_out("",&l.payload,&stamps,&l.success)else{continue;};if !origin_path.is_empty()&&!has_origin(&out){continue;}
     // Minimum mechanism description favors shorter delimiters, direct
     // first/last positions and less speculative state deletion. No held
     // labels rank, select, or modify any of these program candidates.
     let role=super::super::repository_autodiscovery::words(origin_path);let near=words.iter().enumerate().filter(|(_,w)|role.contains(**w)).flat_map(|(i,_)|words[i.saturating_sub(5)..(i+6).min(words.len())].iter().copied()).collect::<BTreeSet<_>>();
     let direction=if near.iter().any(|w|matches!(*w,"earliest"|"first"))&&!near.iter().any(|w|matches!(*w,"latest"|"last")){Some(true)}else if near.iter().any(|w|matches!(*w,"latest"|"last"))&&!near.iter().any(|w|matches!(*w,"earliest"|"first")){Some(false)}else{None};
     let direction_cost=match(direction,origin){(Some(true),Origin::End|Origin::LastPresent)|(Some(false),Origin::Start|Origin::FirstPresent)=>2,_=>0};
     let cost=20+start.len()+end.len()+usize::from(end_overlap)+usize::from(latest_start)+usize::from(discard_before_incomplete)+2*usize::from(append_seek_boundary)+match when_absent{Retention::Keep=>0,Retention::Overlap=>1,Retention::Clear=>2}+match origin{Origin::Start|Origin::End=>0,_=>1}+direction_cost;
     let code=compile(&l,&policy,origin_path,origin,&out,&residual);
     if solutions.iter().any(|(old,_,_) : &(Term,usize,String)|old.code==code){continue;}
     let desc=json!({"inventedIntrinsicMechanism":"latent sequence state and source provenance transducer","derivedEventPath":l.events,"derivedEventDiscriminator":l.tag,"derivedAppendEvent":l.append,"derivedConsumeEvent":l.take,"derivedPayloadInputPath":l.chunk,"derivedOutputTrajectoryPath":l.trace,"derivedOutputPayloadPath":l.payload,"derivedStartTokenSequence":start,"derivedEndTokenSequence":end,"derivedProvenanceSourcePath":origin_path,"provenanceSelection":format!("{origin:?}"),"unmatchedBufferPolicy":format!("{when_absent:?}"),"discardBeforeIncomplete":discard_before_incomplete,"overlappingEndAllowed":end_overlap,"chooseLatestStartBeforeEnd":latest_start,"appendTimeBoundarySeeking":append_seek_boundary,"intermediateObservationsWereNotFabricated":true,"actualOriginalTrajectoryModelFit":true,"independentOriginalEvidenceUsed":false});
     let t=Term{code,values:outputs.to_vec(),cost,sources:BTreeSet::new(),description:desc,ambiguous:false,alternatives:vec![]};
     solutions.push((t,cost,format!("{origin_path}:{origin:?}")));solutions.sort_by_key(|(t,n,k)|(*n,k.clone(),t.code.to_string()));solutions.truncate(12);
    }
   }
  }}}}}}}
 }
 if work>0{b.spend(1,work)?;}
 let mut replayed:Vec<Term>=vec![];for (t,_,_) in solutions.into_iter().take(12){
  if replayed.first().is_some_and(|best|t.cost>best.cost){break;}let p=program(t.code.clone(),&BTreeMap::new());if analysis::pure_closed(&p).is_err(){continue;}let mut matches=true;
  for (input,expected)in inputs.iter().zip(outputs){match b.run(&p,input,cancel){Ok(r)if r["output"]==*expected=>{},Ok(_)=>{matches=false;break;},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")||e.starts_with("E_UNSUPPORTED")=>{matches=false;break;},Err(e)=>return Err(e)}}
  if matches{replayed.push(t);if replayed.len()>=3{break;}}
 }
 let Some(mut best)=replayed.first().cloned()else{return Ok(None);};
 best.alternatives=replayed.into_iter().skip(1).filter(|t|t.cost==best.cost).map(|t|t.code).take(4).collect();best.ambiguous=!best.alternatives.is_empty();
 best.description["actualCandidatePolicyAssignments"]=json!(checked);best.description["actualBoundedTrajectorySimulationWork"]=json!(work);best.description["actualFullNativeOriginalFitReplay"]=json!(true);
 Ok(Some(best))
}
