//! Candidate lexeme reading acquisition and conservative segmentation.
//! Only the original aligned fit observations are counted. The model revision
//! is an integrity pin, not independent authority or Character voice acceptance.
use super::{contains_kanji,supports_kana_reading};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,HashMap};
use std::sync::atomic::{AtomicBool,Ordering};

const SCHEMA:&str="asterion.control.japanese-lexeme-readings/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Alternative{reading:String,count:u64,source_roots:BTreeSet<String>,witness:Value}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub(crate) struct ReadingModel{
    schema:String,language:String,revision:String,
    corpus_documents:Value,entries:BTreeMap<String,Vec<Alternative>>,
    pronunciation_qualified:bool,activation_authorized:bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    parent_revision:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    projected_text_sha256:Option<String>,
}
fn hash(value:&str)->bool{value.len()==64&&value.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c))}
impl ReadingModel{
    pub(super) fn revision(&self)->&str{&self.revision}
    pub(super) fn parent_revision(&self)->Option<&str>{self.parent_revision.as_deref()}
    pub(super) fn require_text(&self,text:&str)->Result<(),String>{
        if self.projected_text_sha256.as_ref().is_some_and(|pin|pin!=&crate::voice::scorer::sha256(text.as_bytes())){
            return Err("E_PRONUNCIATION_EVIDENCE: reading projection belongs to a different utterance".into());
        }
        Ok(())
    }
    fn computed_revision(&self)->Result<String,String>{
        let mut content=serde_json::to_value(self).map_err(|e|e.to_string())?;
        content["revision"]=json!("");
        asterion_store::operative::digest("control-japanese-lexeme-reading-candidate",&content).map_err(|e|e.to_string())
    }
    fn validate(&self)->Result<(),String>{
        if self.schema!=SCHEMA||self.language!="ja"||self.pronunciation_qualified||self.activation_authorized||self.entries.is_empty()||
            !hash(&self.revision)||self.computed_revision()?!=self.revision{return Err("E_PRONUNCIATION_EVIDENCE: exact unaccepted reading candidate required".into());}
        match (&self.parent_revision,&self.projected_text_sha256){
            (None,None)=>{},
            (Some(parent),Some(text))if hash(parent)&&hash(text)&&parent!=&self.revision=>{},
            _=>return Err("E_PRONUNCIATION_EVIDENCE: reading projection identity required".into()),
        }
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
    pub(crate) fn parse(value:&Value)->Result<Self,String>{
        let model:Self=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
        model.validate()?;Ok(model)
    }
    /// Evaluation may only open independently partitioned original source
    /// identities, never a document or work that produced the candidate.
    pub(crate) fn validate_selection_documents(&self,documents:&[Value])->Result<(),String>{
        if self.parent_revision.is_some()||documents.is_empty(){return Err("E_PRONUNCIATION_EVALUATION: full immutable candidate and selection documents required".into());}
        let mut ids=BTreeSet::new();let mut works=BTreeSet::new();let mut hashes=BTreeSet::new();
        for row in self.corpus_documents.as_array().ok_or("E_PRONUNCIATION_EVIDENCE: original fit sources")?{
            ids.insert(row["id"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: source id")?);
            works.insert(row["sourceWork"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: source work")?);
            hashes.insert(row["sourceSha256"].as_str().ok_or("E_PRONUNCIATION_EVIDENCE: source hash")?);
        }
        for row in documents{
            if row["partition"]!="selection"||row["language"]!="ja"||
                !ids.insert(row["id"].as_str().ok_or("E_PRONUNCIATION_EVALUATION: source id")?)||
                !works.insert(row["sourceWork"].as_str().ok_or("E_PRONUNCIATION_EVALUATION: source work")?)||
                !hashes.insert(row["sourceSha256"].as_str().filter(|v|hash(v)).ok_or("E_PRONUNCIATION_EVALUATION: source hash")?){
                return Err("E_PRONUNCIATION_EVALUATION: disjoint Japanese selection identities required".into());
            }
        }
        Ok(())
    }
    /// Exact lexical-label comparison, not acoustic intelligibility. The
    /// immutable candidate is only consulted; no selected label updates it.
    pub(crate) fn evaluate(&self,observations:&[Value],cancel:&AtomicBool)->Result<Value,String>{
        let(mut exact,mut wrong,mut ambiguous,mut unknown)=(0u64,0u64,0u64,0u64);
        let(mut lookup_exact,mut lookup_wrong,mut lookup_ambiguous,mut lookup_unknown)=(0u64,0u64,0u64,0u64);
        for row in observations{
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Japanese reading selection".into());}
            if row["partition"]!="selection"||row["readingAuthority"]!="documented-UniDic-lForm-exact-annotated-base-form"{
                return Err("E_PRONUNCIATION_EVALUATION: independent original reading observation required".into());
            }
            let surface=row["surface"].as_str().ok_or("E_PRONUNCIATION_EVALUATION: surface")?;
            let expected=row["originalLexemeReading"].as_str().ok_or("E_PRONUNCIATION_EVALUATION: original reading")?;
            // The independent corpus provides exact original token spans,
            // not inferred segmentation. Measure exact lexical lookup and
            // raw continuous planning separately instead of conflating them.
            match self.entries.get(surface){
                None=>lookup_unknown+=1,
                Some(alternatives)if alternatives.len()!=1=>lookup_ambiguous+=1,
                Some(alternatives)=>if alternatives[0].reading==expected{lookup_exact+=1;}else{lookup_wrong+=1;},
            }
            match self.resolve(surface){
                Ok(predicted)=>{if predicted==expected{exact+=1;}else{wrong+=1;}},
                Err(error)if error.starts_with("E_PRONUNCIATION_AMBIGUOUS")=>ambiguous+=1,
                Err(error)if error.starts_with("E_PRONUNCIATION_UNACQUIRED")=>unknown+=1,
                Err(error)=>return Err(error),
            }
        }
        let count=observations.len();
        if count==0{return Err("E_PRONUNCIATION_EVALUATION: no independently aligned reading observations".into());}
        Ok(json!({"candidateRevision":self.revision,"observationCount":count,"exactReadingCount":exact,
            "wrongResolvedReadingCount":wrong,"ambiguousRefusals":ambiguous,"unacquiredRefusals":unknown,
            "exactOriginalReadingFraction":exact as f64/count as f64,
            "exactLexemeLookup":{"exactReadingCount":lookup_exact,"wrongResolvedReadingCount":lookup_wrong,
                "ambiguousRefusals":lookup_ambiguous,"unacquiredRefusals":lookup_unknown,
                "exactOriginalReadingFraction":lookup_exact as f64/count as f64},
            "selectionParametersUpdated":false,
            "acousticIntelligibilityQualified":false,"pronunciationQualified":false,"activationAuthorized":false}))
    }
    /// Keep every original alternative for every surface present in this
    /// exact utterance. This is a deterministic evidence projection, not a
    /// second fit, and cannot change ambiguity by dropping alternatives.
    pub(super) fn project(mut self,text:&str)->Result<Self,String>{
        if self.parent_revision.is_some()||text.is_empty()||text.len()>16_384{
            return Err("E_PRONUNCIATION_EVIDENCE: full original candidate and bounded utterance required".into());
        }
        self.entries.retain(|surface,_|text.contains(surface));
        if self.entries.is_empty(){return Err("E_PRONUNCIATION_UNACQUIRED: no original reading evidence in this utterance".into());}
        self.parent_revision=Some(self.revision.clone());
        self.projected_text_sha256=Some(crate::voice::scorer::sha256(text.as_bytes()));
        self.revision=self.computed_revision()?;self.validate()?;
        // The live audio boundary admits at most one MiB, including the
        // text/handle envelope. Never silently omit a relevant alternative.
        if serde_json::to_vec(&self).map_err(|e|e.to_string())?.len()>900_000{
            return Err("E_RESOURCE: this complete reading projection exceeds the live voice request extent".into());
        }
        Ok(self)
    }
    /// Distinct source segmentations only matter to speech when they
    /// produce distinct reading strings. Intern each exact byte suffix as
    /// (byte,next identity), so equivalent partitions collapse without
    /// comparing or copying whole suffix strings and without hash-as-proof.
    pub(super) fn resolve(&self,text:&str)->Result<String,String>{
        #[derive(Clone,Copy)]enum Path{Unavailable,Unique(usize),Ambiguous}
        let mut offsets:Vec<_>=text.char_indices().map(|(i,_)|i).collect();offsets.push(text.len());
        let n=offsets.len()-1;let mut states=vec![Path::Unavailable;n+1];states[n]=Path::Unique(0);
        // Node zero is the empty suffix. Intern keys compare both exact byte
        // and successor identity; a hash collision cannot merge readings.
        let mut nodes=vec![(0u8,0usize)];
        let mut interned=HashMap::<(u8,usize),usize>::new();
        fn offer(current:&mut Path,suffix:Path,reading:Option<&str>,nodes:&mut Vec<(u8,usize)>,interned:&mut HashMap<(u8,usize),usize>)->Result<bool,String>{
            let next=match suffix{
                Path::Unavailable=>return Ok(false),
                Path::Ambiguous=>Path::Ambiguous,
                Path::Unique(mut id)=>if let Some(reading)=reading{
                    for byte in reading.bytes().rev(){
                        let key=(byte,id);
                        if let Some(found)=interned.get(&key){id=*found;continue;}
                        nodes.try_reserve(1).map_err(|_|"E_RESOURCE: native reading path memory")?;
                        interned.try_reserve(1).map_err(|_|"E_RESOURCE: native reading path index memory")?;
                        id=nodes.len();nodes.push(key);interned.insert(key,id);
                    }
                    Path::Unique(id)
                }else{Path::Ambiguous},
            };
            *current=match(*current,next){
                (Path::Unavailable,path)=>path,
                (path,Path::Unavailable)=>path,
                (Path::Unique(a),Path::Unique(b))if a==b=>Path::Unique(a),
                _=>Path::Ambiguous,
            };
            Ok(matches!(current,Path::Ambiguous))
        }
        for i in (0..n).rev(){
            let tail=&text[offsets[i]..];let c=tail.chars().next().unwrap();
            let mut answer=Path::Unavailable;
            if super::is_kana_char(c){
                let mut raw=[0;4];offer(&mut answer,states[i+1],Some(c.encode_utf8(&mut raw)),&mut nodes,&mut interned)?;
            }
            let prefix=c.to_string();
            for (surface,alternatives) in self.entries.range(prefix.clone()..){
                if !surface.starts_with(&prefix){break;}
                if !tail.starts_with(surface){continue;}
                let end=offsets[i]+surface.len();
                let Ok(j)=offsets.binary_search(&end)else{continue;};
                if offer(&mut answer,states[j],(alternatives.len()==1).then(||alternatives[0].reading.as_str()),&mut nodes,&mut interned)?{break;}
            }
            states[i]=answer;
        }
        let mut id=match states[0]{
            Path::Unavailable=>return Err("E_PRONUNCIATION_UNACQUIRED: missing exact Japanese lexeme reading".into()),
            Path::Ambiguous=>return Err("E_PRONUNCIATION_AMBIGUOUS: multiple admitted Japanese readings".into()),
            Path::Unique(id)=>id,
        };
        let mut result=Vec::new();
        while id!=0{let(byte,next)=nodes[id];result.try_reserve(1).map_err(|_|"E_RESOURCE: native reading output memory")?;result.push(byte);id=next;}
        String::from_utf8(result).map_err(|_|"E_INTERNAL: invalid native reading bytes".into())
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
        pronunciation_qualified:false,activation_authorized:false,parent_revision:None,projected_text_sha256:None};
    model.revision=model.computed_revision()?;model.validate()?;
    serde_json::to_value(model).map_err(|e|e.to_string())
}
