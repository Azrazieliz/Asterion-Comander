//! Adaptive native response realization over distinct exact semantic claims.
//! Work is charged by actual renewable search progress rather than reserved
//! and discarded in equal slices. An incomplete current search is retained
//! as a cursor, never cached permanently as failed grammar. Requested-language
//! grammar, attributed source-language evidence, and structural fallback are
//! distinct presentation qualifications of the same original proof.
use super::*;
#[derive(Clone)]pub(in crate::cognition::workspace::dialogue) struct Surface{pub text:String,pub native:Option<Value>,pub attributed_source:Option<Value>,pub deferred:Option<Value>}
#[derive(Clone)]enum Row{Native(Value),Attributed(Value),Structural(String),Pending(Value),Exhausted}
impl Row{fn extent(&self,key:&str)->Result<u64,String>{let payload=match self{Self::Native(v)|Self::Attributed(v)|Self::Pending(v)=>crate::cognition::workspace::serialized_extent(v)?.saturating_mul(4),Self::Structural(s)=>s.len()as u64*4,Self::Exhausted=>0};Ok(payload.saturating_add(key.len()as u64*4+128))}fn complete(&self)->bool{!matches!(self,Self::Pending(_))}}
pub(in crate::cognition::workspace::dialogue) struct Cache{grant:Value,remaining:u64,planned:usize,seen:BTreeSet<String>,rows:BTreeMap<String,Row>,memory:u64,bytes:u64,measured_success_work:u64,successes:u64,initial:u64}
impl Cache{
 pub(in crate::cognition::workspace::dialogue) fn new(grant:&Value,work:u64,planned:usize)->Self{Self{grant:grant.clone(),remaining:work,planned:planned.max(1),seen:BTreeSet::new(),rows:BTreeMap::new(),memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8,bytes:0,measured_success_work:0,successes:0,initial:work}}
 pub(in crate::cognition::workspace::dialogue) fn work_used(&self)->u64{self.initial.saturating_sub(self.remaining)}
 fn store(&mut self,key:String,row:Row)->Result<(),String>{let prior=self.rows.get(&key).map(|p|p.extent(&key)).transpose()?.unwrap_or(0);let required=row.extent(&key)?;let total=self.bytes.saturating_sub(prior).saturating_add(required);if total<=self.memory{self.bytes=total;self.rows.insert(key,row);}Ok(())}
 fn debit(&mut self,reported:u64,limit:u64){self.remaining=self.remaining.saturating_sub(reported.max(1).min(limit).min(self.remaining));}
 fn source_surface(s:&Interaction,mut v:Value)->Row{let requested=if s.language=="auto"{"en"}else{s.language.as_str()};if v["actualSurfaceOutputLanguage"].as_str().is_some_and(|lang|lang!=requested)&&v["actualSourceLanguageFallback"]!=true{let incomplete=v["actualSpeechUnits"].as_array().is_none_or(Vec::is_empty);v["actualSourceLanguageFallback"]=json!(true);v["actualSourceLanguageAttributionIncomplete"]=json!(incomplete);}if v["actualSourceLanguageFallback"]==true||v["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true{return Row::Attributed(v);}if v["exactNativeRelationalSurface"]==true&&v["exactSemanticReplay"]!=true&&v["exactRoleAndPolarityReplay"]!=true{return v["text"].as_str().map(|t|Row::Structural(t.to_owned())).unwrap_or(Row::Exhausted);}Row::Native(v)}
 fn structural_final(s:&Interaction,a:&Atom)->Row{if matches!(s.language.as_str(),"en"|"auto"){if let Some(text)=sentence(s,&json!(a)){return Row::Structural(text);}}Row::Exhausted}
 fn drive(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Row,String>{
  if a.validate(true).is_err(){return Ok(Row::Exhausted);}let key=a.key();if let Some(row)=self.rows.get(&key).filter(|r|r.complete()){return Ok(row.clone());}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native cached proof realization".into());}
  if self.seen.insert(key.clone()){self.planned=self.planned.saturating_sub(1);}if self.remaining==0{return Ok(self.rows.get(&key).cloned().unwrap_or(Row::Pending(json!({"cursor":Value::Null,"actualNativeSurfaceContinues":true}))));}
  let requested=if s.language=="auto"{"en"}else{s.language.as_str()};let initial=self.remaining;let fair=(initial/(self.planned as u64+1)).max(1);let measured=if self.successes==0{fair/2}else{self.measured_success_work/self.successes};let reserve=(self.planned as u64).saturating_mul(measured.max(1)).min(initial.saturating_sub(fair));let allowance=initial.saturating_sub(reserve).max(fair);let mut time_left=allowance;let mut slice=fair;let mut cursor=match self.rows.get(&key){Some(Row::Pending(v))=>v["cursor"].clone(),_=>Value::Null};
  // Scoped and foreign copular composition maintain their own semantics;
  // do not flatten them into an ordinary binary-role grammar.
  if a.predicate=="source_scoped_predication"||a.predicate=="be"&&requested!="en"{
   let mut local=self.grant.clone();local["work"]=json!(allowance);let result=if a.predicate=="source_scoped_predication"{surface_graph::realize_source_scoped(s,a,&local,c)?}else{super::realize(s,a,&local,c)?};self.debit(allowance,allowance);let row=result.map(|v|Self::source_surface(s,v)).unwrap_or(Row::Pending(json!({"cursor":Value::Null,"actualNativeSurfaceContinues":true})));if matches!(&row,Row::Native(_)){self.successes+=1;self.measured_success_work=self.measured_success_work.saturating_add(allowance);}self.store(key,row.clone())?;return Ok(row);
  }
  loop{if c.load(Ordering::Acquire){return Err("E_CANCELLED: renewable cached source realization".into());}let limit=slice.min(time_left).min(self.remaining);if limit==0{let row=Row::Pending(json!({"cursor":cursor,"actualNativeSurfaceContinues":true}));self.store(key,row.clone())?;return Ok(row);}let mut local=self.grant.clone();local["work"]=json!(limit);
   let attempt=match surface_graph::search_flat(s,a,false,&mut cursor,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>surface_graph::FlatSurfaceSearch::Blocked(json!({"kind":"native-source-resource","detail":e}),0),Err(e)=>return Err(e)};
   use surface_graph::FlatSurfaceSearch as R;
   let reported=match &attempt{R::Realized(_,w)|R::Pending(w)|R::Blocked(_,w)|R::Incomplete(_,w)|R::Exhausted(w)=>*w,R::Unsupported=>0};let before=self.remaining;self.debit(reported,limit);time_left=time_left.saturating_sub(before-self.remaining);
   match attempt{
    R::Realized(v,_)=>{let row=Self::source_surface(s,v);let used=initial.saturating_sub(self.remaining);if matches!(&row,Row::Native(_)){self.successes+=1;self.measured_success_work=self.measured_success_work.saturating_add(used);}self.store(key,row.clone())?;return Ok(row);},
    R::Pending(_)=>{slice=slice.saturating_mul(2).max(1);if time_left==0||self.remaining==0{let row=Row::Pending(json!({"cursor":cursor,"actualNativeSurfaceContinues":true}));self.store(key,row.clone())?;return Ok(row);}},
    R::Blocked(gap,_)|R::Incomplete(gap,_)=>{let row=Row::Pending(json!({"cursor":cursor,"actualNativeSurfaceContinues":true,"actualOriginalResourceOrSearchGap":gap}));self.store(key,row.clone())?;return Ok(row);},
    R::Exhausted(_)|R::Unsupported=>{let row=Self::structural_final(s,a);self.store(key,row.clone())?;return Ok(row);},
   }
  }
 }
 pub(in crate::cognition::workspace::dialogue) fn native(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Option<Value>,String>{Ok(match self.drive(s,a,c)?{Row::Native(v)=>Some(v),_=>None})}
 pub(in crate::cognition::workspace::dialogue) fn exact(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Surface,String>{
  Ok(match self.drive(s,a,c)?{
   Row::Native(native)=>if let Some(text)=native["text"].as_str().filter(|v|!v.trim().is_empty()){Surface{text:text.to_owned(),native:Some(native),attributed_source:None,deferred:None}}else{Surface{text:structural(s,a),native:None,attributed_source:None,deferred:None}},
   Row::Attributed(receipt)=>if let Some(text)=receipt["text"].as_str().filter(|v|!v.trim().is_empty()){Surface{text:text.to_owned(),native:None,attributed_source:Some(receipt),deferred:None}}else{Surface{text:structural(s,a),native:None,attributed_source:None,deferred:None}},
   Row::Structural(text)=>Surface{text,native:None,attributed_source:None,deferred:None},
   Row::Pending(v)=>Surface{text:structural(s,a),native:None,attributed_source:None,deferred:Some(json!({"actualOriginalResourceOrSearchGap":v["actualOriginalResourceOrSearchGap"],"actualNativeContinuationDigest":if v["cursor"].is_object(){digest("control.current-proof-surface-frontier",&v["cursor"]).ok()}else{None},"actualNativeSourceGrammarStillUnresolved":true,"actualSearchFrontierRetainedWithinResponseCache":true,"actualCompleteRequestedLanguageRealizationNotClaimed":true}))},Row::Exhausted=>Surface{text:structural(s,a),native:None,attributed_source:None,deferred:None},
  })
 }
}
/// Keep predicate, explicit negation and every typed argument. A blank
/// grammatical surface may not suppress a proved proposition or negate it.
/// Original symbols are displayed rather than guessed translations.
pub(in crate::cognition::workspace::dialogue) fn structural(s:&Interaction,a:&Atom)->String{
 let prefix=match(s.language.as_str(),a.negative){("fr",true)=>"Relation négative : ",("fr",false)=>"Relation : ",("de",true)=>"Verneinte Relation: ",("de",false)=>"Relation: ",("ja",true)=>"否定関係：",("ja",false)=>"関係：",(_,true)=>"Negated relation: ",(_,false)=>"Relation: "};
 let args=a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ");format!("{prefix}{}({args})",a.predicate)
}
