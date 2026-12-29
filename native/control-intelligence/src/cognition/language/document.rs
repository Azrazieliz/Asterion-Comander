//! Source-attributed ordinary text acquisition through the existing inverse chart.
//! Documents are not instructions. An interpreted assertion remains conditional
//! evidence; no parser result authorizes a tool or establishes an observed fact.
use super::{bootstrap_model,cancelled,digest,parse,read_model,text};
use crate::cognition::semantic::{Atom,Epistemic,Fact,Interval,ReasonState,Rule};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

#[path="document/question.rs"] pub(super) mod question;
#[path="document/focus.rs"] mod focus;
/// Exact relevant original passages for ordinary source questions whose
/// semantic proof is still incomplete. Retrieval never promotes a claim to
/// current truth or treats unread text as evidence of absence.
pub(super) fn focused_excerpts(source:&str,question:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let all=split(source);let Some((_,scope))=focus::choose(source,&all,question,memory,cancel)?else{return Ok(None);};
    let mut passages=Vec::new();let mut deferred=Vec::new();let mut used=0u64;for witness in scope["sourceRetrievalWitnesses"].as_array().into_iter().flatten(){
        cancelled(cancel)?;
        let Some(i)=witness["originalSpanIndex"].as_u64().map(|x|x as usize)else{continue;};let Some(&(a,b))=all.get(i)else{continue;};
        let raw=&source[a..b];let passage=json!({"exactOriginalByteSpan":[a,b],"exactOriginalText":raw,"originalSpanSha256":asterion_store::persistence::hash(raw.as_bytes()),"retrievalWitness":witness});let bytes=crate::cognition::workspace::json_wire_extent(&passage).saturating_mul(4);if used.saturating_add(bytes)>memory/16{deferred.push(json!({"originalSpanIndex":i,"exactOriginalByteSpan":[a,b],"minimumAdditionalWorkingBytes":bytes,"reason":"current-source-retrieval-memory-grant"}));continue;}used=used.saturating_add(bytes);passages.push(passage);
    }
    if passages.is_empty(){return Ok(None);}Ok(Some(json!({"focusedScope":scope,"actualOriginalPassages":passages,"actualRelevantOriginalPassagesDeferred":deferred,"underlyingSourceMeaningProofEstablished":false,"externalEffectsAuthorized":false})))
}


const SCHEMA:&str="asterion.control.language.document/1";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Document {
    schema:String, source_root:String, source_revision:String, source_sha256:String,
    source_text:String, language:Value, model:Value,
    spans:Vec<(usize,usize)>, cursor:usize, pending:Option<Value>, records:Vec<Value>,
    facts:Vec<Fact>, rules:Vec<Rule>, work:u64,
    #[serde(default,skip_serializing_if="Value::is_null")] focused_original_scope:Value,
    #[serde(default,skip_serializing_if="std::collections::BTreeMap::is_empty")] prepared_structural_spans:std::collections::BTreeMap<String,Value>,
}
fn encode(s:&Document)->Result<Value,String>{serde_json::to_value(s).map_err(|e|e.to_string())}
fn seal(s:&Document)->Result<Value,String>{
    let state=encode(s)?;
    Ok(json!({"schema":SCHEMA,"digest":digest("control-document-checkpoint",&state)?,"state":state}))
}
fn split(source:&str)->Vec<(usize,usize)>{
    // Segmentation is not semantic interpretation. Preserve exact byte spans
    // including punctuation; decimal points and internal punctuation are not
    // unconditional boundaries. Unrecognized spans remain visible.
    let mut spans=Vec::new();let mut start=0;
    let mut chars=source.char_indices().peekable();
    while let Some((i,c))=chars.next(){
        let boundary=c=='\n'||(matches!(c,'.'|'?'|'!')&&chars.peek().map_or(true,|(_,n)|n.is_whitespace()));
        if boundary {
            let end=i+c.len_utf8();
            push_span(source,start,end,&mut spans);
            start=end;
        }
    }
    push_span(source,start,source.len(),&mut spans);spans
}
fn push_span(source:&str,start:usize,end:usize,spans:&mut Vec<(usize,usize)>){
    let raw=&source[start..end];let trimmed=raw.trim();
    if !trimmed.is_empty(){
        let a=start+raw.len()-raw.trim_start().len();
        spans.push((a,a+trimmed.len()));
    }
}
fn load(q:&Value,cancel:&AtomicBool)->Result<Document,String>{
    if let Some(cp)=q.get("checkpoint"){
        if cp["schema"]!=SCHEMA||cp["digest"]!=digest("control-document-checkpoint",&cp["state"])?{
            return Err("E_DOCUMENT_CHECKPOINT: invalid content pin".into());
        }
        let s:Document=Document::deserialize(&cp["state"]).map_err(|e|e.to_string())?;
        let full=split(&s.source_text);
        let scope_valid=if s.focused_original_scope.is_null(){s.spans==full}else{
            let f=&s.focused_original_scope;
            f["schema"]=="asterion.control.focused-original-document-reading/1"&&f["originalDocumentSha256"]==s.source_sha256&&f["originalSourceSpanCount"]==json!(full.len())&&f["originalDocumentCoverageComplete"]==false&&f["unreadSegmentsNotEvidenceOfAbsence"]==true&&f["externalEffectsAuthorized"]==false&&
            f["selectedSourceSpanIndices"].as_array().and_then(|a|a.iter().map(|i|full.get(i.as_u64()? as usize).copied()).collect::<Option<Vec<_>>>()).is_some_and(|spans|spans==s.spans&&spans.windows(2).all(|p|p[0]<p[1]))&&f["selectedExactOriginalSpans"]==json!(s.spans)
        };
        if s.schema!=SCHEMA||s.cursor>s.spans.len()||s.records.len()!=s.cursor||!scope_valid||!prepared_scope_valid(&s)?||s.source_sha256!=asterion_store::persistence::hash(s.source_text.as_bytes()){
            return Err("E_DOCUMENT_CHECKPOINT: invalid retained source or cursor".into());
        }
        // Every original input is immutable, even if a direct native caller
        // supplies it alongside a retained authenticated host checkpoint.
        for (field,expected) in [
            ("sourceRoot",json!(s.source_root)),("sourceRevision",json!(s.source_revision)),
            ("sourceSha256",json!(s.source_sha256)),("sourceText",json!(s.source_text)),
            ("language",s.language.clone()),("model",s.model.clone())]{
            if q.get(field).is_some_and(|v|v!=&expected){return Err("E_DOCUMENT_CHECKPOINT: input changed".into());}
        }
        return Ok(s);
    }
    let source_root=text(q,"sourceRoot")?.to_owned();
    let source_revision=text(q,"sourceRevision")?.to_owned();
    let source_text=text(q,"sourceText")?.to_owned();
    let source_sha256=asterion_store::persistence::hash(source_text.as_bytes());
    if q["sourceSha256"]!=source_sha256{return Err("E_DOCUMENT_SOURCE: original SHA-256 mismatch".into());}
    let model=match q.get("model"){Some(v)=>v.clone(),None=>bootstrap_model(cancel)?};
    read_model(&json!({"model":model}))?;
    let all=split(&source_text);if all.is_empty(){return Err("E_DOCUMENT_SOURCE: no nonempty source spans".into());}
    let selected=if let Some(question)=q["focusQuestion"].as_str(){focus::choose_multilingual(&source_text,&all,question,q["focusQuestionLanguage"].as_str().unwrap_or("en"),q["language"].as_str().unwrap_or("en"),q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel,q.get("focusRequestPlan"))?}else{None};
    let (spans,focused_original_scope)=selected.unwrap_or((all,Value::Null));
    Ok(Document{schema:SCHEMA.into(),source_root,source_revision,source_sha256,source_text,
        language:q["language"].clone(),model,spans,cursor:0,pending:None,
        records:vec![],facts:vec![],rules:vec![],work:0,focused_original_scope,prepared_structural_spans:std::collections::BTreeMap::new()})
}
fn typed<T:serde::de::DeserializeOwned>(v:&Value)->Result<T,String>{
    T::deserialize(v).map_err(|e|format!("E_DOCUMENT_MEANING: {e}"))
}
fn claims(meaning:&Value,roots:&[String],span_id:&str)->Result<(Vec<Fact>,Vec<Rule>),String>{
    let mut facts=Vec::new();let mut rules=Vec::new();
    match meaning["act"].as_str(){
        Some("assert")=>{
            for (i,atom) in typed::<Vec<Atom>>(&meaning["atoms"])?.into_iter().enumerate(){
                atom.validate(true)?;
                facts.push(Fact{id:format!("{span_id}:fact:{i}"),atom,epistemic:Epistemic::Hypothesis,
                    sources:roots.to_vec(),valid:Interval::default()});
            }
        },
        Some("rule")=>rules.push(Rule{id:format!("{span_id}:rule"),premises:typed(&meaning["premises"])?,
            conclusion:typed(&meaning["conclusion"])?,sources:roots.to_vec(),epistemic:Epistemic::Hypothesis}),
        _=>{},
    }
    // Same production validation as the native reasoner, including variable binding.
    ReasonState::new(facts.clone(),rules.clone())?;
    Ok((facts,rules))
}
// A chart may settle before the shared structural reader can load under a
// cold/limited memory reservation. Preserve its exact terminal receipt and
// source span instead of recording a no-reading conclusion or re-running it.
const STRUCTURAL_PENDING:&str="asterion.control.document.awaiting-structural-memory/1";
fn structural_memory_needed(detail:&str)->Option<u64>{
    if !detail.starts_with("E_RESOURCE:"){return None;}detail.split_whitespace().collect::<Vec<_>>().windows(3).find_map(|w|if matches!(w[0],"needs"|"requires")&&w[2].trim_end_matches(['.',','])=="bytes"{w[1].parse().ok()}else{None})
}
// The exact original source, model and already decoded records do not
// change inside a renewable document quantum. Count their serialized
// extent once, then charge only appended records/facts/rules and the
// replaced child checkpoint. The estimate is conservative (array commas
// and scalar cursor growth are included), with no full-document byte
// allocation or repeated reserialization per acquired span.
fn original_span_identity(s:&Document,a:usize,b:usize)->Result<String,String>{digest("control-document-span",&json!({"sourceRoot":s.source_root,"revision":s.source_revision,"sha256":s.source_sha256,"start":a,"end":b}))}
fn prepared_scope_valid(s:&Document)->Result<bool,String>{
 let mut ids=std::collections::BTreeMap::new();for &(a,b)in s.spans.iter().skip(s.cursor){ids.insert(original_span_identity(s,a,b)?,(a,b));}
 for(id,row)in &s.prepared_structural_spans{let Some((a,b))=ids.get(id).copied()else{return Ok(false);};if row["originalSpanId"]!=id.as_str()||row["actualOriginalByteSpan"]!=json!([a,b])||row["sourceSha256"]!=s.source_sha256||row["actualOriginalSpanSha256"]!=asterion_store::persistence::hash(s.source_text[a..b].as_bytes())||row["actualSourceScopedNativeReadCompleted"]!=true{return Ok(false);}}Ok(true)
}
// Independent selected original clauses have no order-dependent semantic
// inputs in the focused reader. Prepare several under separately reserved
// memory, then admit them in exact source order; completed work is retained
// across grants, while resource-deferred clauses retry with the full grant.
fn prepare_independent_spans(s:&mut Document,remaining:u64,available:u64,retained:&BTreeMap<&str,&Value>,cancel:&AtomicBool)->Result<u64,String>{
 if s.pending.is_some()||!s.focused_original_scope.is_object(){return Ok(0);}
 let selected=s.language.as_str().filter(|v|matches!(*v,"fr"|"de"|"ja"));let structure=if let Some(language)=selected{control_language_structure::multilingual_pack::required_memory(language)?.unwrap_or(128<<20)}else{control_language_structure::embedded::required_memory()};let minimum=structure.max(control_language_structure::lexical_knowledge::minimum_verification_memory()?.saturating_mul(2)).max(128<<20);
 let cpu=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1);
 let workers=cpu.min((available.saturating_mul(3)/4/minimum)as usize).min(remaining as usize);
 if workers<2{return Ok(0);}
 let mut jobs=vec![];
 for &(a,b)in s.spans.iter().skip(s.cursor){if jobs.len()>=workers{break;}if s.source_text[a..b].split_whitespace().count()<=9&&s.source_text[a..b].chars().count()<=64{break;}
  let id=original_span_identity(s,a,b)?;if s.prepared_structural_spans.contains_key(&id)||retained.contains_key(id.as_str()){continue;}jobs.push((a,b,id));
 }
 if jobs.len()<2{return Ok(0);}
 let per=available.saturating_mul(3)/4/jobs.len()as u64;
 let completed=std::thread::scope(|scope|{let source=&s.source_text;let root=&s.source_root;let model=&s.model;let language=s.language.as_str();
  let tasks=jobs.iter().map(|(a,b,id)|{let (a,b,id)=(*a,*b,id.clone());scope.spawn(move||{let _syntax_scope=control_language_structure::joint_structure::request_scope();let reading=crate::cognition::workspace::document_open_reading_in_language(&source[a..b],root,model,None,false,language,per,cancel);(a,b,id,reading)})}).collect::<Vec<_>>();
  tasks.into_iter().map(|task|task.join().map_err(|_|"E_INTERNAL: independent native document clause reader failed".to_owned())).collect::<Result<Vec<_>,String>>()
 })?;
 let mut count=0u64;for(a,b,id,reading)in completed{match reading{Ok(v)=>{let row=json!({"originalSpanId":id,"actualOriginalByteSpan":[a,b],"sourceSha256":s.source_sha256,"actualOriginalSpanSha256":asterion_store::persistence::hash(s.source_text[a..b].as_bytes()),"actualSourceScopedNativeReadCompleted":true,"reading":v,"actualIndependentParallelSourceRead":true});s.prepared_structural_spans.insert(id,row);count+=1;},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{} }}
 Ok(count)
}
struct DocumentExtent{raw:u64,records:usize,facts:usize,rules:usize,pending:u64,prepared:u64}
impl DocumentExtent{
 fn count<T:Serialize>(v:&T)->Result<u64,String>{crate::cognition::workspace::serialized_extent(v)}
 fn new(s:&Document)->Result<Self,String>{Ok(Self{raw:Self::count(s)?.saturating_add(256),records:s.records.len(),facts:s.facts.len(),rules:s.rules.len(),pending:Self::count(&s.pending)?,prepared:Self::count(&s.prepared_structural_spans)?})}
 fn retained(&self)->u64{self.raw.saturating_mul(4)}
 fn refresh(&mut self,s:&Document)->Result<u64,String>{
  if self.records>s.records.len()||self.facts>s.facts.len()||self.rules>s.rules.len(){return Err("E_INTEGRITY: original document extent append invariant".into());}
  for v in &s.records[self.records..]{self.raw=self.raw.saturating_add(crate::cognition::workspace::json_wire_extent(v).saturating_add(1));}
  for v in &s.facts[self.facts..]{self.raw=self.raw.saturating_add(Self::count(v)?.saturating_add(1));}
  for v in &s.rules[self.rules..]{self.raw=self.raw.saturating_add(Self::count(v)?.saturating_add(1));}
  let pending=Self::count(&s.pending)?;self.raw=self.raw.saturating_sub(self.pending).saturating_add(pending);self.pending=pending;let prepared=Self::count(&s.prepared_structural_spans)?;self.raw=self.raw.saturating_sub(self.prepared).saturating_add(prepared);self.prepared=prepared;
  self.records=s.records.len();self.facts=s.facts.len();self.rules=s.rules.len();Ok(self.retained())
 }
}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{acquire_retained(q,&[],cancel)}
pub(super) fn acquire_retained(q:&Value,retained_spans:&[Value],cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;
    // One source-document acquisition has a shared immutable native syntax scope.
    // Worker threads open the same kind of local scope independently; unused
    // diagnostics must not eagerly expand every competing dependency graph.
    let _syntax_scope=control_language_structure::joint_structure::request_scope();
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let work=q["grant"]["work"].as_u64().unwrap_or(100000);
    let mut s=load(q,cancel)?;
    let mut retained_index=BTreeMap::new();for row in retained_spans{if let Some(id)=row["record"]["id"].as_str(){retained_index.entry(id).or_insert(row);}}
    let mut extent=DocumentExtent::new(&s)?;
    let mut retained=extent.retained();
    let mut blocker=Value::Null;let mut boundary=Value::Null;let mut advanced=false;let mut used=0u64;
    // Process as many exact spans as the physical quantum permits. Earlier
    // versions marshalled the entire retained document after every sentence.
    // Work, cancellation and memory still apply to every child chart.
    while s.cursor<s.spans.len(){
        cancelled(cancel)?;
        let remaining=work.saturating_sub(used);
        if retained>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)});break;}
        else if remaining==0{blocker=json!({"kind":"work-grant"});break;}
        else{
            let (a,b)=s.spans[s.cursor];
            let span_id=digest("control-document-span",&json!({"sourceRoot":s.source_root,"revision":s.source_revision,
                "sha256":s.source_sha256,"start":a,"end":b}))?;
            // Only the internal reviewed-workspace call supplies retained
            // source readings already revalidated against live conditional
            // knowledge and the exact native parser identity. Standalone
            // document acquisition does not accept a cache from its caller.
            if s.pending.is_none(){if let Some(row)=retained_index.get(span_id.as_str()).copied().filter(|r|r["record"]["byteStart"]==a&&r["record"]["byteEnd"]==b){
                let mut record=row["record"].clone();let facts:Vec<Fact>=typed(&row["facts"])?;let rules:Vec<Rule>=typed(&row["rules"])?;
                if matches!(record["state"].as_str(),Some("understood"|"source-attributed-partial"))&&record["sourceRoot"]==s.source_root&&record["sourceRevision"]==s.source_revision&&record["sourceSha256"]==s.source_sha256&&facts.iter().all(|f|f.epistemic==Epistemic::Hypothesis&&f.sources.contains(&s.source_root))&&rules.iter().all(|r|r.epistemic==Epistemic::Hypothesis&&r.sources.contains(&s.source_root))&&(!facts.is_empty()||!rules.is_empty()){
                    record["actualExactRetainedSemanticReadingReused"]=json!(true);record["newIndependentSourceObservation"]=json!(false);s.prepared_structural_spans.remove(&span_id);s.records.push(record);s.facts.extend(facts);s.rules.extend(rules);s.cursor+=1;s.work=s.work.saturating_add(1);used=used.saturating_add(1);advanced=true;retained=extent.refresh(&s)?;continue;
                }
            }}
            // Interactive source questions use the existing general learned
            // structural reader first on longer relevant passages. The full
            // document acquisition route remains exhaustive. Unresolved
            // focused passages stay original, available for exact retrieval
            // or a subsequent full reading; they are never treated as false.
            if s.focused_original_scope.is_object()&&s.pending.is_none()&&(s.source_text[a..b].split_whitespace().count()>9||s.source_text[a..b].chars().count()>64){
                if !s.prepared_structural_spans.contains_key(&span_id){
                    let charged=prepare_independent_spans(&mut s,remaining,memory.saturating_sub(retained),&retained_index,cancel)?;
                    if charged>0{used=used.saturating_add(charged);s.work=s.work.saturating_add(charged);advanced=true;retained=extent.refresh(&s)?;}
                    if retained>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)});break;}
                    if used>=work&&!s.prepared_structural_spans.contains_key(&span_id){blocker=json!({"kind":"work-grant"});break;}
                }
                let prepared=s.prepared_structural_spans.remove(&span_id);let already_charged=prepared.is_some();
                let reading=if let Some(row)=prepared{Ok(serde_json::from_value::<Option<Value>>(row["reading"].clone()).map_err(|e|e.to_string())?)}else{crate::cognition::workspace::document_open_reading_in_language(&s.source_text[a..b],&s.source_root,&s.model,None,false,s.language.as_str(),memory.saturating_sub(retained),cancel)};
                match reading{
                    Ok(reading)=>{
                        let mut record=json!({"id":span_id,"byteStart":a,"byteEnd":b,"state":"unresolved-focused-original-structure","sourceRoot":s.source_root,"sourceRevision":s.source_revision,"sourceSha256":s.source_sha256,"originalExactSpanRetained":true,"fullInverseChartDeferredForFocusedReading":true});
                        if let Some(reading)=reading{let(facts,rules)=claims(&reading["meaning"],&[s.source_root.clone()],&span_id)?;
                            if !facts.is_empty()||!rules.is_empty(){record["state"]=json!(if reading["sourceRoleEvidence"]["allClaimsAreSourceAttributedScopeOnly"]==true{"source-attributed-partial"}else{"understood"});record["sharedStructuralReading"]=reading;record["factIds"]=json!(facts.iter().map(|f|&f.id).collect::<Vec<_>>());record["ruleIds"]=json!(rules.iter().map(|r|&r.id).collect::<Vec<_>>());s.facts.extend(facts);s.rules.extend(rules);}
                        }
                        if already_charged{record["actualIndependentParallelSourceRead"]=json!(true);}s.records.push(record);s.cursor+=1;if !already_charged{s.work=s.work.saturating_add(1);used=used.saturating_add(1);}advanced=true;retained=extent.refresh(&s)?;continue;
                    },
                    Err(error)if structural_memory_needed(&error).is_some()=>{blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(structural_memory_needed(&error).unwrap()),"scope":"focused original document shared structural reader","detail":error,"originalSpanId":span_id});break;},
                    Err(error)if error.starts_with("E_CANCELLED")=>return Err(error),
                    Err(_)=>{} // original inverse chart remains fallback if the structural reader errors
                }
            }
            let mut input=json!({"model":s.model,"text":&s.source_text[a..b],
                "grant":{"work":remaining,"memoryBytes":memory-retained}});
            if !s.language.is_null(){input["language"]=s.language.clone();}
            let retained_structural=s.pending.as_ref().filter(|p|p["schema"]==STRUCTURAL_PENDING);
            if let Some(p)=retained_structural{if p["originalSpanId"]!=span_id||p["chartResult"]["state"]=="suspended"||!p["chartResult"].is_object(){return Err("E_DOCUMENT_CHECKPOINT: wrong deferred original span".into());}}
            else if let Some(p)=&s.pending{input["checkpoint"]=p.clone();}
            let resumed_structural=retained_structural.is_some();
            let result=if let Some(p)=retained_structural{p["chartResult"].clone()}else{parse(&input,cancel)?};
            let chart_work=if resumed_structural{0}else{result["progress"]["grantWork"].as_u64().ok_or("E_DOCUMENT: missing interpretation receipt")?};
            if chart_work>remaining{return Err("E_DOCUMENT: interpretation grant exceeded".into());}
            let charged=if resumed_structural||result["state"]=="suspended"{chart_work}else{chart_work.max(1)};
            used=used.checked_add(charged).ok_or("E_DOCUMENT: quantum work overflow")?;
            s.work=s.work.checked_add(charged).ok_or("E_DOCUMENT: work overflow")?;
            if result["state"]=="suspended"{
                boundary=result["policyBoundary"].clone();
                blocker=json!({"kind":result["suspension"],"policyBoundary":boundary,
                    "detail":result["verificationDiagnostic"]});
                if let Some(needed)=result["progress"]["residentEstimateBytes"].as_u64().filter(|_|result["suspension"]=="memory"){
                    blocker["minimumMemoryBytes"]=json!(retained.saturating_add(needed).saturating_add(1));
                }
                let cp=result["checkpoint"].clone();
                advanced|=chart_work>0&&s.pending.as_ref()!=Some(&cp);
                s.pending=Some(cp);
                retained=extent.refresh(&s)?;
                break;
            }else{
                let mut record=json!({"id":span_id,"byteStart":a,"byteEnd":b,"state":result["state"],
                    "interpretations":result["interpretations"],"sourceRoot":s.source_root,
                    "sourceRevision":s.source_revision,"sourceSha256":s.source_sha256});
                if result["state"]=="understood"&&result["completeSearch"]==true{
                    let interpretation=&result["interpretations"][0];
                    let meaning=&interpretation["meaning"];
                    // Only exact, independently replayed chart readings of
                    // the original span can contribute source claims. This is
                    // not the conversational interpreter: source commands,
                    // corrections and questions cannot dispatch anything.
                    let accepted=interpretation["surfaceReplayed"]==true&&
                        meaning.as_object().is_some_and(|object|match meaning["act"].as_str(){
                            Some("assert")=>object.keys().all(|k|matches!(k.as_str(),"act"|"atoms")),
                            Some("rule")=>object.keys().all(|k|matches!(k.as_str(),"act"|"premises"|"conclusion")),
                            _=>false,
                        });
                    if accepted{
                        let mut roots=BTreeSet::from([s.source_root.clone()]);
                        if let Some(items)=interpretation["evidence"].as_array(){
                            roots.extend(items.iter().filter_map(Value::as_str).map(str::to_owned));
                        }
                        let roots=roots.into_iter().collect::<Vec<_>>();
                        match claims(meaning,&roots,&span_id){
                            Ok((facts,rules)) if !facts.is_empty()||!rules.is_empty()=>{
                                record["factIds"]=json!(facts.iter().map(|f|&f.id).collect::<Vec<_>>());
                                record["ruleIds"]=json!(rules.iter().map(|r|&r.id).collect::<Vec<_>>());
                                s.facts.extend(facts);s.rules.extend(rules);
                            },
                            Ok(_)=>record["state"]=json!("unresolved-empty-claim"),
                            Err(e)=>{record["state"]=json!("unresolved-meaning");record["diagnostic"]=json!(e);}
                        }
                    }else{
                        record["state"]=json!("interpreted-nonclaim-or-unresolved-scope");
                    }
                }
                // The old exact grammar must not be a permanent ceiling
                // for original document comprehension. Reuse the shared
                // open structural interpreter, but retain claims as
                // hypotheses with the original document/source span roots.
                if record["state"]!="understood"{
                    match crate::cognition::workspace::document_open_reading_in_language(&s.source_text[a..b],&s.source_root,&s.model,None,false,s.language.as_str(),memory.saturating_sub(retained),cancel){
                        Ok(Some(reading))=>{
                            let (facts,rules)=claims(&reading["meaning"],&[s.source_root.clone()],&span_id)?;
                            if !facts.is_empty()||!rules.is_empty(){record["state"]=json!(if reading["sourceRoleEvidence"]["allClaimsAreSourceAttributedScopeOnly"]==true{"source-attributed-partial"}else{"understood"});record["sharedStructuralReading"]=reading;record["factIds"]=json!(facts.iter().map(|f|&f.id).collect::<Vec<_>>());record["ruleIds"]=json!(rules.iter().map(|r|&r.id).collect::<Vec<_>>());s.facts.extend(facts);s.rules.extend(rules);}
                        },
                        Ok(None)=>{},
                        Err(error)if structural_memory_needed(&error).is_some()=>{
                            let minimum=structural_memory_needed(&error).unwrap();let next=json!({"schema":STRUCTURAL_PENDING,"originalSpanId":span_id,"chartResult":result});advanced|=s.pending.as_ref()!=Some(&next);s.pending=Some(next);retained=extent.refresh(&s)?;blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(minimum),"scope":"shared original document structural reader","detail":error,"originalSpanId":span_id,"chartReceiptRetained":true});break;
                        },
                        Err(error)=>return Err(error),
                    }
                }
                if resumed_structural{used=used.checked_add(1).ok_or("E_DOCUMENT: structural work overflow")?;s.work=s.work.checked_add(1).ok_or("E_DOCUMENT: work overflow")?;}
                s.records.push(record);s.cursor+=1;s.pending=None;advanced=true;
                retained=extent.refresh(&s)?;
            }
        }
    }
    finish(&s,advanced,used,blocker,boundary,retained)
}
fn finish(s:&Document,advanced:bool,used:u64,blocker:Value,boundary:Value,retained:u64)->Result<Value,String>{
    let complete=s.cursor==s.spans.len();
    let unresolved=s.records.iter().filter(|r|r["state"]!="understood").count();
    // Export typed evidence for the existing semantic computation, not a
    // competing knowledge store. No implicit promotion into live Chat memory.
    let knowledge=if complete{
        Some(ReasonState::new(s.facts.clone(),s.rules.clone())?)
    }else{None};
    let mut source_roots=BTreeSet::from([s.source_root.clone()]);
    source_roots.extend(s.facts.iter().flat_map(|f|f.sources.iter().cloned()));
    source_roots.extend(s.rules.iter().flat_map(|r|r.sources.iter().cloned()));
    Ok(json!({"state":if complete{"completed"}else{"suspended"},"complete":complete,
        "objectiveComplete":false,"checkpoint":seal(&s)?,"sourceRoot":s.source_root,
        "sourceRevision":s.source_revision,"sourceSha256":s.source_sha256,"modelRevision":s.model["revision"],
        "sourceRoots":source_roots,"records":if complete{json!(s.records)}else{Value::Null},
        "facts":if complete{json!(s.facts)}else{Value::Null},"rules":if complete{json!(s.rules)}else{Value::Null},
        "knowledge":knowledge,"policyBoundary":boundary,"blocker":blocker,
        "progress":{"segmentsCompleted":s.cursor,"segmentsTotal":s.spans.len(),"unresolvedSegments":unresolved,
            "workThisGrant":used,"workTotal":s.work,"zeroProgress":!advanced&&!complete,"retainedEstimateBytes":retained},
        "assertionAuthority":"source-attributed conditional evidence, not observation or canonical fact",
        "sourceTruthIndependentlyEstablished":false,"crossSentenceContextQualified":false,"focusedOriginalDocumentScope":s.focused_original_scope,"originalDocumentCoverageComplete":s.focused_original_scope.is_null(),"unreadSegmentsNotEvidenceOfAbsence":!s.focused_original_scope.is_null(),
        "externalEffectsAuthorized":false,"independentQualification":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn unicode_ranges_and_decimal(){
        let t="  Valeur 2.5 m.  Question ?\n  Fin";
        assert_eq!(split(t).iter().map(|&(a,b)|&t[a..b]).collect::<Vec<_>>(),vec!["Valeur 2.5 m.","Question ?","Fin"]);
    }
    #[test]fn typed_claims_never_become_authority(){
        let roots=vec!["original".into()];
        let (facts,rules)=claims(&json!({"act":"assert","atoms":[{"predicate":"owns","arguments":["a","b"]}]}),&roots,"span").unwrap();
        assert_eq!(facts[0].epistemic,Epistemic::Hypothesis);assert!(rules.is_empty());
        let (f,r)=claims(&json!({"act":"goal","atoms":[{"predicate":"delete","arguments":["a"]}]}),&roots,"span").unwrap();
        assert!(f.is_empty()&&r.is_empty());
    }
    #[test]fn actual_document_interpretation_and_resume(){
        let cancel=AtomicBool::new(false);
        let source="Nexus uses memory. Astra stores Knowledge. Unrecognized qzx.";
        let mut q=json!({"sourceRoot":"authored-document-test","sourceRevision":"1","sourceText":source,
            "sourceSha256":asterion_store::persistence::hash(source.as_bytes()),"language":"en",
            "grant":{"work":100000,"memoryBytes":268435456u64}});
        let mut result=acquire(&q,&cancel).unwrap();
        for _ in 0..64{
            if result["complete"]==true{break;}
            q["checkpoint"]=result["checkpoint"].clone();
            result=acquire(&q,&cancel).unwrap();
        }
        assert_eq!(result["complete"],true);
        assert_eq!(result["progress"]["segmentsCompleted"],3);
        assert!(result["facts"].as_array().unwrap().iter().all(|f|f["epistemic"]=="hypothesis"));
        assert!(!result["facts"].as_array().unwrap().is_empty(),"novel chart compositions must produce evidence");
        assert_eq!(result["externalEffectsAuthorized"],false);
        assert!(result["progress"]["unresolvedSegments"].as_u64().unwrap()>=1);
        q["sourceText"]=json!("changed");
        assert!(acquire(&q,&cancel).is_err());
    }
}
