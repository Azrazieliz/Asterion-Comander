//! Bridge independent original-source dialogue readers into the ordinary
//! continually acquired structural semantic bank. No output is a training
//! answer until a distinct owner utterance selects the exact reviewed
//! proposal. Evidence remains scoped to the original source.
use super::*;

fn span(value:&Value)->Option<(usize,usize)>{let a=value.as_array()?;if a.len()!=2{return None;}let start=usize::try_from(a[0].as_u64()?).ok()?;let end=usize::try_from(a[1].as_u64()?).ok()?;(start<end).then_some((start,end))}
fn source_core(candidate:&Value)->Option<Value>{
 let meaning=&candidate["meaning"];let fields=meaning.as_object()?;
 // Metadata from a complete binary/connected role reader is not itself
 // a transferable proposition. Unknown semantic constraints are not
 // discarded to obtain a simpler trainable construction.
 if fields.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"|"composition"|"sourceRoleParticipants"|"sourceCanonicalRoleAlternation"|"sourceOwnerLexicalEvidence"|"coordination")){return None;}
 let act=meaning["act"].as_str()?;if !matches!(act,"assert"|"query"){return None;}
 let atoms=meaning["atoms"].as_array()?;if atoms.is_empty(){return None;}
 if atoms.iter().any(|atom|!atom.as_object().is_some_and(|o|o.len()==3&&o.contains_key("predicate")&&o.contains_key("arguments")&&o.contains_key("negative"))||atom["predicate"].as_str().is_none_or(str::is_empty)||atom["arguments"].as_array().is_none_or(|a|a.len()!=2)||!atom["negative"].is_boolean()){return None;}
 let normalized=json!({"act":act,"atoms":atoms});if meaning["coordination"].is_null(){Some(normalized)}else if meaning["coordination"]=="conjunction"{let mut normalized=normalized;normalized["coordination"]=json!("conjunction");Some(normalized)}else{None}
}
/// Ground each atom by the actual source frame that emitted that exact
/// atom occurrence. For a joined source, consume each constituent in its
/// explicitly constructed order and check equality of the entire result.
/// An equal predicate/argument label elsewhere is not an alignment.
fn align(candidate:&Value,original:&str,offset:usize,parent_atoms:&[Value],next:&mut usize,out:&mut Vec<Value>)->Option<()>{
 let core=source_core(candidate)?;if candidate["completeSourceCoverage"]!=true||!candidate["unresolvedReference"].is_null()||candidate["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty()){return None;}
 let first=*next;let local=core["atoms"].as_array()?;
 if let Some(clauses)=candidate["sourceClauseEvidence"].as_array(){
  if clauses.is_empty(){return None;}for clause in clauses{
   let (child,start)=if let Some(source)=clause.get("originalSourceFrame"){
    let(a,b)=span(&clause["originalSourceSpan"])?;let absolute=offset.checked_add(a)?;let end=offset.checked_add(b)?;
    if original.get(absolute..end)!=clause["originalText"].as_str(){return None;}(source,absolute)
   }else{(clause,offset)};
   align(child,original,start,parent_atoms,next,out)?;
  }
 }else{
  let [atom]=local.as_slice()else{return None;};if parent_atoms.get(*next)!=Some(atom){return None;}
  for(path,field)in [("arguments/0","subjectSpan"),("predicate","predicateSpan"),("arguments/1","objectSpan")]{
   let(a,b)=span(&candidate["sourceRoles"][field])?;let a=offset.checked_add(a)?;let b=offset.checked_add(b)?;original.get(a..b)?;
   out.push(json!({"pointer":format!("/atoms/{}/{path}",*next),"sourceSpan":[a,b]}));
  }
  *next=next.checked_add(1)?;
 }
 if parent_atoms.get(first..*next)!=Some(local.as_slice()){return None;}Some(())
}
pub(super) fn selected_source(s:&Interaction,body:&Value,selected:&Value)->Result<Option<Value>,String>{
 let source=body["source"].as_str().filter(|v|registered_utterance(v));
 let Some(source)=source else{return Ok(None);};let Some(original)=body["text"].as_str()else{return Ok(None);};
 if !registered_utterance(&s.source)||source==s.source||body["actualWholeOriginalForGraphInduction"]!=true||body["actualOwnerLanguageModelRevision"]!=s.model["revision"]||body["textSha256"]!=asterion_store::persistence::hash(original.as_bytes())||!structurally_admitted(&selected["candidate"]){return Ok(None);}
 // The displayed label is exact, owner review selected this source
 // alternative, and this includes only its full semantic core.
 let mut alignments=vec![];let Some(meaning)=source_core(&selected["candidate"])else{return Ok(None);};
 let Some(atoms)=meaning["atoms"].as_array()else{return Ok(None);};let mut next=0;
 if align(&selected["candidate"],original,0,atoms,&mut next,&mut alignments).is_none()||next!=atoms.len(){return Ok(None);}
 let mut dependencies=BTreeSet::<String>::new();let mut pending=vec![&selected["candidate"]];
 while let Some(value)=pending.pop(){match value{Value::String(text)=>{if text.starts_with("transient:"){return Ok(None);}if registered_utterance(text){dependencies.insert(text.clone());}},Value::Object(o)=>pending.extend(o.values()),Value::Array(a)=>pending.extend(a),_=>{}}}
 Ok(Some(json!({"actualOriginalSourceDependencies":dependencies,"schema":"asterion.control.reviewed-open-source-graph/1","originalSource":source,"confirmationSource":s.source,"originalText":original,"originalSha256":body["textSha256"],"meaning":meaning,"actualOriginalAlignments":alignments,"actualOwnerSelectedDisplayedLabel":selected["label"],"actualOriginalCandidate":selected["candidate"],"actualOriginalReviewBodyDigest":digest("control.open-dialogue-pending",body)?,"actualOriginalStructuralRevision":body["modelRevision"],"languageModelRevision":s.model["revision"],"ownerMeaningConfirmed":true,"independentOriginalSurfaceReplay":false,"canonicalModelActivationAuthorized":false,"externalEffectsAuthorized":false})))
}
pub(in crate::cognition::workspace) fn prepare(s:&Interaction,retained:&Value,grant:&Value,c:&AtomicBool,consumed:&mut u64)->Result<Option<Value>,String>{
 if retained["schema"]!="asterion.control.reviewed-open-source-graph/1"||retained["languageModelRevision"]!=s.model["revision"]||retained["actualOriginalStructuralRevision"]!=control_language_structure::embedded::MODEL_REVISION||retained["ownerMeaningConfirmed"]!=true||retained["canonicalModelActivationAuthorized"]!=false{return Ok(None);}
 let Some(original)=retained["originalText"].as_str()else{return Ok(None);};if retained["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return Ok(None);}
 let Some(meaning)=source_core(&retained["actualOriginalCandidate"])else{return Ok(None);};if meaning!=retained["meaning"]{return Ok(None);}let Some(atoms)=meaning["atoms"].as_array()else{return Ok(None);};
 let mut alignment=vec![];let mut next=0;if align(&retained["actualOriginalCandidate"],original,0,atoms,&mut next,&mut alignment).is_none()||next!=atoms.len()||json!(alignment)!=retained["actualOriginalAlignments"]{return Ok(None);}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed source graph acquisition".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let reserve=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(2);
 let available=memory.saturating_sub(reserve);if available<control_language_structure::embedded::required_memory(){return Err("E_RESOURCE: reviewed graph original structure memory".into());}
 // Admission depends on the actual source extent and owned lexical
 // inventory rather than an arbitrary count of permissible roles.
 let words=original.split_whitespace().count().max(1)as u64;
 let lexemes=s.model["grammar"]["lexemes"].as_array().ok_or("E_EVIDENCE: owned lexical inventory")?;
 let forms=lexemes.iter().map(|l|l["forms"].as_array().map_or(0,Vec::len)as u64+1).fold(0u64,u64::saturating_add);
 let categories=lexemes.iter().filter_map(|l|l["category"].as_str()).collect::<BTreeSet<_>>().len()as u64;
 let work=forms.saturating_add(words.saturating_mul(words).saturating_mul(categories).saturating_mul(alignment.len()as u64));
 if work>grant["work"].as_u64().unwrap_or(0){return Err("E_RESOURCE: reviewed graph source alignment work".into());}
 // Charge the actual admitted search frontier once, including interrupted
 // attempts; this is a work budget reservation, not a proof of learning.
 *consumed=work;
 let model=control_language_structure::embedded::model(available)?;let graph=control_language_structure::analyze(model,original,available,c)?;
 let Some(mut proof)=control_language_structure::meaning::propose_original_graph_roles(model,&s.model,original,&graph,&meaning,&json!(alignment),available,c)?else{return Ok(None);};
 let known=s.model["evidence"].as_array().into_iter().flatten().chain(s.model["sourceWorks"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut roots=BTreeSet::<String>::new();
 for role in proof["resolvedRoles"].as_array().into_iter().flatten(){let Some(rows)=role["lexicalEvidence"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};for row in rows{let Some(root)=row.as_str().filter(|v|known.contains(v))else{return Ok(None);};roots.insert(root.to_owned());}}
 proof["sourceRoots"]=json!(roots);
 proof["sourceWorks"]=json!(s.model["sourceWorks"].as_array().into_iter().flatten().filter(|v|v.as_str().is_some_and(|id|roots.contains(id))).collect::<Vec<_>>());
 proof["ownerConfirmable"]=json!(proof["resolvedRoles"].as_array().is_some_and(|rows|rows.iter().all(|role|matches!(role["basis"].as_str(),Some("original-acquired-form"|"original-acquired-lemma")))));
 Ok(Some(json!({"schema":"asterion.control.confirmed-source-semantic-observation/1","originalSource":retained["originalSource"],"confirmationSource":retained["confirmationSource"],"originalText":original,"originalSha256":retained["originalSha256"],"meaning":meaning,"meaningDigest":digest("control.source-semantic-choice-meaning",&meaning)?,"hypothesis":proof,"context":Value::Null,"languageModelRevision":retained["languageModelRevision"],"structureRevision":retained["actualOriginalStructuralRevision"],"frameRevision":Value::Null,"actualOwnerReviewedIndependentOpenGraph":retained,"ownerMeaningConfirmed":true,"independentOriginalSurfaceReplay":false,"canonicalModelActivationAuthorized":false,"externalEffectsAuthorized":false})))
}
