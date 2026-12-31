//! On-demand original lexical and semantic relation evidence. The archive is
//! a human-authored reference corpus, not pretrained intelligence. Exact
//! source records remain distinct from the contextual sense ranking.
use crate::{hash,Result};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},io::Read,sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
mod packed{include!("original-lexical-bank-parts.rs");}
const MANIFEST:&str=include_str!("../assets/original-lexical-bank-manifest.json");
pub const ORIGINAL_SHA256:&str="126d271824ccfb57a991bbdfdf4d73b2662bda54b461a010b1aed83eb2a04597";
pub const SOURCE_ROOT:&str="original-lexical-bank:126d271824ccfb57a991bbdfdf4d73b2662bda54b461a010b1aed83eb2a04597";
static INDEX:OnceLock<Result<Value>>=OnceLock::new();
fn manifest()->Result<&'static Value>{
    INDEX.get_or_init(||{
        let v:Value=serde_json::from_str(MANIFEST).map_err(|e|format!("E_LEXICAL_SOURCE: {e}"))?;
        if v["schema"]!="asterion.control.original-lexical-source-bank/1"||v["originalArchiveSha256"]!=ORIGINAL_SHA256||v["externalModel"]!=false||
            v["exampleSentencesUsedToRank"]!=false||v["bucketCount"]!=64||v["parts"].as_array().is_none_or(|rows|rows.len()!=packed::PARTS.len()){
            return Err("E_INTEGRITY: original lexical source manifest".into());
        }
        Ok(v)
    }).as_ref().map_err(Clone::clone)
}
fn norm(text:&str)->String{text.replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
/// Original lexical entries may distinguish homographs with an indexed
/// POS identifier (for example n-1 / n-2). The suffix is an original
/// entry discriminator, not a different grammatical part of speech.
/// Keep the exact raw record and sense identity; normalize only the
/// grammatical category used for source inventory selection.
pub(crate) fn original_pos_family(raw:&str)->Option<&'static str>{
 let base=if let Some((base,index))=raw.split_once('-'){
  if index.is_empty()||!index.bytes().all(|v|v.is_ascii_digit()){return None;}base
 }else{raw};
 match base{"n"=>Some("n"),"v"=>Some("v"),"a"=>Some("a"),"s"=>Some("s"),"r"=>Some("r"),_=>None}
}
fn original_pos(row:&Value)->Option<&'static str>{row["pos"].as_str().and_then(original_pos_family)}
fn terms(text:&str)->BTreeSet<String>{text.split(|c:char|!c.is_alphabetic()).filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn bucket(key:&str)->usize{Sha256::digest(key.as_bytes())[0]as usize%64}
fn cancelled(cancel:&AtomicBool)->Result<()>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: original lexical source".into())}else{Ok(())}}
struct Cached{value:std::sync::Arc<Value>,estimated:u64,age:u64}
/// Each shard is decoded independently and can be evicted. The source bank
/// is not inflated in full at app startup or under a narrow phone grant.
pub struct Bank{memory:u64,used:u64,age:u64,cache:BTreeMap<String,Cached>}
impl Bank{
    pub fn memory_budget(&self)->u64{self.memory}

    pub fn new(memory:u64)->Self{Self{memory,used:0,age:0,cache:BTreeMap::new()}}
    fn shard(&mut self,kind:&str,key:&str,cancel:&AtomicBool)->Result<&Value>{
        self.shard_id(kind,bucket(key),cancel)
    }
    fn shard_id(&mut self,kind:&str,bucket_id:usize,cancel:&AtomicBool)->Result<&Value>{
        cancelled(cancel)?;let id=format!("{kind}:{bucket_id}");self.age=self.age.saturating_add(1);
        if !self.cache.contains_key(&id){
            let index=manifest()?;let row=&index["buckets"][&id];
            let number=|field:&str|row[field].as_u64().ok_or("E_INTEGRITY: lexical bucket extent".to_owned()).and_then(|n|usize::try_from(n).map_err(|_|"E_RESOURCE: lexical bucket representation".into()));
            let part=number("part")?;let start=number("offset")?;let bytes=number("bytes")?;let raw=number("decodedBytes")?;
            let estimate=(raw as u64).saturating_mul(8).saturating_add(bytes as u64).saturating_add(512<<10);
            if estimate>self.memory{return Err(format!("E_RESOURCE: original lexical shard requires {estimate} bytes"));}
            while self.used.saturating_add(estimate)>self.memory{
                let Some(old)=self.cache.iter().min_by_key(|(_,r)|r.age).map(|(k,_)|k.clone())else{return Err("E_RESOURCE: lexical resident cache".into());};
                self.used=self.used.saturating_sub(self.cache.remove(&old).unwrap().estimated);
            }
            let compressed=packed::PARTS.get(part).and_then(|p|p.get(start..start.checked_add(bytes)?)).ok_or("E_INTEGRITY: lexical shard bytes")?;
            if row["sha256"]!=hash(compressed){return Err("E_INTEGRITY: original lexical source shard changed".into());}
            let digest=row["sha256"].as_str().ok_or("E_INTEGRITY: original lexical shard digest")?;
            let value=crate::shared_source_shard_cache::original_asset(digest,raw,estimate,self.memory,cancel,||{
                let mut plain=Vec::with_capacity(raw);flate2::read::GzDecoder::new(compressed).take(raw as u64+1).read_to_end(&mut plain).map_err(|e|format!("E_LEXICAL_SOURCE: {e}"))?;
                if plain.len()!=raw{return Err("E_INTEGRITY: original lexical decoded extent".into());}
                let value:Value=serde_json::from_slice(&plain).map_err(|e|format!("E_LEXICAL_SOURCE: {e}"))?;
                if !value.is_object(){return Err("E_INTEGRITY: original lexical shard object".into());}
                Ok(value)
            })?;
            self.used=self.used.saturating_add(estimate);
            self.cache.insert(id.clone(),Cached{value,estimated:estimate,age:self.age});
        }
        let row=self.cache.get_mut(&id).unwrap();row.age=self.age;Ok(&row.value)
    }
    fn record(&mut self,kind:&str,key:&str,cancel:&AtomicBool)->Result<Value>{
        let id=format!("{kind}:{}",bucket(key));let row=&manifest()?["buckets"][&id];
        let raw=row["decodedBytes"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INTEGRITY: lexical original record extent")?;
        let estimate=(raw as u64).saturating_mul(8).saturating_add(row["bytes"].as_u64().ok_or("E_INTEGRITY: lexical original record packed extent")?).saturating_add(512<<10);
        let digest=row["sha256"].as_str().ok_or("E_INTEGRITY: lexical original record source identity")?;
        let number=|field:&str|row[field].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INTEGRITY: original lexical record location");
        let part=number("part")?;let start=number("offset")?;let len=number("bytes")?;
        let encoded=packed::PARTS.get(part).and_then(|p|p.get(start..start.checked_add(len)?)).ok_or("E_INTEGRITY: original lexical record bytes")?;
        while self.used.saturating_add(estimate)>self.memory&&!self.cache.is_empty(){let oldest=self.cache.iter().min_by_key(|(_,r)|r.age).map(|(k,_)|k.clone()).unwrap();self.used=self.used.saturating_sub(self.cache.remove(&oldest).unwrap().estimated);}
        let memory=self.memory.saturating_sub(self.used);let result=crate::shared_source_shard_cache::original_record(digest,key,raw,estimate,memory,cancel,||crate::shared_source_shard_cache::original_raw_record(digest,key,encoded,raw,estimate,None,memory,cancel));
        match result{Err(e)if e.starts_with("E_RESOURCE")=>Ok(self.shard(kind,key,cancel)?[key].clone()),value=>value}
    }
    fn lexical(&mut self,key:&str,cancel:&AtomicBool)->Result<Value>{self.record("lexemes",key,cancel)}
    fn concept(&mut self,key:&str,cancel:&AtomicBool)->Result<Value>{self.record("synsets",key,cancel)}
    /// Exact original source concept by its current source identity. The
    /// interlingual lexicon independently verifies its original shared ILI.
    pub fn original_concept(&mut self,synset:&str,cancel:&AtomicBool)->Result<Option<Value>>{
        let source=self.concept(synset,cancel)?;if source.is_null(){return Ok(None);}let file=source["sourceFile"].as_str().ok_or("E_INTEGRITY: original concept source file")?;Ok(Some(json!({"synset":synset,"originalSynset":source,"sourceRoot":SOURCE_ROOT,"originalSynsetFileSha256":manifest()?["sourceFiles"][file],"semanticMeaningEstablished":false})))
    }
    /// Exact lexical existence and original record evidence without
    /// loading any sense definitions or ranking an objective context. Used
    /// as an independent generic lexical constraint on measured glyph paths,
    /// never as evidence that a printed source word or a world fact exists.
    pub fn exact_lexeme_evidence(&mut self,word:&str,cancel:&AtomicBool)->Result<Option<Value>>{
        let key=norm(word);if key.is_empty(){return Ok(None);}
        let entry=self.lexical(&key,cancel)?;let Some(rows)=entry["senses"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
        let index=manifest()?;let mut witnesses=BTreeMap::new();
        for row in rows{cancelled(cancel)?;let Some(file)=row["sourceFile"].as_str()else{continue;};let Some(pin)=index["sourceFiles"][file].as_str()else{continue;};if row["lemma"].as_str().is_none_or(|v|norm(v)!=key){continue;}witnesses.entry(file.to_string()).or_insert_with(||json!({"sourceFile":file,"sourceFileSha256":pin,"originalLemma":row["lemma"],"originalPartOfSpeech":row["pos"],"canonicalOriginalPartOfSpeech":original_pos(row)}));}
        if witnesses.is_empty(){return Ok(None);}
        Ok(Some(json!({"exactNormalizedOriginalLexeme":key,"originalLexicalSourceRoot":SOURCE_ROOT,"originalLexicalArchiveSha256":ORIGINAL_SHA256,"originalLexemeRecordSha256":hash(&serde_json::to_vec(&entry).map_err(|e|e.to_string())?),"exactOriginalLexicalWitnesses":witnesses,"printedIdentityOrWorldTruthEstablished":false})))
    }
    /// Score possible senses by distinctive original definition/member
    /// words. The independently supplied examples never fit these weights.
    /// No contextual rank is represented as an established world fact.
    pub fn lookup(&mut self,word:&str,pos:Option<&str>,context:&str,cancel:&AtomicBool)->Result<Value>{
        let key=norm(word);if key.is_empty(){return Err("E_LEXICAL_INPUT: nonempty original word".into());}
        let entry=self.lexical(&key,cancel)?;let index=manifest()?;let total=index["synsets"].as_u64().ok_or("E_INTEGRITY: lexical source count")?;
        let mut words=terms(context);for t in terms(&key){words.remove(&t);}
        let rows=entry["senses"].as_array().cloned().unwrap_or_default();
        let wanted=|row:&Value|match pos{
            None|Some("any")=>true,Some("VERB"|"v")=>original_pos(row)==Some("v"),Some("NOUN"|"PROPN"|"n")=>original_pos(row)==Some("n"),
            Some("ADJ"|"a"|"s")=>matches!(original_pos(row),Some("a"|"s")),Some("ADV"|"r")=>original_pos(row)==Some("r"),_=>false};
        for r in rows.iter().filter(|r|wanted(r)){if let Some(lemma)=r["lemma"].as_str(){for t in terms(lemma){words.remove(&t);}}}
        let mut weights=BTreeMap::new();for word in words{cancelled(cancel)?;let df=self.lexical(&word,cancel)?["documentFrequency"].as_u64().unwrap_or(0);
            let weight=1+(total.saturating_add(1)/(df.saturating_add(1))).max(1).ilog2()as u64;weights.insert(word,weight);}
        let mut senses=vec![];let mut output_bytes=0u64;for row in rows.iter().filter(|r|wanted(r)){
            cancelled(cancel)?;let synset=row["synset"].as_str().ok_or("E_INTEGRITY: original lexical synset identity")?;
            let source=self.concept(synset,cancel)?;if source.is_null(){return Err("E_INTEGRITY: original lexical synset unavailable".into());}
            let words_of=|field:&str|source[field].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(terms).collect::<BTreeSet<_>>();
            let definition=words_of("definition");let members=words_of("members");
            let mut gloss_matches=vec![];let mut member_matches=vec![];let mut score=0u64;
            for (term,weight) in &weights{if definition.contains(term){gloss_matches.push(term.clone());score=score.saturating_add(weight.saturating_mul(2));}
                if members.contains(term){member_matches.push(term.clone());score=score.saturating_add(*weight);}}
            let entry_file=row["sourceFile"].as_str().ok_or("E_INTEGRITY: original lexical entry source")?;
            let synset_file=source["sourceFile"].as_str().ok_or("E_INTEGRITY: original lexical synset source")?;
            let record=json!({"lexicalSense":row,"originalSynset":source,"contextScore":score,"definitionMatches":gloss_matches,"memberMatches":member_matches,
                "originalLexicalFileSha256":index["sourceFiles"][entry_file],"originalSynsetFileSha256":index["sourceFiles"][synset_file],
                "sourceRoot":SOURCE_ROOT,"semanticMeaningEstablished":false});
            output_bytes=output_bytes.saturating_add(serde_json::to_vec(&record).map_err(|e|e.to_string())?.len()as u64*4);
            if output_bytes>self.memory/2{return Err(format!("E_RESOURCE: lexical result requires {} bytes",output_bytes.saturating_mul(2)));}
            senses.push(record);
        }
        senses.sort_by(|a,b|b["contextScore"].as_u64().cmp(&a["contextScore"].as_u64()).then_with(||a["lexicalSense"]["originalSenseOrdinal"].as_u64().cmp(&b["lexicalSense"]["originalSenseOrdinal"].as_u64())).then_with(||a["lexicalSense"]["sense"].as_str().cmp(&b["lexicalSense"]["sense"].as_str())));
        let unique_rank=senses.first().is_some_and(|first|first["contextScore"].as_u64().unwrap_or(0)>0&&senses.get(1).is_none_or(|next|next["contextScore"]!=first["contextScore"]));
        Ok(json!({"schema":"asterion.control.original-lexical-knowledge/1","originalQuery":word,"normalizedForm":key,"partOfSpeech":pos,"sourceRoot":SOURCE_ROOT,
            "originalArchiveSha256":ORIGINAL_SHA256,"originalSource":index["originalSource"],"originalAttribution":index["originalAttribution"],"originalLicense":index["originalLicense"],
            "lexicalKeys":index["lexicalKeys"],"synsets":total,"senses":senses,"uniqueContextRank":unique_rank,"contextRankingOnly":true,"contextRankingQualified":false,"originalExamplesUsedToRank":false,
            "externalModel":false,"canonicalModelChanged":false,"worldFactsAsserted":false,"generalLanguageQualified":false}))
    }
    /// Return the complete original lemma+POS sense inventory and its
    /// source ordinal, independently of any learned disambiguation score.
    pub fn original_candidates(&mut self,lemma:&str,pos:&str,cancel:&AtomicBool)->Result<BTreeMap<String,usize>>{
        let key=norm(lemma);let entry=self.lexical(&key,cancel)?;let mut result=BTreeMap::new();
        for row in entry["senses"].as_array().into_iter().flatten(){
            if row["lemma"].as_str().is_none_or(|value|norm(value)!=key){continue;}
            let canonical=original_pos(row).map(|p|if p=="s"{"a"}else{p});
            let requested=original_pos_family(pos).map(|p|if p=="s"{"a"}else{p});
            if canonical.is_none()||canonical!=requested{continue;}
            let label=row["synset"].as_str().ok_or("E_INTEGRITY: original lexical candidate synset")?;
            let ordinal=row["originalSenseOrdinal"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: original lexical sense ordinal")?;
            result.entry(label.to_owned()).and_modify(|prior:&mut usize|*prior=(*prior).min(ordinal)).or_insert(ordinal);
        }Ok(result)
    }
    /// Full original lexical role record for a lemma, including distinct
    /// sense frames even when no transitive/intransitive frame was supplied.
    /// The frame set is grammatical attestation, not a thematic role mapping.
    pub fn original_verb_frame_domains(&mut self,lemma:&str,cancel:&AtomicBool)->Result<BTreeMap<String,Value>>{
        let key=norm(lemma);let entry=self.lexical(&key,cancel)?;let mut groups=BTreeMap::<String,Vec<Value>>::new();
        for row in entry["senses"].as_array().into_iter().flatten(){
            cancelled(cancel)?;if original_pos(row)!=Some("v")||row["lemma"].as_str().is_none_or(|v|norm(v)!=key){continue;}
            let id=row["synset"].as_str().ok_or("E_INTEGRITY: original role domain concept")?;
            let file=row["sourceFile"].as_str().ok_or("E_INTEGRITY: original role domain file")?;
            groups.entry(id.into()).or_default().push(json!({"sourceLexicalSenseId":row["sense"],"originalSenseOrdinal":row["originalSenseOrdinal"],"originalSubcategorization":row["subcat"],"originalLexicalFileSha256":manifest()?["sourceFiles"][file]}));
        }
        Ok(groups.into_iter().map(|(id,records)|{
            let frames=records.iter().flat_map(|r|r["originalSubcategorization"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
            (id,json!({"originalSenseRoleRecords":records,"originalFrameCodes":frames,"sourceRoot":SOURCE_ROOT,"sourceGrammarAttestationOnly":true,"thematicRoleIdentityEstablished":false}))
        }).collect())
    }
    /// One exact original verb frame witness for an already identified
    /// synset. No contextual ranking or unrelated sense tree is decoded.
    pub fn original_verb_role_witness(&mut self,lemma:&str,synset:&str,arity:usize,cancel:&AtomicBool)->Result<Option<Value>>{
        if !(1..=2).contains(&arity){return Ok(None);}let key=norm(lemma);if key.is_empty(){return Ok(None);}
        let entry=self.lexical(&key,cancel)?;let mut matches=entry["senses"].as_array().into_iter().flatten().filter(|row|original_pos(row)==Some("v")&&row["synset"]==synset&&row["subcat"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|v|if arity==2{v.starts_with("vt")}else{v.starts_with("vi")})).collect::<Vec<_>>();
        // Same empty-context ordering as lookup; a synset may have multiple
        // original lexical entries/inflections in the same source record.
        matches.sort_by(|a,b|a["originalSenseOrdinal"].as_u64().cmp(&b["originalSenseOrdinal"].as_u64()).then_with(||a["sense"].as_str().cmp(&b["sense"].as_str())));
        let Some(row)=matches.first()else{return Ok(None);};let source=self.concept(synset,cancel)?;if source.is_null(){return Err("E_INTEGRITY: original role witness synset unavailable".into());}
        let entry_file=row["sourceFile"].as_str().ok_or("E_INTEGRITY: original lexical role entry")?;let source_file=source["sourceFile"].as_str().ok_or("E_INTEGRITY: original lexical role synset")?;let index=manifest()?;
        Ok(Some(json!({"lexicalSense":row,"originalSynset":source,"contextScore":0,"definitionMatches":[],"memberMatches":[],"originalLexicalFileSha256":index["sourceFiles"][entry_file],"originalSynsetFileSha256":index["sourceFiles"][source_file],"sourceRoot":SOURCE_ROOT,"semanticMeaningEstablished":false})))
    }
    /// Original noun synset ancestry. All-senses and context-ranked
    /// hypotheses are kept distinct; a contextual rank is not a proof of
    /// referent identity. Traverse only exact source hypernym edges.
    pub fn noun_entailment(&mut self,source:&str,target:&str,context:&str,cancel:&AtomicBool)->Result<Value>{
        let senses=|entry:&Value|entry["senses"].as_array().into_iter().flatten().filter(|r|original_pos(r)==Some("n")).filter_map(|r|r["synset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        let source_ids=senses(&self.lexical(&norm(source),cancel)?);let target_ids=senses(&self.lexical(&norm(target),cancel)?);
        if source_ids.is_empty()||target_ids.is_empty(){return Ok(json!({"allOriginalSensesCovered":false,"contextRankedSenseCovered":false,"originalPaths":[]}));}
        let mut paths=Vec::new();let mut covered=BTreeSet::new();
        for start in &source_ids{
            cancelled(cancel)?;let mut queue=std::collections::VecDeque::from([start.clone()]);let mut parents=BTreeMap::<String,Option<String>>::from([(start.clone(),None)]);
            let found=loop{
                let Some(current)=queue.pop_front()else{break None;};cancelled(cancel)?;
                if target_ids.contains(&current){break Some(current);}
                let original=self.concept(&current,cancel)?;
                if original["partOfSpeech"]!="n"{continue;}
                for field in ["hypernym","instance_hypernym"]{
                    for next in original[field].as_array().into_iter().flatten().filter_map(Value::as_str){
                        if !parents.contains_key(next){parents.insert(next.into(),Some(current.clone()));queue.push_back(next.into());}
                    }
                }
                if (parents.len()as u64).saturating_mul(512)>self.memory/4{return Err("E_RESOURCE: original lexical ancestry traversal".into());}
            };
            if let Some(mut found)=found{let mut path=vec![found.clone()];while let Some(Some(prior))=parents.get(&found){found=prior.clone();path.push(found.clone());}path.reverse();covered.insert(start.clone());paths.push(path);}
        }
        let context_ranked=if covered.len()==source_ids.len(){true}else if covered.is_empty(){false}else{
            let rank=self.lookup(source,Some("NOUN"),context,cancel)?;
            rank["uniqueContextRank"]==true&&rank["senses"][0]["lexicalSense"]["synset"].as_str().is_some_and(|s|covered.contains(s))
        };
        Ok(json!({"allOriginalSensesCovered":covered.len()==source_ids.len(),"contextRankedSenseCovered":context_ranked,"originalPaths":paths,"originalSourceSenseCount":source_ids.len(),"originalTargetSenseCount":target_ids.len(),"originalCoveredSenseCount":covered.len(),"originalSourceRoot":SOURCE_ROOT,"meaningEstablished":false,"externalModel":false}))
    }
    pub fn verify_synonym(&mut self,lemma:&str,member:&str,synset:&str,cancel:&AtomicBool)->Result<bool>{
        let entry=self.lexical(&norm(lemma),cancel)?;let member=norm(member);
        let source_member=entry["senses"].as_array().is_some_and(|rows|rows.iter().any(|r|original_pos(r)==Some("v")&&r["synset"]==synset));
        if !source_member{return Ok(false);}
        let source=self.concept(synset,cancel)?;
        Ok(source["partOfSpeech"]=="v"&&source["members"].as_array().is_some_and(|rows|rows.iter().any(|m|m.as_str().is_some_and(|m|norm(m)==member))))
    }
}
/// The exact largest packed bucket, not a fixed lexical extent or result cap.
pub fn minimum_verification_memory()->Result<u64>{
    let index=manifest()?;Ok(index["buckets"].as_object().ok_or("E_INTEGRITY: lexical bucket index")?.values().map(|row|
        row["decodedBytes"].as_u64().unwrap_or(u64::MAX).saturating_mul(8).saturating_add(row["bytes"].as_u64().unwrap_or(u64::MAX)).saturating_add(512<<10)).max().unwrap_or(0))
}
pub fn lookup(word:&str,pos:Option<&str>,context:&str,memory:u64,cancel:&AtomicBool)->Result<Value>{Bank::new(memory).lookup(word,pos,context,cancel)}
/// Explicit host acquisition from exact original embedded source shards.
/// Callers must reserve a source acquisition grant; ordinary lexical queries
/// never inflate the complete English inventory.
pub fn original_ili_inventory(memory:u64,cancel:&AtomicBool)->Result<Value>{if memory<384<<20{return Err("E_RESOURCE: original ILI source acquisition requires 384 MiB".into());}let parts=packed::PARTS.iter().map(|p|p.to_vec()).collect::<Vec<_>>();crate::interlingual_source_acquisition::english_ili_inventory(manifest()?,&parts,cancel)}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn original_lexical_forms_and_semantic_relations_are_distinct_and_source_pinned(){
        let cancel=AtomicBool::new(false);let mut bank=Bank::new(64<<20);
        let result=bank.lookup("ran",Some("VERB"),"run a computer program",&cancel).unwrap();
        assert_eq!(result["externalModel"],false);assert_eq!(result["generalLanguageQualified"],false);
        assert!(result["senses"].as_array().unwrap().iter().any(|r|r["lexicalSense"]["lemma"]=="run"&&r["originalSynset"]["definition"].is_array()));
        let use_synonym=bank.lookup("utilize",Some("VERB"),"use a tool",&cancel).unwrap();
        let synset=use_synonym["senses"].as_array().unwrap().iter().find(|r|r["originalSynset"]["members"].as_array().unwrap().iter().any(|m|m=="use")).unwrap()["lexicalSense"]["synset"].as_str().unwrap();
        assert!(bank.verify_synonym("utilize","use",synset,&cancel).unwrap());assert!(!bank.verify_synonym("utilize","destroy",synset,&cancel).unwrap());
        assert!(lookup("ran",Some("VERB"),"run",4096,&cancel).unwrap_err().starts_with("E_RESOURCE"));
    }
}

mod taxonomy;

mod concept_graph;
