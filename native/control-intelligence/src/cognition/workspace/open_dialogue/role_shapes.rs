//! Corpus-trained dependency roles are translated into invariant semantic
//! participants across surface alternations. Explicit passive agent and
//! patient roles are canonicalized; prepositional complements retain their
//! case identity instead of being silently equated with another predicate.
use super::*;
const SHAPE:&str="asterion.control.open-role-shape/1";
pub(super) fn plausible(text:&str)->bool{
 text.split(|c:char|!c.is_alphabetic()).any(|w|matches!(w.to_ascii_lowercase().as_str(),"by"|"to"|"with"|"from"|"for"|"on"|"in"|"at"|"of"|"about"|"into"|"through"|"under"|"over"|"against"))
}
fn nominal(s:&Interaction,nodes:&[Value],id:u64,skip:&BTreeSet<u64>,ask:bool,slot:usize)->Option<(Value,Value,BTreeSet<u64>)>{
 let filtered=nodes.iter().filter(|n|n["id"].as_u64().is_none_or(|v|!skip.contains(&v))).cloned().collect::<Vec<_>>();
 let node=filtered.iter().find(|n|n["id"].as_u64()==Some(id))?;
 let (text,ids,span)=phrase(&filtered,id,&s.text)?;
 let value=if interrogative_role(node,&text,ask){json!({"var":"answer"})}else{
  // An unresolved interrogative cannot be admitted as a literal name.
  if ask&&matches!(text.to_ascii_lowercase().as_str(),"who"|"whom"|"what"|"which"){return None;}
  dialogue::open_frame_term(s,&text,slot,ask).ok()?
 };
 Some((value,span,ids))
}
fn derive(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")else{return Ok(vec![]);};
 let Some(rid)=root["id"].as_u64()else{return Ok(vec![]);};let ask=s.text.trim_end().ends_with('?');
 let tag=root["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger"){return Ok(vec![]);}
 let mut covered=BTreeSet::from([rid]);let mut subjects=vec![];let mut complement=None;let mut passive=false;let mut auxiliary=None;let mut negative=false;let mut strand=None;
 for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){
  let Some(id)=n["id"].as_u64()else{return Ok(vec![]);};let rel=n["relation"].as_str().unwrap_or("");let word=n["surface"].as_str().unwrap_or("").to_ascii_lowercase();
  match rel{
   "nsubj"|"nsubj:pass"=>subjects.push((id,rel.to_owned())),
   "aux:pass" if !passive&&matches!(word.as_str(),"is"|"am"|"are")=>{passive=true;auxiliary=Some(n["byteSpan"].clone());covered.insert(id);},
   "aux" if auxiliary.is_none()&&matches!(word.as_str(),"do"|"does")=>{auxiliary=Some(n["byteSpan"].clone());covered.insert(id);},
   "obl"|"obl:agent" if complement.is_none()&&n["partOfSpeech"]!="ADP"=>complement=Some((id,rel.to_owned())),
   "advmod"|"compound:prt"|"obl"|"mark" if ask&&strand.is_none()&&n["partOfSpeech"]=="ADP"=>{strand=Some((id,word,n["byteSpan"].clone()));covered.insert(id);},
   "advmod"|"neg" if !negative&&matches!(word.as_str(),"not"|"n't")=>{negative=true;covered.insert(id);},
   "punct"=>{covered.insert(id);},
   _=>return Ok(vec![]),
  }
 }
 if !passive&&(tag.contains("Tense=Past")||tag.contains("VerbForm=Part")){return Ok(vec![]);}
 let mut skip=BTreeSet::new();let (first,second,case,role_basis)=if let Some((cid,relation))=complement{
  if subjects.len()!=1||strand.is_some(){return Ok(vec![]);}
  let (sid,srel)=&subjects[0];
  let cases=nodes.iter().filter(|n|n["head"].as_u64()==Some(cid)&&n["relation"]=="case"&&n["partOfSpeech"]=="ADP").collect::<Vec<_>>();
  let [case_node]=cases.as_slice()else{return Ok(vec![]);};let Some(case_id)=case_node["id"].as_u64()else{return Ok(vec![]);};skip.insert(case_id);covered.insert(case_id);
  let case=case_node["surface"].as_str().unwrap_or("").to_ascii_lowercase();
  if passive{
   if srel!="nsubj:pass"||relation!="obl:agent"||case!="by"{return Ok(vec![]);}
   (cid,*sid,case,"native marked passive agent and patient")
  }else{
   if srel!="nsubj"||relation!="obl"{return Ok(vec![]);}
   (*sid,cid,case,"native subject and explicit case complement")
  }
 }else if let Some((_id,case,strand_span))=strand{
  // A stranded preposition can leave two apparent subject attachments.
  // Recover the missing interrogative oblique only with an overt subject,
  // fronted grammatical interrogative, intervening auxiliary, and adposition
  // after the predicate; all are exact original source spans.
  if subjects.len()!=2||auxiliary.is_none()||!ask{return Ok(vec![]);}
  let mut wh=None;let mut overt=None;
  for (id,rel) in &subjects{
   let Some(node)=nodes.iter().find(|n|n["id"].as_u64()==Some(*id))else{return Ok(vec![]);};
   let text=node["surface"].as_str().unwrap_or("");
   if interrogative_role(node,text,true){if wh.replace((*id,node["byteSpan"].clone())).is_some(){return Ok(vec![]);}}
   else if overt.replace((*id,node["byteSpan"].clone(),rel.clone())).is_some(){return Ok(vec![]);}
  }
  let (Some((wh,wh_span)),Some((overt,overt_span,relation)))=(wh,overt)else{return Ok(vec![]);};let aux=auxiliary.as_ref().unwrap();
  if wh_span[1].as_u64().zip(aux[0].as_u64()).is_none_or(|(a,b)|a>b)||aux[1].as_u64().zip(overt_span[0].as_u64()).is_none_or(|(a,b)|a>b)||root["byteSpan"][1].as_u64().zip(strand_span[0].as_u64()).is_none_or(|(a,b)|a>b){return Ok(vec![]);}
  if passive{if case!="by"||relation!="nsubj:pass"{return Ok(vec![]);}(wh,overt,case,"fronted passive agent restored from source-stranded case")}
  else{if relation!="nsubj"{return Ok(vec![]);}(overt,wh,case,"fronted oblique restored from source-stranded case")}
 }else{return Ok(vec![]);};
 if case.is_empty()||!case.chars().all(char::is_alphabetic){return Ok(vec![]);}
 let (Some((a,ap,aa)),Some((b,bp,bb)))=(nominal(s,nodes,first,&skip,ask,0),nominal(s,nodes,second,&skip,ask,1))else{return Ok(vec![]);};
 covered.extend(aa);covered.extend(bb);
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id)))||a.is_object()&&b.is_object(){return Ok(vec![]);}
 let surface=root["surface"].as_str().unwrap_or("");let mut result=vec![];
 for lexical in lex.verbs(model,surface,memory,cancel)?{
  let lemma=lexical["lemma"].as_str().unwrap_or("");
  let predicate=if passive{lemma.into()}else{format!("preposition:{lemma}:{case}")};
  let atom=Atom{predicate,arguments:vec![a.clone(),b.clone()],negative};if atom.validate(!ask).is_err(){continue;}
  let meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"semanticRoleShape":{"schema":SHAPE,"voice":if passive{"passive"}else{"prepositional"},"lexicalLemma":lemma,"sourceCase":case,"canonicalRoleIdentity":passive}});
  result.push(json!({"meaning":meaning,"sourceRoles":{"canonicalFirst":ap,"canonicalSecond":bp,"predicateSpan":root["byteSpan"],"basis":role_basis,"sourceCase":case,"negative":negative},"completeSourceCoverage":true,"sourceTokensCovered":covered,"lexicalEvidence":lexical,"structureRank":rank}));
 }
 Ok(result)
}
pub(super) fn candidates(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery)->Result<Vec<Value>,String>{
 let mut rows=derive(s,model,baseline,0,memory,cancel,lex)?;
 for (i,p) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){rows.extend(derive(s,model,&p["graph"],i+1,memory,cancel,lex)?);}
 let mut seen=BTreeSet::new();rows.retain(|r|seen.insert(r["meaning"].to_string()));Ok(rows)
}
pub(super) fn admit(s:&mut Interaction,mut rows:Vec<Value>)->Result<bool,String>{
 if rows.is_empty(){return Ok(false);}
 if rows.len()>1{reject(s,"source-role-alternation-ambiguity",json!({"candidateCount":rows.len(),"originalUtterancePreserved":true}));return Ok(true);}
 let row=rows.remove(0);s.meaning=row["meaning"].clone();
 s.meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"completeSourceCoverage":true,"independentStructuralWitness":true,"uniqueInterpretableProposition":true,"sourceRoleAlternation":true,"externalEffectsAuthorized":false});
 if s.meaning["act"]=="assert"{s.meaning["openOriginalText"]=json!(s.text);}
 s.interpretations=json!([{"meaning":s.meaning,"originalRoleShape":row,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.corpus-trained-role-shape",1,Some(true),Value::Null);Ok(true)
}
