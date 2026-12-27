//! Original multilingual request to original live service contract alignment.
//! Interlingual lexical identities are conditional retrieval/role proposals,
//! never a translated executable request or grant to contact a partner.
use super::*;
use control_language_structure::{interlingual_bank,objective,StructureModel};
fn lang(text:&str,requested:Option<&str>,memory:u64)->Result<String,String>{
 if let Some(q)=requested.filter(|q|matches!(*q,"fr"|"de"|"ja")){return Ok(q.into());}
 let evidence=control_language_structure::language_id_runtime::identify(text,memory/4).unwrap_or(Value::Null);
 Ok(evidence["bestCandidate"].as_str().filter(|q|matches!(*q,"fr"|"de"|"ja")&&evidence["relativeSourceEvidenceQualified"]==true&&evidence["sourceEvidenceQualified"]==true).unwrap_or("en").into())
}
pub(super) fn language(text:&str,requested:Option<&str>,memory:u64)->Result<String,String>{lang(text,requested,memory)}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: multilingual original service alignment".into())}else{Ok(())}}
fn token_terms(raw:&str,model:&StructureModel)->BTreeSet<String>{super::terms(raw,model)}
fn span(v:&Value)->Option<(u64,u64)>{v[0].as_u64().zip(v[1].as_u64())}
fn overlap(a:&Value,b:&Value)->bool{span(a).zip(span(b)).is_some_and(|((x,y),(a,b))|a<=x&&x<y&&y<=b)}
#[derive(Clone)]struct SourceRole{token:Value,kind:String,forms:BTreeSet<String>,witnesses:Vec<Value>}
fn primary(o:&Value,rows:&[Value])->bool{let mut current=o;let mut seen=BTreeSet::new();loop{if current["predictedParent"]==0||current["parentRelation"]=="root"{return true;}if current["parentRelation"]!="conj"{return false;}let Some(parent)=current["predictedParent"].as_u64()else{return false;};if !seen.insert(parent){return false;}let Some(next)=rows.iter().find(|r|r["clauseId"].as_u64()==Some(parent))else{return false;};current=next;}}
pub(super) fn align(text:&str,language:&str,rows:&[Value],english:&StructureModel,memory:u64,work:u64,c:&AtomicBool)->Result<(Value,BTreeMap<String,Value>),String>{
 let Some(pack)=control_language_structure::multilingual_pack::get(language,memory/2)?else{return Ok((json!({"hypotheses":[],"sourceObligationContract":null}),BTreeMap::new()));};
 let model=&pack.model;let g=control_language_structure::analyze(model,text,memory/2,c)?;let contract=objective::source_contract_from_graph(model,text,&g,&Value::Null)?;
 let clauses=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut bank=interlingual_bank::Bank::new(memory/2);let mut cache=BTreeMap::<(String,String),(BTreeSet<String>,Vec<Value>)>::new();let mut acquired=Vec::<(Value,Vec<SourceRole>)>::new();
 let mut remaining=work.max(1);
 for clause in clauses.iter().filter(|r|primary(r,clauses)&&r["negativeDirectiveSignal"]!=true){stop(c)?;
  let mut roles=Vec::new();let mut owned=vec![("predicate".to_owned(),clause["predicateSpan"].clone())];
  owned.extend(clause["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|r["role"].as_str().is_some_and(|role|!role.starts_with("nsubj")&&role!="subject")).map(|r|("argument".to_owned(),r["originalSpan"].clone())));
  for(kind,role)in owned{for token in tokens.iter().filter(|t|overlap(&t["originalSpan"],&role)){stop(c)?;let Some(pos)=token["partOfSpeech"].as_str().filter(|p|matches!(*p,"VERB"|"NOUN"|"ADJ"|"ADV"|"PROPN"))else{continue;};let Some(raw)=token["originalText"].as_str()else{continue;};
    let mut lemmas=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{lemmas.extend(space.lemmas(raw));}
    let mut forms=BTreeSet::new();let mut witnesses=vec![];
    for lemma in lemmas{let key=(lemma.clone(),pos.to_owned());if !cache.contains_key(&key){if remaining==0{continue;}remaining-=1;let mut target_words=BTreeSet::new();let mut exact=vec![];
      if pos=="PROPN"{target_words.extend(token_terms(&lemma,english));exact.push(json!({"actualUntranslatedOriginalProperName":lemma}));}
      else{let senses=match bank.english_senses(language,&lemma,Some(pos),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>vec![]};
       for sense in senses{let members=sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();for member in &members{target_words.extend(token_terms(member,english));}
        if !members.is_empty(){exact.push(json!({"originalSourceLemma":lemma,"originalLexicalConceptId":sense["ili"],"actualEnglishSourceSynset":sense["englishSourceSynset"],"actualEnglishOriginalMembers":members,"roleEquivalenceNotEstablished":true}));}}
      }cache.insert(key.clone(),(target_words,exact));}
     if let Some((w,p))=cache.get(&key){forms.extend(w.iter().cloned());witnesses.extend(p.iter().cloned());}
    }
    if !forms.is_empty(){roles.push(SourceRole{token:token.clone(),kind:kind.clone(),forms,witnesses});}
  }}
  if roles.iter().any(|r|r.kind=="predicate"){acquired.push((clause.clone(),roles));}
 }
 let mut descriptors=vec![];let mut frequency=BTreeMap::<String,usize>::new();
 for row in rows{stop(c)?;let title=token_terms(row["title"].as_str().unwrap_or(""),english);let mut all=title.clone();all.extend(token_terms(row["description"].as_str().unwrap_or(""),english));for w in &all{*frequency.entry(w.clone()).or_default()+=1;}descriptors.push((row,title,all));}
 let weight=|term:&String|frequency.get(term).map(|n|((rows.len()+1)as f64/(*n+1)as f64).ln()+1.).unwrap_or(0.);
 let mut hypotheses=vec![];let mut distinct=BTreeMap::new();
 for(row,title,all)in descriptors{stop(c)?;let mut covered=0usize;let mut score=0.;let mut evidence=vec![];let mut matching=BTreeSet::new();
  for(clause,roles)in &acquired{let mut pred=false;let mut args=0.;let mut local=vec![];
   for r in roles{let hits=r.forms.intersection(&all).cloned().collect::<Vec<_>>();if hits.is_empty(){continue;}
    let best=hits.iter().map(|w|weight(w)*(if title.contains(w){1.5}else{1.})).fold(0.,f64::max);if r.kind=="predicate"{pred=true;score+=best;}else{args+=best;}
    matching.extend(hits.iter().cloned());local.push(json!({"actualOriginalRequestRole":r.kind,"actualOriginalRequestToken":r.token,"actualSourceLexicalIdentityCandidates":r.witnesses,"actualOriginalCatalogLexemesMatched":hits,"actualOriginalCatalogTitleRole":row["title"],"conditionalServiceRelevanceOnly":true}));
   }
   if pred{covered+=1;score+=args*0.65;evidence.push(json!({"actualOriginalRequestClause":clause,"actualSourceRoleAndCatalogAlignment":local,"actualPredicateEvidencePresent":true,"originalMeaningOrAuthorizationNotEstablished":true}));}
  }
  if covered==0{continue;}let id=row["id"].as_str().unwrap_or("").to_owned();let normalized=score/(acquired.len().max(1)as f64);
  distinct.insert(id.clone(),json!({"score":normalized/(1.+normalized),"distinctOriginalCatalogTerms":matching,"actualMultilingualCatalogRoleEvidence":true}));
  hypotheses.push(json!({"capability":id,"primaryClauseCoverage":covered,"score":normalized,"clauseEvidence":evidence,"actualOriginalNativeLanguage":language,"actualIndependentServiceContractQualificationRequired":true}));
 }
 Ok((json!({"hypotheses":hypotheses,"sourceObligationContract":contract,"workflowHypothesis":null,"actualSourceLexicalWorkRemaining":remaining,"actualSourcePrimaryClausesWithLexicalRoles":acquired.len(),"externalEffectsAuthorized":false}),distinct))
}
