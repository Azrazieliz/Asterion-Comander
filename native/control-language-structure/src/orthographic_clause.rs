//! Independent source-corpus finite clause decoding over exact orthographic
//! spans. A learned dependency tagger can wrongly split an inflected noun
//! or select a nominal root. Joint lexical membership, productive finite
//! morphology, grammatical agreement and acquired role-order statistics
//! provide a separate compositional reading rather than accepting that tree.
use super::{StructureModel,Result,lexical_knowledge::Bank,morphology,narrative_surface};
mod modal;
pub fn decode_modal(model:&StructureModel,original:&str,baseline:&Value,memory:u64,force_question:bool,cancel:&AtomicBool)->Result<Vec<Value>>{modal::decode_modal(model,original,baseline,memory,force_question,cancel)}
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
const SOURCE:&str=include_str!("../assets/native-narrative-english-surface.json");
static PROFILE:OnceLock<Result<Value>>=OnceLock::new();
fn profile()->Result<&'static Value>{PROFILE.get_or_init(||serde_json::from_str(SOURCE).map_err(|e|e.to_string())).as_ref().map_err(Clone::clone)}
#[derive(Clone,Debug)]
struct Word{start:usize,end:usize,text:String}
fn words(source:&str)->Option<Vec<Word>>{
 let mut out=vec![];let mut start=None;
 for(i,c)in source.char_indices(){if c.is_alphanumeric()||matches!(c,'-'|'\''|'’'){if start.is_none(){start=Some(i);}}else{
  if let Some(a)=start.take(){out.push(Word{start:a,end:i,text:source.get(a..i)?.into()});}
  if !c.is_whitespace(){if !matches!(c,'.'|'?'|'!'|','|';'|':'){return None;}out.push(Word{start:i,end:i+c.len_utf8(),text:c.to_string()});}
 }}
 if let Some(a)=start{out.push(Word{start:a,end:source.len(),text:source.get(a..)?.into()});}
 if out.len()<3||out.len()>24{return None;}Some(out)
}
fn lower(w:&Word)->String{w.text.to_lowercase()}
fn punctuation(w:&Word)->bool{matches!(w.text.as_str(),"."|"?"|"!"|","|";"|":")}
fn span(w:&Word)->Value{json!([w.start,w.end])}
#[derive(Clone,Default)]
struct Lex{forms:BTreeMap<String,Value>,noun:Vec<Value>,adj:Vec<Value>,verb:Vec<Value>,source_tags:BTreeSet<String>}
fn lexical(model:&StructureModel,w:&Word,graph:&Value,bank:&mut Bank,morph:Option<&morphology::Morphology>,cancel:&AtomicBool)->Result<Lex>{
 let raw=lower(w);let mut forms=BTreeMap::from([(raw.clone(),json!({"basis":"exact orthographic source surface"}))]);
 if let Some(space)=&model.semantic{for lemma in space.lemmas(&raw){forms.entry(lemma).or_insert(json!({"basis":"original corpus inflection","semanticRevision":space.revision}));}}
 if let Some(morph)=morph{let mut proposals=morph.infer_with_membership(&raw,|_|true,cancel)?;proposals.sort_by_key(|r|(std::cmp::Reverse(r.1),std::cmp::Reverse(r.2)));for(lemma,types,observations)in proposals.into_iter().take(16){if types>=2{forms.entry(lemma).or_insert(json!({"basis":"independently witnessed productive inflection","sourceLemmaTypes":types,"sourceObservations":observations}));}}}
 // An exact token span is evidence only when the original native
 // tokenization agrees with the orthographic segmentation.
 let source_tags=graph["tokens"].as_array().into_iter().flatten().filter(|n|n["byteSpan"]==span(w)).filter_map(|n|n["partOfSpeech"].as_str().map(str::to_owned)).collect();
 let mut out=Lex{forms:forms.clone(),source_tags,..Default::default()};
 for(lemma,form)in forms{if !lemma.chars().all(|c|c.is_alphabetic()||c=='-'){continue;}for(p,target)in [("n",&mut out.noun),("a",&mut out.adj),("v",&mut out.verb)]{
  let senses=bank.original_candidates(&lemma,p,cancel)?;if !senses.is_empty(){target.push(json!({"lemma":lemma,"originalSynsets":senses.keys().collect::<Vec<_>>(),"sourceInflection":form}));}
 }}Ok(out)
}
fn det(v:&str)->Option<&'static str>{match v{"a"|"an"|"the"|"this"|"that"|"these"|"those"|"some"|"each"|"every"|"any"|"no"|"all"=>Some("det"),"my"|"our"|"your"|"his"|"her"|"its"|"their"=>Some("nmod:poss"),_=>None}}
fn quantifier(v:&str)->bool{matches!(v,"each"|"every"|"any"|"no"|"all"|"some")}
#[derive(Clone)]
struct Nominal{head:usize,modifiers:Vec<(usize,String,String)>,person:String,number:Option<String>,evidence:Value}
fn nominal(words:&[Word],lex:&[Lex],indices:&[usize],allow_wh:bool)->Option<Nominal>{
 let &head=indices.last()?;let raw=lower(&words[head]);let headlex=&lex[head];
 let pronouns=profile().ok()?.get("pronounProfiles")?;
 if indices.len()==1{
  if allow_wh&&profile().ok()?["interrogativeForms"].get(&raw).is_some(){return Some(Nominal{head,modifiers:vec![],person:"3".into(),number:None,evidence:json!({"interrogativeRoleSourceInventory":raw})});}
  if let Some(v)=pronouns.get(&raw).and_then(Value::as_object){let persons=v.keys().filter_map(|s|s.split_once(':')).filter(|(p,_)|matches!(*p,"1"|"2"|"3")).collect::<BTreeSet<_>>();
   if persons.len()==1{let(p,n)=persons.first().unwrap();return Some(Nominal{head,modifiers:vec![],person:(*p).into(),number:if matches!(*n,"Sing"|"Plur"){Some((*n).into())}else{None},evidence:json!({"originalPronounProfile":v})});}
  }
 }
 if headlex.noun.is_empty()&&!headlex.source_tags.contains("NOUN")&&!headlex.source_tags.contains("PROPN")&&!words[head].text.chars().next().is_some_and(char::is_uppercase){return None;}
 let noun_exact=headlex.noun.iter().any(|r|r["lemma"]==raw);let noun_inflected=headlex.noun.iter().any(|r|r["lemma"]!=raw);
 let number=if noun_exact&&!noun_inflected&&!raw.ends_with('s'){Some("Sing".into())}else if !noun_exact&&noun_inflected{Some("Plur".into())}else{None};
 let mut modifiers=vec![];let mut evidence=vec![];
 for(i,&idx)in indices[..indices.len()-1].iter().enumerate(){let raw=lower(&words[idx]);let l=&lex[idx];
  let(role,tag)=if i==0&&det(&raw).is_some(){if quantifier(&raw){return None;}let role=det(&raw).unwrap();(role,if role=="nmod:poss"{"PRON|PronType=Prs|Poss=Yes"}else{"DET"})}
  else if !l.adj.is_empty()||l.source_tags.contains("ADJ"){("amod","ADJ")}
  else if !l.noun.is_empty()||l.source_tags.contains("NOUN")||l.source_tags.contains("PROPN"){("compound","NOUN")}
  else if raw.chars().all(|c|c.is_ascii_digit()){("nummod","NUM")}else{return None;};
  modifiers.push((idx,role.into(),tag.into()));evidence.push(json!({"span":span(&words[idx]),"role":role,"nounOriginalLexicalEvidence":l.noun,"adjectiveOriginalLexicalEvidence":l.adj,"exactOriginalParserTags":l.source_tags}));
 }
 Some(Nominal{head,modifiers,person:"3".into(),number,evidence:json!({"sourceHeadSpan":span(&words[head]),"sourceHeadNounMembership":headlex.noun,"sourceHeadParserTags":headlex.source_tags,"sourceModifierRoles":evidence,"exactOrthographicSpan":true})})
}
fn set(tokens:&mut[Value],idx:usize,head:u64,role:&str,tag:&str){tokens[idx]["head"]=json!(head);tokens[idx]["relation"]=json!(role);tokens[idx]["tag"]=json!(tag);tokens[idx]["partOfSpeech"]=json!(tag.split('|').next().unwrap_or(tag));}
fn put_nominal(tokens:&mut[Value],n:&Nominal,role:&str,root:u64){
 let head=(n.head+1)as u64;let tag=if n.evidence["interrogativeRoleSourceInventory"].is_string(){"PRON|PronType=Int".to_owned()}else if n.evidence["originalPronounProfile"].is_object(){format!("PRON|PronType=Prs|Person={}|Number={}",n.person,n.number.as_deref().unwrap_or("_"))}else{format!("NOUN|Number={}",n.number.as_deref().unwrap_or("_"))};set(tokens,n.head,root,role,&tag);
 for(i,rel,tag)in &n.modifiers{set(tokens,*i,head,rel,tag);}
}
fn finite(p:&Value,lemma:&str,surface:&str,person:&str,number:Option<&str>,aux:Option<&str>)->Vec<Value>{
 if let Some(aux)=aux{if lemma==surface{return vec![json!({"originalLemma":lemma,"originalSurface":surface,"sourceAuxiliary":aux,"finiteAuxiliaryScope":true,"tense":if aux=="did"{"Past"}else{"Pres"}})];}return vec![];}
 let mut rows=p["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|r|r["surface"]==surface&&r["mood"]=="Ind"&&r["person"].as_str().is_none_or(|v|v==person||v=="_")&&number.is_none_or(|n|r["number"].as_str().is_none_or(|v|v==n||v=="_"))).cloned().collect::<Vec<_>>();
 if rows.is_empty()&&person=="3"{for tense in ["Pres","Past"]{for singular in [true,false]{if number.is_some_and(|v|v!=if singular{"Sing"}else{"Plur"}){continue;}rows.extend(narrative_surface::forms(p,lemma,tense,singular).into_iter().filter(|r|r["surface"]==surface));}}}
 rows
}
fn has_transitive_sense(bank:&mut Bank,lemma:&str,cancel:&AtomicBool)->Result<Vec<Value>>{
 let row=bank.lookup(lemma,Some("VERB"),"",cancel)?;Ok(row["senses"].as_array().into_iter().flatten().filter(|r|r["lexicalSense"]["subcat"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|s.starts_with("vt"))).cloned().collect())
}
pub fn decode(model:&StructureModel,original:&str,baseline:&Value,memory:u64,ask:bool,cancel:&AtomicBool)->Result<Vec<Value>>{
 let p=profile()?;let total=p["finiteTransitiveRoleObservations"].as_u64().unwrap_or(0);let svo=p["roleOrderCounts"]["subject predicate object"].as_u64().unwrap_or(0);if total<100||svo*100<total*90{return Ok(vec![]);}
 let Some(words)=words(original)else{return Ok(vec![]);};let significant=words.iter().enumerate().filter(|(_,w)|!punctuation(w)).map(|(i,_)|i).collect::<Vec<_>>();
 if significant.len()<3||words.iter().enumerate().any(|(i,w)|punctuation(w)&&i+1!=words.len()){return Ok(vec![]);}
 let mut bank=Bank::new(memory/2);let morph=if let Some(space)=&model.semantic{if morphology::required_bytes(space)<=memory{Some(morphology::owned(space,cancel)?)}else{None}}else{None};
 let mut lex=vec![];for w in &words{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: orthographic lexical grammar".into());}lex.push(if punctuation(w){Lex::default()}else{lexical(model,w,baseline,&mut bank,morph.as_deref(),cancel)?});}
 let mut result=vec![];let mut known=BTreeSet::new();
 for (offset,vi) in significant.iter().copied().enumerate().skip(1){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: orthographic lexical grammar".into());}if lex[vi].verb.is_empty(){continue;}
  let mut head=significant[..offset].to_vec();let mut tail=significant[offset+1..].to_vec();let mut aux=None;let mut neg=None;
  // Closed-class auxiliary/negation words are independently attested in
  // the source inventory; do-support determines finite scope and inversion.
  head.retain(|i|{let v=lower(&words[*i]);if aux.is_none()&&matches!(v.as_str(),"do"|"does"|"did"){aux=Some(*i);false}else if neg.is_none()&&p["negativeForms"].get(&v).is_some()&&matches!(v.as_str(),"not"|"n't"){neg=Some(*i);false}else{true}});
  if tail.first().is_some_and(|i|lower(&words[*i])=="not")&&neg.is_none(){neg=Some(tail.remove(0));}
  let aux_word=aux.map(|i|lower(&words[i]));let mut fronted=None;
  if ask&&aux.is_some()&&head.len()>1&&p["interrogativeForms"].get(lower(&words[head[0]])).is_some(){fronted=Some(head.remove(0));}
  let Some(subject)=nominal(&words,&lex,&head,ask)else{continue;};
  if aux_word.as_deref()==Some("does")&&(subject.person!="3"||subject.number.as_deref()==Some("Plur")){continue;}
  if aux_word.as_deref()==Some("do")&&subject.person=="3"&&subject.number.as_deref()==Some("Sing"){continue;}
  // Actual source-attested case forms can separate several oblique nominal
  // roles even if the original dependency model mis-tags the preposition.
  let is_case=|idx:usize|{let w=lower(&words[idx]);p["caseForms"].get(&w).and_then(Value::as_u64).unwrap_or(0)>=3&&(!lex[idx].noun.iter().any(|r|r["lemma"]==w)||lex[idx].source_tags.contains("ADP")||matches!(w.as_str(),"to"|"for"|"with"|"from"|"in"|"on"|"at"|"by"|"into"|"of"))};
  let split=tail.iter().position(|i|is_case(*i)).unwrap_or(tail.len());let direct=if let Some(wh)=fronted{if split!=0{continue;}vec![wh]}else{tail[..split].to_vec()};let Some(object)=nominal(&words,&lex,&direct,ask)else{continue;};
  let mut obliques=vec![];let mut cursor=split;let mut valid=true;
  while cursor<tail.len(){let ci=tail[cursor];if !is_case(ci){valid=false;break;}let end=tail[cursor+1..].iter().position(|i|is_case(*i)).map(|i|cursor+1+i).unwrap_or(tail.len());
   let Some(n)=nominal(&words,&lex,&tail[cursor+1..end],ask)else{valid=false;break;};obliques.push((ci,n));cursor=end;
  }
  if !valid||neg.is_some()&&!obliques.is_empty(){continue;}
  for v in &lex[vi].verb{let Some(lemma)=v["lemma"].as_str()else{continue;};let forms=finite(p,lemma,&lower(&words[vi]),&subject.person,subject.number.as_deref(),aux_word.as_deref());if forms.is_empty(){continue;}let roles=has_transitive_sense(&mut bank,lemma,cancel)?;if roles.is_empty(){continue;}
   let key=json!([vi,lemma,head,direct,obliques.iter().map(|(i,n)|[*i,n.head]).collect::<Vec<_>>(),neg]).to_string();if !known.insert(key){continue;}
   let mut tokens=words.iter().enumerate().map(|(i,w)|json!({"id":i+1,"surface":w.text,"byteSpan":span(w),"head":0,"relation":"unassigned","partOfSpeech":"X","tag":"X"})).collect::<Vec<_>>();let root=(vi+1)as u64;
   let tenses=forms.iter().filter_map(|r|r["tense"].as_str()).collect::<BTreeSet<_>>();let tag=if tenses.len()==1{format!("VERB|Mood=Ind|VerbForm=Fin|Tense={}",tenses.first().unwrap())}else{"VERB|Mood=Ind|VerbForm=Fin".to_owned()};set(&mut tokens,vi,0,"root",&tag);put_nominal(&mut tokens,&subject,"nsubj",root);put_nominal(&mut tokens,&object,"obj",root);
   if let Some(ai)=aux{set(&mut tokens,ai,root,"aux","AUX|Mood=Ind|VerbForm=Fin");}if let Some(ni)=neg{set(&mut tokens,ni,root,"advmod","PART|Polarity=Neg");}
   for(ci,n)in &obliques{put_nominal(&mut tokens,n,"obl",root);set(&mut tokens,*ci,(n.head+1)as u64,"case","ADP");}
   if let Some((i,_))=words.iter().enumerate().find(|(_,w)|punctuation(w)){set(&mut tokens,i,root,"punct","PUNCT");}
   if tokens.iter().any(|n|n["relation"]=="unassigned"){continue;}
   result.push(json!({"schema":"asterion.control.independent-orthographic-clause/1","originalSource":original,"originalSha256":crate::hash(original.as_bytes()),"semanticLemma":lemma,"nativeRoleGraph":{"root":root,"tokens":tokens},"sourceFiniteMorphology":forms,"originalTransitiveVerbSenseWitnesses":roles,"predicateOriginalLexicalEvidence":v,"subjectLexicalStructure":subject.evidence,"objectLexicalStructure":object.evidence,"obliqueLexicalStructures":obliques.iter().map(|(i,n)|json!({"sourceCaseSpan":span(&words[*i]),"actualOriginalCaseFormObservations":p["caseForms"][lower(&words[*i])],"nominal":n.evidence})).collect::<Vec<_>>(),"sourceCorpusRoleOrder":{"fitSha256":p["fitSha256"],"observedOrder":"subject predicate object","matchingOriginalRoleOrderCount":svo,"allFiniteTransitiveOriginalCases":total},"originalDependencyWasNotAssumedCorrect":true,"allOrthographicSourceSpansPreserved":true,"completeOriginalSourceCoverage":true}));
   if result.len()>12{return Ok(vec![]);}
  }
 }
 Ok(result)
}
