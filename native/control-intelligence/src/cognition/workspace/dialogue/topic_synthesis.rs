//! Evidence-driven information-seeking discourse. Rather than guessing a
//! requested predicate, collect relevant independently verified propositions
//! around the named topic, distinguish direct and related context, reconcile
//! duplicate witnesses and explicitly surface contradictory claims. Each
//! generated clause is the same proof-grounded native realization used for
//! ordinary dialogue, not a prewritten profile for the topic.
use super::*;
use semantic::Belief;
const SCHEMA:&str="asterion.control.grounded-topic-synthesis/1";
const MAX_DIRECT:usize=16;
const MAX_RELATED:usize=8;
#[derive(Clone,Serialize,Deserialize)]
struct Row{atom:Atom,evidence:Vec<Value>,score:u32}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{stage:String,position:usize,direct:BTreeMap<String,Row>,related:BTreeMap<String,Row>,neighbors:BTreeSet<String>,ordered:Vec<(bool,Row)>,contrary:BTreeMap<String,Vec<Value>>,rendered:Vec<Value>,omitted:usize,scanned:usize,direct_witnesses:usize,related_witnesses:usize}
fn blank()->Cursor{Cursor{stage:"direct".into(),position:0,direct:BTreeMap::new(),related:BTreeMap::new(),neighbors:BTreeSet::new(),ordered:vec![],contrary:BTreeMap::new(),rendered:vec![],omitted:0,scanned:0,direct_witnesses:0,related_witnesses:0}}
fn mention(atom:&Atom,entity:&str)->bool{
 if matches!(atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"){return false;}
 atom.arguments.iter().enumerate().any(|(slot,v)|v.as_str()==Some(entity)&&!(atom.predicate=="be"&&slot==1))
}
fn related_names<'a>(atom:&'a Atom,topic:&'a str)->impl Iterator<Item=&'a str>+'a{
 atom.arguments.iter().enumerate().filter(move |(slot,_)|!(atom.predicate=="be"&&*slot==1)).filter_map(|(_,v)|v.as_str()).filter(move |name|*name!=topic&&!matches!(*name,"i"|"me"|"you"|"we"|"us"))
}
fn source_row(b:&Belief)->Value{json!({"belief":b.id,"atom":b.atom,"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid})}
fn relevance(atom:&Atom,entity:&str,direct:bool)->u32{
 let mut value=if direct{16}else{4};
 if atom.arguments.first().and_then(Value::as_str)==Some(entity){value+=4;}
 if atom.predicate=="be"{value+=2;}
 if atom.arguments.get(1).is_some_and(|v|v.get("proposition").is_some()){value+=1;}
 value
}
fn insert(map:&mut BTreeMap<String,Row>,b:&Belief,score:u32,max:usize)->bool{
 let key=b.atom.key();
 if let Some(row)=map.get_mut(&key){if row.evidence.len()<4{let witness=source_row(b);if !row.evidence.contains(&witness){row.evidence.push(witness);}}return false;}
 let mut evicted=false;
 if map.len()>=max{
  let worst=map.iter().min_by(|(ka,a),(kb,b)|a.score.cmp(&b.score).then(ka.cmp(kb))).map(|(k,r)|(k.clone(),r.score));
  if let Some((old,old_score))=worst{if old_score>=score{return true;}map.remove(&old);evicted=true;}
 }
 map.insert(key,Row{atom:b.atom.clone(),evidence:vec![source_row(b)],score});evicted
}
pub(super) fn begin(s:&mut Interaction)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let source=s.text.trim();let lower=source.to_ascii_lowercase();
 // Information-seeking speech act, not a domain vocabulary. Every suffix
 // is an owner-provided topic; no semantic facts are synthesized here.
 let patterns=["what do you know about ","what can you tell me about ","tell me about ","describe ","summarize what you know about ","summarize "];
 let Some(prefix)=patterns.into_iter().find(|p|lower.starts_with(p))else{return Ok(false);};
 let tail=source[prefix.len()..].trim().trim_end_matches(['?','.','!']);
 if tail.is_empty()||!tail.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||matches!(c,'-'|'\''|'’')){return Ok(false);}
 let Ok(topic)=open_frame_term(s,tail,0,true)else{return Ok(false);};let Some(name)=topic.as_str()else{return Ok(false);};
 let nominal=tail.to_lowercase();let words=nominal.split_whitespace().collect::<Vec<_>>();
 let reference=match super::discourse_history::resolve(s,&words,0){Some(Ok(receipt)) if receipt["entity"]==topic=>receipt,_=>Value::Null};
 let offset=s.text.len()-s.text.trim_start().len()+prefix.len()+source[prefix.len()..].len()-source[prefix.len()..].trim_start().len();
 let known=s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&mention(&f.atom,name));
 // Do not mistake a new creative objective for a fact summary. Explicit
 // information-seeking prompts may still return an honest unknown topic.
 if !known&&matches!(prefix,"describe "|"summarize "){return Ok(false);}
 s.meaning=json!({"act":"topic-summary","composition":SCHEMA,"topic":topic,"topicSourceSpan":[offset,offset+tail.len()],"topicReferenceEvidence":reference,"directAndRelatedSourceVerified":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"topicOriginalSurface":tail,"completeSourceCoverage":true,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.topic-information-intent",1,Some(true),Value::Null);Ok(true)
}
fn order(map:&BTreeMap<String,Row>)->Vec<Row>{let mut rows=map.values().cloned().collect::<Vec<_>>();rows.sort_by(|a,b|b.score.cmp(&a.score).then(a.atom.key().cmp(&b.atom.key())));rows}
fn text_for(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 let atom=json!(a);
 let text=if a.arguments.get(1).is_some_and(|v|v.get("proposition").is_some()){open_dialogue::render_scoped_atom(s,&atom,grant,cancel)?}
 else{realize_scoped_leaf(s,&atom,grant,cancel)?};
 Ok(text.unwrap_or_else(||format!("Structured evidence: {}{}({}).",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))))
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let topic=s.meaning["topic"].as_str().ok_or("E_LANGUAGE: missing topic identity")?.to_owned();
 let mut cursor=match &s.pending{Some(v)=>decode::<Cursor>(v,"topic synthesis continuation")?,None=>blank()};
 let work=grant["work"].as_u64().unwrap_or(1).max(1);let mut used=0;
 while used<work{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: grounded topic synthesis".into());}
  match cursor.stage.as_str(){
   "direct"|"related"=>{
    if cursor.position>=s.knowledge.beliefs.len(){
     if cursor.stage=="direct"{
      for row in cursor.direct.values(){for name in related_names(&row.atom,&topic){if cursor.neighbors.len()<32{cursor.neighbors.insert(name.into());}}}
      cursor.stage="related".into();cursor.position=0;continue;
     }else{
      cursor.ordered.extend(order(&cursor.direct).into_iter().filter(|r|!r.atom.negative||!cursor.direct.contains_key(&r.atom.opposite().key())).map(|r|(true,r)));
      cursor.ordered.extend(order(&cursor.related).into_iter().filter(|r|!r.atom.negative||!cursor.related.contains_key(&r.atom.opposite().key())).map(|r|(false,r)));
      cursor.stage="conflicts".into();cursor.position=0;continue;
     }
    }
    let i=cursor.position;cursor.position+=1;used+=1;cursor.scanned+=1;
    let Some(b)=s.knowledge.beliefs[i].as_ref().filter(|b|b.valid.contains(s.time)&&!b.epistemic.conditional())else{continue;};
    if cursor.stage=="direct"{
     if mention(&b.atom,&topic){cursor.direct_witnesses+=1;if insert(&mut cursor.direct,b,relevance(&b.atom,&topic,true),MAX_DIRECT){cursor.omitted+=1;}}
    }else if !mention(&b.atom,&topic){
     if let Some(anchor)=cursor.neighbors.iter().find(|name|mention(&b.atom,name)){
      cursor.related_witnesses+=1;
      if insert(&mut cursor.related,b,relevance(&b.atom,anchor,false),MAX_RELATED){cursor.omitted+=1;}
     }
    }
   },
   "conflicts"=>{
    if cursor.position>=s.knowledge.beliefs.len(){cursor.stage="render".into();cursor.position=0;continue;}
    let i=cursor.position;cursor.position+=1;used+=1;cursor.scanned+=1;
    let Some(b)=s.knowledge.beliefs[i].as_ref().filter(|b|b.valid.contains(s.time)&&!b.epistemic.conditional())else{continue;};
    let opposite=b.atom.opposite().key();
    if cursor.direct.contains_key(&opposite)||cursor.related.contains_key(&opposite){
      let witnesses=cursor.contrary.entry(opposite).or_default();if witnesses.len()<4{witnesses.push(source_row(b));}
    }
   },
   "render"=>{
    if cursor.position>=cursor.ordered.len(){break;}
    let (direct,row)=&cursor.ordered[cursor.position];cursor.position+=1;used+=1;
    // Opposite proof witnesses were indexed during one bounded scan,
    // including the side that may have exceeded the display budget.
    let contrary=cursor.contrary.get(&row.atom.key()).cloned().unwrap_or_default();
    let mut text=text_for(s,&row.atom,grant,cancel)?;
    if !contrary.is_empty(){text=format!("Conflicting evidence concerns the claim: {text}");}
    cursor.rendered.push(json!({"direct":direct,"atom":row.atom,"text":text,"evidence":row.evidence,"contraryEvidence":contrary}));
   },_=>return Err("E_STATE: topic synthesis stage".into())
  }
 }
 if cursor.stage!="render"||cursor.position<cursor.ordered.len(){s.pending=Some(encode(&cursor)?);s.blocker=json!({"kind":"primitive-grant","workCompleted":used});experience(s,"language.topic-evidence-synthesis",used,None,Value::Null);return Ok(());}
 let direct=cursor.rendered.iter().filter(|r|r["direct"]==true).filter_map(|r|r["text"].as_str()).map(str::to_owned).collect::<Vec<_>>();
 let related=cursor.rendered.iter().filter(|r|r["direct"]==false).filter_map(|r|r["text"].as_str()).map(str::to_owned).collect::<Vec<_>>();
 // The same whole-message proof/content graph used by explanations is
 // also used by ordinary open-topic conversation. Conflict qualifiers and
 // exact fallback text cannot be rephrased as established facts.
 let (direct_text,related_text,realization)=match compositional_response::paragraphs(s,&cursor.rendered,Some(&topic),grant,cancel){
  Ok(Some((parts,r)))=>{let(d,q):(Vec<_>,Vec<_>)=parts.into_iter().partition(|(direct,_)|*direct);(d.into_iter().map(|(_,t)|t).collect::<Vec<_>>().join("\n\n"),q.into_iter().map(|(_,t)|t).collect::<Vec<_>>().join("\n\n"),r)},
  Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),_ => (direct.join("\n"),related.join("\n"),Value::Null)
 };
 let label=scoped_subject_label(s,&topic);
 let reply=if direct.is_empty(){format!("I don't have independently supported information about {label} in our retained conversation.")}
 else{
  let mut reply=format!("About {label}, here is what the available evidence establishes:\n{direct_text}");
  if !related.is_empty(){reply.push_str(&format!("\n\nRelated context:\n{related_text}"));}
  if cursor.omitted>0{reply.push_str("\nAdditional relationships are available; this is a bounded summary.");}reply
 };
 let evidence=cursor.rendered.iter().filter(|r|r["direct"]==true).flat_map(|r|r["evidence"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
 let conflicts=cursor.rendered.iter().filter(|r|r["contraryEvidence"].as_array().is_some_and(|v|!v.is_empty())).cloned().collect::<Vec<_>>();
 s.answers=json!({"status":if direct.is_empty(){"unknown"}else if conflicts.is_empty(){"supported"}else{"inconsistent"},"closureComplete":true,"topic":topic,"topicSummary":cursor.rendered,"wholeMessageProofDiscourse":realization,"solutions":if evidence.is_empty(){vec![]}else{vec![json!({"bindings":{},"evidence":evidence})]},"conflicts":conflicts,"boundedSummary":true,"coverage":{"proofClosureVerified":true,"nativeBeliefEntriesScanned":cursor.scanned,"directWitnessesExamined":cursor.direct_witnesses,"relatedWitnessesExamined":cursor.related_witnesses,"selectedDirectPropositions":cursor.direct.len(),"selectedRelatedPropositions":cursor.related.len(),"displayedDirectPropositions":direct.len(),"displayedRelatedPropositions":related.len(),"omittedCandidateRows":cursor.omitted},"omittedCandidateRows":cursor.omitted,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":reply}));s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"language.topic-evidence-synthesis",used,Some(true),Value::Null);Ok(())
}
