//! Speech realization from the same accepted native meaning graph and exact
//! answer surface. Content is never regenerated; expression controls pacing,
//! focus and boundaries. All contours are compositional engineering proposals,
//! not acquired speaker emotion, voice fidelity, or intelligibility.
use super::*;
use semantic::meaning_graph::{Expression,MeaningGraph,ContextLinkKind};
#[path="source_native_delivery_continuity.rs"] mod source_native_delivery_continuity;
#[path="source_native_realtime_voice_transition.rs"] mod source_native_realtime_voice_transition;
pub(super) fn interrupted_native_delivery_context(s:&Interaction)->Value{
 // A new physical owner interruption outranks remembered pending work. If
 // its exact former meaning cannot be recovered, do not silently substitute
 // an older independent interruption.
 let delivered=meaning_context::current_voice_delivery(s).unwrap_or(Value::Null);
 if delivered["actualPriorReplyInterruption"].is_object(){
  if delivered["actualPriorReplyInterruption"]["actualNativeInterruptedHostStage"]=="forming-response"{return source_native_realtime_voice_transition::current_context(s);}
  return source_native_delivery_continuity::immediate(s);
 }
 let mut pending=source_native_delivery_continuity::pending_contexts(s);pending.extend(source_native_realtime_voice_transition::pending_contexts(s));
 pending.sort_by_key(|r|r["actualInterruptedNativeSemanticFrontierDigest"].as_str().unwrap_or("").to_owned());pending.dedup_by(|a,b|a["actualInterruptedNativeSemanticFrontierDigest"]==b["actualInterruptedNativeSemanticFrontierDigest"]);
 if pending.len()==1{return pending.pop().unwrap();}if pending.is_empty(){return Value::Null;}
 let mut result=json!({"schema":"asterion.control.competing-live-interrupted-delivery-or-objective/1","actualCompetingInterruptedOriginalObjectives":pending,"actualSomeOriginalInterruptedObjectivesNotYetQualifiedReadOnly":pending.iter().any(|r|r["actualOriginalAcceptedCandidateMeaningNotAcquired"]==true),"newCaptureOrExternalExecutionAuthorized":false});
 result["actualInterruptedNativeSemanticFrontierDigest"]=json!(hash(&result.to_string()));result
}
pub(super) fn resume_interrupted_native_delivery(s:&mut Interaction,witness:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native interrupted dialogue selection".into());}
 let context=interrupted_native_delivery_context(s);
 if context.is_null()||witness["actualInterruptedNativeSemanticDelivery"]["actualInterruptedNativeSemanticFrontierDigest"]!=context["actualInterruptedNativeSemanticFrontierDigest"]{return Ok(false);}
 if context["schema"]=="asterion.control.competing-live-interrupted-delivery-or-objective/1"{
  if witness["operation"]!="continue"||witness["acquiredOperationWitnesses"]["continue"].is_null()||witness["actualInterruptedNativeSemanticDelivery"]["actualInterruptedNativeSemanticFrontierDigest"]!=context["actualInterruptedNativeSemanticFrontierDigest"]{return Ok(false);}
  let mut labels=Vec::new();for row in context["actualCompetingInterruptedOriginalObjectives"].as_array().into_iter().flatten(){
   let(Some(root),Some(original))=(row["actualPreviousReviewedVoiceSourceRoot"].as_str(),row["actualOriginalInterruptedGoalSource"].as_str())else{continue;};
   let Some((_,facts))=s.evidence.original_visual_facts().find(|(r,_)|*r==root)else{continue;};
   if let Some(text)=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt").filter_map(|f|f.atom.arguments.get(1)).find(|v|v["actualAcceptedNativeRecognitionDispatch"]==true&&v["actualNativeUtteranceSource"]==original).and_then(|v|v["actualRecognitionCandidateText"].as_str().filter(|text|v["actualRecognitionCandidateTextSha256"]==hash(text))){labels.push(text.to_owned());}
  }
  let language=witness["sourceLanguage"].as_str().unwrap_or("en");let intro=match language{"fr"=>"Plusieurs échanges ont été interrompus. Lequel souhaitez-vous reprendre ?","de"=>"Mehrere Gesprächsthemen wurden unterbrochen. Welches möchtest du fortsetzen?","ja"=>"中断された話題が複数あります。どの話題を続けますか？",_=>"Several exchanges were interrupted. Which would you like to continue?"};
  let text=if labels.is_empty(){intro.to_owned()}else{format!("{intro}\n{}",labels.iter().map(|text|format!("• {text}")).collect::<Vec<_>>().join("\n"))};
  s.language=language.into();s.meaning=json!({"act":"source-conversation-clarification","actualCompetingInterruptedObjectiveSources":context,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));reject(s,"live-interrupted-objective-ambiguous",json!({"actualCompetingOriginalSourceObjectivesPreserved":true}));return Ok(true);
 }
 if source_native_delivery_continuity::resume(s,witness,grant,c)?{return Ok(true);}source_native_realtime_voice_transition::resume(s,witness,grant,c)
}
pub(super) fn verified_interrupted_visual_read(s:&Interaction)->bool{source_native_realtime_voice_transition::verified_interrupted_visual_read(s)}
pub(super) fn interrupted_visual_read_evidence(s:&Interaction)->bool{source_native_realtime_voice_transition::interrupted_visual_read_evidence(s)}
pub(super) fn revise_interrupted_ordinary_response(s:&mut Interaction,answer:&mut String,grant:&Value,c:&AtomicBool)->Result<Value,String>{if let Err(error)=source_native_delivery_continuity::retain_interruption(s,grant){if s.answers.is_object(){s.answers["actualInterruptedDeliveryReferenceRetentionDeferred"]=json!({"detail":error,"ordinaryAnswerPreserved":true});}}source_native_realtime_voice_transition::revise(s,answer,grant,c)}
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{let mut out=source_native_delivery_continuity::surviving_after_retraction(s,removed);out.extend(source_native_realtime_voice_transition::surviving_after_retraction(s,removed));out}
pub(super) fn retained_delivery_roots(s:&Interaction)->BTreeSet<String>{let mut roots=source_native_delivery_continuity::roots(s);roots.extend(source_native_realtime_voice_transition::roots(s));roots}

fn hash(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn prose(source:&str)->String{
 let mut out=String::new();let mut fence=None::<(char,usize)>;
 for line in source.lines(){let t=line.trim_start();let first=t.chars().next();let count=first.filter(|v|matches!(*v,'`'|'~')).map(|v|t.chars().take_while(|x|*x==v).count()).unwrap_or(0);
  if let Some((c,n))=fence{if first==Some(c)&&count>=n&&t.get(count..).is_some_and(|x|x.trim().is_empty()){fence=None;}continue;}
  if count>=3{if let Some(c)=first{fence=Some((c,count));}continue;}out.push_str(line);out.push('\n');
 }out.trim().to_owned()
}
#[derive(Clone)]
struct Anchor{expression:String,kind:String,phrase:String,proof:bool,source_scope:String}
fn words(v:&str)->Vec<(usize,usize,String)>{
 let mut out=Vec::new();let mut start=None;for(i,c)in v.char_indices(){if c.is_alphanumeric()||c=='\''||c=='’'{start.get_or_insert(i);}else if let Some(a)=start.take(){out.push((a,i,v[a..i].to_lowercase()));}}if let Some(a)=start{out.push((a,v.len(),v[a..].to_lowercase()));}out
}
fn collect_graph(g:&MeaningGraph,roots:&[String],remaining:&mut u64,c:&AtomicBool,max_phrase_bytes:usize)->Vec<Anchor>{
 let mut out=Vec::new();let mut seen=BTreeSet::new();let mut pending=Vec::<(String,String)>::new();
 for r in roots{pending.push((r.clone(),"request".into()));for l in g.context_links.iter().filter(|l|l.from==*r&&l.kind==ContextLinkKind::DerivedFrom){pending.push((l.to.clone(),"answer".into()));}}
 while let Some((id,parent))=pending.pop(){if *remaining==0||c.load(Ordering::Acquire){break;}*remaining-=1;if !seen.insert((id.clone(),parent.clone())){continue;}let Some(n)=g.expressions.get(&id)else{continue;};
  let semantic=match &n.expression{Expression::Answer{..}=>"answer",Expression::Conditional{..}=>"conditional",Expression::Hypothetical{..}=>"hypothetical",Expression::Attributed{..}=>"attributed",Expression::Not{..}=>"contrast",Expression::Any{..}=>"alternatives",Expression::All{..}=>"conjunctive",Expression::Goal{..}=>"goal",Expression::Temporal{..}=>"temporal",Expression::Causal{..}=>"explanation",Expression::Modal{..}=>"modal",_=>parent.as_str()};
  if let Expression::Atom{atom,..}=&n.expression{let proof=!n.proof_references.is_empty();let kind=if atom.negative{"contrast"}else{semantic};
   let scope=serde_json::to_value(&n.scope.mode).ok().and_then(|v|v.as_str().map(str::to_owned)).unwrap_or_default();
   for p in std::iter::once(atom.predicate.replace('_'," ")).chain(atom.arguments.iter().filter_map(|v|match v{Value::String(s)=>Some(s.replace('_'," ")),Value::Number(n)=>Some(n.to_string()),_=>None})){
    if p.len()<=max_phrase_bytes&&!words(&p).is_empty()&&*remaining>0{*remaining-=1;out.push(Anchor{expression:id.clone(),kind:kind.into(),phrase:p,proof,source_scope:scope.clone()});}
   }
  }
  for x in n.expression.children(){pending.push((x.into(),semantic.into()));}
 }out
}
fn exact_spans(text:&str,phrase:&str,ts:&[(usize,usize,String)],index:&BTreeMap<&str,Vec<usize>>,remaining:&mut u64)->Vec<[usize;2]>{
 if phrase.trim().is_empty()||phrase.len()>text.len(){return vec![];}let p=words(phrase).into_iter().map(|t|t.2).collect::<Vec<_>>();if p.is_empty(){return vec![];}
 let mut out=Vec::new();for &i in index.get(p[0].as_str()).into_iter().flatten(){
  if *remaining<p.len()as u64{break;}*remaining-=p.len()as u64;
  let Some(row)=ts.get(i..i.saturating_add(p.len()))else{continue;};if row.iter().map(|x|&x.2).eq(p.iter()){out.push([row[0].0,row[row.len()-1].1]);}
 }
 // Languages without inter-word spaces may use exact source character
 // matches. Charge the real source extent and never split alphabetic
 // words into invented meaning anchors.
 if out.is_empty()&&phrase.chars().any(|c|!c.is_ascii()&&c as u32>=0x3000)&&*remaining>=text.len()as u64{
  *remaining-=text.len()as u64;for(i,_)in text.match_indices(phrase){out.push([i,i+phrase.len()]);}
 }
 out
}
fn clauses(text:&str)->Vec<(usize,usize,&'static str)>{
 let mut out=Vec::new();let mut start=0;let mut pending=None;
 for(i,c)in text.char_indices(){let boundary=match c{'?'|'？'=>Some("question"),'!'|'！'=>Some("exclamation"),'.'|'。'=>Some("sentence"),';'|'；'|':'|'：'=>Some("clause"),','|'，'|'、'=>Some("continuation"),'\n'=>Some("paragraph"),_=>None};
  if let Some(kind)=boundary{if matches!(c,'.'|',' )&&text.get(..i).and_then(|p|p.chars().last()).is_some_and(|x|x.is_ascii_digit())&&text.get(i+c.len_utf8()..).and_then(|p|p.chars().next()).is_some_and(|x|x.is_ascii_digit()){continue;}pending=Some((i+c.len_utf8(),kind));}
  else if !c.is_whitespace(){if let Some((end,k))=pending.take(){if text[start..end].chars().any(|v|v.is_alphanumeric()){out.push((start,end,k));}start=i;}}
 }
 if let Some((end,k))=pending{if text[start..end].chars().any(|v|v.is_alphanumeric()){out.push((start,end,k));}start=end;}
 if start<text.len()&&text[start..].chars().any(|v|v.is_alphanumeric()){out.push((start,text.len(),"sentence"));}out
}
/// Keep complete source role spans together when choosing a breath group.
/// A long orthographic sentence can have several articulation groups; a
/// split is a byte-exact existing token boundary, never new spoken content.
fn articulation_groups(text:&str,accents:&[Value])->Vec<(usize,usize,&'static str)>{
 let mut out=Vec::new();
 for(a,b,terminal)in clauses(text){let ts=words(&text[a..b]).into_iter().map(|(x,y,w)|(x+a,y+a,w)).collect::<Vec<_>>();let mut first=0usize;let mut left=a;
  while ts.len().saturating_sub(first)>24{
   let lo=first+12;let hi=(first+22).min(ts.len()-2);let mut best=None::<(i32,usize)>;
   for i in lo..=hi{let cut=ts[i].0;if accents.iter().any(|r|r["sourceStartByte"].as_u64().unwrap_or(0)<cut as u64&&r["sourceEndByte"].as_u64().unwrap_or(0)>cut as u64){continue;}
    let edge=accents.iter().any(|r|r["sourceEndByte"].as_u64().is_some_and(|x|x>=ts[i-1].0 as u64&&x<=cut as u64));
    let score=if edge{12}else{0}-(i as i32-(first+17)as i32).abs();if best.is_none_or(|(x,_)|score>x){best=Some((score,i));}}
   let Some((_,i))=best else{break;};let cut=ts[i].0;if cut<=left{break;}out.push((left,cut,"breath"));left=cut;first=i;
  }
  out.push((left,b,terminal));
 }out
}
/// Preserve exact source-grounded language units already emitted by the
/// canonical shared response. Text extraction may remove only leading or
/// trailing material here; noncontiguous prose requires an independently
/// projected span map, never language inferred from output glyphs.
fn acoustic_clarification_suffix<'a>(s:&'a Interaction,answer:&'a str)->Option<(&'a str,&'a str,&'a Value)>{
 let r=&s.answers["actualNativeConditionalAcousticClarification"];if r["schema"]!="asterion.control.native-same-acoustic-path-meaning-clarification/1"||r["actualOriginalUtteranceSource"]!=s.source||r["actualFinalAnswerSha256"]!=hash(answer)||r["actualPriorAcceptedTranscriptAnswerPreserved"]!=true||r["otherCandidateAdmittedAsOwnerIntent"]!=false||r["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let (core,suffix)=answer.rsplit_once("\n\n")?;
 if r["actualOriginalCoreAnswerSha256"]!=hash(core)||r["actualClarificationTextSha256"]!=hash(suffix)||r["actualClarificationLanguage"]!=s.language||suffix.trim().is_empty(){return None;}Some((core,suffix,r))
}
fn canonical_speech_languages(s:&Interaction,answer:&str,text:&str)->Option<Value>{
 let a=&s.answers;let receipts=[&a["actualNativeDiscourseSpeechPresentation"],&a["actualResumableProofDiscourseProgram"]["speechPresentation"],&a["coherentTurnRealization"]["speechPresentation"],&a["actualSharedCompoundCommunication"]["speechPresentation"]];
 let positions=answer.match_indices(text).map(|(i,_)|i).collect::<Vec<_>>();let [origin]=positions.as_slice()else{return None;};let end=origin.checked_add(text.len())?;let mut candidates=BTreeMap::<String,Value>::new();
 let clarification=acoustic_clarification_suffix(s,answer);
 for r in receipts{
  let original=if r["finalAnswerSha256"]==hash(answer){answer}else if let Some((core,_,_))=clarification{if r["finalAnswerSha256"]==hash(core){core}else{continue;}}else{continue;};
  if r["schema"]!="asterion.control.exact-native-discourse-speech-presentation/1"||r["actualAllSourceLanguageSpansVerified"]!=true||r["sharedConversationIdentityPreserved"]!=true||r["playbackAuthorized"]!=false{continue;}
  let Some(rows)=r["exactSpeechUnits"].as_array()else{continue;};let mut units=Vec::new();let mut at=0usize;let mut valid=true;
  for row in rows{
   let Some((lo,hi))=row["exactFinalAnswerUtf8Span"][0].as_u64().zip(row["exactFinalAnswerUtf8Span"][1].as_u64())else{valid=false;break;};let (Ok(lo),Ok(hi))=(usize::try_from(lo),usize::try_from(hi))else{valid=false;break;};let Some(lang)=row["language"].as_str().filter(|l|matches!(*l,"en"|"fr"|"de"|"ja"))else{valid=false;break;};
   if lo<at||lo>=hi||original.get(lo..hi)!=row["text"].as_str()||original.get(at..lo).is_none_or(|t|!t.chars().all(char::is_whitespace)){valid=false;break;}at=hi;
   let start=lo.max(*origin);let stop=hi.min(end);if start<stop{let Some(part)=answer.get(start..stop)else{valid=false;break;};units.push(json!({"sourceStartByte":start-*origin,"sourceEndByte":stop-*origin,"language":lang,"actualExactSourceSpanSha256":hash(part)}));}
  }
  if !valid||original.get(at..).is_none_or(|t|!t.chars().all(char::is_whitespace)){continue;}
  // The actual localized repair suffix has an independently sealed native
  // source/language projection. Extending the core map preserves every
  // earlier canonical multilingual span rather than guessing its language.
  let mut suffix_pin=Value::Null;
  if original.len()!=answer.len(){
   let Some((core,suffix,proof))=clarification else{continue;};
   if core!=original{continue;}let start=answer.len().saturating_sub(suffix.len()).max(*origin);let stop=answer.len().min(end);
   if start<stop{let Some(part)=answer.get(start..stop)else{continue;};units.push(json!({"sourceStartByte":start-*origin,"sourceEndByte":stop-*origin,"language":proof["actualClarificationLanguage"],"actualExactSourceSpanSha256":hash(part)}));}
   suffix_pin=json!(hash(&proof.to_string()));
  }
  if units.is_empty(){continue;}
  // Distinct independently emitted language maps may disagree; no ranked
  // choice by output language or lexical guesses is allowed.
  let key=units.iter().map(|u|json!([u["sourceStartByte"],u["sourceEndByte"],u["language"]])).collect::<Vec<_>>();candidates.entry(json!(key).to_string()).or_insert_with(||json!({"schema":"asterion.control.canonical-speech-language-projection/1","actualFinalAnswerSha256":hash(answer),"actualSpeakableTextSha256":hash(text),"actualOriginalNativeSpeechPresentationSha256":hash(&r.to_string()),"actualQualifiedNativeAcousticClarificationSuffixSha256":suffix_pin,"actualOriginalSpeakableAnswerSpan":[origin,end],"actualExactLanguageUnits":units,"actualSourceLanguageSpansVerified":true,"sourceTextUnchangedForExpression":true,"newPlaybackOrExternalExecutionAuthorized":false}));
 }
 if candidates.len()==1{candidates.into_values().next()}else{None}
}
pub(super) fn plan(s:&mut Interaction,answer:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if s.phase!="done"||answer.is_empty()||answer.len()>16384||c.load(Ordering::Acquire){return Ok(Value::Null);}
 let text=prose(answer);if text.is_empty(){return Ok(Value::Null);}let exact_languages=canonical_speech_languages(s,answer,&text);if exact_languages.is_none()&&!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(Value::Null);}
 let mut anchors=Vec::new();let mut graph_stamp=None;let mut request_ids=Vec::new();
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);let mut anchor_work=(work/3).max(1).min(memory/768);
 if let Ok(Some((g,roots)))=meaning_context::response_graph(s){let encoded=serde_json::to_vec(&g).map_err(|e|e.to_string())?;graph_stamp=Some(asterion_store::persistence::hash(&encoded));anchors=collect_graph(&g,&roots,&mut anchor_work,c,text.len());request_ids=roots;}
 // The optional native communicative move is distinct from the original
 // proof graph. An exact accepted suffix can guide expressive cadence
 // without implying that a suggestion is a world fact or an authorized act.
 if let Some((identity,suffix))=super::source_presence_state::integrated_initiative(s,answer){anchors.push(Anchor{expression:identity,kind:"conditional".into(),phrase:suffix,proof:false,source_scope:"owner-approved-foreground-native-initiative-proposal".into()});}
 if let Some((_,suffix,receipt))=acoustic_clarification_suffix(s,answer){anchors.push(Anchor{expression:hash(&receipt.to_string()),kind:"alternatives".into(),phrase:suffix.into(),proof:false,source_scope:"exact-current-acoustic-path-conditional-native-meaning-repair".into()});}
 // Actual grammar realization frames may provide complete compositional
 // spans when translated or inflected terms do not literally match names.
 let program=&s.answers["actualMeaningCommunicativeProgram"];for group in program["actualAnswerGroups"].as_array().into_iter().flatten(){let Some(id)=group["answerExpression"].as_str()else{continue;};for row in group["actualClaimRealizations"].as_array().into_iter().flatten(){if let Some(t)=row["text"].as_str(){anchors.push(Anchor{expression:id.into(),kind:"answer".into(),phrase:t.into(),proof:true,source_scope:"actual-native-answer-realization".into()});}}}
 // The independently acquired proof-disourse engine emits exact
 // paragraph-to-proof-node mappings. Let speech stress the actual proof
 // continuation/explanation, not only lexical overlap with a query.
 let proof_discourse=&s.answers["actualResumableProofDiscourseProgram"]["program"];
 for paragraph in proof_discourse["paragraphs"].as_array().into_iter().flatten(){
  let Some(phrase)=paragraph["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
  let semantic=match paragraph["segment"].as_str(){Some("direct-answer")=>"answer",Some("logical-proof-step")=>"explanation",_=>"conditional"};
  for slot in paragraph["slots"].as_array().into_iter().flatten(){let Some(i)=slot.as_u64()else{continue;};if let Some(id)=proof_discourse["nodes"][i.to_string()]["belief"].as_str(){anchors.push(Anchor{expression:id.into(),kind:semantic.into(),phrase:phrase.into(),proof:semantic!="conditional",source_scope:"actual-native-proof-discourse-paragraph".into()});}}
 }
 for row in source_native_delivery_continuity::source_moves(s){
  let Some(phrase)=row["actualCompactSourceClaimText"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
  let semantic=match row["actualEpistemicDiscourseKind"].as_str(){Some("measured")=>"answer",Some("independent-native-inference")=>"explanation",Some("attributed")=>"attributed",Some("hypothetical-explanation")=>"hypothetical",_=>"conditional"};
  anchors.push(Anchor{expression:hash(&row["actualOriginalNativeSourceAtom"].to_string()),kind:semantic.into(),phrase:phrase.into(),proof:semantic=="answer",source_scope:"actual-compact-original-multimodal-source-meaning".into()});
 }
 let scene=if s.answers["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"].is_object(){&s.answers["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"]}else{&s.answers["actualNativeUnifiedVisualScene"]};
 let scene_proof=&scene["actualCanonicalMeaningGraphProof"];
 if scene_proof["schema"]=="asterion.control.native-unified-scene-meaning-proof/1"{
  if graph_stamp.is_none(){graph_stamp=scene_proof["actualCanonicalMeaningGraphDigest"].as_str().map(str::to_owned);}
  for row in scene_proof["actualSelectedSourceRelationProofs"].as_array().into_iter().flatten(){let Some(id)=row["actualOriginalSceneRelationId"].as_str()else{continue;};let r=&scene["relations"][id];let Some(phrase)=r["sourceRelation"].as_str()else{continue;};let kind=if r["status"]=="measured"||r["status"]=="derived"{"answer"}else{"attributed"};
   anchors.push(Anchor{expression:id.into(),kind:kind.into(),phrase:phrase.into(),proof:kind=="answer",source_scope:"actual-source-qualified-perceptual-relation".into()});
  }
  for row in scene["conceptCandidates"].as_array().into_iter().flatten(){if anchor_work==0{break;}anchor_work-=1;if let(Some(id),Some(phrase))=(row["id"].as_str(),row["phrase"].as_str()){anchors.push(Anchor{expression:id.into(),kind:"alternatives".into(),phrase:phrase.into(),proof:false,source_scope:"conditional-native-perceptual-role".into()});}}
 }
 if graph_stamp.is_none()&&anchors.is_empty()&&exact_languages.is_none(){return Ok(Value::Null);}
 let tokens=words(&text);let mut token_index=BTreeMap::<&str,Vec<usize>>::new();for(i,(_,_,word))in tokens.iter().enumerate(){token_index.entry(word.as_str()).or_default().push(i);}
 let priority=|a:&Anchor|usize::from(a.proof)*3+usize::from(a.kind!="request")*2+usize::from(a.kind=="contrast"||a.kind=="alternatives")*2;
 anchors.sort_by_key(|a|std::cmp::Reverse((priority(a),a.phrase.len())));
 let mut matching_work=(work/3).max(1);let mut focus=Vec::<(usize,[usize;2],Value)>::new();let max_candidates=(memory/1536).min(work.max(1))as usize;
 for a in &anchors{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native speech expression".into());}if matching_work==0||focus.len()>=max_candidates{break;}
  let rank=priority(a);
  for span in exact_spans(&text,&a.phrase,&tokens,&token_index,&mut matching_work){if focus.len()>=max_candidates{break;}focus.push((rank,span,json!({"sourceStartByte":span[0],"sourceEndByte":span[1],"actualMeaningExpressionId":a.expression,"actualSemanticRole":a.kind,"actualQualificationScope":a.source_scope,"actualProofBackedSurfaceAnchor":a.proof})));}
 }
 focus.sort_by_key(|r|std::cmp::Reverse((r.0,r.1[1]-r.1[0])));let mut occupied=BTreeMap::<usize,usize>::new();let mut accents=Vec::new();
 for(_,span,v)in focus{if occupied.range(..=span[0]).next_back().is_some_and(|(_,b)|*b>span[0])||occupied.range(span[0]..).next().is_some_and(|(a,_)|*a<span[1]){continue;}occupied.insert(span[0],span[1]);accents.push(v);}
 accents.sort_by_key(|r|r["sourceStartByte"].as_u64().unwrap_or(0));
 let delivery=meaning_context::current_voice_delivery(s).unwrap_or(Value::Null);let interruption=delivery["actualPriorReplyInterruption"].is_object();
 let presence=super::source_presence_state::speech_appraisal(s);let attentive_reserve=presence["sourceUncertainty"].as_f64().filter(|x|x.is_finite()).unwrap_or(0.5).clamp(0.,1.);
 let measured=|k:&str|presence[k].as_f64().filter(|x|(0.0..=1.0).contains(x));
 // Shared cognitive evidence and continuity, not an emotion detector or a
 // separate personality model. Only actual source-qualified appraisal can
 // condition the relative expressive style of a phrase.
 let appraisal=if presence["ownerEmotionOrSubjectiveFeelingInferred"]==false{
  measured("evidenceBackedProgress").zip(measured("sourceNovelty")).zip(measured("evidenceSeekingEngagement")).zip(measured("continuityEngagement")).zip(measured("cognitiveAttention")).zip(measured("continuityPrecision")).map(|(((((progress,novelty),interest),continuity),attention),precision)|(progress,novelty,(interest+continuity)/2.0,(attention+precision+attentive_reserve)/3.0))
 }else{None};
 let appraisal_digest=hash(&presence.to_string());
 let speech_preferences=super::dialogue::pragmatic_speech_preferences(s);let speech_preference_digest=hash(&speech_preferences.to_string());
 let mut segments=Vec::new();let mut previous_kind=String::new();
 for(i,(a,b,boundary))in articulation_groups(&text,&accents).into_iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native phrase expression".into());}let local=accents.iter().filter(|r|r["sourceStartByte"].as_u64().is_some_and(|n|n>=a as u64)&&r["sourceEndByte"].as_u64().is_some_and(|n|n<=b as u64)).collect::<Vec<_>>();
  let kinds=local.iter().filter_map(|r|r["actualSemanticRole"].as_str()).collect::<BTreeSet<_>>();let uncertain=kinds.iter().any(|x|matches!(*x,"modal"|"conditional"|"hypothetical"|"attributed"|"alternatives"));let contrast=kinds.contains("contrast");let dense=words(&text[a..b]).len()>22;
  let contour=if i==0&&interruption{"reorientation"}else if boundary=="question"{"open-question"}else if uncertain{"held-conditional"}else if contrast{"contrast-reset"}else if matches!(boundary,"continuation"|"clause"|"breath"){"continuing"}else{"completed"};
  let relationship=if i==0&&interruption{"restart-after-actual-owner-interruption"}else if i==0{"initial-source-utterance"}else if contour=="contrast-reset"{ "semantic-contrast"}else if previous_kind=="held-conditional"||uncertain{"conditional-continuation"}else if boundary=="breath"{"same-source-breath-group"}else{"ordinary-compositional-continuation"};
  let count=words(&text[a..b]).len();let focus_count=local.len();
  let(base_cadence,control,boundary_scale)=if let Some((progress,novelty,engagement,precision))=appraisal{
   let cadence=0.045*(precision-0.5)-0.04*(progress-0.5)+if uncertain{0.02*(attentive_reserve-0.5)}else{0.};
   let pitch=(1.0+0.22*(engagement-0.5)+0.12*(novelty-0.5)-0.10*(precision-0.5)+if contrast{0.06}else{0.}).clamp(0.8,1.25);
   let gain=(1.0+0.08*(progress-0.5)+0.10*(engagement-0.5)-0.07*(attentive_reserve-0.5)).clamp(0.85,1.15);
   let air=(1.0+0.16*(attentive_reserve-0.5)+0.06*(novelty-0.5)-0.08*(progress-0.5)).clamp(0.75,1.25);
   (cadence,json!({"actualSourceAppraisalSha256":appraisal_digest,"relativePitchExcursionScale":pitch,"relativeGainScale":gain,"relativeAirScale":air,"subjectiveEmotionOrSpeakerIdentityInferred":false}),
    1.0+0.24*(attentive_reserve-0.5)+0.10*(precision-0.5))
  }else{(0.,Value::Null,1.)};
  let duration=(1.0+if uncertain{0.06}else{0.0}+if dense{0.045}else{0.0}+if i==0&&interruption{0.05}else{0.0}+if uncertain{0.03*attentive_reserve}else{0.0}+((focus_count as f64/count.max(1)as f64).min(0.25))*0.12+base_cadence).clamp(0.90,1.15);
  previous_kind=contour.into();let pause=(match boundary{"paragraph"=>230.0,"breath"=>125.0,"sentence"|"question"|"exclamation"=>150.0,"clause"=>110.0,_=>70.0}*boundary_scale).round().clamp(40.,260.)as u64;
  segments.push(json!({"sourceStartByte":a,"sourceEndByte":b,"phraseOrdinal":i,"surfaceBoundary":boundary,"semanticPhraseContour":contour,"conditionalDiscoursePhraseRelationship":relationship,"actualSourceTokenCount":count,"actualAlignedMeaningExpressionIds":local.iter().filter_map(|r|r["actualMeaningExpressionId"].as_str()).collect::<Vec<_>>(),"conditionalDurationScale":duration,"conditionalBoundaryPauseMs":pause,"actualSourceCognitiveProsodicControl":control,"actualSemanticConstraintNotEmotionClassification":true}));
 }
 let receipt=json!({"schema":"asterion.control.native-semantic-speech-expression/1","actualOriginalAnswerSha256":hash(answer),"actualSpeakableTextSha256":hash(&text),"actualAcceptedMeaningGraphDigest":graph_stamp,"actualCurrentRequestExpressionIds":request_ids,"actualResponseLanguage":s.language,"actualCanonicalSpeechLanguageProjection":exact_languages,"actualSourceSpeechDeliveryPreferenceBindings":speech_preferences,"actualSourceSpeechDeliveryPreferenceBindingsSha256":speech_preference_digest,"actualSourceSpeechDeliveryPreferenceChangesWordsOrVoiceIdentity":false,"sourceSpeechPhrases":segments,"actualPriorSourceDeliveryContext":if interruption{delivery["actualPriorReplyInterruption"].clone()}else{Value::Null},"actualFinalAcousticMeaningComparison":delivery["actualFinalAcousticMeaningComparison"].clone(),"previousReplyFullyHeardAssumed":false,"actualSharedNativePresenceAppraisal":presence,"actualMeaningAlignedFocusSpans":accents,"sourceTextUnchangedForExpression":true,"spokenContentOrEmotionalFidelityQualified":false,"externalEffectsAuthorized":false});
 if crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12{return Ok(Value::Null);}source_native_delivery_continuity::remember(s,&receipt,&text,grant,c)?;Ok(receipt)
}
