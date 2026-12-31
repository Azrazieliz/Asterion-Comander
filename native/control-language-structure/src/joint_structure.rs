//! Joint source-trained syntax inference. The original implementation chose
//! a single independent tag at every token and one greedy parse action;
//! early errors were irreversible. This decoder retains lexical/tag and
//! structural alternatives and evaluates them in the same actual source-
//! trained transition model. Scores are hypotheses, not accepted meaning.
use super::*;
use std::{cell::RefCell,collections::VecDeque,marker::PhantomData,rc::Rc};
mod role_conditioned;
/// Current owner-reviewed learned role proposals are separate from the
/// immutable original grammar cache. They are scoped to this exact current
/// utterance and never retained across turns or outside the host-authorized
/// native interaction. Nested source-clause use requires one exact original
/// location, not string overlap with an unrelated utterance.
#[derive(PartialEq,Eq)]struct RoleCacheKey{revision:String,model_instance:usize,offset:usize,text_digest:String,width:usize,maximum_graphs:usize,memory:u64}
struct RoleCacheEntry{key:RoleCacheKey,value:Value,extent:u64}
struct RoleScopeData{full:String,receipts:Vec<Value>,cached:RefCell<VecDeque<RoleCacheEntry>>}
thread_local!{static ROLE_SCOPE:RefCell<Option<Rc<RoleScopeData>>>=RefCell::new(None);}
pub struct QualifiedRoleScope{previous:Option<Rc<RoleScopeData>>,_marker:PhantomData<Rc<()>>}
pub fn qualified_role_scope(original:&str,receipts:Vec<Value>)->QualifiedRoleScope{let data=if receipts.is_empty(){None}else{Some(Rc::new(RoleScopeData{full:original.into(),receipts,cached:RefCell::new(VecDeque::new())}))};let previous=ROLE_SCOPE.with(|s|s.replace(data));QualifiedRoleScope{previous,_marker:PhantomData}}
impl Drop for QualifiedRoleScope{fn drop(&mut self){ROLE_SCOPE.with(|s|{s.replace(self.previous.take());});}}
fn apply_role_scope(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,base:Value,c:&AtomicBool)->Result<Value>{
 let Some(scope)=ROLE_SCOPE.with(|s|s.borrow().clone())else{return Ok(base);};if c.load(std::sync::atomic::Ordering::Acquire){scope.cached.borrow_mut().clear();cancelled(c)?;}let offset=if text==scope.full{0}else{let positions=scope.full.match_indices(text).map(|(i,_)|i).take(2).collect::<Vec<_>>();let [i]=positions.as_slice()else{return Ok(base);};*i};if !scope.receipts.iter().any(|r|r["actualCurrentQualifiedNativeRoleProjection"]["sourceLanguage"]==model.language){return Ok(base);}
 let key=RoleCacheKey{revision:model.revision.clone(),model_instance:model as *const StructureModel as usize,offset,text_digest:hash(text.as_bytes()),width,maximum_graphs,memory};let budget=memory/32;{let mut cache=scope.cached.borrow_mut();while cache.iter().map(|r|r.extent).fold(0u64,u64::saturating_add)>budget{cache.pop_front();}if let Some(row)=cache.iter().find(|r|r.key==key){return Ok(row.value.clone());}}
 let value=role_conditioned::augment(model,text,&scope.full,offset,&scope.receipts,width,maximum_graphs,memory,base,c)?;cancelled(c)?;let extent=(serde_json::to_vec(&value).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);if extent<=budget{let mut cache=scope.cached.borrow_mut();while cache.iter().map(|r|r.extent).fold(0u64,u64::saturating_add).saturating_add(extent)>budget{if cache.pop_front().is_none(){break;}}cache.push_back(RoleCacheEntry{key,value:value.clone(),extent});}Ok(value)
}
// Cache only within one exact native objective. A host-resident continuation
// can preserve original lexical structure between renewable work slices;
// a different request, source, model identity, permission context or an
// untrusted serialized restart still starts a fresh transient scope.
#[derive(PartialEq,Eq)]struct SyntaxKey{revision:String,model_instance:usize,source_digest:String,width:usize,maximum_graphs:usize,memory:u64,greedy:bool,budget_independent:bool}
struct SyntaxEntry{key:SyntaxKey,value:Value,minimum:u64,bytes:u64}
#[derive(Default)]struct RequestCache{depth:usize,bytes:u64,entries:VecDeque<SyntaxEntry>,ranked:Option<RankedEntry>,host_scope:Option<String>}
thread_local!{static REQUEST_CACHE:RefCell<RequestCache>=RefCell::new(RequestCache::default());}
/// Only an exact host-native cursor with an admitted continuation lease
/// may keep the thread-local syntax results on outermost exit. All public
/// and unrelated conversational scopes clear them as before.
pub struct RequestScope{_marker:PhantomData<Rc<()>>,host:bool,retain:bool}
pub fn request_scope()->RequestScope{REQUEST_CACHE.with(|c|{let mut c=c.borrow_mut();if c.depth==0{c.entries.clear();c.ranked=None;c.bytes=0;c.host_scope=None;}c.depth+=1;});RequestScope{_marker:PhantomData,host:false,retain:false}}
pub fn exact_host_request_scope(identity:&str,continuation:bool)->RequestScope{
 let host=REQUEST_CACHE.with(|c|{let mut c=c.borrow_mut();let outer=c.depth==0;if outer{if !continuation||c.host_scope.as_deref()!=Some(identity){c.entries.clear();c.ranked=None;c.bytes=0;}c.host_scope=Some(identity.into());}c.depth+=1;outer});
 RequestScope{_marker:PhantomData,host,retain:false}
}
pub fn clear_host_continuation_cache(){REQUEST_CACHE.with(|c|{let mut c=c.borrow_mut();if c.depth==0&&c.host_scope.is_some(){c.entries.clear();c.ranked=None;c.bytes=0;c.host_scope=None;}});}
impl RequestScope{pub fn retain_exact_host_continuation(&mut self){if self.host{self.retain=true;}}}
impl Drop for RequestScope{fn drop(&mut self){REQUEST_CACHE.with(|c|{let mut c=c.borrow_mut();c.depth=c.depth.saturating_sub(1);if c.depth==0&&!(self.host&&self.retain){c.entries.clear();c.ranked=None;c.bytes=0;c.host_scope=None;}});}}
fn cache_trim(c:&mut RequestCache,budget:u64){
 if c.ranked.as_ref().is_some_and(|r|r.extent>budget){c.ranked=None;}
 while c.bytes.saturating_add(c.ranked.as_ref().map_or(0,|r|r.extent))>budget{if let Some(row)=c.entries.pop_front(){c.bytes=c.bytes.saturating_sub(row.bytes);}else{c.ranked=None;break;}}
}
fn cache_budget(memory:u64)->u64{memory/32}
fn cache_key(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,greedy:bool)->SyntaxKey{SyntaxKey{revision:model.revision.clone(),model_instance:model as *const StructureModel as usize,source_digest:hash(text.as_bytes()),width,maximum_graphs,memory,greedy,budget_independent:model.training.get("sourceSegmentation").is_none()}}
// Unsegmented native tokenization, fixed beam width and exact integer score
// accumulation do not vary with scratch cache size. A larger/smaller grant
// may change memoization work but cannot change the actual structural result.
// Source-segmentation profiles retain the stricter grant identity.
fn same_computation(a:&SyntaxKey,b:&SyntaxKey)->bool{a==b||(a.budget_independent&&b.budget_independent&&a.revision==b.revision&&a.model_instance==b.model_instance&&a.source_digest==b.source_digest&&a.width==b.width&&a.maximum_graphs==b.maximum_graphs&&a.greedy==b.greedy)}
/// Cache retention must fit alongside the estimated current syntax workspace.
pub(crate) fn reserve_syntax_workspace(memory:u64,minimum:u64){let spare=memory.saturating_sub(minimum);let has_roles=ROLE_SCOPE.with(|scope|scope.borrow().is_some());REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();cache_trim(&mut cache,cache_budget(memory).min(if has_roles{spare/2}else{spare}));});ROLE_SCOPE.with(|scope|{if let Some(data)=scope.borrow().as_ref(){let mut cache=data.cached.borrow_mut();let bound=cache_budget(memory).min(spare/2);while cache.iter().map(|r|r.extent).fold(0u64,u64::saturating_add)>bound{if cache.pop_front().is_none(){break;}}}});}
#[derive(Clone)]struct Tagged{tags:Vec<usize>,score:f64}
#[derive(Clone)]struct Parse{state:State,margins:Vec<i64>,score:f64,steps:usize}
fn log_weights(scores:&[i64],indices:&[usize])->Vec<(usize,f64)>{
 let maximum=indices.iter().map(|&i|scores[i]).max().unwrap_or(0);
 // The owned perceptron weights are stored as 128 times the averaged
 // training update. This returns relative normalized model evidence only.
 let normal=indices.iter().map(|&i|((scores[i]-maximum)as f64/128.).exp()).sum::<f64>().ln();
 indices.iter().map(|&i|(i,(scores[i]-maximum)as f64/128.-normal)).collect()
}
pub(crate) type LexicalTagFrontier=BTreeMap<[usize;2],BTreeSet<String>>;
fn tag_lattice(model:&StructureModel,tokens:&[Token],width:usize,frontier:Option<&LexicalTagFrontier>,c:&AtomicBool)->Result<(Vec<Tagged>,Vec<Value>)>{
 let mut beam=vec![Tagged{tags:vec![],score:0.}];let mut lattice=vec![];let mut sites=vec![];
 for (i,t) in tokens.iter().enumerate(){cancelled(c)?;
  let scores=model.tagger.scores(&tag_features(tokens,i));let all=(0..scores.len()).collect::<Vec<_>>();let ranked=log_weights(&scores,&all);
  let mut coarse=BTreeMap::<String,(usize,f64)>::new();
  for &(tag,score) in &ranked{let category=model.tags[tag].split('|').next().unwrap_or("").to_owned();if coarse.get(&category).is_none_or(|&(_,old)|score>old){coarse.insert(category,(tag,score));}}
  let mut alternatives=coarse.into_values().collect::<Vec<_>>();alternatives.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
  // Coarse-category diversity must not erase alternatives in finite mood,
  // voice, interrogative or negation morphology within the same POS.
  let coarse_count=alternatives.len();let selected=alternatives.iter().map(|x|x.0).collect::<BTreeSet<_>>();let mut morphology=ranked.iter().copied().filter(|(tag,_)|!selected.contains(tag)).collect::<Vec<_>>();morphology.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));alternatives.extend(morphology.into_iter().take(width.max(2)));
  // Preserve all coarse POS alternatives in the receipt. An independent
  // lexical tag need not survive the sequence beam to be inspected.
  lattice.push(json!({"token":i+1,"sourceSpan":[t.start,t.end],"surface":t.form,"coarseCategoryCount":coarse_count,"coarseAlternatives":alternatives[..coarse_count].iter().map(|&(id,score)|json!({"tag":model.tags[id],"relativeLogScore":score})).collect::<Vec<_>>(),"tagAlternatives":alternatives.iter().map(|&(id,score)|json!({"tag":model.tags[id],"relativeLogScore":score})).collect::<Vec<_>>() }));
  let mut beam_alternatives=alternatives[..coarse_count].iter().take(width).copied().collect::<Vec<_>>();beam_alternatives.extend(alternatives[coarse_count..].iter().take(width/2+1).copied());let mut next=vec![];for row in &beam{for &(id,score) in &beam_alternatives{let mut tags=row.tags.clone();tags.push(id);next.push(Tagged{tags,score:row.score+score});}}
  next.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.tags.cmp(&b.tags)));next.truncate(width);beam=next;sites.push(alternatives);
 }
 // An early categorical error may suppress every globally top independent
 // sequence. A separate single-site frontier keeps the strongest alternatives
 // outside that beam, ranked by their actual score deficit, not by a verb list.
 let baseline=beam.first().cloned().ok_or("E_STRUCTURE: empty native tag lattice")?;
 // Single-site frontier only allocates full tag assignments that actually
 // enter the retained beam. Ranking is exactly the original full vector
 // lexicographic tie-break, because only the two modified sites can differ.
 let mut contrast=vec![];
 for (i,site) in sites.iter().enumerate(){for &(tag,score) in site.iter().skip(1){contrast.push((i,tag,baseline.score+score-site[0].1));}}
 contrast.sort_by(|a,b|b.2.total_cmp(&a.2).then_with(||{
  let first=a.0.min(b.0);let second=a.0.max(b.0);let at=|row:&(usize,usize,f64),i:usize|if row.0==i{row.1}else{baseline.tags[i]};
  at(a,first).cmp(&at(b,first)).then_with(||at(a,second).cmp(&at(b,second)))
 }));
 let mut known=beam.iter().map(|r|r.tags.clone()).collect::<BTreeSet<_>>();
 for (i,tag,score) in contrast{if beam.len()>=width.saturating_mul(2){break;}let mut tags=baseline.tags.clone();tags[i]=tag;if known.insert(tags.clone()){beam.push(Tagged{tags,score});}}
 // An exact original lexical category can be omitted from the globally
 // strongest independent score sequences. Preserve its best actual model
 // morphology as a separate single-site hypothesis. The learned score is
 // unchanged; it does not become an owner-supplied classification or truth.
 if let Some(frontier)=frontier{for(i,token)in tokens.iter().enumerate(){if let Some(categories)=frontier.get(&[token.start,token.end]){for category in categories{
   if let Some(&(tag,score))=sites[i].iter().filter(|(id,_)|model.tags[*id].split('|').next()==Some(category.as_str())).max_by(|a,b|a.1.total_cmp(&b.1)){
    let mut tags=baseline.tags.clone();tags[i]=tag;if known.insert(tags.clone()){beam.push(Tagged{tags,score:baseline.score+score-sites[i][0].1});}
   }
 }}}}
 Ok((beam,lattice))
}
// Exact per-utterance packed feature index shared across grammatical
// alternatives. Repeated features (including absent rows) avoid millions
// of binary searches over the same immutable trained table, while scoring
// still accumulates every original coefficient in its original order.
struct PackedFeatureIndex{
 rows:std::collections::HashMap<u64,Option<usize>>,limit:usize,lookups:u64,reused:u64,
 score_rows:std::collections::HashMap<Vec<u64>,std::sync::Arc<[i64]>>,score_budget:u64,score_bytes:u64,score_lookups:u64,score_reused:u64
}
impl PackedFeatureIndex{
 fn new(limit:usize,score_budget:u64)->Self{Self{rows:std::collections::HashMap::new(),limit,lookups:0,reused:0,score_rows:std::collections::HashMap::new(),score_budget,score_bytes:0,score_lookups:0,score_reused:0}}
 fn scores(&mut self,model:&SparseWeights,features:&[u64])->std::sync::Arc<[i64]>{
  // Exact feature sequence is the cache key; hash collisions still compare
  // all feature IDs. The model and grant are immutable for this search.
  self.score_lookups=self.score_lookups.saturating_add(1);if let Some(row)=self.score_rows.get(features){self.score_reused=self.score_reused.saturating_add(1);return row.clone();}
  let mut scores=if model.keys.is_empty()||self.limit==0{model.scores(features)}else{vec![0i64;model.classes]};
  if !model.keys.is_empty()&&self.limit>0{for &id in features{
    self.lookups=self.lookups.saturating_add(1);
    let at=if let Some(row)=self.rows.get(&id){self.reused=self.reused.saturating_add(1);*row}
    else{let row=model.keys.binary_search(&id).ok();if self.rows.len()<self.limit{self.rows.insert(id,row);}row};
    if let Some(i)=at{model.accumulate_packed_row(i,&mut scores);}
  }}
  let output:std::sync::Arc<[i64]>=scores.into();
  let cost=(features.len()as u64).saturating_add(output.len()as u64).saturating_mul(8).saturating_add(256).saturating_mul(2);
  if self.score_rows.len()<8192&&self.score_bytes.saturating_add(cost)<=self.score_budget{self.score_bytes+=cost;self.score_rows.insert(features.to_vec(),output.clone());}
  output
 }
}
fn parse_for(model:&StructureModel,tokens:&[Token],tags:&[usize],width:usize,index:&mut PackedFeatureIndex,c:&AtomicBool)->Result<Vec<Parse>>{
 let root=model.relations.iter().position(|r|r=="root").ok_or("E_MODEL: dependency root relation")?;
 let mut beam=vec![Parse{state:State::new(tokens.len()),margins:vec![0;tokens.len()+1],score:0.,steps:0}];let mut finished=vec![];
 let limit=max_steps(tokens.len())?;
 for _ in 0..limit{cancelled(c)?;let mut next=vec![];
  for row in beam{if row.state.done(){finished.push(row);continue;}
   let scores=index.scores(&model.parser,&state_features(&row.state,tokens,tags,&model.tags,&model.relations));let allowed=(0..scores.len()).filter(|&i|row.state.legal(action(i),root)).collect::<Vec<_>>();
   if allowed.is_empty(){continue;}
   let mut ranked=log_weights(&scores,&allowed);let order=|a:&(usize,f64),b:&(usize,f64)|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0));if ranked.len()>width{ranked.select_nth_unstable_by(width,order);ranked.truncate(width);}ranked.sort_by(order);
   let mut top:Option<(usize,i64)>=None;let mut next_score:Option<i64>=None;
   for &i in &allowed{let v=scores[i];if top.is_none_or(|(_,old)|v>old){next_score=top.map(|(_,old)|old);top=Some((i,v));}else if next_score.is_none_or(|old|v>old){next_score=Some(v);}}
   for &(id,score) in ranked.iter().take(width){let mut child=row.clone();child.score+=score;child.steps+=1;
    if let Some((_,token))=child.state.step(action(id)){let competing=top.and_then(|(best,val)|if best==id{next_score}else{Some(val)});child.margins[token]=competing.map_or(0,|v|scores[id].saturating_sub(v));}
    next.push(child);
   }
  }
  if next.is_empty(){break;}
  next.sort_by(|a,b|b.score.total_cmp(&a.score));let mut retained:Vec<Parse>=Vec::with_capacity(width);
  for p in next{if retained.len()>=width{break;}if retained.iter().any(|q|q.state.stack==p.state.stack&&q.state.buffer==p.state.buffer&&q.state.heads==p.state.heads&&q.state.relations==p.state.relations){continue;}retained.push(p);}beam=retained;
  // Finished paths have no additional nonpositive transition scores. Once
  // the retained complete frontier dominates every partial path, no later
  // extension of this beam can improve it.
  finished.sort_by(|a,b|b.score.total_cmp(&a.score));finished.truncate(width);
  if finished.len()==width&&beam.first().is_none_or(|p|p.score<=finished.last().unwrap().score){break;}
 }
 finished.sort_by(|a,b|b.score.total_cmp(&a.score));finished.truncate(width);Ok(finished)
}
type RankedStructure=(f64,f64,f64,Vec<usize>,Parse);
#[derive(Default)]struct StructureSearchMetrics{lookups:u64,reused:u64,score_lookups:u64,score_reused:u64,score_bytes:u64}
impl StructureSearchMetrics{fn add(&mut self,other:Self){self.lookups=self.lookups.saturating_add(other.lookups);self.reused=self.reused.saturating_add(other.reused);self.score_lookups=self.score_lookups.saturating_add(other.score_lookups);self.score_reused=self.score_reused.saturating_add(other.score_reused);self.score_bytes=self.score_bytes.saturating_add(other.score_bytes);}}
/// The complete native beam for each admitted tag assignment is independent.
/// Search distinct assignments concurrently without changing any score,
/// transition ordering or diversity criterion. Retain the original tag order
/// at the join and charge each concurrent working beam and feature memo.
fn search_assignments(model:&StructureModel,tokens:&[Token],tagged:&[Tagged],width:usize,entries:usize,score_budget:u64,c:&AtomicBool)->Result<(Vec<RankedStructure>,StructureSearchMetrics)>{let mut index=PackedFeatureIndex::new(entries,score_budget);let mut candidates=Vec::new();for row in tagged{cancelled(c)?;for tree in parse_for(model,tokens,&row.tags,width,&mut index,c)?{let joint=row.score+tree.score;candidates.push((joint,row.score,tree.score,row.tags.clone(),tree));}}Ok((candidates,StructureSearchMetrics{lookups:index.lookups,reused:index.reused,score_lookups:index.score_lookups,score_reused:index.score_reused,score_bytes:index.score_bytes}))}
// The expensive native tag and dependency search does not depend on the
// number of final returned graphs. Diversity selection does, so re-slicing
// previously emitted JSON would be incorrect. Memoize the immutable ranked
// search inventory and select again under the actual current request.
struct RankedInventory{
 candidates:Vec<RankedStructure>,lattice:Vec<Value>,tagged_count:usize,complete_count:usize,workers:usize,extra:u64,metrics:StructureSearchMetrics
}
struct RankedEntry{key:SyntaxKey,value:Rc<RankedInventory>,extent:u64}
fn ranked_extent(v:&RankedInventory)->Result<u64>{
 let mut bytes=2048u64.saturating_add((serde_json::to_vec(&v.lattice).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8));
 for row in &v.candidates{let p=&row.4;let s=&p.state;let words=row.3.capacity().saturating_add(p.margins.capacity()).saturating_add(s.stack.capacity()).saturating_add(s.buffer.capacity()).saturating_add(s.heads.capacity()).saturating_add(s.relations.capacity()).saturating_add(s.left.capacity()).saturating_add(s.right.capacity());bytes=bytes.saturating_add((words as u64).saturating_mul(16)).saturating_add(384);}
 Ok(bytes)
}
fn ranked_lookup(key:&SyntaxKey,memory:u64,minimum:u64,c:&AtomicBool)->Result<Option<Rc<RankedInventory>>>{
 cancelled(c)?;if !key.budget_independent{return Ok(None);}
 let budget=cache_budget(memory).min(memory.saturating_sub(minimum));
 Ok(REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return None;}cache_trim(&mut cache,budget);let row=cache.ranked.as_ref()?;if same_computation(&row.key,key){Some(row.value.clone())}else{None}}))
}
fn ranked_retain(key:SyntaxKey,value:Rc<RankedInventory>,memory:u64,minimum:u64,c:&AtomicBool)->Result<()>{
 cancelled(c)?;if !key.budget_independent{return Ok(());}
 let extent=ranked_extent(&value)?;let budget=cache_budget(memory).min(memory.saturating_sub(minimum));
 if extent<=budget{REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return;}cache.ranked=None;cache_trim(&mut cache,budget.saturating_sub(extent));cache.ranked=Some(RankedEntry{key,value,extent});});}Ok(())
}
fn syntax_uncached(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,frontier:Option<&LexicalTagFrontier>,c:&AtomicBool)->Result<(Value,u64)>{
 let (tokens,boundary_alternatives,boundary_evidence)=source_tokenization(text,model,memory,c)?;if tokens.is_empty()||width==0||maximum_graphs==0{return Err("E_STRUCTURE: original tokens and positive search grant required".into());}
 let per_state=(tokens.len()as u64).saturating_mul(192).saturating_add(4096);
 let frontier_extent=frontier.map_or(0u64,|f|f.values().map(|v|v.len()as u64).sum());let minimum=per_state.saturating_mul(width as u64).saturating_mul((width as u64).saturating_add(frontier_extent)).saturating_add((tokens.len()as u64).saturating_mul(width as u64).saturating_mul(maximum_graphs as u64).saturating_mul(1024)).saturating_add(1<<20);
 if minimum>memory{return Err(format!("E_RESOURCE: joint syntax hypothesis workspace requires {minimum} bytes"));}
 reserve_syntax_workspace(memory,minimum);
 let rank_key=cache_key(model,text,width,0,memory,false);
 let existing=if frontier.is_none(){ranked_lookup(&rank_key,memory,minimum,c)?}else{None};
 let reused_ranked=existing.is_some();
 let inventory=if let Some(inventory)=existing{inventory}else{
 let (tagged,lattice)=tag_lattice(model,&tokens,width,frontier,c)?;
 let spare=memory.saturating_sub(minimum);let cpu=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);let concurrent_beam=per_state.saturating_mul((width as u64).saturating_mul(4).saturating_add(4));let workers=if tokens.len()<4{1}else{cpu.min(tagged.len().max(1)).min((1+spare/concurrent_beam.max(1))as usize).max(1)};let extra=concurrent_beam.saturating_mul(workers.saturating_sub(1)as u64);let remaining=spare.saturating_sub(extra);let max_index_entries=(remaining/256).min(32768) as usize;let index_extent=(max_index_entries as u64).saturating_mul(128);let score_budget=remaining.saturating_sub(index_extent).min(4<<20);
 reserve_syntax_workspace(memory,minimum.saturating_add(extra).saturating_add(index_extent).saturating_add(score_budget));
 let mut candidates=Vec::<RankedStructure>::new();let mut metrics=StructureSearchMetrics::default();let actual_workers;if workers==1{let (rows,stats)=search_assignments(model,&tokens,&tagged,width,max_index_entries,score_budget,c)?;candidates=rows;metrics=stats;actual_workers=1;}else{let each=tagged.len().div_ceil(workers);actual_workers=tagged.chunks(each).count();let results=std::thread::scope(|scope|{let input=&tokens;let mut tasks=Vec::new();for part in tagged.chunks(each){tasks.push(scope.spawn(move||search_assignments(model,input,part,width,max_index_entries/workers,score_budget/workers as u64,c)));}tasks.into_iter().map(|task|task.join().map_err(|_|"E_INTERNAL: original native joint syntax worker failed".to_owned())?).collect::<Result<Vec<_>>>()})?;for (rows,stats)in results{candidates.extend(rows);metrics.add(stats);}}
 let completed=candidates.len();
 candidates.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)).then(a.4.state.heads.cmp(&b.4.state.heads)).then(a.4.state.relations.cmp(&b.4.state.relations)));

 let mut seen=BTreeSet::new();candidates.retain(|(_,_,_,tags,tree)|seen.insert((tags.clone(),tree.state.heads.clone(),tree.state.relations.clone())));
 let value=Rc::new(RankedInventory{candidates,lattice,tagged_count:tagged.len(),complete_count:completed,workers:actual_workers,extra,metrics});
 if frontier.is_none(){ranked_retain(rank_key,value.clone(),memory,minimum,c)?;}
 value};
 let candidates=&inventory.candidates;
 // Select diversity from the complete same-search inventory afresh,
 // including differing graph limits; never reuse an old graph prefix.
 let mut selected=vec![];let mut selected_indices=BTreeSet::new();let mut coarse_paths=BTreeSet::new();let mut role_paths=BTreeSet::new();
 let coarse=|tags:&[usize]|tags.iter().map(|&i|model.tags[i].split('|').next().unwrap_or("")).collect::<Vec<_>>().join("|");
 let roles=|tags:&[usize],tree:&Parse|{let mut evidence=vec![];for i in 1..=tokens.len(){let relation=model.relations[tree.state.relations[i]].split(':').next().unwrap_or("");let tag=&model.tags[tags[i-1]];if tree.state.heads[i]==0||matches!(relation,"nsubj"|"csubj"|"obj"|"iobj"|"obl"|"conj"|"ccomp"|"xcomp"|"advcl"|"aux"|"cop"|"mark")||tag.contains("Polarity=Neg")||tag.contains("Mood="){evidence.push(json!([i,tree.state.heads[i],relation,tag]));}}json!(evidence).to_string()};
 if let Some(frontier)=frontier{
  if let Some((_,_,_,tags,tree))=candidates.first(){selected_indices.insert(0);coarse_paths.insert(coarse(tags));role_paths.insert(roles(tags,tree));selected.push(0);}
  for(i,t)in tokens.iter().enumerate(){if let Some(categories)=frontier.get(&[t.start,t.end]){for category in categories{
   if selected.len()>=maximum_graphs{break;}
   if let Some((ordinal,(_,_,_,tags,tree)))=candidates.iter().enumerate().find(|(_,(_,_,_,tags,_))|model.tags[tags[i]].split('|').next()==Some(category.as_str())){
    if selected_indices.insert(ordinal){coarse_paths.insert(coarse(tags));role_paths.insert(roles(tags,tree));selected.push(ordinal);}
   }
  }}}
 }
 for (i,(_,_,_,tags,tree)) in candidates.iter().enumerate(){if selected.len()>=(maximum_graphs+1)/2{break;}if coarse_paths.insert(coarse(tags))&&selected_indices.insert(i){role_paths.insert(roles(tags,tree));selected.push(i);}}
 for (i,(_,_,_,tags,tree)) in candidates.iter().enumerate(){if selected.len()>=maximum_graphs{break;}if selected_indices.contains(&i){continue;}if role_paths.insert(roles(tags,tree)){selected_indices.insert(i);selected.push(i);}}
 for i in 0..candidates.len(){if selected.len()>=maximum_graphs{break;}if selected_indices.insert(i){selected.push(i);}}
 let mut hypotheses=vec![];for i in selected{let (joint,tag,structure,tags,tree)=&candidates[i];let graph=render_structure(model,text,&tokens,tags,&tree.state,&tree.margins,c)?;hypotheses.push(json!({"graph":graph,"tagLogScore":tag,"transitionLogScore":structure,"jointRelativeLogScore":joint,"transitionSteps":tree.steps,"originalJointRank":i,"coarsePosTopologyRetained":true,"meaningEstablished":false}));}
 // Independent token paths cannot be compared by total log score, which
 // scales with token/transition count. Preserve an actual original-source
 // dependency graph per ambiguous boundary, subject to the same graph and
 // physical memory grant. The strongest primary structure is never dropped.
 let mut boundary_rows=Vec::new();let mut boundary_deferred=0u64;let mut boundary_extent=0u64;
 let retained_primary=(serde_json::to_vec(&hypotheses).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
 for alternative in boundary_alternatives{cancelled(c)?;
  if boundary_rows.len()>=maximum_graphs.saturating_sub(1){boundary_deferred+=1;continue;}
  let Some(first)=tokens.iter().position(|t|t.start==alternative.start)else{boundary_deferred+=1;continue;};let Some(last)=tokens.iter().rposition(|t|t.end==alternative.end)else{boundary_deferred+=1;continue;};if last<first{boundary_deferred+=1;continue;}
  let mut replacement=tokens[..first].to_vec();replacement.extend(alternative.replacement);replacement.extend_from_slice(&tokens[last+1..]);
  let workspace=(text.len()as u64).saturating_mul(8).saturating_add((replacement.len()as u64).saturating_mul(2048)).saturating_add((model.parser.classes as u64).saturating_mul(16));
  let retained=retained_primary.saturating_add(boundary_extent);if workspace.saturating_add(retained)>memory.saturating_sub(minimum){boundary_deferred+=1;continue;}
  reserve_syntax_workspace(memory,minimum.saturating_add(retained).saturating_add(workspace));let(tags,state,margins)=parse_tokens(model,&replacement,c)?;
  let graph=render_structure(model,text,&replacement,&tags,&state,&margins,c)?;
  let row=json!({"graph":graph,"actualOriginalCompetingTokenBoundaryEvidence":alternative.evidence,"actualCrossTokenCountScoresNotComparable":true,"actualOriginalSourceGreedyAlternative":true,"meaningEstablished":false});
  let extent=(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);if extent.saturating_add(retained)>memory.saturating_sub(minimum){boundary_deferred+=1;continue;}
  boundary_extent=boundary_extent.saturating_add(extent);boundary_rows.push(row);
 }
 if !boundary_rows.is_empty(){hypotheses.truncate(maximum_graphs.saturating_sub(boundary_rows.len()).max(1));hypotheses.extend(boundary_rows);}
 let baseline=analyze(model,text,memory.saturating_sub(boundary_extent),c)?;
 Ok((json!({"schema":"asterion.control.joint-structure-hypotheses/1","modelRevision":model.revision,"originalSha256":hash(text.as_bytes()),"originalGreedyStructure":baseline,"tagLattice":inventory.lattice,"actualOriginalTokenBoundaryEvidence":boundary_evidence,"actualUnsearchedCompetingBoundaryCount":boundary_deferred,"retainedTagAssignments":inventory.tagged_count,"distinctCoarsePosAssignmentsRetained":coarse_paths.len(),"distinctRoleTopologiesRetained":role_paths.len(),"structuralDiversitySelection":true,"completeNativeStructuresScored":inventory.complete_count,"actualIndependentNativeTagSearchWorkerCount":if reused_ranked{0}else{inventory.workers},"actualOriginalRankedSearchWorkerCount":inventory.workers,"actualExactNativeRankedSearchReused":reused_ranked,"actualAllAdmittedNativeTagAssignmentsSearched":true,"actualConcurrentNativeBeamMemoryCharge":if reused_ranked{0}else{inventory.extra},"exactPackedFeatureIndexLookups":if reused_ranked{0}else{inventory.metrics.lookups},"exactPackedFeatureIndexReused":if reused_ranked{0}else{inventory.metrics.reused},"exactTransitionScoreLookups":if reused_ranked{0}else{inventory.metrics.score_lookups},"exactTransitionScoresReused":if reused_ranked{0}else{inventory.metrics.score_reused},"exactTransitionScoreMemoEstimatedBytes":if reused_ranked{0}else{inventory.metrics.score_bytes},"hypotheses":hypotheses,"exactWholeSearch":false,"candidateActivated":false,"externalModel":false,"meaningEstablished":false,"externalEffectsAuthorized":false,"generalLanguageQualified":false}),minimum.saturating_add(boundary_extent)))
}
fn cached_structure<F>(key:SyntaxKey,memory:u64,c:&AtomicBool,compute:F)->Result<(Value,u64)> where F:FnOnce()->Result<(Value,u64)>{
 if c.load(std::sync::atomic::Ordering::Acquire){REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();cache.entries.clear();cache.ranked=None;cache.bytes=0;});cancelled(c)?;}let budget=cache_budget(memory);
 let cached=REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.depth==0{return None;}cache_trim(&mut cache,budget);let at=cache.entries.iter().position(|r|same_computation(&r.key,&key)&&r.minimum.saturating_add(r.bytes)<=memory&&r.bytes<=budget)?;let r=cache.entries.remove(at)?;let minimum=r.minimum;let allowed=budget.min(memory.saturating_sub(minimum));cache.entries.push_back(r);cache_trim(&mut cache,allowed);let last=cache.entries.back()?;if !same_computation(&last.key,&key){return None;}let mut value=last.value.clone();if last.key.memory!=key.memory&&!key.greedy&&value.is_object(){value["actualExactNativeSyntaxReusedAcrossMemoryGrant"]=json!(true);value["actualOriginalSyntaxComputationMemoryGrant"]=json!(last.key.memory);value["actualCurrentSyntaxMemoryGrant"]=json!(memory);}Some((value,last.minimum))});if let Some(result)=cached{cancelled(c)?;return Ok(result);}
 let computed=compute();if c.load(std::sync::atomic::Ordering::Acquire){REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();cache.entries.clear();cache.ranked=None;cache.bytes=0;});cancelled(c)?;}let (value,minimum)=computed?;
 // A conservative decoded-value allocation estimate avoids pinning large
 // graph receipts. No error/cancellation or partially scored graph is cached.
 if REQUEST_CACHE.with(|cache|cache.borrow().depth>0){let bytes=serde_json::to_vec(&value).map_err(|e|e.to_string())?.len()as u64*8+1024;if bytes<=budget&&minimum.saturating_add(bytes)<=memory{REQUEST_CACHE.with(|cache|{let mut cache=cache.borrow_mut();cache_trim(&mut cache,budget.min(memory.saturating_sub(minimum)).saturating_sub(bytes));cache.bytes+=bytes;cache.entries.push_back(SyntaxEntry{key,value:value.clone(),minimum,bytes});cache_trim(&mut cache,budget.min(memory.saturating_sub(minimum)));});}}
 Ok((value,minimum))
}
fn syntax(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,c:&AtomicBool)->Result<(Value,u64)>{
 if width==0||maximum_graphs==0{return Err("E_STRUCTURE: original tokens and positive search grant required".into());}let key=cache_key(model,text,width,maximum_graphs,memory,false);cached_structure(key,memory,c,||syntax_uncached(model,text,width,maximum_graphs,memory,None,c))
}
/// Greedy source structure uses the same transient request cache, with a
/// distinct mode key. Its original tokenization/validation still runs once
/// under exactly the caller's memory grant.
pub(crate) fn cached_greedy<F>(model:&StructureModel,text:&str,memory:u64,c:&AtomicBool,compute:F)->Result<Value> where F:FnOnce()->Result<(Value,u64)>{
 if REQUEST_CACHE.with(|cache|cache.borrow().depth==0){return compute().map(|(value,_)|value);}
 cached_structure(cache_key(model,text,0,0,memory,true),memory,c,compute).map(|(value,_)|value)
}
/// Exact syntax candidates, with no unused per-graph lexical expansion. In
/// a native conversation scope the callers independently admit meaning from
/// these graphs using their own lexical and proof requirements. Public calls
/// outside that scope retain the complete conceptual diagnostic contract.
pub fn analyze_hypotheses(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,c:&AtomicBool)->Result<Value>{
 if REQUEST_CACHE.with(|cache|cache.borrow().depth>0){let(value,_)=syntax(model,text,width,maximum_graphs,memory,c)?;let mut value=apply_role_scope(model,text,width,maximum_graphs,memory,value,c)?;value["conceptualProjectionDeferred"]=json!(true);Ok(value)}else{analyze_hypotheses_with_concepts(model,text,width,maximum_graphs,memory,c)}
}
/// Explore exact source-backed lexical categories omitted by the ordinary
/// global tag beam. This computation has a distinct input and is never
/// confused with a cached unconstrained parse. All emitted graphs are
/// competing syntax hypotheses, not licensed actions or final meaning.
pub(crate) fn analyze_original_syntax_alternatives(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,c:&AtomicBool)->Result<Value>{
 let (value,_)=syntax(model,text,width,maximum_graphs,memory,c)?;
 let mut value=apply_role_scope(model,text,width,maximum_graphs,memory,value,c)?;
 value["conceptualProjectionDeferred"]=json!(true);Ok(value)
}
pub(crate) fn analyze_hypotheses_with_lexical_frontier(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,frontier:&LexicalTagFrontier,project_concepts:bool,c:&AtomicBool)->Result<Value>{
 let (value,minimum)=syntax_uncached(model,text,width,maximum_graphs,memory,Some(frontier),c)?;
 let mut value=apply_role_scope(model,text,width,maximum_graphs,memory,value,c)?;
 value["actualOriginalLexicalCategoryFrontier"]=json!(frontier.iter().map(|(sp,c)|json!({"actualOriginalSpan":sp,"actualLexicalCategoryCandidates":c,"actualNativeScoreNotOverridden":true})).collect::<Vec<_>>());
 if !project_concepts{value["conceptualProjectionDeferred"]=json!(true);return Ok(value);}
 let graphs=value["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"]).collect::<Vec<_>>();
 let conceptual=match conceptual_roles::alternatives(model,&graphs,text,0,memory.saturating_sub(minimum).min(memory/4),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>vec![]};
 if let Some(hypotheses)=value["hypotheses"].as_array_mut(){for(row,projection)in hypotheses.iter_mut().zip(conceptual){row["conceptualRoleHypotheses"]=projection;}}
 Ok(value)
}
/// Explicit full lexical/conceptual projection for objective meaning and the
/// public diagnostic. Syntax search and candidate ranking remain identical.
pub fn analyze_hypotheses_with_concepts(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,c:&AtomicBool)->Result<Value>{
 let(value,minimum)=syntax(model,text,width,maximum_graphs,memory,c)?;let mut value=apply_role_scope(model,text,width,maximum_graphs,memory,value,c)?;let graphs=value["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"]).collect::<Vec<_>>();let conceptual=match conceptual_roles::alternatives(model,&graphs,text,0,memory.saturating_sub(minimum).min(memory/4),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>vec![]};if let Some(hypotheses)=value["hypotheses"].as_array_mut(){for(row,projection)in hypotheses.iter_mut().zip(conceptual){row["conceptualRoleHypotheses"]=projection;}}Ok(value)
}
#[cfg(test)]mod cache_tests{
 use super::*;
 fn key(text:&str,memory:u64)->SyntaxKey{SyntaxKey{revision:"revision".into(),model_instance:1,source_digest:hash(text.as_bytes()),width:6,maximum_graphs:8,memory,greedy:false,budget_independent:false}}
 #[test]fn request_cache_is_exact_and_transient(){let c=AtomicBool::new(false);let memory=32<<20;let mut calls=0;{
  let _scope=request_scope();for _ in 0..2{let (v,_)=cached_structure(key("same source",memory),memory,&c,||{calls+=1;Ok((json!({"value":7}),1024))}).unwrap();assert_eq!(v["value"],7);}assert_eq!(calls,1);
  let _child=request_scope();cached_structure(key("different source",memory),memory,&c,||{calls+=1;Ok((json!({"value":8}),1024))}).unwrap();cached_structure(key("same source",memory/2),memory/2,&c,||{calls+=1;Ok((json!({"value":9}),1024))}).unwrap();assert_eq!(calls,3);
 }let _new_scope=request_scope();cached_structure(key("same source",memory),memory,&c,||{calls+=1;Ok((json!({"value":10}),1024))}).unwrap();assert_eq!(calls,4);}
 #[test]fn cancelled_request_does_not_reuse_source_receipt(){use std::sync::atomic::Ordering;let c=AtomicBool::new(false);let memory=32<<20;let _scope=request_scope();cached_structure(key("source",memory),memory,&c,||Ok((json!(1),1024))).unwrap();c.store(true,Ordering::Release);assert!(cached_structure(key("source",memory),memory,&c,||Ok((json!(2),1024))).is_err());c.store(false,Ordering::Release);assert_eq!(cached_structure(key("source",memory),memory,&c,||Ok((json!(3),1024))).unwrap().0,json!(3));}
}
