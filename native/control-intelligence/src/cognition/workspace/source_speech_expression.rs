//! Speech realization from the same accepted native meaning graph and exact
//! answer surface. Content is never regenerated; expression controls pacing,
//! focus and boundaries. All contours are compositional engineering proposals,
//! not acquired speaker emotion, voice fidelity, or intelligibility.
use super::*;
use semantic::meaning_graph::{Expression,MeaningGraph,ContextLinkKind};
#[path="source_host_interruption_observation.rs"] mod source_host_interruption_observation;
#[path="source_native_delivery_continuity.rs"] mod source_native_delivery_continuity;
#[path="source_native_realtime_voice_transition.rs"] mod source_native_realtime_voice_transition;
pub(super) fn interrupted_native_delivery_context(s:&Interaction)->Value{
 // A new physical owner interruption outranks remembered pending work. If
 // its exact former meaning cannot be recovered, do not silently substitute
 // an older independent interruption.
 let delivered=source_host_interruption_observation::current_delivery(s);
 if delivered["actualPriorReplyInterruption"].is_object(){
  if delivered["actualPriorReplyInterruption"]["actualNativeInterruptedHostStage"]=="forming-with-progressive-delivery"{let exact=source_native_delivery_continuity::immediate(s);if exact.is_object(){return exact;}}
  if matches!(delivered["actualPriorReplyInterruption"]["actualNativeInterruptedHostStage"].as_str(),Some("forming-response"|"forming-with-progressive-delivery")){return source_native_realtime_voice_transition::current_context(s);}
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
   let Some((_,facts))=s.evidence.original_voice_facts().find(|(r,_)|*r==root)else{continue;};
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
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{let mut out=source_native_delivery_continuity::surviving_after_retraction(s,removed);out.extend(source_native_realtime_voice_transition::surviving_after_retraction(s,removed));let offer=&s.discourse[PROGRESSIVE];if progressive_scope_for(s,offer,false)&&super::source_presence_state::value_disjoint(offer,removed){out.insert(PROGRESSIVE.into(),offer.clone());let final_binding=&s.discourse[PROGRESSIVE_FINAL];if final_binding["actualOriginalProofPrefixDigest"]==offer["actualExactNativeProofPrefix"]["digest"]&&super::source_presence_state::value_disjoint(final_binding,removed){out.insert(PROGRESSIVE_FINAL.into(),final_binding.clone());}}out}
pub(super) fn retained_delivery_roots(s:&Interaction)->BTreeSet<String>{let mut roots=source_native_delivery_continuity::roots(s);roots.extend(source_native_realtime_voice_transition::roots(s));let offer=&s.discourse[PROGRESSIVE];if progressive_scope_for(s,offer,false){roots.extend(offer["actualExactNativeProofPrefix"]["body"]["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}roots}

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
/// Joint source answer groups are discourse scopes, not lexical stress
/// anchors. A factorized answer can carry many exact claims in one scope
/// without pretending that each claim was independently pronounced.
fn semantic_regions(s:&Interaction,text:&str)->Vec<Value>{
 let mut candidates=Vec::<(usize,usize,String,String)>::new();
 let mut add=|id:&str,kind:&str,phrase:&str|{if phrase.trim().is_empty(){return;}let positions=text.match_indices(phrase).map(|(i,_)|i).collect::<Vec<_>>();if let [a]=positions.as_slice(){candidates.push((*a,*a+phrase.len(),id.into(),kind.into()));}};
 let program=&s.answers["actualMeaningCommunicativeProgram"];
 if program["allCurrentAnswerBindingsRealized"]==true&&program["allOriginalQueryRelationsRealized"]==true&&program["externalEffectsAuthorized"]==false{
  for group in program["actualAnswerGroups"].as_array().into_iter().flatten(){if let(Some(id),Some(phrase))=(group["answerExpression"].as_str(),group["actualSyntaxComposition"]["text"].as_str()){add(id,"joint-source-answer-scope",phrase);}}
 }
 for paragraph in s.answers["actualResumableProofDiscourseProgram"]["program"]["paragraphs"].as_array().into_iter().flatten(){if let Some(phrase)=paragraph["text"].as_str(){add(&hash(&paragraph.to_string()),"proof-discourse-paragraph",phrase);}}
 candidates.sort_by_key(|(a,b,id,_)|(b-a,*a,id.clone()));let mut regions=Vec::new();let mut occupied=BTreeMap::<usize,usize>::new();
 for(a,b,id,kind)in candidates{if occupied.range(..=a).next_back().is_some_and(|(_,v)|*v>a)||occupied.range(a..).next().is_some_and(|(v,_)|*v<b){continue;}occupied.insert(a,b);regions.push(json!({"actualSemanticDiscourseRegionId":hash(&json!([id,a,b,kind]).to_string()),"actualOriginalNativeGroupIdentity":id,"actualRegionKind":kind,"sourceStartByte":a,"sourceEndByte":b,"actualExactTextSha256":hash(&text[a..b]),"individualClaimReplayNotInferred":true}));}
 // The complete actual reply is an independent fallback scope when the
 // source parser did not expose a finer verified compositional region.
 regions.sort_by_key(|r|r["sourceStartByte"].as_u64().unwrap_or(0));regions.push(json!({"actualSemanticDiscourseRegionId":hash(&json!(["actual-answer",hash(text)]).to_string()),"actualOriginalNativeGroupIdentity":hash(text),"actualRegionKind":"complete-actual-reply-fallback","sourceStartByte":0,"sourceEndByte":text.len(),"actualExactTextSha256":hash(text),"individualClaimReplayNotInferred":true}));regions
}
/// Adapt the relative pace to actual within-capture acoustic activity
/// intervals in the current accepted utterance. This is measured activity
/// timing, not word alignment, owner emotion, identity or imitation.
fn current_delivery_cadence(s:&Interaction,delivery:&Value)->Option<Value>{
 let root=delivery["actualVoiceSourceRoot"].as_str()?;let(_,facts)=s.evidence.original_voice_facts().find(|(r,_)|*r==root)?;
 let capture=facts.iter().find(|f|delivery["actualAcceptedCaptureFactId"].as_str()==Some(f.id.as_str())&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time))?;let candidate=facts.iter().find(|f|delivery["actualFinalCandidateFactId"].as_str()==Some(f.id.as_str())&&f.epistemic==Epistemic::Hypothesis&&!f.atom.negative&&f.valid.contains(s.time))?;
 let pcm=&capture.atom.arguments.get(1)?["actualForegroundPcmCaptureReceipt"];let rec=candidate.atom.arguments.get(1)?;let revision=&rec["actualNativeAcousticPrefixRevision"];let timing=&revision["actualNativeTurnTakingReceipt"];
 if rec["actualNativeUtteranceSource"]!=s.source||pcm["actualPcm16LittleEndianSha256"]!=delivery["actualOriginalPcmSha256"]||!super::source_native_voice_revision::validated(revision,pcm,rec)||!super::source_native_voice_revision::turn_timing_valid(timing,pcm){return None;}
 let rate=pcm["actualSampleRateHz"].as_u64()?;if rate==0{return None;}let mut intervals=BTreeMap::<u64,u64>::new();for row in timing["actualNativeAcousticActivityEndCandidates"].as_array()?{let(Some(a),Some(b))=(row["actualNativeActivityStartSourceFrame"].as_u64(),row["actualNativeLastActiveEndSourceFrame"].as_u64())else{continue;};if a<b{intervals.entry(a).and_modify(|end|*end=(*end).max(b)).or_insert(b);}}
 let mut end=0;let mut gaps=Vec::new();for(a,b)in intervals{if end>0&&a>end{gaps.push(a.saturating_sub(end).saturating_mul(1000)/rate);}end=end.max(b);}
 if gaps.len()<2{return None;}gaps.sort_unstable();let median=gaps[(gaps.len()-1)/2];let variability=gaps[gaps.len()*3/4].saturating_sub(gaps[gaps.len()/4]);
 let proofs=s.evidence.original_visual_fact_proofs(&candidate.id,&BTreeSet::from([root.into()]),s.time);let [(r,pin)]=proofs.as_slice()else{return None;};
 Some(json!({"schema":"asterion.control.native-current-acoustic-cadence/1","actualOriginalVoiceSourceRoot":r,"actualOriginalCandidateFactId":candidate.id,"actualOriginalCandidateFactDigest":pin,"actualOriginalPcmSha256":pcm["actualPcm16LittleEndianSha256"],"actualOriginalTurnTimingReceiptSha256":hash(&timing.to_string()),"actualSeparatedAcousticActivityGapCount":gaps.len(),"actualMedianConditionalAcousticGapMs":median,"actualInterquartileConditionalGapExtentMs":variability,"relativeBoundaryCadenceScale":(1.+((median as f64-180.)/1200.)).clamp(0.86,1.17),"actualAcousticActivityNotWordTimingOrOwnerIdentity":true,"newCaptureOrExecutionAuthorized":false}))
}
/// Preserve exact source-grounded language units already emitted by the
/// canonical shared response. Text extraction may remove only leading or
/// trailing material here; noncontiguous prose requires an independently
/// projected span map, never language inferred from output glyphs.
fn acoustic_clarification_suffix<'a>(s:&'a Interaction,answer:&'a str)->Option<(&'a str,&'a str,&'a Value)>{
 let primary=&s.answers["actualNativeConditionalAcousticClarification"];let cross=&s.answers["actualNativeCrossLanguageAcousticMeaningClarification"];
 let r=if primary["schema"]=="asterion.control.native-same-acoustic-path-meaning-clarification/1"{primary}else if cross["schema"]=="asterion.control.native-cross-language-acoustic-meaning-clarification/1"&&cross["actualCurrentOwnerMustRestateOrType"]==true{cross}else{return None;};
 if r["actualOriginalUtteranceSource"]!=s.source||r["actualFinalAnswerSha256"]!=hash(answer)||r["actualPriorAcceptedTranscriptAnswerPreserved"]!=true||r["otherCandidateAdmittedAsOwnerIntent"]!=false||r["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let (core,suffix)=answer.rsplit_once("\n\n")?;
 if r["actualOriginalCoreAnswerSha256"]!=hash(core)||r["actualClarificationTextSha256"]!=hash(suffix)||r["actualClarificationLanguage"]!=s.language||suffix.trim().is_empty(){return None;}Some((core,suffix,r))
}
pub(super) fn generated_source_language_fragment(text:&str,locale:&str)->Value{
 if text.is_empty()||!matches!(locale,"en"|"fr"|"de"|"ja"){return Value::Null;}
 json!({"text":text,"actualExactNativeSourceSurfaceSha256":hash(text),"actualExactNativeGeneratedLanguageUnits":true,"actualExactSourceGeneratedConnective":true,"actualSpeechUnits":[{"text":text,"language":locale,"exactFinalAnswerUtf8Span":[0,text.len()]}]})
}
/// Project independently produced native leaf realizations into the exact
/// final explanatory surface. English connective prose is emitted by the
/// source discourse composer itself; retained arbitrary source surfaces and
/// quoted literals have only an explicit pronunciation context, not a proven
/// language or a translation. Never promote one to an exact language claim.
pub(super) fn source_explanation_language_map(text:&str,fragments:&[Value],attributed:&[Value],origin:&Value)->Option<Value>{
 if text.is_empty(){return None;}
 #[derive(Clone,PartialEq,Eq)]
 struct Route{language:String,verified:bool,source:Option<String>}
 let default=Route{language:"en".into(),verified:true,source:None};
 let mut positions=vec![default;text.len()];
 let locate=|raw:&str|->Vec<(usize,usize)>{if raw.is_empty(){return vec![];}text.match_indices(raw).map(|(i,v)|(i,i+v.len())).collect()};
 let context=|part:&str,pin:&Value|Route{language:"en".into(),verified:false,source:Some(hash(&json!([hash(part),pin]).to_string()))};
 // A retained response can have unsupported literal or mixed-language
 // parts. Its exact bytes are retained, but its source language is unknown.
 for row in attributed{let Some(raw)=row["text"].as_str()else{continue;};let mut route=context(raw,&row["origin"]);if let Some(locale)=row["actualPronunciationContextLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")){route.language=locale.into();}for(a,b)in locate(raw){positions[a..b].fill(route.clone());}}
 let mut assigned=vec![false;text.len()];
 for fragment in fragments{
  let Some(raw)=fragment["text"].as_str()else{continue;};if fragment["actualExactNativeGeneratedLanguageUnits"]!=true||fragment["actualExactNativeSourceSurfaceSha256"]!=hash(raw){continue;}
  let trimmed=raw.trim_end_matches(['.','!','?','。','！','？']);if trimmed.is_empty(){continue;}
  let contains=fragment["actualFinalSourceSurfaceContainer"].as_str().map(locate);let restricted=|v:&str|{let mut spans=locate(v);if let Some(scopes)=&contains{spans.retain(|(a,b)|scopes.iter().any(|(lo,hi)|a>=lo&&b<=hi));}spans};let spans=restricted(raw);let (spans,extent)=if spans.is_empty(){(restricted(trimmed),trimmed.len())}else{(spans,raw.len())};
  let Some(units)=fragment["actualSpeechUnits"].as_array()else{continue;};let mut at=0usize;let mut local=vec![];let mut valid=true;
  for unit in units{let(Some(a),Some(b),Some(locale))=(unit["exactFinalAnswerUtf8Span"][0].as_u64().and_then(|n|usize::try_from(n).ok()),unit["exactFinalAnswerUtf8Span"][1].as_u64().and_then(|n|usize::try_from(n).ok()),unit["language"].as_str().filter(|l|matches!(*l,"en"|"fr"|"de"|"ja")))else{valid=false;break;};if a!=at||a>=b||raw.get(a..b)!=unit["text"].as_str(){valid=false;break;}at=b;let verified=unit["actualOriginalLanguageVerified"]!=false;let source=if verified{None}else{let Some(pin)=unit["actualSourceSurfaceOriginDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))else{valid=false;break;};if unit["actualSourceSurfacePronunciationContextOnly"]!=true{valid=false;break;}Some(pin.to_owned())};if a<extent{local.push((a,b.min(extent),Route{language:locale.into(),verified,source}));}}
  if !valid||at!=raw.len(){continue;}
  for(start,_)in spans{for(a,b,route)in &local{let lo=start+*a;let hi=start+*b;if (lo..hi).any(|i|assigned[i]&&positions[i]!=*route){return None;}positions[lo..hi].fill(route.clone());assigned[lo..hi].fill(true);}}
 }
 // Source-label and original utterance quotation spans are not independently
 // identified lexical pronunciations. Keep the surrounding route solely as
 // their pronunciation context, and retain an exact literal origin digest.
 let mut open:Option<(usize,char)>=None;for(i,ch)in text.char_indices(){match(ch,open){
  ('‘'|'“'|'«'|'„'|'「'|'『',None)=>open=Some((i+ch.len_utf8(),match ch{'‘'=>'’','“'=>'”','«'=>'»','„'=>'“','「'=>'」',_=>'』'})),
  (_,Some((a,end)))if ch==end=>{if a<i{let Some(part)=text.get(a..i)else{return None;};let mut route=context(part,origin);route.language=positions[a].language.clone();positions[a..i].fill(route);}open=None;},
  _=>{}
 }}
 if let Some((a,_))=open{if a<text.len(){let part=text.get(a..)?;let mut route=context(part,origin);route.language=positions[a].language.clone();positions[a..].fill(route);}}
 let mut units=Vec::new();let mut at=0usize;while at<positions.len(){let route=&positions[at];let b=positions[at..].iter().position(|v|v!=route).map(|n|at+n).unwrap_or(text.len());let part=text.get(at..b)?;units.push(json!({"exactFinalAnswerUtf8Span":[at,b],"text":part,"language":route.language,"actualOriginalLanguageVerified":route.verified,"actualSourceSurfacePronunciationContextOnly":!route.verified,"actualSourceSurfaceOriginDigest":route.source,"actualExactSourceSpanSha256":hash(part)}));at=b;}
 let all=positions.iter().all(|v|v.verified);
 let languages=positions.iter().map(|v|v.language.as_str()).collect::<BTreeSet<_>>();
 Some(json!({"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":hash(text),"exactSpeechUnits":units,"actualAllSourceLanguageSpansVerified":all,"actualExactLanguageOrExplicitPronunciationContextCoverage":true,"actualUnqualifiedSourceSurfacePronunciationContextsRetained":!all,"homogeneousLanguage":if all&&languages.len()==1{languages.iter().next().copied()}else{None},"mixedLanguage":!all||languages.len()>1,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false}))
}
/// Append only a caller-identified independently generated English suffix;
/// the old exact answer bytes and language evidence have not changed.
pub(super) fn extend_source_explanation_map(map:&Value,original:&str,final_text:&str)->Option<Value>{
 if map["finalAnswerSha256"]!=hash(original)||!final_text.starts_with(original){return None;}
 let mut r=map.clone();if original.len()<final_text.len(){let tail=final_text.get(original.len()..)?;r["exactSpeechUnits"].as_array_mut()?.push(json!({"exactFinalAnswerUtf8Span":[original.len(),final_text.len()],"text":tail,"language":"en","actualOriginalLanguageVerified":true,"actualExactSourceSpanSha256":hash(tail)}));if r["homogeneousLanguage"]!="en"{r["homogeneousLanguage"]=Value::Null;r["mixedLanguage"]=json!(true);}}
 r["finalAnswerSha256"]=json!(hash(final_text));Some(r)
}
fn project_exact_presentation_suffix(receipt:&Value,suffix:&str,offset:usize,origin:usize,end:usize,units:&mut Vec<Value>)->Option<()>{
 if receipt["schema"]!="asterion.control.exact-native-discourse-speech-presentation/1"||receipt["finalAnswerSha256"]!=hash(suffix)||receipt["sharedConversationIdentityPreserved"]!=true||receipt["playbackAuthorized"]!=false||(receipt["actualAllSourceLanguageSpansVerified"]!=true&&receipt["actualExactLanguageOrExplicitPronunciationContextCoverage"]!=true){return None;}
 let rows=receipt["exactSpeechUnits"].as_array()?;let mut at=0usize;for row in rows{
  let a=usize::try_from(row["exactFinalAnswerUtf8Span"][0].as_u64()?).ok()?;let b=usize::try_from(row["exactFinalAnswerUtf8Span"][1].as_u64()?).ok()?;let part=suffix.get(a..b)?;let locale=row["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))?;
  if a<at||a>=b||row["text"]!=part||!suffix.get(at..a)?.chars().all(char::is_whitespace){return None;}at=b;
  let verified=row["actualOriginalLanguageVerified"]!=false&&(receipt["actualAllSourceLanguageSpansVerified"]==true||row["actualOriginalLanguageVerified"]==true);
  if !verified&&(row["actualSourceSurfacePronunciationContextOnly"]!=true||row["actualSourceSurfaceOriginDigest"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))||row["actualExactSourceSpanSha256"]!=hash(part)){return None;}
  let lo=(offset+a).max(origin);let hi=(offset+b).min(end);if lo<hi{let part=suffix.get(lo-offset..hi-offset)?;units.push(json!({"sourceStartByte":lo-origin,"sourceEndByte":hi-origin,"language":locale,"actualExactSourceSpanSha256":hash(part),"actualOriginalLanguageVerified":verified,"actualSourceSurfacePronunciationContextOnly":!verified,"actualSourceSurfaceOriginDigest":row["actualSourceSurfaceOriginDigest"]}));}
 }
 if !suffix.get(at..)?.chars().all(char::is_whitespace){return None;}Some(())
}
fn canonical_speech_languages(s:&Interaction,answer:&str,text:&str,additional:Option<&Value>)->Option<Value>{
 let a=&s.answers;let mut receipts=vec![&a["actualNativeDiscourseSpeechPresentation"],&a["actualResumableProofDiscourseProgram"]["speechPresentation"],&a["coherentTurnRealization"]["speechPresentation"],&a["actualSharedCompoundCommunication"]["speechPresentation"]];if let Some(extra)=additional{receipts.push(extra);}
 let positions=answer.match_indices(text).map(|(i,_)|i).collect::<Vec<_>>();let [origin]=positions.as_slice()else{return None;};let end=origin.checked_add(text.len())?;let mut candidates=BTreeMap::<String,Value>::new();
 let clarification=acoustic_clarification_suffix(s,answer);let initiative=super::source_presence_state::integrated_initiative_speech(s,answer);
 for r in receipts{
  let original=if r["finalAnswerSha256"]==hash(answer){answer}else if let Some((core,_,_))=clarification{if r["finalAnswerSha256"]==hash(core){core}else{continue;}}else if let Some((core,_,_))=initiative{if r["finalAnswerSha256"]==hash(core){core}else{continue;}}else{continue;};
  if r["schema"]!="asterion.control.exact-native-discourse-speech-presentation/1"||(r["actualAllSourceLanguageSpansVerified"]!=true&&r["actualExactLanguageOrExplicitPronunciationContextCoverage"]!=true)||r["sharedConversationIdentityPreserved"]!=true||r["playbackAuthorized"]!=false{continue;}
  let Some(rows)=r["exactSpeechUnits"].as_array()else{continue;};let mut units=Vec::new();let mut at=0usize;let mut valid=true;
  for row in rows{
   let Some((lo,hi))=row["exactFinalAnswerUtf8Span"][0].as_u64().zip(row["exactFinalAnswerUtf8Span"][1].as_u64())else{valid=false;break;};let (Ok(lo),Ok(hi))=(usize::try_from(lo),usize::try_from(hi))else{valid=false;break;};let Some(lang)=row["language"].as_str().filter(|l|matches!(*l,"en"|"fr"|"de"|"ja"))else{valid=false;break;};
   if lo<at||lo>=hi||original.get(lo..hi)!=row["text"].as_str()||original.get(at..lo).is_none_or(|t|!t.chars().all(char::is_whitespace)){valid=false;break;}at=hi;
   let start=lo.max(*origin);let stop=hi.min(end);if start<stop{let Some(part)=answer.get(start..stop)else{valid=false;break;};let verified=row["actualOriginalLanguageVerified"]!=false&&(r["actualAllSourceLanguageSpansVerified"]==true||row["actualOriginalLanguageVerified"]==true);if !verified&&(row["actualSourceSurfacePronunciationContextOnly"]!=true||row["actualSourceSurfaceOriginDigest"].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit()))||row["actualExactSourceSpanSha256"]!=hash(original.get(lo..hi).unwrap_or(""))){valid=false;break;}units.push(json!({"sourceStartByte":start-*origin,"sourceEndByte":stop-*origin,"language":lang,"actualExactSourceSpanSha256":hash(part),"actualOriginalLanguageVerified":verified,"actualSourceSurfacePronunciationContextOnly":!verified,"actualSourceSurfaceOriginDigest":row["actualSourceSurfaceOriginDigest"]}));}
  }
  if !valid||original.get(at..).is_none_or(|t|!t.chars().all(char::is_whitespace)){continue;}
  // The actual localized repair suffix has an independently sealed native
  // source/language projection. Extending the core map preserves every
  // earlier canonical multilingual span rather than guessing its language.
  let mut suffix_pin=Value::Null;let mut initiative_pin=Value::Null;
  if original.len()!=answer.len()&&initiative.is_some(){
   let Some((core,suffix,proof))=initiative else{continue;};if core!=original{continue;}let base=answer.len().saturating_sub(suffix.len());if project_exact_presentation_suffix(&proof["actualInitiativeSpeechPresentation"],suffix,base,*origin,end,&mut units).is_none(){continue;}initiative_pin=json!(hash(&proof.to_string()));
  }else if original.len()!=answer.len(){
   let Some((core,suffix,proof))=clarification else{continue;};
   if core!=original{continue;}let base=answer.len().saturating_sub(suffix.len());
   if proof["schema"]=="asterion.control.native-cross-language-acoustic-meaning-clarification/1"{
    let Some(rows)=proof["actualClarificationExactLanguageUnits"].as_array()else{continue;};let mut at=0;let mut valid=true;
    for row in rows{let(Some(a),Some(b),Some(locale))=(row["sourceStartByte"].as_u64().and_then(|v|usize::try_from(v).ok()),row["sourceEndByte"].as_u64().and_then(|v|usize::try_from(v).ok()),row["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")))else{valid=false;break;};
     if a!=at||a>=b||suffix.get(a..b).is_none_or(|part|row["actualExactSourceSpanSha256"]!=hash(part)){valid=false;break;}at=b;
     let start=(base+a).max(*origin);let stop=(base+b).min(end);if start<stop{let Some(part)=answer.get(start..stop)else{valid=false;break;};units.push(json!({"sourceStartByte":start-*origin,"sourceEndByte":stop-*origin,"language":locale,"actualExactSourceSpanSha256":hash(part),"actualOriginalLanguageVerified":true}));}
    }if !valid||at!=suffix.len(){continue;}
   }else{let start=base.max(*origin);let stop=answer.len().min(end);if start<stop{let Some(part)=answer.get(start..stop)else{continue;};units.push(json!({"sourceStartByte":start-*origin,"sourceEndByte":stop-*origin,"language":proof["actualClarificationLanguage"],"actualExactSourceSpanSha256":hash(part),"actualOriginalLanguageVerified":true}));}}
   suffix_pin=json!(hash(&proof.to_string()));
  }
  if units.is_empty(){continue;}
  // Distinct independently emitted language maps may disagree; no ranked
  // choice by output language or lexical guesses is allowed.
  let key=units.iter().map(|u|json!([u["sourceStartByte"],u["sourceEndByte"],u["language"],u["actualOriginalLanguageVerified"],u["actualSourceSurfaceOriginDigest"]])).collect::<Vec<_>>();let all_verified=units.iter().all(|v|v["actualOriginalLanguageVerified"]!=false);candidates.entry(json!(key).to_string()).or_insert_with(||json!({"schema":"asterion.control.canonical-speech-language-projection/1","actualFinalAnswerSha256":hash(answer),"actualSpeakableTextSha256":hash(text),"actualOriginalNativeSpeechPresentationSha256":hash(&r.to_string()),"actualQualifiedNativeAcousticClarificationSuffixSha256":suffix_pin,"actualQualifiedNativePresenceInitiativeSuffixSha256":initiative_pin,"actualOriginalSpeakableAnswerSpan":[origin,end],"actualExactLanguageUnits":units,"actualSourceLanguageSpansVerified":all_verified,"actualExactLanguageOrExplicitPronunciationContextCoverage":true,"sourceTextUnchangedForExpression":true,"newPlaybackOrExternalExecutionAuthorized":false}));
 }
 if candidates.len()==1{candidates.into_values().next()}else{None}
}
pub(super) fn plan(s:&mut Interaction,answer:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{plan_impl(s,answer,grant,c,None,true)}
fn plan_impl(s:&mut Interaction,answer:&str,grant:&Value,c:&AtomicBool,exact_presentation:Option<&Value>,remember_delivery:bool)->Result<Value,String>{
 if remember_delivery&&s.phase!="done"||answer.is_empty()||answer.len()>16384||c.load(Ordering::Acquire){return Ok(Value::Null);}
 let text=prose(answer);if text.is_empty(){return Ok(Value::Null);}let exact_languages=canonical_speech_languages(s,answer,&text,exact_presentation);if exact_languages.is_none()&&!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(Value::Null);}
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
 let regions=semantic_regions(s,&text);let regions_digest=hash(&json!(regions).to_string());let cadence=current_delivery_cadence(s,&delivery).unwrap_or(Value::Null);let cadence_digest=hash(&cadence.to_string());
 let source_boundary_scale=cadence["relativeBoundaryCadenceScale"].as_f64().filter(|v|(0.86..=1.17).contains(v)).unwrap_or(1.);

 let presence=super::source_presence_state::speech_appraisal(s);let attentive_reserve=presence["sourceUncertainty"].as_f64().filter(|x|x.is_finite()).unwrap_or(0.5).clamp(0.,1.);
 let measured=|k:&str|presence[k].as_f64().filter(|x|(0.0..=1.0).contains(x));
 // Shared cognitive evidence and continuity, not an emotion detector or a
 // separate personality model. Only actual source-qualified appraisal can
 // condition the relative expressive style of a phrase.
 let appraisal=if presence["ownerEmotionOrSubjectiveFeelingInferred"]==false{
  measured("evidenceBackedProgress").zip(measured("sourceNovelty")).zip(measured("evidenceSeekingEngagement")).zip(measured("continuityEngagement")).zip(measured("cognitiveAttention")).zip(measured("continuityPrecision")).map(|(((((progress,novelty),interest),continuity),attention),precision)|(progress,novelty,(interest+continuity)/2.0,(attention+precision+attentive_reserve)/3.0))
 }else{None};
 let contextual_reorientation=presence["actualCurrentRevisionRequiresExpressiveReorientation"]==true;
 let continuing_context=presence["actualContextLinkedExperienceMass"].as_f64().is_some_and(|v|v>0.)&&!contextual_reorientation;
 let appraisal_digest=hash(&presence.to_string());
 let speech_preferences=super::dialogue::pragmatic_speech_preferences(s);let speech_preference_digest=hash(&speech_preferences.to_string());
 let mut segments=Vec::new();let mut previous_kind=String::new();let mut previous_group=String::new();let mut register=1.025f64;
 let groups=articulation_groups(&text,&accents);let group_count=groups.len();
 for(i,(a,b,boundary))in groups.into_iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native phrase expression".into());}let local=accents.iter().filter(|r|r["sourceStartByte"].as_u64().is_some_and(|n|n>=a as u64)&&r["sourceEndByte"].as_u64().is_some_and(|n|n<=b as u64)).collect::<Vec<_>>();
  let kinds=local.iter().filter_map(|r|r["actualSemanticRole"].as_str()).collect::<BTreeSet<_>>();let uncertain=kinds.iter().any(|x|matches!(*x,"modal"|"conditional"|"hypothetical"|"attributed"|"alternatives"));let contrast=kinds.contains("contrast");let dense=words(&text[a..b]).len()>22;
  let contour=if i==0&&(interruption||contextual_reorientation){"reorientation"}else if boundary=="question"{"open-question"}else if uncertain{"held-conditional"}else if contrast{"contrast-reset"}else if matches!(boundary,"continuation"|"clause"|"breath"){"continuing"}else{"completed"};
  let relationship=if i==0&&interruption{"restart-after-actual-owner-interruption"}else if i==0&&contextual_reorientation{"reorientation-after-actual-semantic-correction"}else if i==0&&continuing_context{"continuing-independently-linked-context"}else if i==0{"initial-source-utterance"}else if contour=="contrast-reset"{ "semantic-contrast"}else if previous_kind=="held-conditional"||uncertain{"conditional-continuation"}else if boundary=="breath"{"same-source-breath-group"}else{"ordinary-compositional-continuation"};
  let count=words(&text[a..b]).len();let focus_count=local.len();
  let region=regions.iter().filter(|r|{let x=r["sourceStartByte"].as_u64().unwrap_or(0)as usize;let y=r["sourceEndByte"].as_u64().unwrap_or(0)as usize;r["actualRegionKind"]!="complete-actual-reply-fallback"&&b.min(y).saturating_sub(a.max(x))*2>=b-a}).min_by_key(|r|r["sourceEndByte"].as_u64().unwrap_or(0).saturating_sub(r["sourceStartByte"].as_u64().unwrap_or(0))).or_else(||regions.last());
  let region_id=region.and_then(|r|r["actualSemanticDiscourseRegionId"].as_str()).unwrap_or("");let same_group=i>0&&previous_group==region_id;
  // Progressive register within one discourse scope, resetting modestly
  // only at a real semantic change/contrast/owner interruption. The renderer
  // realizes this trajectory on actual phrase sample extents, not byte time.
  let register_start=if i==0{if interruption||contextual_reorientation{1.035}else if continuing_context{1.0}else{1.025}}else if !same_group||contrast{(register+0.026).clamp(1.015,1.075)}else{register};
  let decline=if contour=="open-question"||uncertain{0.003}else if boundary=="breath"||boundary=="continuation"{0.008}else{0.014};
  let register_end=if i+1==group_count&&!uncertain&&contour!="open-question"{(register_start-decline-0.007).max(0.94)}else{(register_start-decline).max(0.94)};
  register=register_end;previous_group=region_id.into();
  let(base_cadence,control,boundary_scale)=if let Some((progress,novelty,engagement,precision))=appraisal{
   let cadence=0.045*(precision-0.5)-0.04*(progress-0.5)+if uncertain{0.02*(attentive_reserve-0.5)}else{0.};
   let pitch=(1.0+0.22*(engagement-0.5)+0.12*(novelty-0.5)-0.10*(precision-0.5)+if contrast{0.06}else{0.}).clamp(0.8,1.25);
   let gain=(1.0+0.08*(progress-0.5)+0.10*(engagement-0.5)-0.07*(attentive_reserve-0.5)).clamp(0.85,1.15);
   let air=(1.0+0.16*(attentive_reserve-0.5)+0.06*(novelty-0.5)-0.08*(progress-0.5)).clamp(0.75,1.25);
   (cadence,json!({"actualSourceAppraisalSha256":appraisal_digest,"relativePitchExcursionScale":pitch,"relativeGainScale":gain,"relativeAirScale":air,"subjectiveEmotionOrSpeakerIdentityInferred":false}),
    1.0+0.24*(attentive_reserve-0.5)+0.10*(precision-0.5))
  }else{(0.,Value::Null,1.)};
  let duration=(1.0+if uncertain{0.06}else{0.0}+if dense{0.045}else{0.0}+if i==0&&(interruption||contextual_reorientation){0.05}else{0.0}+if uncertain{0.03*attentive_reserve}else{0.0}+((focus_count as f64/count.max(1)as f64).min(0.25))*0.12+base_cadence).clamp(0.90,1.15);
  previous_kind=contour.into();let native_boundary=if !same_group&&i>0{1.10}else if same_group&&matches!(boundary,"continuation"|"breath"){0.94}else{1.};let pause=(match boundary{"paragraph"=>230.0,"breath"=>125.0,"sentence"|"question"|"exclamation"=>150.0,"clause"=>110.0,_=>70.0}*boundary_scale*source_boundary_scale*native_boundary).round().clamp(40.,260.)as u64;
  segments.push(json!({"sourceStartByte":a,"sourceEndByte":b,"phraseOrdinal":i,"surfaceBoundary":boundary,"semanticPhraseContour":contour,"conditionalDiscoursePhraseRelationship":relationship,"actualSourceTokenCount":count,"actualAlignedMeaningExpressionIds":local.iter().filter_map(|r|r["actualMeaningExpressionId"].as_str()).collect::<Vec<_>>(),"conditionalDurationScale":duration,"conditionalBoundaryPauseMs":pause,"actualSourceCognitiveProsodicControl":control,"actualSourceDiscourseRegister":{"actualSemanticDiscourseRegionId":region_id,"actualSourceSemanticDiscourseRegionsSha256":regions_digest,"actualOriginalAcousticCadenceSha256":cadence_digest,"relativeRegisterStart":register_start,"relativeRegisterEnd":register_end,"samePriorSemanticDiscourseRegion":same_group,"wordingOrVoiceIdentityChanged":false},"actualSemanticConstraintNotEmotionClassification":true}));
 }
 let prior_progressive_device_receipts=source_native_delivery_continuity::progressive_device_receipts(s);
 let receipt=json!({"schema":"asterion.control.native-semantic-speech-expression/1","actualPreviouslyObservedProgressiveDeviceDelivery":prior_progressive_device_receipts,"actualOriginalAnswerSha256":hash(answer),"actualSpeakableTextSha256":hash(&text),"actualAcceptedMeaningGraphDigest":graph_stamp,"actualCurrentRequestExpressionIds":request_ids,"actualResponseLanguage":s.language,"actualCanonicalSpeechLanguageProjection":exact_languages,"actualSourceSpeechDeliveryPreferenceBindings":speech_preferences,"actualSourceSpeechDeliveryPreferenceBindingsSha256":speech_preference_digest,"actualSourceSpeechDeliveryPreferenceChangesWordsOrVoiceIdentity":false,"sourceSpeechPhrases":segments,"actualSourceSemanticDiscourseRegions":regions,"actualSourceSemanticDiscourseRegionsSha256":regions_digest,"actualCurrentOriginalAcousticCadence":cadence,"actualCurrentOriginalAcousticCadenceSha256":cadence_digest,"actualPriorSourceDeliveryContext":if interruption{delivery["actualPriorReplyInterruption"].clone()}else{Value::Null},"actualFinalAcousticMeaningComparison":delivery["actualFinalAcousticMeaningComparison"].clone(),"previousReplyFullyHeardAssumed":false,"actualSharedNativePresenceAppraisal":presence,"actualMeaningAlignedFocusSpans":accents,"sourceTextUnchangedForExpression":true,"spokenContentOrEmotionalFidelityQualified":false,"externalEffectsAuthorized":false});
 if crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12{return Ok(Value::Null);}if remember_delivery{source_native_delivery_continuity::remember(s,&receipt,&text,grant,c)?;}Ok(receipt)
}


const PROGRESSIVE:&str="nativeProgressiveProofSpeechFrontier";
const PROGRESSIVE_FINAL:&str="nativeProgressiveSpeechFinalBinding";
fn progressive_scope(s:&Interaction,offer:&Value)->bool{progressive_scope_for(s,offer,true)}
fn progressive_scope_for(s:&Interaction,offer:&Value,current:bool)->bool{
 let proof=&offer["actualExactNativeProofPrefix"];let b=&proof["body"];let Some(lease)=meaning_context::ephemeral_elysium_context(s)else{return false;};let Some(g)=s.evidence.source_packet_generation()else{return false;};
 offer["schema"]=="asterion.control.native-progressive-proof-speech-offer/1"&&proof["digest"].as_str()==super::super::digest("control.native-progressive-proof-prefix",b).ok().as_deref()&&b["actualOriginalOwnerSource"].as_str().is_some_and(|v|meaning_context::contextual_owner_source(s,v)&&evidence::packet_source_allowed(lease,g,v))&&(!current||b["actualOriginalOwnerSource"]==s.source&&b["actualOriginalInputSha256"]==hash(&s.text)&&b["actualSourcePacketGeneration"]==g&&b["actualNativeModelRevision"]==s.model["revision"]&&b["actualKnowledgeRevision"]==s.knowledge.revision)&&b["actualSourcePacketLease"]==lease&&b["actualSourcePacketGeneration"].as_u64().is_some_and(|v|v>0&&v<=g)&&b["actualCompleteOriginalObjectiveFulfillmentEstablished"]==false&&b["actualDeviceDeliveryOrOwnerUnderstandingEstablished"]==false&&b["newCaptureOrExternalExecutionAuthorized"]==false&&b["actualOriginalSourceRoots"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v.as_str().is_some_and(|root|evidence::packet_source_allowed(lease,g,root))))&&
 b["actualExactPrefixText"].as_str().is_some_and(|v|b["actualExactPrefixSha256"]==hash(v)&&b["actualExactPrefixUtf8Bytes"]==json!(v.len())&&offer["actualExactPrefixSpeechExpression"]["actualSpeakableTextSha256"]==hash(v)&&offer["actualPrefixExpressionSha256"]==hash(&offer["actualExactPrefixSpeechExpression"].to_string())&&offer["actualExactPrefixSpeechExpressionEncoded"]==offer["actualExactPrefixSpeechExpression"].to_string())
}
/// Exact selected proof paragraphs and expression remain independent from
/// the host's later observed device playback. Neither preview nor
/// preparation completes any original objective.
pub(super) fn progressive_delivery(s:&mut Interaction,answer:&str,full_expression:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if meaning_context::ephemeral_elysium_context(s).is_none()||c.load(Ordering::Acquire){return Ok(Value::Null);}
 let existing=s.discourse[PROGRESSIVE].clone();let offer=if progressive_scope(s,&existing){existing}else if s.phase=="semantic-discourse-realize"{
  let Some(proof)=dialogue::stable_live_proof_prefix(s,grant,c)?else{return Ok(Value::Null);};let b=&proof["body"];let Some(prefix)=b["actualExactPrefixText"].as_str().filter(|v|prose(v)==*v)else{return Ok(Value::Null);};
  let expression=plan_impl(s,prefix,grant,c,Some(&b["actualPrefixSpeechPresentation"]),false)?;if expression.is_null(){return Ok(Value::Null);}
  let candidate=json!({"schema":"asterion.control.native-progressive-proof-speech-offer/1","actualExactNativeProofPrefix":proof,"actualExactPrefixSpeechExpression":expression,"actualExactPrefixSpeechExpressionEncoded":expression.to_string(),"actualPrefixExpressionSha256":hash(&expression.to_string()),"actualNativePrefixPreparationNotDelivery":true,"newCaptureOrExternalExecutionAuthorized":false});
  if crate::cognition::engineering::resident_bytes(&candidate)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(0)/48{return Ok(Value::Null);}
  s.discourse[PROGRESSIVE]=candidate.clone();candidate
 }else{return Ok(Value::Null);};
 if s.phase!="done"{return Ok(offer);}
 let b=&offer["actualExactNativeProofPrefix"]["body"];let prefix=b["actualExactPrefixText"].as_str().unwrap_or("");let text=prose(answer);if prefix.is_empty()||!text.starts_with(prefix)||text.get(prefix.len()..).is_none_or(|v|!v.is_empty()&&!v.chars().next().is_some_and(char::is_whitespace)){
  return Ok(json!({"schema":"asterion.control.native-progressive-proof-speech-final/1","actualPriorOffer":offer,"actualCompleteFinalResponseSupersedesProgressivePrefix":true,"actualExactFinalSpeakableSha256":hash(&text),"actualPriorDeliveryNotAssumed":true,"newCaptureOrExternalExecutionAuthorized":false}));
 }
 if full_expression["schema"]!="asterion.control.native-semantic-speech-expression/1"||full_expression["actualSpeakableTextSha256"]!=hash(&text){return Ok(Value::Null);}
 let raw=text.get(prefix.len()..).unwrap_or("");let suffix=raw.trim_start();let start=text.len().saturating_sub(suffix.len());
 let suffix_expression=if suffix.is_empty(){Value::Null}else{
  // Use the final answer's actual canonical language spans whenever
  // available; otherwise retain explicit pronunciation context only.
  let canonical=&full_expression["actualCanonicalSpeechLanguageProjection"];let mut units=Vec::new();let mut complete=true;let mut at=start;
  if canonical["actualSpeakableTextSha256"]==hash(&text){if let Some(spans)=canonical["actualExactLanguageUnits"].as_array(){for row in spans{
   let(Some(a),Some(b))=(row["sourceStartByte"].as_u64().and_then(|v|usize::try_from(v).ok()),row["sourceEndByte"].as_u64().and_then(|v|usize::try_from(v).ok()))else{complete=false;break;};
   let lo=a.max(start);let hi=b.min(text.len());if lo>=hi{continue;}if lo!=at{complete=false;break;}let Some(part)=text.get(lo..hi)else{complete=false;break;};let mut unit=json!({"exactFinalAnswerUtf8Span":[lo-start,hi-start],"text":part,"language":row["language"],"actualExactSourceSpanSha256":hash(part),"actualOriginalLanguageVerified":row["actualOriginalLanguageVerified"]});
   if row["actualOriginalLanguageVerified"]==false{unit["actualSourceSurfacePronunciationContextOnly"]=json!(true);unit["actualSourceSurfaceOriginDigest"]=row["actualSourceSurfaceOriginDigest"].clone();}units.push(unit);at=hi;
  }}else{complete=false;}}else{complete=false;}
  let presentation=if complete&&at==text.len()&&!units.is_empty(){json!({"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":hash(suffix),"exactSpeechUnits":units,"actualAllSourceLanguageSpansVerified":units.iter().all(|v|v["actualOriginalLanguageVerified"]!=false),"actualExactLanguageOrExplicitPronunciationContextCoverage":true,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false})}else{
   let context=json!({"actualFinalOriginalNativeAnswerSha256":hash(answer),"actualFinalSpeakableTextSha256":hash(&text),"actualOriginalFinalSuffixByteSpan":[start,text.len()]});source_explanation_language_map(suffix,&[],&[json!({"text":suffix,"origin":context,"actualPronunciationContextLanguage":s.language})],&context).unwrap_or(Value::Null)
  };
  if presentation.is_null(){Value::Null}else{plan_impl(s,suffix,grant,c,Some(&presentation),false)?}
 };
 if !suffix.is_empty()&&suffix_expression.is_null(){return Ok(Value::Null);}
 let binding=json!({"schema":"asterion.control.native-progressive-speech-final-binding/1","actualOriginalOwnerSource":s.source,"actualOriginalInputSha256":b["actualOriginalInputSha256"],"actualSourcePacketLease":b["actualSourcePacketLease"],"actualOriginalProofPrefixDigest":offer["actualExactNativeProofPrefix"]["digest"],"actualExactPrefixSha256":b["actualExactPrefixSha256"],"actualExactPrefixUtf8Bytes":prefix.len(),"actualPrefixExpressionSha256":hash(&offer["actualExactPrefixSpeechExpression"].to_string()),"actualExactFinalSpeakableSha256":hash(&text),"actualFullFinalSourceByteExtent":text.len(),"actualExactFinalRemainderFromByte":start,"actualRemainderTextSha256":hash(suffix),"actualRemainderExpressionSha256":if suffix.is_empty(){Value::Null}else{json!(hash(&suffix_expression.to_string()))},"actualOriginalFullExpressionSha256":hash(&full_expression.to_string()),"actualOriginalSourceRoots":b["actualOriginalSourceRoots"],"actualPlaybackOrOwnerUnderstandingEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 if !source_native_delivery_continuity::bind_progressive_final(s,&binding,grant)?{return Ok(Value::Null);}
 s.discourse[PROGRESSIVE_FINAL]=binding.clone();
 Ok(json!({"schema":"asterion.control.native-progressive-proof-speech-final/1","actualNativeFinalDeliveryBinding":binding,"actualPriorOffer":offer,"actualCompleteFinalResponseSupersedesProgressivePrefix":false,"actualExactFinalSpeakableSha256":hash(&text),"actualExactFinalPrefixThroughByte":prefix.len(),"actualExactFinalRemainderFromByte":start,"actualExactRemainderText":suffix,"actualExactRemainderSpeechExpression":suffix_expression,"actualExactRemainderSpeechExpressionEncoded":if suffix_expression.is_null(){Value::Null}else{json!(suffix_expression.to_string())},"actualOriginalFullExpressionSha256":hash(&full_expression.to_string()),"actualPriorDeliveryNotAssumed":true,"newCaptureOrExternalExecutionAuthorized":false}))
}
