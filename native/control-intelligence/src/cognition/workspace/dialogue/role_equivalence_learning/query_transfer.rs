//! Native query paraphrase acquisition is separate from looking up its
//! answer. The current acquired source context restricts a finite graph of
//! independently qualified role correspondences. Competing original
//! mappings become explicit interpretation choices, not answer-dependent
//! sense selection. One exact source-owned cursor is renewed by grants.
use super::*;
const FIELD:&str="nativeRoleTransferQuery";
const SCHEMA:&str="asterion.control.source-role-query-transfer/2";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Factor{original:Atom,context:Value,candidates:Vec<Value>,direct_candidates:Vec<Value>,selected:Option<Value>,native_signature_already_established:bool}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Cursor{schema:String,source:String,text:String,text_sha:String,language:String,project:Option<String>,meaning:Value,meaning_digest:String,graph_identity:String,atoms:Vec<Atom>,factors:Vec<Factor>,index:usize,active:Option<closure::Search>,active_context:Value,pending_choice:Option<usize>,choice_sources:Vec<String>}
fn pin(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.source-role-query-transfer",&body)?}))}
fn store(s:&mut Interaction,p:&Cursor)->Result<(),String>{s.discourse[FIELD]=pin(p)?;Ok(())}
fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(FIELD));}
fn restore(s:&Interaction)->Result<Option<Cursor>,String>{let Some(r)=s.discourse.get(FIELD)else{return Ok(None);};if r["digest"]!=digest("control.source-role-query-transfer",&r["body"])?{return Err("E_INTEGRITY: source role query cursor".into());}let p:Cursor=decode(&r["body"],"source role query cursor")?;if p.schema!=SCHEMA||p.text_sha!=asterion_store::persistence::hash(p.text.as_bytes())||p.meaning_digest!=digest("control.original-role-query-meaning",&p.meaning)?||p.index>p.atoms.len()||p.factors.len()!=p.index{return Err("E_INTEGRITY: original role transfer scope".into());}Ok(Some(p))}
fn native_signature(s:&Interaction,a:&Atom)->bool{
 // Only the retained vocabulary of a domain is considered here. Neither
 // concrete values of an answer nor success of current proof is examined.
 let matches=|v:&Atom|v.predicate==a.predicate&&v.arguments.len()==a.arguments.len();
 s.knowledge.bases.iter().any(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&matches(&f.atom))||s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&!r.id.starts_with(PROJECTION_PREFIX)).any(|r|matches(&r.conclusion)||r.premises.iter().any(matches))
}
fn safe(s:&Interaction)->bool{s.meaning["act"]=="query"&&s.meaning.get("roleEquivalenceTransfer").is_none()&&!read_only_context(&s.meaning)&&!s.meaning["sourceTypedAnswerConstraint"].is_object()&&!s.meaning["sourceTypedAnswerConstraints"].is_array()&&!s.meaning["relativeConjunction"].as_bool().unwrap_or(false)&&!s.meaning["openEventFrame"].is_object()&&!s.meaning["purposeExplanation"].is_object()&&s.meaning["excludedBinding"].is_null()}
fn contextual_factor(s:&Interaction,p:&Cursor,i:usize,a:&Atom,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let joint=&p.meaning["actualFactorizedJointDiscourse"];let scope=&joint["actualOriginalScope"];let row=&joint["actualSelectedSourceClauseFactors"][i];let predicate_span=&row["sourceRoles"]["predicateSpan"];
 if scope["originalSourceSha256"]==p.text_sha&&scope["exactTokenWitnessesPreserved"]==true&&predicate_span.is_array()&&row["sourceTokensCovered"].is_array()&&scope["sourceLanguage"]=="en"&&!a.predicate.contains(':'){
  let covered=row["sourceTokensCovered"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let mut words=scope["originalSourceTokens"].as_array().into_iter().flatten().filter(|n|n["tokenId"].as_u64().is_some_and(|id|covered.contains(&id))).collect::<Vec<_>>();words.sort_by_key(|n|n["originalSpan"][0].as_u64());
  let exact=words.iter().all(|n|n["originalSpan"][0].as_u64().zip(n["originalSpan"][1].as_u64()).is_some_and(|(lo,hi)|p.text.get(lo as usize..hi as usize)==n["originalText"].as_str()));let targets=words.iter().enumerate().filter(|(_,n)|n["originalSpan"]==*predicate_span).map(|(i,_)|i).collect::<Vec<_>>();
  if exact{if let [target]=targets.as_slice(){let tokens=words.iter().filter_map(|n|n["originalText"].as_str().map(str::to_owned)).collect::<Vec<_>>();if tokens.len()==words.len(){let lemma=lexical_lemma(a);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let senses=match bank.original_candidates(lemma,"v",c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};let ranking=match control_language_structure::contextual_sense::rank(lemma,"v",&tokens,*target,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
   return Ok(json!({"lemma":lemma,"sourcePredicateSpan":predicate_span,"originalSenseInventory":senses,"actualContextRanking":ranking,"actualOriginalSemanticFactorTokenScope":words,"actualReusedAcquiredStructureRevision":scope["sourceStructureRevision"],"corpusContextIsEvidenceNotEquivalenceProof":true}));
  }}}
 }
 contextual(s,a,&p.text,memory,c)
}
fn map_receipt(f:&Factor,target:&Value)->Value{let mut path=target["mappingPath"].clone();if let Some(first)=path.as_array_mut().and_then(|v|v.first_mut()){let context=&f.context["actualOriginalOwnerCorrectionConcept"];if context.is_object(){first["actualOriginalContextSenseSources"]=context["actualOriginalContextSenseSources"].clone();first["actualOriginalContextSenseEvidence"]=context.clone();}}json!({"originalAtom":f.original,"transformedAtom":target["atom"],"mappingPath":path,"mappingPathLength":target["actualPathLength"],"actualFiniteSemanticStateClosureComplete":true,"actualAllQualifiedSemanticCandidates":f.candidates.iter().map(|r|json!({"atom":r["atom"],"actualSourceSenseAlternatives":r["actualSourceSenseAlternatives"],"actualPathLength":r["actualPathLength"]})).collect::<Vec<_>>(),"actualAllDirectSourceMappings":f.direct_candidates.iter().map(|r|&r["atom"]).collect::<Vec<_>>(),"queryCorpusContext":f.context,"actualSourceSenseAlternatives":target["actualSourceSenseAlternatives"],"explicitOwnerEquivalence":!path.as_array().into_iter().flatten().any(|e|e["actualOwnerConfirmedCorrectionTransferEvidence"].is_object()),"actualOwnerConfirmedCorrectionTransfer":path.as_array().into_iter().flatten().any(|e|e["actualOwnerConfirmedCorrectionTransferEvidence"].is_object()),"sourceDisjointValidated":true,"worldFactsAsserted":false,"actualCandidateSelectionIndependentOfAnswerProof":true})}
fn describe(a:&Value)->String{let arg=|v:&Value|v.as_str().map(str::to_owned).unwrap_or_else(||"?".into());format!("{}{}({})",if a["negative"]==true{"¬"}else{""},a["predicate"].as_str().unwrap_or(""),a["arguments"].as_array().into_iter().flatten().map(arg).collect::<Vec<_>>().join(", "))}
fn offer(s:&mut Interaction,p:&mut Cursor,index:usize)->Result<(),String>{
 let rows=&p.factors[index].direct_candidates;let labels=rows.iter().map(|r|describe(&r["atom"])).collect::<Vec<_>>();let intro=match p.language.as_str(){"fr"=>"Quel sens correspond à votre question ?","de"=>"Welche Bedeutung meinst du in deiner Frage?","ja"=>"どの意味で質問していますか？",_=>"Which relationship do you mean in this question?"};let text=format!("{intro}\n{}",labels.iter().enumerate().map(|(i,l)|format!("{}. {l}",i+1)).collect::<Vec<_>>().join("\n"));
 p.pending_choice=Some(index);store(s,p)?;s.language=p.language.clone();s.responses=vec![json!({"text":text,"state":"clarification"})];s.response_meanings.clear();s.response_index=0;s.answers=json!({"status":"source-role-meaning-choice","actualOriginalScope":p.source,"actualCandidateMeanings":rows,"meaningEstablished":false,"worldFactsAsserted":false});reject(s,"native-role-transfer-interpretation-choice",json!({"originalMeaningPreserved":true,"actualSourceMeaningAlternatives":labels,"answerDidNotChooseSense":true}));Ok(())
}
fn finish(s:&mut Interaction,p:&mut Cursor)->Result<bool,String>{
 for i in 0..p.factors.len(){let f=&p.factors[i];if f.selected.is_none()&&!f.native_signature_already_established&&f.direct_candidates.len()>1{offer(s,p,i)?;return Ok(false);}}
 let mut meaning=p.meaning.clone();let mut result=p.atoms.clone();let mut receipts=vec![];let mut roots=BTreeSet::<String>::new();for(i,f)in p.factors.iter().enumerate(){if let Some(row)=&f.selected{let atom=decode::<Atom>(&row["atom"],"actual selected source-role transfer")?;if atom==f.original{continue;}result[i]=atom;let r=map_receipt(f,row);roots.extend(path_roots(&r["mappingPath"]));receipts.push(r);}}
 if !receipts.is_empty(){meaning["atoms"]=json!(result);meaning["roleEquivalenceTransfer"]=json!(receipts);meaning["actualOriginalRoleQueryMeaning"]=p.meaning.clone();if receipts.iter().any(|r|r["originalAtom"]["arguments"]!=r["transformedAtom"]["arguments"]){meaning["actualOriginalSourceRoleParticipantWitnesses"]=meaning["sourceRoleParticipants"].clone();meaning.as_object_mut().map(|m|m.remove("sourceRoleParticipants"));}meaning["actualAllRoleFactorsResolvedWithoutAnswerSelection"]=json!(true);}
 if !p.choice_sources.is_empty(){roots.insert(p.source.clone());roots.extend(p.choice_sources.iter().cloned());meaning["clarifiedBy"]=json!({"source":p.source,"referenceSources":roots,"originalTextSha256":p.text_sha,"schema":SCHEMA});meaning["openOriginalText"]=json!(p.text);}
 s.meaning=meaning;s.language=p.language.clone();s.interpretations=json!([{"meaning":s.meaning,"actualIndependentSourceRoleClosure":true,"externalEffectsAuthorized":false}]);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;clear(s);
 if !receipts.is_empty(){let correction=receipts.iter().any(|r|r["actualOwnerConfirmedCorrectionTransfer"]==true);experience(s,"language.learned-role-application",1,if correction{None}else{Some(true)},if correction{json!({"actualReadOnlySourceInterpretationSelected":true,"actualObjectiveFulfillmentNotEstablished":true})}else{Value::Null});}Ok(true)
}
fn preferred(s:&Interaction,graph:&closure::Graph,cursor:&closure::Search,original:&Atom,context:Value)->Result<Factor,String>{
 let candidates=cursor.candidates(graph)?;let direct_candidates=cursor.first_candidates(graph)?;let known=native_signature(s,original);
 // When the original domain already establishes this predicate, retain
 // its original meaning; qualified mapped source facts are independently
 // projected by the dedicated source synchronization mechanism. Otherwise
 // a unique source mapping may enter an established target vocabulary.
 // Signature availability is not a successful answer, and none of the
 // concrete query results is examined.
 let selected=if known||direct_candidates.is_empty(){None}else if direct_candidates.len()==1{
  let mut eligible=candidates.iter().filter_map(|row|decode::<Atom>(&row["atom"],"source candidate").ok().filter(|a|native_signature(s,a)).map(|_|row)).collect::<Vec<_>>();
  eligible.sort_by_key(|r|(r["actualPathLength"].as_u64().unwrap_or(u64::MAX),r["atom"].to_string()));if let Some(first)=eligible.first(){let depth=first["actualPathLength"].as_u64().unwrap_or(u64::MAX);let nearest=eligible.into_iter().filter(|r|r["actualPathLength"].as_u64()==Some(depth)).collect::<Vec<_>>();if nearest.len()==1{Some(nearest[0].clone())}else{Some(direct_candidates[0].clone())}}else{Some(direct_candidates[0].clone())}
 }else{None};
 Ok(Factor{original:original.clone(),context,candidates,direct_candidates,selected,native_signature_already_established:known})
}
pub(super) fn prepare(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !safe(s){clear(s);return Ok(true);}let atoms=atoms(&s.meaning)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let graph=closure::Graph::compile_query(s,&atoms,memory,c)?;if graph.empty(){clear(s);return Ok(true);}if atoms.iter().all(|a|!graph.has(a)){clear(s);return Ok(true);}
 let current_digest=digest("control.original-role-query-meaning",&s.meaning)?;let project=super::super::super::meaning_context::project_identity(s);
 let mut p=match restore(s)?{Some(p)if p.source==s.source&&p.meaning_digest==current_digest&&p.graph_identity==graph.identity&&p.project==project=>p,_=>Cursor{schema:SCHEMA.into(),source:s.source.clone(),text:s.text.clone(),text_sha:asterion_store::persistence::hash(s.text.as_bytes()),language:s.language.clone(),project,meaning:s.meaning.clone(),meaning_digest:current_digest,graph_identity:graph.identity.clone(),atoms,factors:vec![],index:0,active:None,active_context:Value::Null,pending_choice:None,choice_sources:vec![]}};
 let mut remaining=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);
 while p.index<p.atoms.len(){if c.load(Ordering::Acquire){store(s,&p)?;s.blocker=json!({"kind":"interrupted","actualSourceRoleSearchRetained":true});return Ok(false);}if remaining==0{store(s,&p)?;s.blocker=Value::Null;return Ok(false);}
  let a=p.atoms[p.index].clone();if !graph.has(&a){p.factors.push(Factor{original:a,context:Value::Null,candidates:vec![],direct_candidates:vec![],selected:None,native_signature_already_established:true});p.index+=1;remaining-=1;s.total_work=s.total_work.saturating_add(1);continue;}
  if p.active.is_none(){p.active_context=contextual_factor(s,&p,p.index,&a,memory,c)?;if qualified_contextual_sense(&p.active_context).is_none()&&graph.requires_source_concept(&a){if let Some(w)=correction_concept_witness(s,&a,memory/2,c)?{if !p.active_context.is_object(){p.active_context=json!({});}p.active_context["actualOriginalOwnerCorrectionConcept"]=w;}}let sense=qualified_contextual_sense(&p.active_context).map(str::to_owned);p.active=Some(closure::Search::new(&graph,&a,sense));let used=32u64.min(remaining);remaining-=used;s.total_work=s.total_work.saturating_add(used);}
  let held=held.saturating_add(crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8));let active=p.active.as_mut().ok_or("E_STATE: source role search")?;let before=active.work();let blocker=active.advance(&graph,remaining,memory.saturating_sub(held),c)?;let used=active.work().saturating_sub(before);remaining=remaining.saturating_sub(used);s.total_work=s.total_work.saturating_add(used);
  if !active.complete(){store(s,&p)?;s.blocker=blocker;if let Some(n)=s.blocker["minimumMemoryBytes"].as_u64(){s.blocker["minimumMemoryBytes"]=json!(n.saturating_add(held));}return Ok(false);}
  let f=preferred(s,&graph,active,&a,p.active_context.clone())?;p.factors.push(f);p.active=None;p.active_context=Value::Null;p.index+=1;
 }
 finish(s,&mut p)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(mut p)=restore(s)?else{return Ok(false);};let Some(i)=p.pending_choice else{return Ok(false);};if p.source==s.source{return Ok(false);}
 let rows=p.factors.get(i).ok_or("E_STATE: source role choice position")?.direct_candidates.clone();let labels=rows.iter().map(|r|json!(describe(&r["atom"]))).collect::<Vec<_>>();let Some(chosen)=select_option(&s.text,&labels)else{clear(s);return Ok(false);};
 let graph=closure::Graph::compile_query(s,&p.atoms,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c)?;if graph.identity!=p.graph_identity||p.project!=super::super::super::meaning_context::project_identity(s)||!registered_utterance(&p.source){clear(s);return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);for factor in &p.factors{let old=&factor.context["actualOriginalOwnerCorrectionConcept"];if old.is_object()&&correction_concept_witness(s,&factor.original,memory/2,c)?.as_ref()!=Some(old){clear(s);reject(s,"native-role-transfer-original-context-revoked",json!({"actualOriginalOwnerCorrectionConceptNoLongerEstablished":true,"worldFactsAsserted":false}));return Ok(true);}}
 p.factors[i].selected=Some(rows[chosen].clone());p.pending_choice=None;p.choice_sources.push(s.source.clone());if finish(s,&mut p)?{s.phase="interpret".into();}Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();if let Ok(Some(p))=restore(s){out.insert(p.source);out.extend(p.choice_sources);for factor in p.factors{out.extend(factor.context["actualOriginalOwnerCorrectionConcept"]["actualOriginalContextSenseSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for row in factor.candidates{out.extend(path_roots(&row["mappingPath"]));}}}out}

pub(super) fn clear_cursor(s:&mut Interaction){clear(s);}
