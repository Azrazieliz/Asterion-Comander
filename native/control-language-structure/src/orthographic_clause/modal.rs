//! Independent modal clause analysis. Modal auxiliaries are grammatical
//! scope operators, not lexical transitive predicates; their complements,
//! inversion, interrogative object and time adjuncts retain exact spans.
use super::*;
fn modal(v:&str)->bool{matches!(v,"can"|"could"|"may"|"might"|"must"|"should"|"would"|"will"|"shall")}
pub(super) fn decode_modal(model:&StructureModel,original:&str,baseline:&Value,memory:u64,force_question:bool,cancel:&AtomicBool)->Result<Vec<Value>>{
 let p=profile()?;let total=p["finiteTransitiveRoleObservations"].as_u64().unwrap_or(0);let svo=p["roleOrderCounts"]["subject predicate object"].as_u64().unwrap_or(0);if total<100||svo*100<total*90{return Ok(vec![]);}
 let Some(words)=words(original)else{return Ok(vec![]);};let significant=words.iter().enumerate().filter(|(_,w)|!punctuation(w)).map(|(i,_)|i).collect::<Vec<_>>();
 if significant.len()<3||words.iter().enumerate().any(|(i,w)|punctuation(w)&&i+1!=words.len()){return Ok(vec![]);}
 let modals=significant.iter().copied().filter(|i|modal(&lower(&words[*i]))).collect::<Vec<_>>();let [mi]=modals.as_slice()else{return Ok(vec![]);};
 let mut bank=Bank::new(memory/2);let morph=if let Some(sp)=&model.semantic{if morphology::required_bytes(sp)<=memory{Some(morphology::owned(sp,cancel)?)}else{None}}else{None};
 let mut lex=vec![];for w in &words{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent modal decoding".into());}lex.push(if punctuation(w){Lex::default()}else{lexical(model,w,baseline,&mut bank,morph.as_deref(),cancel)?});}
 let mid_pos=significant.iter().position(|i|i==mi).unwrap_or(0);let before=&significant[..mid_pos];
 let ask=force_question||original.trim_end().ends_with('?')||before.first().is_some_and(|i|p["interrogativeForms"].get(lower(&words[*i])).and_then(Value::as_u64).unwrap_or(0)>1);
 let mut results=vec![];let mut keys=BTreeSet::new();
 for (pos,vi) in significant.iter().copied().enumerate().skip(mid_pos+1){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent modal decoding".into());}
  let bare=lower(&words[vi]);if lex[vi].verb.iter().all(|r|r["lemma"]!=bare){continue;}
  let mut between=significant[mid_pos+1..pos].to_vec();let mut tail=significant[pos+1..].to_vec();let mut negative=None;
  // Only actual closed grammatical negative markers are removed from
  // nominal search. Modal-vs-content negation remains an unresolved scope.
  between.retain(|i|{let v=lower(&words[*i]);if negative.is_none()&&matches!(v.as_str(),"not"|"n't"){negative=Some(*i);false}else{true}});
  if tail.first().is_some_and(|i|matches!(lower(&words[*i]).as_str(),"not"|"n't"))&&negative.is_none(){negative=Some(tail.remove(0));}
  let mut fronted=None;
  let subject_indices=if ask&&!between.is_empty(){
   if before.len()>1{continue;}
   if let [wh]=before{let v=lower(&words[*wh]);let obj=p["interrogativeRoleProfiles"].get(&v).and_then(Value::as_array).is_some_and(|r|r.iter().any(|q|q["role"]=="obj"&&q["observations"].as_u64().unwrap_or(0)>0));if !obj{continue;}fronted=Some(*wh);}
   between
  }else{
   if !between.is_empty()||before.is_empty(){continue;}
   before.to_vec()
  };
  let Some(subject)=nominal(&words,&lex,&subject_indices,ask)else{continue;};
  let mut temporal=None;
  if ask{if let Some(i)=tail.last().copied(){
   let raw=lower(&words[i]);let mut anchors=BTreeSet::new();
   for a in ["now","currently","presently","at present"]{anchors.extend(bank.original_candidates(a,"r",cancel)?.into_keys());}
   let shared=bank.original_candidates(&raw,"r",cancel)?.into_keys().filter(|v|anchors.contains(v)).collect::<Vec<_>>();
   if !shared.is_empty(){tail.pop();temporal=Some((i,shared));}
  }}
  let is_case=|idx:usize|{let raw=lower(&words[idx]);p["caseForms"].get(&raw).and_then(Value::as_u64).unwrap_or(0)>=3&&(!lex[idx].noun.iter().any(|r|r["lemma"]==raw)||lex[idx].source_tags.contains("ADP")||matches!(raw.as_str(),"to"|"for"|"with"|"from"|"in"|"on"|"at"|"by"|"into"|"of"))};
  let split=tail.iter().position(|i|is_case(*i)).unwrap_or(tail.len());let direct=if let Some(wh)=fronted{if split!=0{continue;}vec![wh]}else{tail[..split].to_vec()};
  let Some(object)=nominal(&words,&lex,&direct,ask)else{continue;};
  let mut obliques=vec![];let mut cursor=split;let mut valid=true;
  while cursor<tail.len(){let ci=tail[cursor];if !is_case(ci){valid=false;break;}let end=tail[cursor+1..].iter().position(|i|is_case(*i)).map(|i|cursor+1+i).unwrap_or(tail.len());let Some(role)=nominal(&words,&lex,&tail[cursor+1..end],ask)else{valid=false;break;};obliques.push((ci,role));cursor=end;}
  if !valid||negative.is_some()&&!obliques.is_empty(){continue;}
  let senses=has_transitive_sense(&mut bank,&bare,cancel)?;if senses.is_empty(){continue;}
  let key=json!([mi,vi,subject_indices,direct,negative,obliques.iter().map(|(i,n)|[*i,n.head]).collect::<Vec<_>>(),temporal.as_ref().map(|(i,_)|i)]).to_string();if !keys.insert(key){continue;}
  let mut tokens=words.iter().enumerate().map(|(i,w)|json!({"id":i+1,"surface":w.text,"byteSpan":span(w),"head":0,"relation":"unassigned","partOfSpeech":"X","tag":"X"})).collect::<Vec<_>>();
  let root=(vi+1)as u64;set(&mut tokens,vi,0,"root","VERB|VerbForm=Inf");set(&mut tokens,*mi,root,"aux:modal","AUX|VerbForm=Fin");put_nominal(&mut tokens,&subject,"nsubj",root);put_nominal(&mut tokens,&object,"obj",root);
  if let Some(i)=negative{set(&mut tokens,i,root,"advmod","PART|Polarity=Neg");}
  if let Some((i,_))=&temporal{set(&mut tokens,*i,root,"advmod","ADV");}
  for(ci,n)in &obliques{put_nominal(&mut tokens,n,"obl",root);set(&mut tokens,*ci,(n.head+1)as u64,"case","ADP");}
  if let Some((i,_))=words.iter().enumerate().find(|(_,w)|punctuation(w)){set(&mut tokens,i,root,"punct","PUNCT");}
  if tokens.iter().any(|n|n["relation"]=="unassigned"){continue;}
  results.push(json!({"schema":"asterion.control.independent-orthographic-modal/1","originalSource":original,"originalSha256":crate::hash(original.as_bytes()),"nativeRoleGraph":{"root":root,"tokens":tokens},"modalOperatorSourceSpan":span(&words[*mi]),"originalModalOperator":lower(&words[*mi]),"sourceBareLexicalPredicate":bare,"actualOriginalTransitiveVerbSenses":senses,"sourceSubjectEvidence":subject.evidence,"sourceObjectEvidence":object.evidence,"sourceContemporaryAdjunct":temporal.map(|(i,senses)|json!({"sourceSpan":span(&words[i]),"originalLexicalSynsets":senses})),"sourceInterrogativeInversion":fronted.is_some()||ask&&mid_pos==0,"sourceCorpusRoleOrder":{"fitSha256":p["fitSha256"],"finiteSourceRoleObservations":total,"matchingOriginalRoleOrderCount":svo},"originalModalNotTreatedAsLexicalPredicate":true,"allOriginalSourceSpansPreserved":true}));
  if results.len()>8{return Ok(vec![]);}
 }
 Ok(results)
}
