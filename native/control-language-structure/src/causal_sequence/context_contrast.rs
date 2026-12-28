//! Learn discrimination between actual independently sourced contextual
//! continuations with the same target-side lexical history. These are
//! construction observations, not held qualification or declarations that
//! every alternative continuation is semantically false.
use super::*;
use sha2::{Digest,Sha256};
#[derive(Clone,Debug)]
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
        for(t,target)in tokens.into_iter().chain([EOS]).enumerate(){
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
        for(t,target)in tokens.into_iter().chain([EOS]).enumerate(){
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
