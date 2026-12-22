//! Candidate lexeme reading acquisition and conservative segmentation.
//! Only the original aligned fit observations are counted. The model revision
//! is an integrity pin, not independent authority or Character voice acceptance.
use super::{contains_kanji,supports_kana_reading};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const SCHEMA:&str="asterion.control.japanese-lexeme-readings/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Alternative{reading:String,count:u64,source_roots:BTreeSet<String>,witness:Value}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub(super) struct ReadingModel{
    schema:String,language:String,revision:String,
    corpus_documents:Value,entries:BTreeMap<String,Vec<Alternative>>,
    pronunciation_qualified:bool,activation_authorized:bool,
}
fn hash(value:&str)->bool{value.len()==64&&value.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c))}
impl ReadingModel{
    pub(super) fn revision(&self)->&str{&self.revision}
    fn computed_revision(&self)->Result<String,String>{
        let mut content=serde_json::to_value(self).map_err(|e|e.to_string())?;
        content["revision"]=json!("");
        asterion_store::operative::digest("control-japanese-lexeme-reading-candidate",&content).map_err(|e|e.to_string())
    }
    fn validate(&self)->Result<(),String>{
        if self.schema!=SCHEMA||self.language!="ja"||self.pronunciation_qualified||self.activation_authorized||self.entries.is_empty()||
            !hash(&self.revision)||self.computed_revision()?!=self.revision{return Err("E_PRONUNCIATION_EVIDENCE: exact unaccepted reading candidate required".into());}
        let mut sources=BTreeSet::new();
        for row in self.corpus_documents.as_array().ok_or("E_PRONUNCIATION_EVIDENCE: original corpus receipts required")?{
            let source=row["sourceSha256"].as_str().filter(|v|hash(v)).ok_or("E_PRONUNCIATION_EVIDENCE: source digest")?;
            if row["partition"]!="fit"||!sources.insert(source){return Err("E_PRONUNCIATION_EVIDENCE: distinct fit sources required".into());}
        }
        for (surface,alternatives) in &self.entries{
            if !contains_kanji(surface)||surface.is_empty()||alternatives.is_empty(){return Err("E_PRONUNCIATION_EVIDENCE: original base-form entry required".into());}
            let mut seen=BTreeSet::new();
            for alternative in alternatives{
                let witness=&alternative.witness;
                if !supports_kana_reading(&alternative.reading)||!seen.insert(alternative.reading.as_str())||alternative.count==0||alternative.source_roots.is_empty()||
                    witness["surface"]!=surface.as_str()||witness["lemma"]!=surface.as_str()||witness["originalLexemeReading"]!=alternative.reading.as_str()||
                    witness["partition"]!="fit"||witness["readingAuthority"]!="documented-UniDic-lForm-exact-annotated-base-form"||
                    !witness["sourceDocumentSha256"].as_str().is_some_and(|v|sources.contains(v))||
                    witness["sourceByteSpan"].as_array().is_none_or(|v|v.len()!=2||v[0].as_u64().zip(v[1].as_u64()).is_none_or(|(a,b)|b<=a)){
                    return Err("E_PRONUNCIATION_EVIDENCE: retained source reading witness required".into());
                }
            }
        }
        Ok(())
    }
    pub(super) fn parse(value:&Value)->Result<Self,String>{
        let model:Self=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
        model.validate()?;Ok(model)
    }
    /// Exact lexical lookup plus a bounded unique covering path. No longest
    /// spelling heuristic can silently choose between two plausible readings.
    /// Kana may pass through as observed; an unknown kanji must remain refused.
    pub(super) fn resolve(&self,text:&str)->Result<String,String>{
        let mut offsets:Vec<_>=text.char_indices().map(|(i,_)|i).collect();offsets.push(text.len());
        let n=offsets.len()-1;let mut ways=vec![0u8;n+1];let mut next:Vec<Option<(usize,String)>>=vec![None;n];ways[n]=1;
        for i in (0..n).rev(){
            let tail=&text[offsets[i]..];let c=tail.chars().next().unwrap();
            let mut add=|j:usize,reading:Option<String>|{
                if ways[j]==0{return false;}
                let count=if reading.is_none()||ways[j]>1{2}else{1};
                if ways[i]==0&&count==1{next[i]=reading.map(|r|(j,r));}else{next[i]=None;}
                ways[i]=ways[i].saturating_add(count).min(2);ways[i]>1
            };
            if super::is_kana_char(c){add(i+1,Some(c.to_string()));}
            let prefix=c.to_string();
            for (surface,alternatives) in self.entries.range(prefix.clone()..){
                if !surface.starts_with(&prefix){break;}
                if !tail.starts_with(surface){continue;}
                let end=offsets[i]+surface.len();
                let Ok(j)=offsets.binary_search(&end)else{continue;};
                if add(j,(alternatives.len()==1).then(||alternatives[0].reading.clone())){break;}
            }
        }
        if ways[0]==0{return Err("E_PRONUNCIATION_UNACQUIRED: missing exact Japanese lexeme reading".into());}
        if ways[0]>1{return Err("E_PRONUNCIATION_AMBIGUOUS: multiple admitted Japanese reading paths".into());}
        let mut result=String::new();let mut i=0;
        while i<n{let(j,reading)=next[i].as_ref().ok_or("E_INTERNAL: reading path lost")?;result.push_str(reading);i=*j;}
        Ok(result)
    }
}

pub(super) fn acquire(observations:Vec<Value>,receipts:Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut groups:BTreeMap<String,BTreeMap<String,Alternative>>=BTreeMap::new();let mut identities=BTreeSet::new();
    for row in observations{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Japanese reading acquisition".into());}
        let id=row["id"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: original token identity")?;
        if !identities.insert(id.to_owned()){return Err("E_PRONUNCIATION_EVIDENCE: duplicate original token identity".into());}
        let surface=row["surface"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: surface")?.to_owned();
        let reading=row["originalLexemeReading"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: lexeme reading")?.to_owned();
        let roots:Vec<String>=serde_json::from_value(row["sourceRoots"].clone()).map_err(|e|e.to_string())?;
        let entry=groups.entry(surface).or_default().entry(reading.clone()).or_insert_with(||Alternative{
            reading,count:0,source_roots:BTreeSet::new(),witness:row});
        entry.count=entry.count.checked_add(1).ok_or("E_PRONUNCIATION_EVIDENCE: observation count overflow")?;
        entry.source_roots.extend(roots);
    }
    let entries=groups.into_iter().map(|(surface,group)|(surface,group.into_values().collect())).collect();
    let mut model=ReadingModel{schema:SCHEMA.into(),language:"ja".into(),revision:String::new(),corpus_documents:receipts,entries,
        pronunciation_qualified:false,activation_authorized:false};
    model.revision=model.computed_revision()?;model.validate()?;
    serde_json::to_value(model).map_err(|e|e.to_string())
}
