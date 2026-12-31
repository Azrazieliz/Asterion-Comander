//! Learn discrimination between actual independently sourced contextual
//! continuations with the same target-side lexical history. These are
//! construction observations, not held qualification or declarations that
//! every alternative continuation is semantically false.
use super::*;
use sha2::{Digest,Sha256};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Rival{pub(super) target:usize,pub(super) weight:f32,#[serde(default,skip_serializing_if="zero_usize")]pub(super) shared_original_history:usize}
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct ContextKey{language:String,context_kind:String,original_history:String,position:usize}
#[derive(Clone)]
struct Witness{source:String,content:String,prefix:String,target:usize}
pub(super) struct Plan{pub(super) rivals:BTreeMap<(usize,usize),Vec<Rival>>,pub(super) report:Value}
fn no_plan(reason:&str)->Plan{Plan{rivals:BTreeMap::new(),report:json!({"state":reason,"actualContrastiveSourcePairsConstructed":0,"independentOutcomeQualified":false})}}
fn pin_history(history:&Sha256)->String{format!("{:x}",history.clone().finalize())}
fn context_key(row:&Example,history:&Sha256,t:usize)->ContextKey{ContextKey{language:row.language.clone(),context_kind:row.context_kind.clone(),original_history:pin_history(history),position:t}}
fn append(history:&mut Sha256,id:usize){history.update((id as u64).to_le_bytes());}
pub(super) fn acquire(m:&Checkpoint,rows:&[Example],selected:&BTreeMap<usize,BTreeSet<usize>>,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Plan>{
    if selected.is_empty(){return Ok(no_plan("no-current-deficient-source-roles"));}
    let max=rows.iter().map(|r|r.text.len()).max().unwrap_or(0);let encoder=m.encoder(max,memory/4,*work,false);
    let mut keys=BTreeMap::<ContextKey,Vec<(usize,usize,Witness)>>::new();let mut bytes=0u64;
    let budget=memory/12;
    let charge=|work:&mut u64,amount:u64|->bool{if *work<amount{false}else{*work-=amount;true}};
    // Only build indexes for actual selected local context deficits.
    for (&i,positions) in selected{
        cancelled(c)?;let row=rows.get(i).ok_or("E_INTEGRITY: original selected contextual row")?;
        if !row.has_original_context()||row.language.is_empty()||row.language=="und"{continue;}
        if !charge(work,encoder.work_extent(row.text.len())){return Ok(no_plan("renewable-original-contrast-acquisition-deferred"));}
        let tokens=encoder.encode(&row.text);let mut history=Sha256::new();append(&mut history,BOS);
        for(t,target)in tokens.into_iter().chain(row.target_end()).enumerate(){
            if !charge(work,4){return Ok(no_plan("renewable-original-contrast-acquisition-deferred"));}
            if positions.contains(&t){
                bytes=bytes.saturating_add(704+row.language.len()as u64+row.context_kind.len()as u64);
                if bytes>budget{return Ok(no_plan("physical-original-contrast-index-deferred"));}
                let witness=Witness{source:hash(row.source.as_bytes()),content:row.content_digest(),prefix:hash(row.prefix.as_bytes()),target};
                keys.entry(context_key(row,&history,t)).or_default().push((i,t,witness));
            }
            append(&mut history,target);
        }
    }
    if keys.is_empty(){return Ok(no_plan("no-qualified-original-contrast-history"));}
    // Scan the complete selected construction inputs, never the independent
    // assessment partition. Exact history keys exclude the original prefix
    // itself so competing original prefixes can supply different responses.
    let mut candidates=BTreeMap::<ContextKey,BTreeMap<usize,BTreeMap<String,Witness>>>::new();
    for row in rows{
        cancelled(c)?;if !row.has_original_context()||row.language.is_empty()||row.language=="und"{continue;}
        if !charge(work,encoder.work_extent(row.text.len())){return Ok(no_plan("renewable-original-contrast-acquisition-deferred"));}
        let tokens=encoder.encode(&row.text);let mut history=Sha256::new();append(&mut history,BOS);
        let source=hash(row.source.as_bytes());let content=row.content_digest();let prefix=hash(row.prefix.as_bytes());
        for(t,target)in tokens.into_iter().chain(row.target_end()).enumerate(){
            if !charge(work,8){return Ok(no_plan("renewable-original-contrast-acquisition-deferred"));}
            let key=context_key(row,&history,t);
            if keys.contains_key(&key){
                let group=candidates.entry(key).or_default().entry(target).or_default();
                if !group.contains_key(&source){bytes=bytes.saturating_add(640);if bytes>budget{return Ok(no_plan("physical-original-contrast-index-deferred"));}
                    group.insert(source.clone(),Witness{source:source.clone(),content:content.clone(),prefix:prefix.clone(),target});}
            }
            append(&mut history,target);
        }
    }
    let mut result=BTreeMap::new();let mut pair_count=0u64;let mut witness_hash=Sha256::new();let mut source_set=BTreeSet::new();
    for (key,current) in keys{
        let Some(alternatives)=candidates.get(&key)else{continue;};
        for(i,t,witness)in current{
            let mut observed=Vec::new();let mut total=0u64;
            for(&target,sources)in alternatives{
                if target==witness.target{continue;}
                let mut unique_contents=BTreeSet::new();let mut unique_prefixes=BTreeSet::new();let mut independent=Vec::new();
                for other in sources.values(){if other.source==witness.source||other.content==witness.content||other.prefix==witness.prefix||!unique_contents.insert(other.content.clone())||!unique_prefixes.insert(other.prefix.clone()){continue;}
                    independent.push(other);
                }
                if independent.is_empty(){continue;}
                for other in &independent{source_set.insert(other.source.clone());witness_hash.update(serde_json::to_vec(&json!([key.language,key.context_kind,key.original_history,key.position,witness.source,witness.content,witness.prefix,witness.target,other.source,other.content,other.prefix,other.target])).map_err(|e|e.to_string())?);}
                let n=independent.len()as u64;total=total.saturating_add(n);pair_count=pair_count.saturating_add(n);observed.push((target,n));
            }
            if total>0{
                source_set.insert(witness.source);
                let mass=total as f64/(total as f64+1.);
                result.insert((i,t),observed.into_iter().map(|(target,n)|Rival{target,weight:(mass*n as f64/total as f64)as f32,shared_original_history:0}).collect());
            }
        }
    }
    let report=json!({"schema":"asterion.control.original-context-contrast-construction/1","state":"complete-original-source-contrast-index","actualContrastiveSourcePairsConstructed":pair_count,
        "actualDeficientOriginalTargetsWithDifferentContextRivals":result.len(),"actualDistinctOriginalSourcePins":source_set,"actualExactSourcePairInventoryDigest":format!("{:x}",witness_hash.finalize()),
        "sameNativeTargetHistoryAndDifferentOriginalPrefixesRequired":true,"distinctSourceAndOriginalContentRequired":true,"actualOriginalContextsNotArtificialNegativeLabels":true,"independentOutcomeQualified":false});
    Ok(Plan{rivals:result,report})
}

// The dense native fitter uses a source-only compact divergence curriculum.
// Unlike the isolated low-rank experiment, this directly updates the
// shared recurrent and attention representation through its exact BPTT.
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct FitEntry{row:usize,position:usize,target:usize,rivals:Vec<Rival>}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct FitPlan{source_digest:String,entries:Vec<FitEntry>,evidence_digest:String,observed_pairs:u64,original_groups:usize,resource_deferred:bool}
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct LocalHistory{language:String,context_kind:String,suffix:Vec<usize>}
#[derive(Clone,Copy)]struct LocalWitness{row:usize,position:usize,target:usize}
struct OriginalPins{source:String,content:String,prefix:String}
fn local_history(m:&Checkpoint,tokens:&[usize],at:usize,work:&mut u64)->Result<Option<Vec<usize>>>{
 if at==0{return Ok(None);}
 let minimum=at.saturating_sub(m.config.context);let mut bytes=Vec::new();
 for start in (minimum..at).rev(){let piece=m.pieces.get(tokens[start]).ok_or("E_INTEGRITY: original contextual history piece")?;let expense=(piece.len().saturating_add(bytes.len())as u64).saturating_mul(4).saturating_add(16);if *work<expense{return Err("E_RESOURCE: original local contextual history work".into());}*work-=expense;let mut next=Vec::with_capacity(piece.len()+bytes.len());next.extend(piece);next.extend(bytes);bytes=next;
  let Ok(text)=std::str::from_utf8(&bytes)else{continue;};let has_meaning=text.chars().any(char::is_alphanumeric);if !has_meaning{continue;}
  // Reuse a complete ordinary lexical suffix, rather than a BOS-only
  // match or an arbitrary last byte. Scripts without word spacing use a
  // complete observed Unicode character/piece sequence.
  let beginning=text.chars().next().unwrap_or(' ');let boundary=beginning.is_whitespace()||start==0||m.pieces.get(tokens[start-1]).and_then(|b|b.last()).is_some_and(u8::is_ascii_whitespace);
  let unspaced=text.chars().any(|ch|!ch.is_ascii()&&ch.is_alphanumeric())&&!text.chars().any(char::is_whitespace);
  if boundary||unspaced{return Ok(Some(tokens[start..at].to_vec()));}
 }
 Ok(None)
}
impl FitPlan{
 fn empty(source:&str,deferred:bool)->Self{Self{source_digest:source.into(),entries:vec![],evidence_digest:hash(b""),observed_pairs:0,original_groups:0,resource_deferred:deferred}}
 pub(super) fn valid(&self,source:&str,vocabulary:usize)->bool{
  self.source_digest==source&&self.evidence_digest.len()==64&&self.evidence_digest.bytes().all(|b|b.is_ascii_hexdigit())&&self.entries.windows(2).all(|p|(p[0].row,p[0].position)<(p[1].row,p[1].position))&&self.entries.iter().all(|e|e.position>0&&e.target<vocabulary&&!e.rivals.is_empty()&&e.rivals.iter().all(|r|r.target<vocabulary&&r.target!=e.target&&r.shared_original_history==0&&r.weight.is_finite()&&r.weight>0.&&r.weight<=1.)&&e.rivals.windows(2).all(|p|p[0].target<p[1].target)&&e.rivals.iter().map(|r|r.weight as f64).sum::<f64>()<=1.00001)
 }
 pub(super) fn valid_source_rows(&self,rows:usize)->bool{self.entries.last().is_none_or(|r|r.row<rows)}
 pub(super) fn resident_bytes(&self)->u64{(self.entries.len()as u64).saturating_mul(128).saturating_add(self.entries.iter().map(|e|(e.rivals.len()as u64).saturating_mul(40)).fold(0u64,u64::saturating_add)).saturating_add(512)}
 pub(super) fn report(&self)->Value{json!({"actualOriginalFitContextualDivergenceTargets":self.entries.len(),"actualOriginalFitContextualDivergencePairs":self.observed_pairs,"actualOriginalFitContextualDivergenceSourceGroups":self.original_groups,"actualOriginalFitContextualDivergenceEvidenceDigest":self.evidence_digest,"actualOriginalFitContextualDivergenceResourceDeferred":self.resource_deferred,"actualIndependentOutcomeQualified":false})}
 pub(super) fn row(&self,row:usize,prefix:usize,ids:&[usize])->Result<Vec<Vec<Rival>>>{
  let mut result=vec![Vec::new();ids.len().saturating_sub(1)];let start=self.entries.partition_point(|entry|entry.row<row);
  for entry in self.entries[start..].iter().take_while(|e|e.row==row){let position=prefix.checked_add(entry.position).ok_or("E_RESOURCE: contextual divergence position")?;if position>=result.len()||ids[position+1]!=entry.target{return Err("E_INTEGRITY: exact native contextual divergence target changed".into());}result[position]=entry.rivals.clone();}Ok(result)
 }
}
pub(super) fn acquire_fit(m:&Checkpoint,rows:&[Example],source:&str,encoder:&indexed_tokenizer::Encoder<'_>,memory:u64,work:&mut u64,c:&AtomicBool)->Result<FitPlan>{
 let mut plan=FitPlan::empty(source,false);if rows.len()<2||!rows.iter().any(|r|r.has_original_context()&&!r.language.is_empty()&&r.language!="und"){return Ok(plan);}
 let floor=cost(&m.config,m.pieces.len(),1,true).saturating_mul(2);let mut extra=work.saturating_sub(floor);if extra==0{plan.resource_deferred=true;return Ok(plan);}
 let initial=extra;let budget=memory/16;let mut extent=0u64;
 let mut index=BTreeMap::<LocalHistory,Vec<LocalWitness>>::new();let mut pins=BTreeMap::<usize,OriginalPins>::new();
 let charge=|remaining:&mut u64,n:u64|->bool{if *remaining<n{false}else{*remaining-=n;true}};
 'scan:for(i,row)in rows.iter().enumerate(){cancelled(c)?;if !row.has_original_context()||row.language.is_empty()||row.language=="und"{continue;}
  let estimate=encoder.work_extent(row.text.len()).saturating_add((row.text.len().saturating_add(row.prefix.len())as u64).saturating_mul(4));if !charge(&mut extra,estimate){plan.resource_deferred=true;break;}
  let tokens=encoder.encode(&row.text);if tokens.is_empty(){continue;}
  let row_pins=OriginalPins{source:hash(row.source.as_bytes()),content:row.content_digest(),prefix:hash(row.prefix.as_bytes())};
  extent=extent.saturating_add(320);if extent>budget{plan.resource_deferred=true;break;}pins.insert(i,row_pins);
  for(t,next)in tokens.iter().copied().chain(row.target_end()).enumerate(){cancelled(c)?;let cost=(t.min(m.config.context)as u64).saturating_mul(64).saturating_add(16);if !charge(&mut extra,cost){plan.resource_deferred=true;break 'scan;}
   let suffix=match local_history(m,&tokens,t,&mut extra){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{plan.resource_deferred=true;break 'scan;},Err(e)=>return Err(e)};let key=LocalHistory{language:row.language.clone(),context_kind:row.context_kind.clone(),suffix};
   let unique=!index.contains_key(&key);let bytes=if unique{256+key.language.len()as u64+key.context_kind.len()as u64+(key.suffix.len()as u64)*8}else{0};
   extent=extent.saturating_add(bytes).saturating_add(48);if extent>budget{plan.resource_deferred=true;break 'scan;}
   index.entry(key).or_default().push(LocalWitness{row:i,position:t,target:next});
  }
 }
 let mut evidence=Sha256::new();let mut groups=BTreeSet::new();let mut plan_extent=512u64;
 'groups:for(key,observed)in index{cancelled(c)?;if observed.len()<2||observed.iter().map(|r|r.target).collect::<BTreeSet<_>>().len()<2{continue;}
  for current in &observed{cancelled(c)?;let own=&pins[&current.row];let mut candidates=BTreeMap::<usize,BTreeSet<&str>>::new();let mut witnesses=Vec::new();let mut contents=BTreeSet::new();let mut prefixes=BTreeSet::new();let mut original_sources=BTreeSet::new();
   for other in &observed{if !charge(&mut extra,16){plan.resource_deferred=true;break 'groups;}if other.target==current.target{continue;}let rival=&pins[&other.row];
    if own.source==rival.source||own.content==rival.content||own.prefix==rival.prefix||!contents.insert(rival.content.as_str())||!prefixes.insert(rival.prefix.as_str())||!original_sources.insert(rival.source.as_str()){continue;}
    if candidates.entry(other.target).or_default().insert(rival.source.as_str()){witnesses.push((other,rival));}
   }
   let total=candidates.values().map(BTreeSet::len).sum::<usize>();if total==0{continue;}
   let proof_work=(witnesses.len()as u64).saturating_mul(768+(key.suffix.len()as u64).saturating_mul(24));if !charge(&mut extra,proof_work){plan.resource_deferred=true;break 'groups;}
   let rivals=candidates.into_iter().map(|(target,sources)|Rival{target,weight:sources.len()as f32/(total as f32+1.),shared_original_history:0}).collect::<Vec<_>>();
   let entry=FitEntry{row:current.row,position:current.position,target:current.target,rivals};
   let additional=128+(entry.rivals.len()as u64)*40;if plan_extent.saturating_add(additional)>budget{plan.resource_deferred=true;break 'groups;}plan_extent=plan_extent.saturating_add(additional);
   // Digest only actual admitted original observations. No text or owner
   // values are encoded into learned parameters as a target lookup table.
   groups.insert(own.source.clone());for(other,rival)in witnesses{groups.insert(rival.source.clone());evidence.update(serde_json::to_vec(&json!([key.language,key.context_kind,key.suffix,own.source,own.content,own.prefix,current.position,current.target,rival.source,rival.content,rival.prefix,other.position,other.target])).map_err(|e|e.to_string())?);plan.observed_pairs=plan.observed_pairs.saturating_add(1);}
   plan.entries.push(entry);
  }
 }
 plan.entries.sort_by_key(|e|(e.row,e.position));plan.original_groups=groups.len();plan.evidence_digest=format!("{:x}",evidence.finalize());*work=work.saturating_sub(initial-extra);
 if !plan.valid(source,m.pieces.len()){return Err("E_INTEGRITY: native original contextual divergence fitting plan".into());}Ok(plan)
}
/// Account the actual additional output clusters which contextual margin
/// derivatives can touch, including an independently found rival cluster.
pub(super) fn gradient_steps(rows:&[Vec<Rival>],head:bool)->usize{
 if !head{return rows.len();}rows.iter().filter(|r|r.first().is_some_and(|x|x.shared_original_history>0)).map(|r|r.len().saturating_add(1)).fold(rows.len(),usize::saturating_add)
}
pub(super) fn additional_gradient_memory(m:&Checkpoint,rows:&[Vec<Rival>],head:bool)->u64{
 let n=m.parameter_count();let v=m.pieces.len();let d=m.config.width;let factored=m.config.factored_output;
 let cache=rows.iter().filter(|r|!r.is_empty()).map(|r|{
  let widths=if factored{m.config.output_group_width(v)}else{v};let groups=if factored{m.config.output_groups(v)}else{1};
  let distinct=(r.len()+1).min(groups);let tokens=v.min(distinct.saturating_mul(widths));
  let one=(tokens as u64).saturating_mul(8).saturating_add((distinct as u64).saturating_mul(d as u64*8+256)).saturating_add(groups as u64*8);
  one.saturating_mul(if r[0].shared_original_history>0{2}else{1}).saturating_add((r.len()as u64).saturating_mul(192))
 }).max().unwrap_or(0);
 gradient_storage::gradient_extent(n,v,d,gradient_steps(rows,head),factored).saturating_sub(gradient_storage::gradient_extent(n,v,d,rows.len(),factored)).saturating_add(cache)
}
pub(super) fn fit_work(m:&Checkpoint,rows:&[Vec<Rival>],head:bool)->u64{
 let n=m.parameter_count();let v=m.pieces.len();let d=m.config.width;let factored=m.config.factored_output;
 let extra_update=gradient_storage::update_extent(n,v,d,gradient_steps(rows,head),factored).saturating_sub(gradient_storage::update_extent(n,v,d,rows.len(),factored));
 let groups=if factored{m.config.output_groups(v)}else{1};let width=if factored{m.config.output_group_width(v)}else{v};
 let derivative_work=rows.iter().filter(|r|!r.is_empty()).map(|r|{
  let history=r[0].shared_original_history;
  let distinct=if factored{r.iter().map(|r|r.target/width).collect::<BTreeSet<_>>().len().saturating_add(1).min(groups)}else{1};
  let leaves=v.min(distinct.saturating_mul(width))as u64;
  let one=(groups as u64).saturating_mul(d as u64+8).saturating_mul(8).saturating_add(leaves.saturating_mul(d as u64+8).saturating_mul(16));
  let paired=if history>0{attention_cache::Cache::consume_cost(m).saturating_mul(history as u64+1)
   .saturating_add(attention_cache::Cache::predict_cost(m,(history+1).min(m.config.context))).saturating_add(one)}else{0};
  let head_work=if head&&history>0{leaves.saturating_add(distinct as u64).saturating_mul(d as u64+8).saturating_mul(16)}else{0};
  one.saturating_add(paired).saturating_add(head_work).saturating_add((r.len()as u64).saturating_mul(d as u64*8+192))
 }).fold(0u64,u64::saturating_add);
 derivative_work.saturating_add(extra_update.saturating_mul(if m.config.adaptive_optimizer{16}else{4}))
}

pub(super) fn ablated_resident(m:&Checkpoint)->u64{
 let d=m.config.width as u64;let layers=m.config.depth as u64;let context=m.config.context as u64;
 d.saturating_mul(layers.saturating_mul(24).saturating_add(96))
  .saturating_add(if m.config.attention_heads>0{context.saturating_mul(d.saturating_mul(16).saturating_add(128))}else{0})
  .saturating_add(4096)
}
pub(super) fn actual_shared_suffix_output(m:&Checkpoint,original_ids:&[usize],input_position:usize,history:usize,c:&AtomicBool)->Result<Vec<f32>>{
 if history==0||history>m.config.context||input_position>=original_ids.len()||history>input_position{return Err("E_INTEGRITY: original shared lexical-history ablation extent".into());}
 let first=input_position+1-history;let suffix=&original_ids[first..=input_position];
 if suffix.iter().any(|&id|id>=m.pieces.len()||id==BOS||id==EOS){return Err("E_INTEGRITY: original shared lexical-history ablation tokens".into());}
 let mut recurrent=m.initial();let mut cache=attention_cache::Cache::new();
 for id in std::iter::once(BOS).chain(suffix.iter().copied()){cancelled(c)?;recurrent=m.step(id,&recurrent);cache.append(m,recurrent.last().unwrap());}
 Ok(cache.output(m,recurrent.last().unwrap()))
}

/// Renewable source-only contextual acquisition follows actual fitting rows.
/// The previous whole-corpus index could freeze a tiny leading subset for
/// every subsequent update when its first physical grant was insufficient.
/// A compact rolling history index instead discovers fresh independent
/// contrasts continuously while numerical fitting advances. Only original
/// fitting rows already admitted to this exact cursor can become witnesses.
#[derive(Clone,Serialize,Deserialize)]struct StreamWitness{source:String,content:String,prefix:String,target:usize,row:usize,position:usize}
#[derive(Clone,Serialize,Deserialize)]struct StreamBucket{last:u64,witnesses:Vec<StreamWitness>}
impl StreamBucket{
 fn contrasting(&self)->bool{self.witnesses.first().is_some_and(|first|self.witnesses.iter().any(|w|w.target!=first.target))}
 fn extent(&self)->u64{256+(self.witnesses.len()as u64).saturating_mul(512)}
 fn rank(&self,key:&str)->(bool,u64,String){(self.contrasting(),self.last,key.into())}
}
#[derive(Clone,Serialize,Deserialize)]struct FrozenStreamRow{epoch:u64,row:usize,entries:Vec<FitEntry>}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct StreamPlan{
 source_digest:String,buckets:BTreeMap<String,StreamBucket>,rank:BTreeSet<(bool,u64,String)>,
 inventory_bytes:u64,clock:u64,frozen:Option<FrozenStreamRow>,rows_observed:u64,
 row_resources_deferred:u64,witnesses_observed:u64,contrasts_observed:u64,contrast_targets:u64,
 evidence_digest:String,evictions:u64,
}
fn sha_pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
impl StreamPlan{
 pub(super) fn new(source:&str)->Self{Self{source_digest:source.into(),buckets:BTreeMap::new(),rank:BTreeSet::new(),inventory_bytes:0,clock:0,frozen:None,rows_observed:0,row_resources_deferred:0,witnesses_observed:0,contrasts_observed:0,contrast_targets:0,evidence_digest:hash(b""),evictions:0}}
 pub(super) fn resident_bytes(&self)->u64{self.inventory_bytes.saturating_add(1024).saturating_add(self.frozen.as_ref().map_or(0,|f|f.entries.iter().map(|e|128u64.saturating_add((e.rivals.len()as u64).saturating_mul(40))).fold(0u64,u64::saturating_add)))}
 pub(super) fn valid(&self,source:&str,vocabulary:usize,epoch:u64,row:usize)->bool{
  self.source_digest==source&&sha_pin(&self.evidence_digest)&&self.rank.len()==self.buckets.len()&&self.buckets.iter().all(|(key,b)|sha_pin(key)&&!b.witnesses.is_empty()&&b.last<=self.clock&&self.rank.contains(&b.rank(key))&&b.witnesses.iter().all(|w|sha_pin(&w.source)&&sha_pin(&w.content)&&sha_pin(&w.prefix)&&w.target<vocabulary&&w.position>0))
   &&self.inventory_bytes==self.buckets.values().map(StreamBucket::extent).fold(0u64,u64::saturating_add)
   &&self.frozen.as_ref().is_none_or(|f|(f.epoch,f.row)<=(epoch,row)&&f.entries.windows(2).all(|p|p[0].position<p[1].position)&&f.entries.iter().all(|e|e.row==f.row&&e.position>0&&e.target<vocabulary&&!e.rivals.is_empty()&&e.rivals.windows(2).all(|p|p[0].target<p[1].target)&&e.rivals.iter().all(|r|r.target<vocabulary&&r.target!=e.target&&r.shared_original_history>0&&r.shared_original_history<=e.position&&r.weight.is_finite()&&r.weight>0.&&r.weight<=1.)&&e.rivals.iter().all(|r|r.shared_original_history==e.rivals[0].shared_original_history)&&e.rivals.iter().map(|r|r.weight as f64).sum::<f64>()<=1.00001))
 }
 pub(super) fn covers_current(&self,epoch:u64,row:usize)->bool{self.frozen.as_ref().is_some_and(|f|f.epoch==epoch&&f.row==row)}
 pub(super) fn valid_source_rows(&self,rows:usize)->bool{self.frozen.as_ref().is_none_or(|f|f.row<rows)&&self.buckets.values().all(|b|b.witnesses.iter().all(|w|w.row<rows))}
 pub(super) fn report(&self)->Value{json!({"actualRenewableOriginalContextualAcquisition":true,"actualOriginalContextualRowsObserved":self.rows_observed,"actualOriginalFitContextualDivergenceTargets":self.contrast_targets,"actualOriginalFitContextualDivergencePairs":self.contrasts_observed,"actualOriginalContextualRowsResourceDeferred":self.row_resources_deferred,"actualOriginalContextualWitnessesAdmitted":self.witnesses_observed,"actualIndependentSourceContrastPairsDiscovered":self.contrasts_observed,"actualRetainedContextHistoryCount":self.buckets.len(),"actualContextHistoryResourceEvictions":self.evictions,"actualOriginalContextEvidenceDigest":self.evidence_digest,"actualRetainedAcquisitionBytes":self.resident_bytes(),"actualOnlyPreviouslyAdmittedOriginalFittingSourcesUsed":true,"actualSharedSuffixAblationReferenceRequiredForNewContrasts":true,"actualIndependentOutcomeQualified":false})}
 fn remove_oldest(&mut self,except:&str,work:&mut u64)->bool{let key=self.rank.iter().find(|(_,_,key)|key.as_str()!=except).cloned();let Some(key)=key else{return false;};let Some(b)=self.buckets.get(&key.2)else{return false;};let expense=(b.witnesses.len()as u64).saturating_mul(16).saturating_add(96);if *work<expense{return false;}*work-=expense;let b=self.buckets.remove(&key.2).unwrap();self.rank.remove(&key);self.inventory_bytes=self.inventory_bytes.saturating_sub(b.extent());self.evictions=self.evictions.saturating_add(1);true}
 pub(super) fn trim_for_grant(&mut self,limit:u64,work:&mut u64,m:&Checkpoint){
  let floor=cost(&m.config,m.pieces.len(),1,true).saturating_mul(2);let mut extra=work.saturating_sub(floor);let initial=extra;
  while self.resident_bytes()>limit&&self.remove_oldest("",&mut extra){}
  *work=work.saturating_sub(initial-extra);
 }
 fn touch(&mut self,key:&str){
  if let Some(b)=self.buckets.get_mut(key){self.rank.remove(&b.rank(key));b.last=self.clock;self.rank.insert(b.rank(key));}
 }
 fn admit(&mut self,key:String,witness:StreamWitness,limit:u64,work:&mut u64)->bool{
  let same=self.buckets.get(&key).is_some_and(|b|b.witnesses.iter().any(|w|w.source==witness.source&&w.target==witness.target&&w.prefix==witness.prefix));
  if same{self.touch(&key);return true;}if *work<128||limit<768{return false;}
  let additional=if self.buckets.contains_key(&key){512}else{768};
  // Give frequent but non-discriminative histories a proportional working
  // share rather than letting one common phrase exhaust the entire index.
  let share=(limit/8).max(768);
  if let Some(b)=self.buckets.get_mut(&key){if b.extent().saturating_add(512)>share{if b.witnesses.len()==1{return false;}self.rank.remove(&b.rank(&key));let at=b.witnesses.iter().position(|w|w.target==witness.target).unwrap_or(0);b.witnesses.remove(at);self.inventory_bytes=self.inventory_bytes.saturating_sub(512);self.rank.insert(b.rank(&key));self.evictions=self.evictions.saturating_add(1);}}
  while self.inventory_bytes.saturating_add(additional)>limit{if !self.remove_oldest(&key,work){return false;}}
  if *work<128{return false;}*work-=128;
  if let Some(b)=self.buckets.get_mut(&key){self.rank.remove(&b.rank(&key));b.last=self.clock;b.witnesses.push(witness);self.inventory_bytes=self.inventory_bytes.saturating_add(512);self.rank.insert(b.rank(&key));}
  else{let b=StreamBucket{last:self.clock,witnesses:vec![witness]};self.inventory_bytes=self.inventory_bytes.saturating_add(b.extent());self.rank.insert(b.rank(&key));self.buckets.insert(key,b);}
  self.witnesses_observed=self.witnesses_observed.saturating_add(1);true
 }
 pub(super) fn row(&mut self,m:&Checkpoint,example:&Example,epoch:u64,row:usize,prefix:usize,ids:&[usize],limit:u64,work:&mut u64,c:&AtomicBool)->Result<Vec<Vec<Rival>>>{
  let same=self.frozen.as_ref().is_some_and(|f|f.epoch==epoch&&f.row==row);
  if !same{
   if self.frozen.as_ref().is_some_and(|f|(f.epoch,f.row)>=(epoch,row)){return Err("E_INTEGRITY: original renewable context cursor order".into());}
   self.frozen=Some(FrozenStreamRow{epoch,row,entries:vec![]});
   if example.has_original_context()&&!example.language.is_empty()&&example.language!="und"{
    self.rows_observed=self.rows_observed.saturating_add(1);
    let floor=cost(&m.config,m.pieces.len(),1,true).saturating_mul(2);
    // Construction never consumes the work needed for a basic future
    // numerical update. A temporarily constrained row can still fit.
    let mut extra=work.saturating_sub(floor);let initial=extra;
    let history_limit=limit.saturating_sub(1024).saturating_mul(3)/4;let entry_limit=limit.saturating_sub(history_limit).saturating_sub(1024);
    let mut deferred=false;let mut extent=0u64;
    let target_tokens=&ids[prefix+1..ids.len()-1];
    let own_source=hash(example.source.as_bytes());let own_content=example.content_digest();let own_prefix=hash(example.prefix.as_bytes());
    let family=example.context_kind.strip_suffix(NONTERMINAL_SOURCE_CUT).unwrap_or(&example.context_kind);
    let mut evidence=Sha256::new();evidence.update(self.evidence_digest.as_bytes());let before=self.contrast_targets;
    // Drop old working observations if the new physical grant shrinks;
    // previously fitted parameters and source lineage are not discarded.
    while self.inventory_bytes>history_limit{if !self.remove_oldest("",&mut extra){deferred=true;break;}}
    if !deferred&&history_limit>=768{
     'scan:for pos in 1..target_tokens.len().saturating_add(usize::from(example.original_terminal_target())){
      cancelled(c)?;let target=ids[prefix+pos+1];let Some(suffix)=(match local_history(m,target_tokens,pos,&mut extra){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{deferred=true;break 'scan;},Err(e)=>return Err(e)})else{continue;};
      let charge=(suffix.len()as u64).saturating_mul(48).saturating_add(512);if extra<charge{deferred=true;break;}extra-=charge;
      let shared_original_history=suffix.len();let key=hash(&serde_json::to_vec(&json!([example.language,family,suffix])).map_err(|e|e.to_string())?);self.clock=self.clock.saturating_add(1);
      let mut pair_digest=Sha256::new();let mut rivals=BTreeMap::<usize,u64>::new();let mut unique_sources=BTreeSet::new();let mut unique_contents=BTreeSet::new();let mut unique_prefixes=BTreeSet::new();
      if let Some(bucket)=self.buckets.get(&key){for witness in &bucket.witnesses{
       if extra<192{deferred=true;break 'scan;}extra-=192;
       if witness.target==target||witness.source==own_source||witness.content==own_content||witness.prefix==own_prefix||unique_sources.contains(&witness.source)||unique_contents.contains(&witness.content)||unique_prefixes.contains(&witness.prefix){continue;}
       unique_sources.insert(witness.source.clone());unique_contents.insert(witness.content.clone());unique_prefixes.insert(witness.prefix.clone());
       *rivals.entry(witness.target).or_default()+=1;
       pair_digest.update(serde_json::to_vec(&json!([key,own_source,own_content,own_prefix,row,pos,target,witness.source,witness.content,witness.prefix,witness.row,witness.position,witness.target])).map_err(|e|e.to_string())?);
      }}
      let total=rivals.values().copied().sum::<u64>();if total>0{
       let size=128+(rivals.len()as u64).saturating_mul(40);if extent.saturating_add(size)<=entry_limit{
        let entry=FitEntry{row,position:pos,target,rivals:rivals.into_iter().map(|(target,n)|Rival{target,weight:n as f32/(total as f32+1.),shared_original_history}).collect()};
        self.frozen.as_mut().unwrap().entries.push(entry);extent=extent.saturating_add(size);self.contrasts_observed=self.contrasts_observed.saturating_add(total);self.contrast_targets=self.contrast_targets.saturating_add(1);evidence.update(pair_digest.finalize());
       }else{deferred=true;}
      }
      let own=StreamWitness{source:own_source.clone(),content:own_content.clone(),prefix:own_prefix.clone(),target,row,position:pos};
      if !self.admit(key,own,history_limit,&mut extra){deferred=true;if extra<128{break;}}
     }
    }else{deferred=true;}
    if self.contrast_targets!=before{self.evidence_digest=format!("{:x}",evidence.finalize());}*work=work.saturating_sub(initial-extra);if deferred{self.row_resources_deferred=self.row_resources_deferred.saturating_add(1);}
   }
  }
  let frozen=self.frozen.as_ref().ok_or("E_INTEGRITY: original renewable row plan")?;
  let mut result=vec![Vec::new();ids.len()-1];for entry in &frozen.entries{let pos=prefix.checked_add(entry.position).ok_or("E_RESOURCE: contextual divergence position")?;if pos>=result.len()||ids[pos+1]!=entry.target{return Err("E_INTEGRITY: exact renewable original context target changed".into());}result[pos]=entry.rivals.clone();}Ok(result)
 }
}
