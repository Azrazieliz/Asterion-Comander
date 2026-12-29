//! Learn discrimination between actual independently sourced contextual
//! continuations with the same target-side lexical history. These are
//! construction observations, not held qualification or declarations that
//! every alternative continuation is semantically false.
use super::*;
use sha2::{Digest,Sha256};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Rival{pub(super) target:usize,pub(super) weight:f32}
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
        if row.prefix.is_empty()||row.language.is_empty()||row.language=="und"{continue;}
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
        cancelled(c)?;if row.prefix.is_empty()||row.language.is_empty()||row.language=="und"{continue;}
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
                result.insert((i,t),observed.into_iter().map(|(target,n)|Rival{target,weight:(mass*n as f64/total as f64)as f32}).collect());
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
  self.source_digest==source&&self.evidence_digest.len()==64&&self.evidence_digest.bytes().all(|b|b.is_ascii_hexdigit())&&self.entries.windows(2).all(|p|(p[0].row,p[0].position)<(p[1].row,p[1].position))&&self.entries.iter().all(|e|e.position>0&&e.target<vocabulary&&!e.rivals.is_empty()&&e.rivals.iter().all(|r|r.target<vocabulary&&r.target!=e.target&&r.weight.is_finite()&&r.weight>0.&&r.weight<=1.)&&e.rivals.windows(2).all(|p|p[0].target<p[1].target)&&e.rivals.iter().map(|r|r.weight as f64).sum::<f64>()<=1.00001)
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
 let mut plan=FitPlan::empty(source,false);if rows.len()<2||!rows.iter().any(|r|!r.prefix.is_empty()&&!r.language.is_empty()&&r.language!="und"){return Ok(plan);}
 let floor=cost(&m.config,m.pieces.len(),1,true).saturating_mul(2);let mut extra=work.saturating_sub(floor);if extra==0{plan.resource_deferred=true;return Ok(plan);}
 let initial=extra;let budget=memory/16;let mut extent=0u64;
 let mut index=BTreeMap::<LocalHistory,Vec<LocalWitness>>::new();let mut pins=BTreeMap::<usize,OriginalPins>::new();
 let charge=|remaining:&mut u64,n:u64|->bool{if *remaining<n{false}else{*remaining-=n;true}};
 'scan:for(i,row)in rows.iter().enumerate(){cancelled(c)?;if row.prefix.is_empty()||row.language.is_empty()||row.language=="und"{continue;}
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
   let rivals=candidates.into_iter().map(|(target,sources)|Rival{target,weight:sources.len()as f32/(total as f32+1.)}).collect::<Vec<_>>();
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
pub(super) fn fit_work(m:&Checkpoint,rows:&[Vec<Rival>])->u64{
 let output=if m.config.factored_output{super::factored_output::group_extent(m.pieces.len())}else{m.pieces.len()};
 let per=(output as u64).saturating_mul(m.config.width as u64).saturating_mul(10).saturating_add(m.config.width as u64*8);
 rows.iter().map(|r|(r.len()as u64).saturating_mul(per)).fold(0u64,u64::saturating_add)
}
