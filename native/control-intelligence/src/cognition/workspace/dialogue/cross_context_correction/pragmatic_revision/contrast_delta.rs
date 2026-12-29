//! Explicit old/new operand contrast identifies a semantic edit, including
//! after intervening topics. This derives the target from independently
//! retained inquiry expressions and complete source grammar, not whichever
//! earlier answer happened to resemble the correction.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn head(n:&Value)->Option<u64>{n["head"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn neg(n:&Value)->bool{matches!(role(n),"neg"|"advmod")&&n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))}
fn nominal(n:&Value)->bool{matches!(pos(n),"NOUN"|"PROPN"|"ADJ"|"NUM")}
fn members(nodes:&[Value],root:u64,other:u64)->Option<(BTreeSet<u64>,Vec<Value>,Vec<Value>)>{
 let mut owned=BTreeSet::from([root]);let mut frontier=vec![root];let mut negative=vec![];let mut operators=vec![];
 while let Some(p)=frontier.pop(){for n in nodes.iter().filter(|n|head(n)==Some(p)){let i=id(n)?;if i==other||pos(n)=="PUNCT"{continue;}if p==root&&neg(n){negative.push(n.clone());continue;}if p==root&&role(n)=="cc"&&pos(n)=="CCONJ"{operators.push(n.clone());continue;}
  if !matches!(role(n),"det"|"amod"|"compound"|"flat"|"fixed"|"nmod"|"nummod"|"case")||n["tag"].as_str().is_some_and(|v|v.contains("Polarity=Neg")||v.contains("PronType=Tot")||v.contains("PronType=Neg")){return None;}if !owned.insert(i){return None;}frontier.push(i);
 }}Some((owned,negative,operators))
}
fn fragment(s:&Interaction,model:&control_language_structure::StructureModel,nodes:&[Value],root:&Value,owned:&BTreeSet<u64>,memory:u64)->Result<Option<Value>,String>{
 let mut rows=nodes.iter().filter(|n|id(n).is_some_and(|i|owned.contains(&i))).collect::<Vec<_>>();rows.sort_by_key(|n|span(n).map(|p|p.0));let Some((a,b))=rows.first().and_then(|n|span(n)).zip(rows.last().and_then(|n|span(n))).map(|(a,b)|(a.0,b.1))else{return Ok(None);};
 if rows.windows(2).any(|p|span(p[0]).zip(span(p[1])).and_then(|(a,b)|s.text.get(a.1..b.0)).is_none_or(|v|!v.chars().all(char::is_whitespace))){return Ok(None);}
 let Some(raw)=s.text.get(a..b).filter(|v|!v.trim().is_empty())else{return Ok(None);};if rows.iter().any(|n|span(n).and_then(|(a,b)|s.text.get(a..b))!=n["surface"].as_str()){return Ok(None);}
 let forms=super::super::super::source_lexical_forms::token_forms(model,root,memory)?;
 Ok(Some(json!({"actualOriginalFragmentText":raw,"actualOriginalFragmentSpan":[a,b],"actualOriginalLocalFragmentSpan":[0,raw.len()],"actualOriginalFragmentRoot":root,"actualOriginalSourceLemmaAlternatives":forms.keys().collect::<Vec<_>>(),"actualOriginalSourceLemmaEvidence":forms,"actualOriginalSourceCase":root["tag"].as_str().and_then(|v|v.split('|').find_map(|x|x.strip_prefix("Case="))),"actualOriginalSourceLanguage":model.language,"actualOriginalStructureRevision":model.revision,"actualOriginalOwnerSource":s.source,"actualOriginalOperandTokenIds":owned,"allOriginalFragmentTokensCovered":true})))
}
pub(super) fn acquire(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some((model,pack))=language_models(language,memory)?else{return Ok(vec![]);};if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(vec![]);}
 let tags=control_language_structure::source_token_tag_evidence(model,&s.text,memory/4,c)?;if !tags["actualSourceTokenTagEvidence"].as_array().into_iter().flatten().any(|n|n["actualPrimarySourceTag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))){return Ok(vec![]);}
 let graph=control_language_structure::analyze(model,&s.text,memory/2,c)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};if nodes.iter().any(|n|span(n).and_then(|(a,b)|s.text.get(a..b))!=n["surface"].as_str()){return Ok(vec![]);}
 let mut intent=Value::Null;let mut external=BTreeSet::new();let verbs=nodes.iter().filter(|n|matches!(pos(n),"VERB"|"AUX")).collect::<Vec<_>>();
 if let [v]=verbs.as_slice(){if head(v)!=Some(0)||pos(v)!="VERB"{return Ok(vec![]);}let vid=id(v).unwrap_or(0);let owners=nodes.iter().filter(|n|head(n)==Some(vid)&&role(n)=="nsubj"&&owner_subject(n,language,pack)).collect::<Vec<_>>();let [owner]=owners.as_slice()else{return Ok(vec![]);};let raw=v["surface"].as_str().unwrap_or("").to_lowercase();let mut forms=BTreeSet::from([raw.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(&raw));}let mut evidence=vec![];for form in forms{evidence.extend(lexical_operator(language,&form,"intent",memory,c)?);}if evidence.is_empty(){return Ok(vec![]);}external.insert(vid);external.insert(id(owner).unwrap_or(0));intent=json!({"actualOriginalIntentPredicate":v,"actualOriginalOwnerSubject":owner,"actualOriginalIntentLexicalWitnesses":evidence});}else if !verbs.is_empty(){return Ok(vec![]);}
 let detached=if intent.is_null(){super::super::factorized_marker(s,language,grant,c)?}else{None};if let Some(marker)=&detached{if let Some(end)=marker["originalDelimitedScopeStart"].as_u64(){for n in nodes{if span(n).is_some_and(|(_,b)|b as u64<=end){if let Some(i)=id(n){external.insert(i);}}}}}
 let mut out=BTreeMap::new();for a in nodes.iter().filter(|n|nominal(n)){
  let Some(ai)=id(a)else{continue;};let matrix=if intent.is_null(){head(a)==Some(0)||head(a).is_some_and(|v|external.contains(&v))}else{role(a)=="obj"&&head(a).is_some_and(|v|external.contains(&v))};if !matrix{continue;}
  for b in nodes.iter().filter(|n|nominal(n)&&head(n)==Some(ai)&&matches!(role(n),"conj"|"parataxis"|"appos")){
   let Some(bi)=id(b)else{continue;};let(Some((aset,aneg,aop)),Some((bset,bneg,bop)))=(members(nodes,ai,bi),members(nodes,bi,ai))else{continue;};if !aset.is_disjoint(&bset){continue;}
   let (old,old_members,new,new_members,negative)=if aneg.len()==1&&bneg.is_empty(){(a,&aset,b,&bset,&aneg[0])}else if bneg.len()==1&&aneg.is_empty(){(b,&bset,a,&aset,&bneg[0])}else{continue;};
   let ops=aop.iter().chain(&bop).collect::<Vec<_>>();if ops.iter().any(|n|super::super::super::composed_scope::original_operator(language,n).is_some()){continue;} // ordinary conjunction/disjunction is not a substitution
   let mut covered=external.clone();covered.extend(aset.iter().copied());covered.extend(bset.iter().copied());covered.extend(id(negative));covered.extend(ops.iter().filter_map(|n|id(n)));if nodes.iter().any(|n|pos(n)!="PUNCT"&&id(n).is_none_or(|i|!covered.contains(&i))){continue;}
   if ops.is_empty()&&intent.is_null()&&detached.is_none(){continue;}
   let(Some(mut old),Some(mut new))=(fragment(s,model,nodes,old,old_members,memory)?,fragment(s,model,nodes,new,new_members,memory)?)else{continue;};
   let qualified=!intent.is_null()||detached.as_ref().is_some_and(|v|v["actualExplicitCorrectionConcept"]==true);
   old["actualOriginalCompleteNominalStructure"]=graph.clone();new["actualOriginalCompleteNominalStructure"]=graph.clone();new["actualSourceRepairForce"]=json!(if intent.is_null(){"repair"}else{"intent"});new["actualExplicitContrastAnchor"]=json!({"actualOriginalOldOperand":old,"actualOriginalScopedNegation":negative,"actualOriginalContrastConnectors":ops,"actualOriginalOwnerIntent":intent,"actualOriginalDetachedRepairMarker":detached,"allOriginalSourceTokensCovered":true,"actualExplicitIntentRevisionQualified":qualified,"actualNegatedOperandNotWorldFact":true});
   out.entry(json!([new["actualOriginalFragmentSpan"],new["actualExplicitContrastAnchor"]["actualOriginalOldOperand"]["actualOriginalFragmentSpan"],qualified]).to_string()).or_insert(new);
  }
 }Ok(out.into_values().collect())
}
fn anchored_role(s:&Interaction,old:&Value,prior:&Value,atom:&Atom,slot:usize,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(entity)=atom.arguments.get(slot).filter(|v|v.is_string()||v.is_number())else{return Ok(None);};let old_lang=old["actualSourceLanguage"].as_str().unwrap_or("en");let prior_lang=prior["originalLanguage"].as_str().unwrap_or("en");let raw=old["actualOriginalFragmentText"].as_str().unwrap_or("");
 let local=continuation::term_candidates(s,old,prior,atom,slot,grant,c)?;if let Some((_,w))=local.iter().find(|(value,_)|value==entity){if w["requiresOwnerConfirmation"]!=true{return Ok(Some(json!({"actualExactOriginalOperand":entity,"actualAnchorEvidence":w,"actualCompleteSourceAnchor":true})));}}
 let Some(entity)=entity.as_str()else{return Ok(None);};if raw.is_empty()||old_lang==prior_lang{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let row=super::super::nominal_alignment::project_between(old_lang,prior_lang,raw,entity,&mut inter,&mut english,c)?;Ok(row.filter(|v|v["exactSourceLabel"]==true||v["fullLexicalComponentCoverage"]==true&&v["uniqueComponentRoleAlignment"]==true).map(|v|json!({"actualExactOriginalOperand":entity,"actualAnchorEvidence":v,"actualCompleteSourceAnchor":true,"actualIndependentUniversalIdentityNotEstablished":true,"requiresOwnerConfirmation":true})))
}
pub(super) fn plans(s:&Interaction,fragment:&Value,prior:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let atoms=decode::<Vec<Atom>>(&prior["query"]["atoms"],"original inquiry explicit contrast target")?;let old=&fragment["actualExplicitContrastAnchor"]["actualOriginalOldOperand"];let mut by_operand=BTreeMap::<String,Vec<((usize,usize),Value)>>::new();let mut remaining=grant["work"].as_u64().unwrap_or(0);
 for (i,a)in atoms.iter().enumerate(){for(j,arg)in a.arguments.iter().enumerate(){if !(arg.is_string()||arg.is_number())||!semantic::variables(arg).is_empty(){continue;}if remaining==0{return Err("E_RESOURCE: original contrast target search remains".into());}remaining-=1;if c.load(Ordering::Acquire){return Err("E_CANCELLED: native explicit inquiry contrast".into());}if let Some(w)=anchored_role(s,old,prior,a,j,grant,c)?{by_operand.entry(arg.to_string()).or_default().push(((i,j),w));}}}
 let mut out=BTreeMap::new();for matches in by_operand.into_values(){let scopes=matches.iter().map(|r|vec![r.clone()]).chain((matches.len()>1).then_some(matches.clone())).collect::<Vec<_>>();for scope in scopes{let &(i,j)=&scope[0].0;let changes=scope.iter().map(|r|r.0).collect::<Vec<_>>();for(value,mut w)in continuation::term_candidates(s,fragment,prior,&atoms[i],j,grant,c)?{if changes.iter().any(|(i,j)|atoms[*i].arguments[*j]==value){continue;}
   // Repeated same-value roles may be distinct occurrences. Keep separate
   // and co-referent edits as alternatives, never collapse by spelling.
   let mut new=atoms.clone();for(i,j)in &changes{new[*i].arguments[*j]=value.clone();}let revised=match query_delta::construct(&prior["query"],new,&changes){Ok(v)=>v,Err(_)=>continue};let confirm=fragment["actualExplicitContrastAnchor"]["actualExplicitIntentRevisionQualified"]!=true||w["requiresOwnerConfirmation"]==true||scope.iter().any(|r|r.1["requiresOwnerConfirmation"]==true);w["requiresOwnerConfirmation"]=json!(confirm);w["actualOriginalContrastAnchorWitnesses"]=json!(scope);w["actualIndependentAnchorNotDerivedFromAnswer"]=json!(true);
   let row=json!({"kind":"question-intent-repair","actualOriginalQuestionRecord":prior,"actualRevisedNativeQuery":revised,"actualChangedArgumentOccurrences":changes,"sourceRoleBindingWitness":w,"actualAllUnchangedOriginalArgumentRolesPreserved":true,"actualQuestionProjectionPreserved":true,"actualOriginalRepairFragment":fragment,"worldFactsAsserted":false});out.entry(revised.to_string()).or_insert(row);
  }} }
 // A detached contrast can instead be correcting an answer already
 // supplied to a variable position. Preserve this independent reading only
 // where the rejected operand actually matches that original binding.
 if fragment["actualSourceRepairForce"]!="intent"&&prior["query"]["act"]=="query"&&atoms.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>().len()==1{
  for (i,a)in atoms.iter().enumerate(){for(j,arg)in a.arguments.iter().enumerate(){let Some(var)=arg["var"].as_str()else{continue;};let mut anchors=vec![];
   for given in prior["lastOutcome"]["supportedBindings"].as_array().into_iter().flatten(){let Ok(binding)=decode::<Bindings>(given,"original supported answer contrast binding")else{continue;};let ground=semantic::substitute_atom(a,&binding)?;if let Some(w)=anchored_role(s,old,prior,&ground,j,grant,c)?{anchors.push(json!({"actualOriginalVerifiedAnswerBinding":given,"actualOriginalAnswerRoleAnchor":w}));}}
   if anchors.is_empty(){continue;}for(value,mut w)in continuation::term_candidates(s,fragment,prior,a,j,grant,c)?{let mut b=Bindings::new();b.insert(var.to_owned(),value);let statement=semantic::substitute_atom(a,&b)?;if statement.validate(true).is_err(){continue;}w["requiresOwnerConfirmation"]=json!(true);w["actualOriginalContrastAnswerAnchors"]=json!(anchors);
    out.entry(json!([i,statement]).to_string()).or_insert(json!({"kind":"answer-source-assertion","actualOriginalQuestionRecord":prior,"actualOriginalAnswerQueryAtom":a,"actualCorrectedSourceAssertion":statement,"originalAnswerRoleOccurrence":[i,j],"sourceRoleBindingWitness":w,"actualPriorVerifiedAnswerBindings":prior["lastOutcome"]["supportedBindings"],"actualOriginalRepairFragment":fragment,"requiresExplicitOwnerSelection":true,"earlierProofsNotRetracted":true}));
   }
  }}
 }
 Ok(out.into_values().collect())
}
