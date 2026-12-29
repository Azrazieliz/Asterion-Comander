//! Native conditional lexical contrast on the *same* original accepted
//! acoustic path. This consumes actual completed lexical alternatives and
//! independent ordinary semantic interpretations, not a confidence guess,
//! invented word, synthetic correction, or second recognition engine.
use super::*;

fn hash(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn span(v:&Value)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b).then_some((a,b))}
fn interval(v:&Value)->Option<(u64,u64)>{let a=v[0].as_u64()?;let b=v[1].as_u64()?;(a<b).then_some((a,b))}
fn surface(row:&Value)->Option<&str>{
 let text=row["conditionalExactSourceLexicalCandidate"].as_str()?;
 if text.is_empty()||row["actualCandidateSha256"]!=hash(text)||row["speechRecognitionAcquired"]!=false||row["ownerIntentEstablished"]!=false{return None;}Some(text)
}
struct Reading<'a>{text:&'a str,from:usize,to:usize,token:(u64,u64),sample:(u64,u64),phone:&'a str}
fn readings<'a>(row:&'a Value,text:&'a str)->Option<Vec<Reading<'a>>>{
 let rows=row["actualExactOriginalLexicalReadings"].as_array()?;
 let mut end=0;let mut output:Vec<Reading<'a>>=Vec::new();
 for r in rows{
  let (a,b)=span(&r["actualOriginalCandidateByteSpan"])?;
  let raw=text.get(a..b)?;let gap=text.get(end..a)?;
  let token=interval(&r["actualObservedAcousticTokenOrdinalRange"])?;let sample=interval(&r["conditionalObservedAnalysisSampleRange"])?;
  if !hex(&r["actualOriginalPhoneSequenceSha256"])||r["word"]!=raw||
      !gap.chars().all(char::is_whitespace)||output.last().is_some_and(|old|old.token.1>token.0||old.sample.1>sample.0){return None;}
  end=b;output.push(Reading{text:raw,from:a,to:b,token,sample,phone:r["actualOriginalPhoneSequenceSha256"].as_str()?});
 }
 (!output.is_empty()&&text.get(end..)?.chars().all(char::is_whitespace)).then_some(output)
}
fn identical(a:&Reading,b:&Reading)->bool{a.text==b.text&&a.token==b.token&&a.sample==b.sample&&a.phone==b.phone}
fn construct(left:&Value,right:&Value,accepted:&str)->Option<Value>{
 let first=surface(left)?;let second=surface(right)?;
 if first!=accepted||first==second||left["actualOriginalAcousticAlternativeIndex"].as_u64()!=right["actualOriginalAcousticAlternativeIndex"].as_u64()||
    left["actualOriginalAcousticAlternativeIndex"].as_u64().is_none()||
    left["actualOriginalRetainedAcousticLogMass"].as_f64().filter(|v|v.is_finite())!=right["actualOriginalRetainedAcousticLogMass"].as_f64().filter(|v|v.is_finite())||
    left["actualOriginalRetainedAcousticLogMass"].as_f64().is_none_or(|v|!v.is_finite()){return None;}
 let l=readings(left,first)?;let r=readings(right,second)?;
 let lead=l.iter().zip(&r).take_while(|(a,b)|identical(a,b)).count();
 let tail=l[lead..].iter().rev().zip(r[lead..].iter().rev()).take_while(|(a,b)|identical(a,b)).count();
 if lead.saturating_add(tail)==0{return None;}
 let l=l.get(lead..l.len().checked_sub(tail)?)?;let r=r.get(lead..r.len().checked_sub(tail)?)?;
 let lf=l.first()?;let ll=l.last()?;let rf=r.first()?;let rl=r.last()?;
 if lf.token.0!=rf.token.0||ll.token.1!=rl.token.1||lf.sample.0!=rf.sample.0||ll.sample.1!=rl.sample.1{return None;}
 let lt=first.get(lf.from..ll.to)?;let rt=second.get(rf.from..rl.to)?;
 // Only a bounded, exact differing lexical constituent, never a dump of
 // every unaccepted transcript. Long or one-sided differences remain in
 // the ordinary conditional meaning comparison.
 if lt==rt||lt.len()>=first.len()||rt.len()>=second.len()||lt.len()>128||rt.len()>128||lt.chars().any(char::is_control)||rt.chars().any(char::is_control)||!lt.chars().any(char::is_alphanumeric)||!rt.chars().any(char::is_alphanumeric){return None;}
 Some(json!({"actualAcceptedCandidateSha256":left["actualCandidateSha256"],"actualOtherConditionalCandidateSha256":right["actualCandidateSha256"],
  "actualSameOriginalRetainedAcousticAlternativeIndex":left["actualOriginalAcousticAlternativeIndex"],"actualCommonOriginalTokenOrdinalInterval":[lf.token.0,ll.token.1],
  "actualCommonConditionalAnalysisSampleInterval":[lf.sample.0,ll.sample.1],"actualAcceptedDifferenceSpan":[lf.from,ll.to],"actualOtherDifferenceSpan":[rf.from,rl.to],
  "actualAcceptedDifference":lt,"actualOtherConditionalDifference":rt,"actualAcceptedDifferenceSha256":hash(lt),"actualOtherDifferenceSha256":hash(rt),
  "acousticOrderingNotCalibratedProbability":true,"otherCandidateNotRecognizedOrOwnerIntent":true}))
}

pub(super) struct Candidate{pub(super) pin:String,pub(super) text:String,pub(super) priority:u8}
/// Reserve meaningful lexical contrast work before unrelated acoustic
/// paths. The actual original native ordering is preserved within each
/// cohort; it is not interpreted as a confidence or selected intent.
pub(super) fn agenda(lattice:&Value,accepted:&str,memory:u64,c:&AtomicBool)->Result<(Vec<Candidate>,Vec<Value>),String>{
 if lattice["schema"]!="asterion.control.native-source-phonetic-lexical-lattice/1"{return Err("E_INTEGRITY: current native acoustic lattice schema".into());}
 let rows=lattice["conditionalLexicalAlternatives"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut originals=BTreeMap::<u64,&Value>::new();
 for row in rows{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contrast agenda".into());}if surface(row)==Some(accepted){if let Some(index)=row["actualOriginalAcousticAlternativeIndex"].as_u64(){originals.entry(index).or_insert(row);}}}
 let mut contrast=BTreeMap::<String,Value>::new();let mut represented=BTreeSet::<String>::new();let mut ordered=Vec::new();let mut used=0u64;
 for row in rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contrast agenda".into());}
  let Some(text)=surface(row)else{continue;};let pin=hash(text);
  if let Some(left)=row["actualOriginalAcousticAlternativeIndex"].as_u64().and_then(|i|originals.get(&i)){
   if let Some(proof)=construct(left,row,accepted){
    let size=crate::cognition::engineering::resident_bytes(&proof)?.saturating_mul(2);
    if !contrast.contains_key(&pin)&&used.saturating_add(size)<=memory/32{used+=size;contrast.insert(pin.clone(),proof);}
   }
  }
  if represented.insert(pin.clone()){ordered.push(Candidate{pin,text:text.into(),priority:if text==accepted{0}else{2}});}
 }
 for candidate in &mut ordered{if candidate.priority!=0&&contrast.contains_key(&candidate.pin){candidate.priority=1;}}
 ordered.sort_by_key(|r|r.priority);
 let proofs=ordered.iter().filter_map(|r|contrast.remove(&r.pin)).collect();
 Ok((ordered,proofs))
}

/// Exact original accepted Elysium voice fact pair. Its accepted text is
/// an attributed acoustic candidate, not an independently proven transcript.
/// The source is re-opened on the later explicit owner correction.
pub(super) fn reviewed_voice(s:&Interaction,source:&str,pcm:&str,text_sha:&str)->Option<(String,String,Vec<Value>)>{
 let mut matches=Vec::new();
 for(root,facts)in s.evidence.original_visual_facts(){
  if !root.starts_with("reviewed-elysium-voice:")||!s.evidence.roots().any(|r|r==root)||facts.len()!=2{continue;}
  let mut observation=None;let mut recognition=None;
  for f in facts{
   if f.atom.negative||!f.valid.contains(s.time)||f.sources.as_slice()!=[root]||f.atom.arguments.len()!=2||f.atom.arguments[0]!=root{continue;}
   let body=&f.atom.arguments[1];
   if f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&f.epistemic==Epistemic::Observed&&
      body["actualForegroundPcmCaptureReceipt"]["actualPcm16LittleEndianSha256"]==pcm&&body["actualForegroundPcmCaptureReceipt"]["microphoneClosureConfirmed"]==true&&body["durableAudioOrConversationRetentionAuthorized"]==false{observation=Some(f);}
   if f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.epistemic==Epistemic::Hypothesis&&
      body["actualNativeUtteranceSource"]==source&&body["actualRecognitionCandidateTextSha256"]==text_sha&&body["actualRecognitionCandidateText"].as_str().is_some_and(|t|hash(t)==text_sha)&&
      body["actualAcceptedNativeRecognitionDispatch"]==true&&body["speechRecognitionTruthOrGeneralCompetenceEstablished"]==false&&body["additionalExecutionAuthorized"]==false{recognition=Some(f);}
  }
  if let (Some(a),Some(b))=(observation,recognition){
   let refs=[a,b].into_iter().map(|f|Some(json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":asterion_store::persistence::hash(&serde_json::to_vec(f).ok()?)}))).collect::<Option<Vec<_>>>()?;
   matches.push((root.to_owned(),b.atom.arguments[1]["actualRecognitionCandidateText"].as_str()?.to_owned(),refs));
  }
 }
 if matches.len()==1{matches.pop()}else{None}
}

fn one_signature<'a>(rows:&'a Value,pin:&str,context_current:bool)->Option<&'a Value>{
 let row=rows.as_array()?.iter().find(|r|r["candidateSha256"]==pin&&r["complete"]==true&&(context_current||r["actualContextRoleMeaningComplete"]==false))?;
 let [only]=row["actualStructuralMeaningSignatures"].as_array()?.as_slice()else{return None;};Some(only)
}
fn material(a:&Value,b:&Value)->bool{
 // Only an actual independently represented semantic change qualifies.
 // Different source evidence or a different lexical spelling is not one.
 a["act"]!=b["act"]||a["atomDigests"]!=b["atomDigests"]||a["quantifiedReadingDigests"]!=b["quantifiedReadingDigests"]||a["nativeScopeDigest"]!=b["nativeScopeDigest"]||a["explain"]!=b["explain"]
}
fn read(sig:&Value)->bool{matches!(sig["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"scoped-quantified-query"))}
/// Selection never inserts the other reading into the knowledge or
/// discourse graph. It asks for a real correction while preserving the
/// actual answer to the accepted acoustic text.
pub(super) fn clarify(s:&Interaction,signature:&Value,answer:&str,c:&AtomicBool)->Option<(String,Value)>{
 if !s.source.starts_with("transient:")||s.evidence.source_packet_lease().is_none()||s.phase!="done"||s.plan["kind"].is_string()||answer.trim().is_empty()||!read(signature)||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return None;}
 let live=&s.live_acoustic_source;
 if live["actualOrdinaryAcousticSourceEphemeral"]!=true||live["actualCurrentOriginalSource"]!=s.source||
    live["actualFinalRecognitionCandidateSha256"]!=hash(&s.text)||live["actualRecognitionLocaleCandidate"]!=s.language||!hex(&live["actualOriginalPcmSha256"]){return None;}
 let accepted=live["actualFinalRecognitionCandidateSha256"].as_str()?;
 let (voice_root,voice_text,voice_refs)=reviewed_voice(s,&s.source,live["actualOriginalPcmSha256"].as_str()?,accepted)?;
 if voice_text!=s.text{return None;}
 let comparison=&live["actualFinalContextualAcousticAlternatives"];let same_context=comparison["actualComparisonContextStillIdentical"]==true;
 let rows=&comparison["actualExaminedAlternativeMeanings"];
 if one_signature(rows,accepted,same_context)?!=signature{return None;}
 let mut best:Option<(&Value,&Value,usize)>=None;let mut alternative_meanings=BTreeSet::new();
 for proof in live["actualEphemeralSamePathLexicalContrasts"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return None;}
  if proof["actualAcceptedCandidateSha256"]!=accepted||proof["otherCandidateNotRecognizedOrOwnerIntent"]!=true{continue;}
  let Some(other)=proof["actualOtherConditionalCandidateSha256"].as_str()else{continue;};let Some(sig)=one_signature(rows,other,same_context)else{continue;};
  if !read(sig)||!material(signature,sig){continue;}
  let Some((a,b))=span(&proof["actualAcceptedDifferenceSpan"])else{continue;};let Some(x)=s.text.get(a..b)else{continue;};
  let Some(y)=proof["actualOtherConditionalDifference"].as_str()else{continue;};
  if proof["actualAcceptedDifference"]!=x||proof["actualAcceptedDifferenceSha256"]!=hash(x)||proof["actualOtherDifferenceSha256"]!=hash(y)||x==y||x.is_empty()||y.is_empty(){continue;}
  alternative_meanings.insert(sig.to_string());
  let cost=x.len().saturating_add(y.len());
  if best.is_none_or(|(_,_,old)|cost<old){best=Some((proof,sig,cost));}
 }
 let (proof,alternative,_)=best?;
 let x=proof["actualAcceptedDifference"].as_str()?;let y=proof["actualOtherConditionalDifference"].as_str()?;
 let prompt=match s.language.as_str(){
  "fr"=>format!("J’ai répondu selon la lecture « {x} ». Le même passage sonore admet aussi « {y} », ce qui donne une autre interprétation de votre question. Vouliez-vous dire « {x} », « {y} », ou autre chose ?"),
  "de"=>format!("Ich habe die Lesart „{x}“ beantwortet. Dieselbe Tonfolge lässt auch „{y}“ zu, was eine andere Deutung der Frage ergibt. Meintest du „{x}“, „{y}“ oder etwas anderes?"),
  "ja"=>format!("「{x}」と解釈して答えました。同じ音から「{y}」とも解釈でき、質問の解釈が異なります。「{x}」、「{y}」、それとも別の意味ですか？"),
  _=>format!("I answered the reading with “{x}”. The same sound also admits “{y}”, which gives me a different interpretation of your question. Did you mean “{x}”, “{y}”, or something else?")
 };
 if answer.contains(&prompt){return None;}
 let original_answer=hash(answer);let final_answer=hash(&format!("{answer}\n\n{prompt}"));
 let receipt=json!({"schema":"asterion.control.native-same-acoustic-path-meaning-clarification/1","actualOriginalUtteranceSource":s.source,
  "actualOriginalPcmSha256":live["actualOriginalPcmSha256"],"actualAcceptedCandidateSha256":accepted,"actualOtherConditionalCandidateSha256":proof["actualOtherConditionalCandidateSha256"],
  "actualReviewedVoiceSourceRoot":voice_root,"actualExactReviewedVoiceSourceFactReferences":voice_refs,"actualOriginalSourcePacketLease":s.evidence.source_packet_lease(),"actualOriginalNativeModelRevision":s.model["revision"],"actualOriginalLanguageInput":super::super::live_acoustic_context::original_comparison_language(s),"actualOriginalAcceptedUtteranceByteLength":s.text.len(),
  "actualSameOriginalRetainedAcousticAlternativeIndex":proof["actualSameOriginalRetainedAcousticAlternativeIndex"],"actualCommonOriginalTokenOrdinalInterval":proof["actualCommonOriginalTokenOrdinalInterval"],"actualCommonConditionalAnalysisSampleInterval":proof["actualCommonConditionalAnalysisSampleInterval"],
  "actualAcceptedMeaningSignature":signature,"actualOtherConditionalMeaningSignature":alternative,"actualObservedDistinctAlternativeMeaningCount":alternative_meanings.len(),
  "actualAcceptedDifferenceSpan":proof["actualAcceptedDifferenceSpan"],"actualOtherDifferenceSpan":proof["actualOtherDifferenceSpan"],"actualAcceptedDifferenceSha256":proof["actualAcceptedDifferenceSha256"],"actualOtherDifferenceSha256":proof["actualOtherDifferenceSha256"],
  "actualOriginalCoreAnswerSha256":original_answer,"actualClarificationTextSha256":hash(&prompt),"actualFinalAnswerSha256":final_answer,
  "actualClarificationLanguage":s.language,"actualCompleteSemanticReadingsCompared":true,"actualExactComparisonContextStillIdentical":same_context,"actualExhaustiveAcousticAlternativesEstablished":false,
  "actualPriorAcceptedTranscriptAnswerPreserved":true,"otherCandidateAdmittedAsOwnerIntent":false,"actualOwnerCorrectionRequiredForDifferentMeaning":true,"newCaptureOrExternalExecutionAuthorized":false});
 Some((prompt,receipt))
}
