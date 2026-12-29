//! An explicit owner metalinguistic role pair is acquired from exact
//! grammatical source scope, not a particular stock teaching sentence.
//! Quotation and speech-content attachment keep the two original clauses
//! independently interpretable, including mixed source languages.
//! Ordinary correction of a fact is not lexical equivalence evidence.
use super::*;
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Span{pub start:usize,pub end:usize,pub text:String}
#[derive(Clone)]
pub(super) struct Pair{pub left:Span,pub right:Span,pub evidence:Value,pub language:String}
#[derive(Clone,Default)]
struct Anchors{meaning:BTreeSet<String>,speech:BTreeSet<String>,equivalence:BTreeSet<String>}
static ANCHORS:std::sync::OnceLock<Anchors>=std::sync::OnceLock::new();
fn anchors(bank:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Anchors,String>{
 if let Some(a)=ANCHORS.get(){return Ok(a.clone());}let mut a=Anchors::default();
 for word in ["mean","define","denote","signify"]{a.meaning.extend(bank.original_candidates(word,"v",c)?.into_keys());}
 for word in ["say","utter","express","state","phrase","speak"]{a.speech.extend(bank.original_candidates(word,"v",c)?.into_keys());}
 for (word,pos) in [("equivalent","a"),("equivalence","n"),("synonymous","a"),("synonym","n"),("paraphrase","v"),("paraphrase","n"),("equate","v"),("same","a")]{a.equivalence.extend(bank.original_candidates(word,pos,c)?.into_keys());}
 let _=ANCHORS.set(a.clone());Ok(a)
}
static VOCAB:std::sync::OnceLock<std::sync::Mutex<BTreeMap<String,BTreeSet<String>>>>=std::sync::OnceLock::new();
fn vocabulary(language:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 let store=VOCAB.get_or_init(||std::sync::Mutex::new(BTreeMap::new()));if let Ok(rows)=store.lock(){if let Some(row)=rows.get(language){return Ok(row.clone());}}
 let a=anchors(bank,c)?;let ids=a.meaning.iter().chain(&a.speech).chain(&a.equivalence).cloned().collect::<BTreeSet<_>>();let mut result=BTreeSet::new();
 for id in ids{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native metalinguistic source inventory".into());}let Some(concept)=bank.original_concept(&id,c)?else{continue;};
  if language=="en"{for member in concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){result.insert(member.to_lowercase());}}
  else if let Some(ili)=concept["originalSynset"]["ili"].as_str(){for row in dictionary.target_sense_candidates(language,&id,ili,None,c)?{if let Some(form)=row["foreignSourceSurface"].as_str(){result.insert(form.to_lowercase());}}}
 }
 if let Ok(mut rows)=store.lock(){rows.insert(language.into(),result.clone());}Ok(result)
}
fn role(n:&Value)->&str{n["dependentRole"].as_str().or_else(||n["relation"].as_str()).unwrap_or("").split(':').next().unwrap_or("")}
fn token_id(n:&Value)->Option<u64>{n["tokenId"].as_u64().or_else(||n["id"].as_u64())}
fn parent(n:&Value)->Option<u64>{n["predictedParent"].as_u64().or_else(||n["head"].as_u64())}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn tag(n:&Value)->&str{n["observedStructuralTag"].as_str().or_else(||n["tag"].as_str()).unwrap_or("")}
fn span(n:&Value)->Option<(usize,usize)>{let row=n.get("originalSpan").or_else(||n.get("byteSpan"))?;Some((row[0].as_u64()?as usize,row[1].as_u64()?as usize))}
fn surface(n:&Value)->&str{n["originalText"].as_str().or_else(||n["surface"].as_str()).unwrap_or("")}
fn token<'a>(nodes:&'a[Value],id:u64)->Option<&'a Value>{nodes.iter().find(|r|token_id(r)==Some(id))}
fn children<'a>(nodes:&'a[Value],id:u64)->impl Iterator<Item=&'a Value>{nodes.iter().filter(move|r|parent(r)==Some(id))}
fn content_pos(n:&Value)->bool{matches!(pos(n),"VERB"|"AUX"|"ADJ"|"NOUN"|"PROPN")}
fn lexical_part(n:&Value)->Option<&'static str>{match pos(n){"VERB"|"AUX"=>Some("v"),"ADJ"=>Some("a"),"NOUN"|"PROPN"=>Some("n"),"ADV"=>Some("r"),_=>None}}
fn original_senses(language:&str,form:&str,part:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{Ok(bank.original_candidates(form,part,c)?.into_keys().collect())}
 else{let pos=match part{"v"=>"VERB","a"=>"ADJ","n"=>"NOUN",_=>"ADV"};Ok(dictionary.english_senses(language,form,Some(pos),c)?.iter().filter_map(|row|row["englishSourceSynset"].as_str().map(str::to_owned)).collect())}
}
#[derive(Clone)]
struct Operator{root:u64,content_parent:u64,tokens:BTreeSet<u64>,meaning:bool,speech:bool,equivalence:bool,evidence:Value}
fn classify(model:&control_language_structure::StructureModel,nodes:&[Value],root:u64,text:&str,memory:u64,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Vec<Operator>,String>{
 let Some(node)=token(nodes,root)else{return Ok(vec![]);};let Some(part)=lexical_part(node)else{return Ok(vec![]);};let a=anchors(bank,c)?;let forms=super::super::source_lexical_forms::token_forms(model,node,memory)?;let mut candidates=BTreeMap::<(u64,BTreeSet<u64>),Vec<Value>>::new();
 let mut single=Vec::new();for (form,morphology) in &forms{let ids=original_senses(&model.language,form,part,bank,dictionary,c)?;let meaning=ids.intersection(&a.meaning).cloned().collect::<Vec<_>>();let speech=ids.intersection(&a.speech).cloned().collect::<Vec<_>>();let equivalence=ids.intersection(&a.equivalence).cloned().collect::<Vec<_>>();if !meaning.is_empty()||!speech.is_empty()||!equivalence.is_empty(){single.push(json!({"actualOriginalMetaPredicateLemma":form,"actualSourceLemmaEvidence":morphology,"meaningConcepts":meaning,"speechConcepts":speech,"equivalenceConcepts":equivalence,"originalPredicateSpan":span(node)}));}}
 if !single.is_empty(){candidates.insert((root,BTreeSet::from([root])),single);}
 // Original contiguous multiword predicate constructions, e.g. a source
 // lexicalized complement/particle. Every lexical form is obtained from
 // native original inflection and source concept inventories.
 for child in children(nodes,root).filter(|n|matches!(role(n),"xcomp"|"compound"|"fixed")&&pos(n)=="VERB"){
  let Some(child_id)=token_id(child)else{continue;};let Some((a0,a1))=span(node)else{continue;};let Some((b0,b1))=span(child)else{continue;};let (first,second,lo,hi)=if a0<=b0{(node,child,a1,b0)}else{(child,node,b1,a0)};
  if lo>hi||!text.get(lo..hi).is_some_and(|v|v.chars().all(char::is_whitespace)){continue;}
  let left=super::super::source_lexical_forms::token_forms(model,first,memory)?;let right=super::super::source_lexical_forms::token_forms(model,second,memory)?;let mut witnesses=vec![];
  for (l,le) in &left{for(r,re)in &right{let phrase=format!("{l} {r}");let ids=original_senses(&model.language,&phrase,"v",bank,dictionary,c)?;let meaning=ids.intersection(&a.meaning).cloned().collect::<Vec<_>>();let speech=ids.intersection(&a.speech).cloned().collect::<Vec<_>>();let equivalence=ids.intersection(&a.equivalence).cloned().collect::<Vec<_>>();if !meaning.is_empty()||!speech.is_empty()||!equivalence.is_empty(){witnesses.push(json!({"actualOriginalMetaPredicateLemma":phrase,"actualOriginalMultiwordPredicateSourceTokens":[first,second],"actualSourceLemmaEvidence":[le,re],"meaningConcepts":meaning,"speechConcepts":speech,"equivalenceConcepts":equivalence}));}}}
  if !witnesses.is_empty(){candidates.insert((child_id,BTreeSet::from([root,child_id])),witnesses);}
 }
 Ok(candidates.into_iter().map(|((content_parent,tokens),rows)|Operator{root,content_parent,tokens,meaning:rows.iter().any(|r|r["meaningConcepts"].as_array().is_some_and(|v|!v.is_empty())),speech:rows.iter().any(|r|r["speechConcepts"].as_array().is_some_and(|v|!v.is_empty())),equivalence:rows.iter().any(|r|r["equivalenceConcepts"].as_array().is_some_and(|v|!v.is_empty())),evidence:json!(rows)}).collect())
}
fn quote_spans(text:&str)->Option<Vec<Span>>{
 let mut open=None::<(usize,char)>;let mut rows=vec![];for (i,c) in text.char_indices(){if let Some((start,close))=open{if c==close{let raw=text.get(start..i)?;let literal=raw.trim();if literal.is_empty(){return None;}let a=start+raw.find(literal)?;rows.push(Span{start:a,end:a+literal.len(),text:literal.into()});open=None;}continue;}
  let close=match c{'"'=>'"','“'=>'”','«'=>'»','„'=>'“','「'=>'」','『'=>'』',_=>continue};open=Some((i+c.len_utf8(),close));}
 if open.is_some(){None}else{Some(rows)}
}
fn tokens_in_span(nodes:&[Value],scope:&Span)->BTreeSet<u64>{nodes.iter().filter(|n|span(n).is_some_and(|(a,b)|a>=scope.start&&b<=scope.end)).filter_map(token_id).collect()}
fn source_span_for_content(nodes:&[Value],root:u64,text:&str,contract:&Value)->Option<(Span,BTreeSet<u64>,Vec<Value>)>{
 let mut ids=BTreeSet::new();let mut agenda=vec![root];while let Some(i)=agenda.pop(){if !ids.insert(i){return None;}for n in children(nodes,i){agenda.push(token_id(n)?);}}
 let mut markers=vec![];for n in children(nodes,root).filter(|n|role(n)=="mark"&&matches!(pos(n),"SCONJ"|"PART"|"ADP")){let id=token_id(n)?;let scope=contract["originalStructuralScopeGraph"]["scopeEdges"].as_array().into_iter().flatten().find(|r|r["childClauseTokenId"].as_u64()==Some(root));
  let meanings=scope.into_iter().flat_map(|r|r["originalOperatorMarkers"].as_array().into_iter().flatten()).find(|r|r["originalMarker"]["tokenId"].as_u64()==Some(id)).and_then(|r|r["candidateOperatorMeanings"].as_array());
  if meanings.is_some_and(|rows|rows.iter().any(|r|!matches!(r.as_str(),Some("unclassified-subordinate-scope")))){return None;}
  if !matches!(token(nodes,root).map(role),Some("ccomp"|"csubj"|"xcomp")){return None;}ids.remove(&id);markers.push(n.clone());
 }
 let mut ordered=nodes.iter().filter(|n|token_id(n).is_some_and(|i|ids.contains(&i))).collect::<Vec<_>>();ordered.sort_by_key(|n|span(n).map(|p|p.0));while ordered.first().is_some_and(|n|pos(n)=="PUNCT"){ordered.remove(0);}while ordered.last().is_some_and(|n|pos(n)=="PUNCT"&&matches!(surface(n),","|":"|"\""|"”"|"»"|"“"|"」"|"』")){ordered.pop();}
 let first=ordered.first()?;let last=ordered.last()?;let a=span(first)?.0;let b=span(last)?.1;let raw=text.get(a..b)?;if raw.is_empty()||!ordered.iter().any(|n|content_pos(n)){return None;}
 for w in ordered.windows(2){if !text.get(span(w[0])?.1..span(w[1])?.0)?.chars().all(char::is_whitespace){return None;}}
 Some((Span{start:a,end:b,text:raw.into()},ids,markers))
}
fn owner_subject(nodes:&[Value],op:&Operator)->Option<Value>{let rows=children(nodes,op.root).filter(|n|role(n)=="nsubj"&&pos(n)=="PRON"&&tag(n).contains("Person=1")&&!tag(n).contains("Number=Plur")).collect::<Vec<_>>();let [n]=rows.as_slice()else{return None;};Some((*n).clone())}
fn content_children(nodes:&[Value],op:&Operator)->Vec<u64>{children(nodes,op.content_parent).filter(|n|matches!(role(n),"ccomp"|"csubj"|"xcomp"|"obj")&&content_pos(n)&&children(nodes,token_id(n).unwrap_or(0)).any(|p|matches!(role(p),"nsubj"|"csubj"))).filter_map(token_id).collect()}
fn clean_matrix(nodes:&[Value],content:&BTreeSet<u64>,operators:&BTreeSet<u64>,markers:&BTreeSet<u64>)->bool{
 nodes.iter().all(|n|{let Some(id)=token_id(n)else{return false;};if content.contains(&id)||operators.contains(&id)||markers.contains(&id){return true;}if matches!(surface(n),"?"|"？")||tag(n).contains("Polarity=Neg")||tag(n).contains("Mood=Cnd")||tag(n).contains("VerbType=Mod")||role(n)=="neg"{return false;}
 pos(n)=="PUNCT"||pos(n)=="PRON"&&role(n)=="nsubj"&&tag(n).contains("Person=1")||matches!(role(n),"aux"|"cop"|"mark"|"case"|"cc"|"det")&&matches!(pos(n),"AUX"|"SCONJ"|"ADP"|"PART"|"CCONJ"|"DET")
 })
}
fn pair_from_contract(model:&control_language_structure::StructureModel,contract:&Value,text:&str,memory:u64,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Vec<Pair>,String>{
 let Some(nodes)=contract["sourceTokens"].as_array()else{return Ok(vec![]);};if nodes.is_empty(){return Ok(vec![]);}
 let mut ordered=nodes.iter().collect::<Vec<_>>();ordered.sort_by_key(|n|span(n).map(|p|p.0));let mut end=0;for n in &ordered{let Some((a,b))=span(n)else{return Ok(vec![]);};if a<end||text.get(a..b)!=Some(surface(n))||!text.get(end..a).is_some_and(|v|v.chars().all(char::is_whitespace)){return Ok(vec![]);}end=b;}if !text.get(end..).is_some_and(|v|v.chars().all(char::is_whitespace)){return Ok(vec![]);}
 let quoted=quote_spans(text).unwrap_or_default();let mut out=vec![];let roots=nodes.iter().filter(|r|parent(r)==Some(0)).filter_map(token_id).collect::<Vec<_>>();
 for root in roots{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native metalinguistic source pair".into());}let Some(root_token)=token(nodes,root)else{continue;};if tag(root_token).contains("Mood=Cnd"){continue;}
  let operators=classify(model,nodes,root,text,memory,bank,dictionary,c)?;
  for op in operators.into_iter().filter(|o|o.meaning||o.equivalence){
   // Explicit quoted complete clauses independently establish source
   // language/roles in their own native parser, even when the matrix
   // utterance is in another language.
   if let [left,right]=quoted.as_slice(){let mut content=tokens_in_span(nodes,left);content.extend(tokens_in_span(nodes,right));if (!op.meaning||op.equivalence||owner_subject(nodes,&op).is_some())&&!op.tokens.iter().any(|i|content.contains(i))&&clean_matrix(nodes,&content,&op.tokens,&BTreeSet::new()){
     out.push(Pair{left:left.clone(),right:right.clone(),language:model.language.clone(),evidence:json!({"actualOriginalMetalinguisticOperator":op.evidence,"actualExactQuotedSourceContent":true,"actualOriginalSourceStructuralRevision":model.revision,"actualOriginalContentSpans":[[left.start,left.end],[right.start,right.end]],"actualWholeOriginalTokenCoverage":true,"actualIndependentContentInterpretationRequired":true,"ownerExplicitEquivalence":true})});
   }}
   // First-person speech-content plus first-person intended-meaning
   // content in the actual original subordinate/matrix role structure.
   let owner=owner_subject(nodes,&op);let meaning_contents=content_children(nodes,&op);if let (Some(owner),[right_id])=(owner.as_ref(),meaning_contents.as_slice()){
   for subordinate in children(nodes,op.root).filter(|n|role(n)=="advcl"&&pos(n)=="VERB"){let Some(speech_root)=token_id(subordinate)else{continue;};
    for speech in classify(model,nodes,speech_root,text,memory,bank,dictionary,c)?.into_iter().filter(|o|o.speech){let Some(speaker)=owner_subject(nodes,&speech)else{continue;};let speech_contents=content_children(nodes,&speech);let [left_id]=speech_contents.as_slice()else{continue;};
     let Some((left,left_tokens,left_markers))=source_span_for_content(nodes,*left_id,text,contract)else{continue;};let Some((right,right_tokens,right_markers))=source_span_for_content(nodes,*right_id,text,contract)else{continue;};
     if left.end>right.start&&right.end>left.start{continue;}let content=left_tokens.union(&right_tokens).copied().collect::<BTreeSet<_>>();let operators=op.tokens.union(&speech.tokens).copied().collect::<BTreeSet<_>>();let markers=left_markers.iter().chain(&right_markers).filter_map(token_id).collect::<BTreeSet<_>>();if !clean_matrix(nodes,&content,&operators,&markers){continue;}
     out.push(Pair{left:left.clone(),right:right.clone(),language:model.language.clone(),evidence:json!({"actualOriginalMetalinguisticOperator":op.evidence,"actualOriginalSpeechOperator":speech.evidence,"actualIndependentOwnerFirstPersonSpeechSubject":speaker,"actualIndependentOwnerFirstPersonMeaningSubject":owner,"actualOriginalSpeechContentClause":left_id,"actualOriginalMeaningContentClause":right_id,"actualOriginalContentSpans":[[left.start,left.end],[right.start,right.end]],"actualOriginalComplementMarkers":[left_markers,right_markers],"actualOriginalSourceStructuralRevision":model.revision,"actualWholeOriginalTokenCoverage":true,"actualIndependentContentInterpretationRequired":true,"ownerExplicitEquivalence":true})});
    }
   }
   }
   // Explicit direct equivalence between independently predicated source
   // argument clauses is not an ordinary factual correction.
   if op.equivalence||(op.meaning&&owner_subject(nodes,&op).is_some()){let source_contents=content_children(nodes,&op);if let [left_id,right_id]=source_contents.as_slice(){let (Some((mut left,la,lm)),Some((mut right,ra,rm)))=(source_span_for_content(nodes,*left_id,text,contract),source_span_for_content(nodes,*right_id,text,contract))else{continue;};if left.start>right.start{std::mem::swap(&mut left,&mut right);}if left.end>right.start{continue;}let content=la.union(&ra).copied().collect::<BTreeSet<_>>();let markers=lm.iter().chain(&rm).filter_map(token_id).collect::<BTreeSet<_>>();if clean_matrix(nodes,&content,&op.tokens,&markers){out.push(Pair{left:left.clone(),right:right.clone(),language:model.language.clone(),evidence:json!({"actualOriginalMetalinguisticOperator":op.evidence,"actualDirectSourcePropositionRoleOperands":source_contents,"actualOriginalContentSpans":[[left.start,left.end],[right.start,right.end]],"actualOriginalSourceStructuralRevision":model.revision,"actualWholeOriginalTokenCoverage":true,"actualIndependentContentInterpretationRequired":true,"ownerExplicitEquivalence":true})});}}}
  }
 }
 Ok(out)
}
pub(super) fn acquire(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Pair>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(legacy_explicit_pair(&s.text));}
 let language=super::super::super::source_requested_operation::language_for_structure(s,grant)?;if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(None);}
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory){Ok(Some(v))=>&v.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/3);let vocab=vocabulary(&language,&mut bank,&mut dictionary,c)?;
 let potential=s.text.split(|ch:char|!ch.is_alphabetic()).filter(|w|!w.is_empty()).any(|w|super::super::source_lexical_forms::surface_forms(model,w,memory).ok().is_some_and(|rows|rows.keys().any(|l|vocab.contains(l)))||vocab.iter().any(|v|v.split_whitespace().next().is_some_and(|x|x.eq_ignore_ascii_case(w))));
 // Japanese and any source with native unspaced tokenization cannot
 // be excluded by a whitespace-derived lexical activation shortcut.
 // The actual original structural operator and complete source scope
 // still decide the owner-equivalence authority below.
 if !potential&&language!="ja"{return Ok(if language=="en"{legacy_explicit_pair(&s.text)}else{None});}let contract=super::super::super::source_requested_operation::request_contract(s,model,memory,c)?;
 if contract.is_null(){return Ok(None);}let mut rows=pair_from_contract(model,&contract,&s.text,memory,&mut bank,&mut dictionary,c)?;
 // Source boundary hypotheses are independent structure candidates. Only
 // the exact original single-sentence meta utterance needs alternatives.
 let spans=contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().filter(|r|r["kind"]=="sentence-hypothesis").collect::<Vec<_>>();if spans.len()==1{
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;
  for candidate in lattice["hypotheses"].as_array().into_iter().flatten(){let Ok(local)=control_language_structure::objective::source_contract_from_graph(model,&s.text,&candidate["graph"],&Value::Null)else{continue;};rows.extend(pair_from_contract(model,&local,&s.text,memory,&mut bank,&mut dictionary,c)?);}
 }
 let mut pairs=BTreeMap::<String,Vec<Pair>>::new();for row in rows{pairs.entry(json!([row.left.start,row.left.end,row.right.start,row.right.end]).to_string()).or_default().push(row);}
 if pairs.is_empty()&&language=="en"{return Ok(legacy_explicit_pair(&s.text));}if pairs.len()!=1{return Ok(None);}let group=pairs.into_values().next().unwrap();let mut result=group[0].clone();result.evidence["actualIndependentOriginalStructuralWitnesses"]=json!(group.iter().map(|p|&p.evidence).collect::<Vec<_>>());Ok(Some(result))
}

// The previous explicit teaching convention remains compatible. Both
// content clauses still require independent exact original meaning and role
// alignment; this syntax never licenses assertion or an inferred synonym.
fn legacy_explicit_pair(text:&str)->Option<Pair>{
 let body=text.trim();let base=text.find(body)?;let lower=body.to_ascii_lowercase();let prefix="when i say ";if !lower.starts_with(prefix){return None;}let at=lower[prefix.len()..].find(", i mean ")?+prefix.len();if lower[at+9..].contains(", i mean "){return None;}
 fn exact(raw:&str,start:usize)->Option<Span>{let t=raw.trim().trim_end_matches(['.','!']).trim_matches('"').trim();if t.is_empty(){return None;}let a=start+raw.find(t)?;Some(Span{start:a,end:a+t.len(),text:t.into()})}
 let left=exact(&body[prefix.len()..at],base+prefix.len())?;let right=exact(&body[at+9..],base+at+9)?;
 Some(Pair{left:left.clone(),right:right.clone(),language:"en".into(),evidence:json!({"actualOriginalExplicitLegacyMetalinguisticConstruction":true,"actualOriginalContentSpans":[[left.start,left.end],[right.start,right.end]],"actualIndependentContentInterpretationRequired":true,"ownerExplicitEquivalence":true})})
}
