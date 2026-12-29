//! An elliptical question inherits an exact earlier independently admitted
//! query, not an earlier answer or action authority. Original source grammar
//! establishes the new operand and question force. Shared variable bindings,
//! constant role identity and competing substitutions remain explicit.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn head(n:&Value)->Option<u64>{n["head"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn nominal(n:&Value)->bool{matches!(pos(n),"PROPN"|"NOUN"|"PRON"|"ADJ"|"NUM")&&!tag(n).contains("PronType=Int")}
fn original_case(n:&Value)->Option<&str>{tag(n).split('|').find_map(|s|s.strip_prefix("Case=")).filter(|v|!v.contains(','))}
fn shape(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,memory:u64)->Result<Vec<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};if nodes.is_empty(){return Ok(vec![]);}
 // A complete finite predicate is an independently expressed question, not
 // an elliptical operand. Never drop it to fit a previous inquiry.
 if nodes.iter().any(|n|matches!(pos(n),"VERB"|"AUX")){return Ok(vec![]);}
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|tag(n).contains("PronType=Int")||tag(n).contains("Mood=Int"));if !question{return Ok(vec![]);}
 let mut out=vec![];
 for root in nodes.iter().filter(|n|nominal(n)){
  let Some(rid)=id(root)else{continue;};let parent=head(root).unwrap_or(0);
  if parent!=0&&!nodes.iter().any(|n|id(n)==Some(parent)&&tag(n).contains("PronType=Int")&&matches!(pos(n),"PRON"|"ADV")){continue;}
  let mut owned=BTreeSet::from([rid]);let mut omitted=vec![];let mut case_markers=vec![];let outer_interrogative=nodes.iter().any(|n|id(n)!=Some(rid)&&tag(n).contains("PronType=Int")&&(head(n)==Some(rid)||id(n)==Some(parent)));let mut pending=vec![rid];let mut structural_ok=true;
  while let Some(p)=pending.pop(){for n in nodes.iter().filter(|n|head(n)==Some(p)){
   let Some(i)=id(n)else{structural_ok=false;break;};if matches!(pos(n),"PUNCT"){continue;}
   if role(n)=="cc"&&super::super::super::composed_scope::original_operator(&model.language,n).is_some(){omitted.push(n.clone());continue;}
   if tag(n).contains("PronType=Int"){omitted.push(n.clone());continue;}
   if p==rid&&role(n)=="case"&&pos(n)=="ADP"{omitted.push(n.clone());if !outer_interrogative{case_markers.push(n.clone());}continue;}
   if !matches!(role(n),"det"|"amod"|"compound"|"flat"|"fixed"|"nmod"|"case"|"nummod"){structural_ok=false;break;}
   if !owned.insert(i){structural_ok=false;break;}pending.push(i);
  }if !structural_ok{break;}}
  if !structural_ok{continue;}
  for n in nodes{if pos(n)=="PUNCT"||id(n).is_some_and(|i|owned.contains(&i))||omitted.iter().any(|v|id(v)==id(n)){continue;}
   if tag(n).contains("PronType=Int")&&matches!(pos(n),"PRON"|"ADV"|"DET"){omitted.push(n.clone());continue;}
   if role(n)=="cc"&&super::super::super::composed_scope::original_operator(&model.language,n).is_some(){omitted.push(n.clone());continue;}
   structural_ok=false;break;
  }if !structural_ok{continue;}
  let mut members=nodes.iter().filter(|n|id(n).is_some_and(|i|owned.contains(&i))).collect::<Vec<_>>();members.sort_by_key(|n|span(n).map(|p|p.0));let Some((a,b))=members.first().and_then(|n|span(n)).zip(members.last().and_then(|n|span(n))).map(|(a,b)|(a.0,b.1))else{continue;};
  if members.windows(2).any(|p|span(p[0]).zip(span(p[1])).and_then(|(a,b)|s.text.get(a.1..b.0)).is_none_or(|v|!v.chars().all(char::is_whitespace))){continue;}
  let Some(raw)=s.text.get(a..b).filter(|v|!v.trim().is_empty())else{continue;};if members.iter().any(|n|span(n).and_then(|(a,b)|s.text.get(a..b))!=Some(word(n))){continue;}
  let forms=super::super::super::source_lexical_forms::token_forms(model,root,memory)?;
  let explicit_ops=omitted.iter().filter_map(|n|super::super::super::composed_scope::original_operator(&model.language,n)).collect::<BTreeSet<_>>();
  let force=if explicit_ops.len()==1{match explicit_ops.into_iter().next().unwrap(){"all"=>"coordinated-continuation","any"=>"alternative-continuation",_=>"interrogative-fragment"}}else if explicit_ops.is_empty(){"interrogative-fragment"}else{continue;};
  let role_case=original_case(root).map(str::to_owned);
  out.push(json!({"actualOriginalFragmentText":raw,"actualOriginalFragmentSpan":[a,b],"actualOriginalLocalFragmentSpan":[0,raw.len()],"actualOriginalFragmentRoot":root,"actualOriginalCompleteNominalStructure":graph,"actualOriginalOperandTokenIds":owned,"actualOriginalContinuationOperatorTokens":omitted,"actualOriginalSourceLemmaAlternatives":forms.keys().collect::<Vec<_>>(),"actualOriginalSourceLemmaEvidence":forms,"actualSourceRepairForce":"read-only-ellipsis-continuation","actualOriginalQuestionContinuationForce":force,"actualOriginalSourceCase":role_case,"actualOriginalBareObliqueCaseMarkers":case_markers,"actualSourceLanguage":model.language,"actualOriginalStructureRevision":model.revision,"actualOriginalOwnerSource":s.source,"allOriginalFragmentTokensCovered":true,"actualOriginalInterrogativeForce":true,"actualPriorQuestionIntentNotRevised":true}));
 }
 Ok(out)
}
pub(super) fn acquire(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some((model,_))=language_models(language,memory)?else{return Ok(vec![]);};
 if !s.text.trim_end().ends_with(['?','？']){let tags=control_language_structure::source_token_tag_evidence(model,&s.text,memory/4,c)?;if !tags["actualSourceTokenTagEvidence"].as_array().into_iter().flatten().any(|n|n["actualPrimarySourceTag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("Mood=Int"))){return Ok(vec![]);}}
 let graph=control_language_structure::analyze(model,&s.text,memory/2,c)?;let mut found=shape(s,model,&graph,memory)?;if found.is_empty(){return Ok(vec![]);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;
 for r in lattice["hypotheses"].as_array().into_iter().flatten(){found.extend(shape(s,model,&r["graph"],memory)?);}
 let mut unique=BTreeMap::<String,Value>::new();for row in found{unique.entry(json!([row["actualOriginalFragmentSpan"],row["actualOriginalFragmentRoot"]["partOfSpeech"],row["actualOriginalSourceCase"],row["actualOriginalQuestionContinuationForce"]]).to_string()).or_insert(row);}Ok(unique.into_values().collect())
}
fn compatible_case(prior:&Value,fragment:&Value,atom:&Atom,slot:usize)->bool{
 let case=fragment["actualOriginalSourceCase"].as_str();let role=match slot{0=>"subject",1=>"object",_=>return true};let Some(arg)=atom.arguments.get(slot)else{return false;};
 let cases=prior["actualOriginalQueryRoleWitnesses"].as_array().into_iter().flatten().filter(|r|r["role"]==role&&r["entity"]==*arg&&r.get("actualOriginalSourceLanguage").filter(|v|!v.is_null()).unwrap_or(&prior["originalLanguage"])==&fragment["actualSourceLanguage"]).filter_map(|r|r["sourceHeadTag"].as_str()).filter_map(|t|t.split('|').find_map(|x|x.strip_prefix("Case="))).filter(|c|!c.contains(',')).collect::<BTreeSet<_>>();if case.is_some_and(|c|!cases.is_empty()&&!cases.contains(c)){return false;}
 let markers=fragment["actualOriginalBareObliqueCaseMarkers"].as_array().into_iter().flatten().map(|n|word(n).to_lowercase()).collect::<BTreeSet<_>>();if markers.is_empty(){return true;}
 let original=prior["actualOriginalQueryRoleWitnesses"].as_array().into_iter().flatten().filter(|r|r["role"]==role&&r["entity"]==*arg&&r.get("actualOriginalSourceLanguage").filter(|v|!v.is_null()).unwrap_or(&prior["originalLanguage"])==&fragment["actualSourceLanguage"]).filter_map(|r|r["actualOriginalSourceCaseMarker"].as_str()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 original.is_empty()||!markers.is_disjoint(&original)
}
fn case_marker_unqualified(prior:&Value,fragment:&Value,atom:&Atom,slot:usize)->bool{
 if fragment["actualOriginalBareObliqueCaseMarkers"].as_array().is_none_or(Vec::is_empty){return false;}let role=match slot{0=>"subject",1=>"object",_=>return true};let Some(arg)=atom.arguments.get(slot)else{return true;};
 !prior["actualOriginalQueryRoleWitnesses"].as_array().into_iter().flatten().any(|r|r["role"]==role&&r["entity"]==*arg&&r.get("actualOriginalSourceLanguage").filter(|v|!v.is_null()).unwrap_or(&prior["originalLanguage"])==&fragment["actualSourceLanguage"]&&r["actualOriginalSourceCaseMarker"].is_string())
}
pub(super) fn term_candidates(s:&Interaction,fragment:&Value,prior:&Value,atom:&Atom,slot:usize,grant:&Value,c:&AtomicBool)->Result<Vec<(Value,Value)>,String>{
 if !compatible_case(prior,fragment,atom,slot){return Ok(vec![]);}let n=&fragment["actualOriginalFragmentRoot"];let language=fragment["actualSourceLanguage"].as_str().unwrap_or("en");let raw=fragment["actualOriginalFragmentText"].as_str().unwrap_or("");
 if atom.arguments.get(slot).is_some_and(Value::is_number){if pos(n)!="NUM"||fragment["actualOriginalOperandTokenIds"].as_array().is_none_or(|v|v.len()!=1){return Ok(vec![]);}let typed=serde_json::from_str::<Value>(raw).ok().filter(Value::is_number);return Ok(typed.into_iter().map(|value|(value.clone(),json!({"actualExactNumericSourceOperand":value,"actualOriginalSourceNumericToken":n,"actualNotAnswerSelected":true}))).collect());}
 if atom.predicate=="be"&&slot==1{
  if pos(n)=="PROPN"{let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);let mut qualified=false;
   for lemma in fragment["actualOriginalSourceLemmaAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str){qualified|=if language=="en"{!english.original_candidates(lemma,"n",c)?.is_empty()}else{!inter.english_senses(language,lemma,Some("NOUN"),c)?.is_empty()};}if !qualified{return Ok(vec![]);}
  }
  let rows=candidates_for_term(s,fragment,prior,atom,slot,grant,c)?;return Ok(rows.into_iter().map(|(label,w)|(json!(label),w)).collect());
 }
 if pos(n)=="ADJ"{return Ok(vec![]);}
 let graph=&fragment["actualOriginalCompleteNominalStructure"];let nodes=graph["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);let ids=fragment["actualOriginalOperandTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut out=BTreeMap::<String,(Value,Value)>::new();let mut insert=|value:Value,evidence:Value|{if value.is_string()||value.is_number(){out.entry(value.to_string()).or_insert((value,evidence));}};
 if pos(n)=="PRON"&&ids.len()==1{
  let resolved=if language=="en"{super::super::super::role_discourse::pronoun_resolution(s,raw,slot,true).map(|r|r.map(|w|(w["entity"].clone(),w)))}else{let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(vec![]);};super::super::super::multilingual_references::resolve_in_source(s,n,&pack.surface,slot,&s.text)};
  match resolved{Some(Ok((value,w)))=>insert(value,json!({"actualOriginalFragmentPronounRoleWitness":w,"actualNotAnswerSelected":true})),Some(Err(gap))=>{for v in gap["options"].as_array().into_iter().flatten().filter(|v|v.is_string()){insert(v.clone(),json!({"actualSourceCompetingNominalIdentity":v,"actualOriginalNominalRoleGap":gap,"requiresOwnerConfirmation":true}));}},_=>{}}
 }else if language=="en"{
  let exact=super::super::super::role_discourse::nominal_resolution(s,&raw.to_lowercase(),slot,true);
  match exact{Some(Ok(w))=>insert(w["entity"].clone(),json!({"actualOriginalFragmentNominalRoleWitness":w,"actualNotAnswerSelected":true})),Some(Err(gap))=>{for v in gap["options"].as_array().into_iter().flatten().filter(|v|v.is_string()){insert(v.clone(),json!({"actualSourceCompetingNominalIdentity":v,"actualSelectedNominalRoleWitness":gap["sourceWitnesses"][v.as_str().unwrap_or("")],"requiresOwnerConfirmation":true}));}},None if pos(n)=="PRON"=>{},None=>match open_frame_term(s,raw,slot,true){Ok(value)=>{insert(value.clone(),json!({"actualOriginalLiteralReference":value,"actualSourceNominalGrammar":fragment,"actualNotAnswerSelected":true}));},Err(gap)=>{for v in gap["options"].as_array().into_iter().flatten().filter(|v|v.is_string()){insert(v.clone(),json!({"actualSourceCompetingNominalIdentity":v,"actualOriginalNominalRoleGap":gap,"requiresOwnerConfirmation":true}));}}}}
 }else{
  let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(vec![]);};
  let exact=super::super::super::multilingual_references::resolve_nominal(s,nodes,n,&pack.surface,slot,&s.text,raw,&fragment["actualOriginalFragmentSpan"],&ids,Some(c),false);
  match exact{Some(Ok((value,w)))=>insert(value,json!({"actualOriginalFragmentNominalRoleWitness":w,"actualNotAnswerSelected":true})),Some(Err(gap))=>{for v in gap["options"].as_array().into_iter().flatten().filter(|v|v.is_string()){insert(v.clone(),json!({"actualSourceCompetingNominalIdentity":v,"actualOriginalNominalRoleGap":gap,"requiresOwnerConfirmation":true}));}},None if pos(n)=="PRON"=>{},None=>{
   let excluded=nodes.iter().filter_map(id).filter(|i|!ids.contains(i)).collect::<BTreeSet<_>>();
   if let Some((value,source_span,covered,w))=super::super::super::foreign_roles::term_cancelable(s,nodes,id(n).unwrap_or(0),&s.text,&excluded,true,slot,&pack.surface,c){if covered==ids&&source_span==fragment["actualOriginalFragmentSpan"]{insert(value.clone(),json!({"actualOriginalLiteralReference":value,"actualSourceNominalGrammar":fragment,"actualNativeSourceRoleReference":w,"actualNotAnswerSelected":true}));}}
  }}
 }
 drop(insert);
 // Reuse an actual prior owner local multilingual role correspondence
 // only for its exact fixed original relation tuple. Do not scan every
 // world fact for a translation that might happen to answer the question.
 let candidates=out.values().cloned().collect::<Vec<_>>();let mut mapped=BTreeMap::<String,(Value,Value)>::new();
 for correction in super::super::super::source_revision_discourse::applicable_role_corrections(s){if correction["historicalConditionalOnly"]==true{continue;}let(Ok(foreign),Ok(target))=(decode::<Atom>(&correction["foreignAtom"],"actual original correction role"),decode::<Atom>(&correction["targetAtom"],"actual canonical correction role"))else{continue;};
  let (from,to)=if target.predicate==atom.predicate{(&foreign,&target)}else if foreign.predicate==atom.predicate{(&target,&foreign)}else{continue;};if from.arguments.len()!=atom.arguments.len()||to.arguments.len()!=atom.arguments.len(){continue;}
  let mut fixed=0;let mut compatible=true;for (i,value) in atom.arguments.iter().enumerate(){if i==slot||!semantic::variables(value).is_empty(){continue;}fixed+=1;if to.arguments[i]!=*value{compatible=false;break;}}
  if !compatible||fixed==0{continue;}
  for(value,source)in &candidates{if from.arguments[slot]!=*value{continue;}let projected=to.arguments[slot].clone();mapped.entry(projected.to_string()).or_insert((projected,json!({"actualCurrentFragmentSourceRole":source,"actualExactLocalOwnerCorrectionRole":correction,"actualAllOtherFixedOriginalRolesMatch":true,"actualNotAnswerSelected":true,"requiresOwnerConfirmation":true})));
  }
 }
 for (k,v)in mapped{out.entry(k).or_insert(v);}Ok(out.into_values().collect())
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Scope{occurrences:Vec<(usize,usize)>,binder:Option<String>}
pub(super) fn scopes(prior:&Value)->Result<Vec<Scope>,String>{
 let query=&prior["query"];if !matches!(query["act"].as_str(),Some("query"|"count-query"))||query["exactNativeQueryScopeVerified"]!=true{return Ok(vec![]);}
 let atoms=decode::<Vec<Atom>>(&query["atoms"],"original independently admitted inquiry continuation")?;let mut constant_groups=BTreeMap::<String,Vec<(usize,usize)>>::new();let mut variable_groups=BTreeMap::<String,Vec<(usize,usize)>>::new();
 for(i,a)in atoms.iter().enumerate(){for(j,arg)in a.arguments.iter().enumerate(){if let Some(var)=arg["var"].as_str(){variable_groups.entry(var.into()).or_default().push((i,j));}else if (arg.is_string()||arg.is_number())&&semantic::variables(arg).is_empty(){constant_groups.entry(arg.to_string()).or_default().push((i,j));}}}
 let mut scopes=vec![];for group in constant_groups.into_values(){if group.len()>1{for &occurrence in &group{scopes.push(Scope{occurrences:vec![occurrence],binder:None});}}scopes.push(Scope{occurrences:group,binder:None});}
 if query["act"]=="query"{for(v,mut occurrences)in variable_groups{
  let mut seen=occurrences.iter().copied().collect::<BTreeSet<_>>();for(i,a)in atoms.iter().enumerate(){for(j,arg)in a.arguments.iter().enumerate(){if semantic::variables(arg).contains(&v)&&seen.insert((i,j)){occurrences.push((i,j));}}}
  scopes.push(Scope{occurrences,binder:Some(v)});
 }}Ok(scopes)
}
fn compact_prior(prior:&Value)->Value{let mut out=json!({});for key in ["queryIdentity","digest","originalSource","originalText","originalSourceSpan","actualAbsoluteOriginalSourceSpan","actualOriginalQuestionSha256","originalLanguage","originalTime","query","meaningRoots","actualOriginalQueryRoleWitnesses"]{if let Some(v)=prior.get(key){out[key]=v.clone();}}out}
fn compact_fragment(fragment:&Value)->Result<Value,String>{let mut out=fragment.clone();let graph=out.as_object_mut().and_then(|m|m.remove("actualOriginalCompleteNominalStructure")).unwrap_or_default();out["actualOriginalFullStructuralEvidenceDigest"]=json!(digest("control.source-continuation-original-structure",&graph)?);out["actualOriginalSourceStructuralTokens"]=graph["tokens"].clone();Ok(out)}
fn compact_role_witness(mut source:Value,fragment:&Value)->Result<Value,String>{
 if source["actualSourceNominalGrammar"].is_object(){source["actualSourceNominalGrammar"]=json!({"actualOriginalSourceNominalGrammarDigest":digest("control.source-continuation-original-nominal-grammar",fragment)?,"actualOriginalFragmentSpan":fragment["actualOriginalFragmentSpan"],"actualOriginalFragmentText":fragment["actualOriginalFragmentText"]});}Ok(source)
}
pub(super) fn plan_scope(s:&Interaction,fragment:&Value,prior:&Value,scope:&Scope,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let query=&prior["query"];let atoms=decode::<Vec<Atom>>(&query["atoms"],"original continuation source role scope")?;let changes=&scope.occurrences;let binder=&scope.binder;let Some(&(i,j))=changes.first()else{return Ok(vec![]);};
 if atoms.get(i).and_then(|a|a.arguments.get(j)).is_none(){return Err("E_INTEGRITY: original continuation role occurrence changed".into());}
 let mut out=BTreeMap::new();let compact_prior=compact_prior(prior);let compact_fragment=compact_fragment(fragment)?;let mut extent=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 for(value,mut witness)in term_candidates(s,fragment,prior,&atoms[i],j,grant,c)?{
  if changes.iter().any(|(i,j)|atoms.get(*i).is_none_or(|a|a.arguments.get(*j).is_none()||!compatible_case(prior,fragment,a,*j))){continue;}
  let mut new=atoms.clone();let kind=if let Some(var)=binder.as_ref(){let mut bindings=Bindings::new();bindings.insert(var.clone(),value.clone());for a in &mut new{*a=semantic::substitute_atom(a,&bindings)?;}if new.iter().all(|a|a.validate(true).is_ok()){"grounded-answer-role-check"}else{"partially-grounded-answer-role-continuation"}}
  else{if changes.iter().all(|(i,j)|atoms[*i].arguments[*j]==value){continue;}for (i,j)in changes{new[*i].arguments[*j]=value.clone();}"fixed-original-role-continuation"};
  if new.iter().any(|a|a.validate(false).is_err())||query::validate_exclusion(&new,query.get("excludedBinding").filter(|v|!v.is_null())).is_err(){continue;}
  let q=match query_delta::construct(query,new,changes){Ok(v)=>v,Err(_)=>continue};
  let old=changes.iter().map(|(i,j)|json!({"originalAtomIndex":i,"originalArgumentIndex":j,"originalArgument":atoms[*i].arguments[*j],"currentArgument":value})).collect::<Vec<_>>();
  if changes.iter().any(|(i,j)|case_marker_unqualified(prior,fragment,&atoms[*i],*j)){witness["requiresOwnerConfirmation"]=json!(true);witness["actualOriginalBareObliqueRoleMarkerStillUnqualified"]=json!(true);}let witness=compact_role_witness(witness,fragment)?;
  let row=json!({"kind":"question-context-continuation","actualOriginalQuestionRecord":compact_prior,"actualRevisedNativeQuery":q,"actualChangedArgumentOccurrences":changes,"actualOriginalAndContinuedRoleBindings":old,"actualContinuationProjectionKind":kind,"actualSharedVariableBindingPreserved":binder,"sourceRoleBindingWitness":witness,"actualAllUnchangedOriginalArgumentRolesPreserved":true,"actualQuestionProjectionPreserved":binder.is_none(),"actualOriginalQuestionProjectionRetained":true,"actualOriginalRepairFragment":compact_fragment,"actualOriginalInquiryNotSuperseded":true,"worldFactsAsserted":false});
  extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if extent>memory/8{return Err("E_RESOURCE: native continuation source role scope needs a larger allocation".into());}out.entry(q.to_string()).or_insert(row);
 }Ok(out.into_values().collect())
}
pub(super) fn label_for_continuation(s:&Interaction,row:&Value,grant:&Value,c:&AtomicBool)->Result<String,String>{
 let q=decode::<Vec<Atom>>(&row["actualRevisedNativeQuery"]["atoms"],"source continuation choice")?;
 let mut statements=vec![];let mut remaining=grant["work"].as_u64().unwrap_or(0);for a in &q{if remaining<16||a.validate(true).is_err(){statements.clear();break;}remaining-=16;let rendered=if s.language=="en"{realize_scoped_leaf(s,&json!(a),grant,c)?}else{super::super::super::surface_graph::realize_multilingual(s,a,grant,c)?.and_then(|r|r["text"].as_str().map(str::to_owned))};let Some(text)=rendered else{statements.clear();break;};statements.push(text);}
 if statements.len()==q.len()&&!statements.is_empty(){let prefix=match s.language.as_str(){"fr"=>"Vérifier si : ","de"=>"Prüfen, ob: ","ja"=>"次の内容を確認：",_=>"Check whether: "};return Ok(format!("{prefix}{}",statements.join(" ")));}
 let original=row["actualOriginalQuestionRecord"]["originalText"].as_str().unwrap_or("");let changes=row["actualOriginalAndContinuedRoleBindings"].as_array().cloned().unwrap_or_default();
 let labels=changes.iter().map(|r|{let old=r["originalArgument"].as_str().map(|v|addressed(s,v)).unwrap_or_else(||r["originalArgument"]["var"].as_str().map(|_|match s.language.as_str(){"fr"=>"le rôle de la réponse","de"=>"die Antwortrolle","ja"=>"回答の役割",_=>"the answer role"}.to_owned()).unwrap_or_default());let new=r["currentArgument"].as_str().map(|v|addressed(s,v)).unwrap_or_else(||r["currentArgument"].to_string());format!("{old} → {new}")}).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("; ");
 Ok(match s.language.as_str(){"fr"=>format!("Reprendre « {original} » avec {labels}"),"de"=>format!("„{original}“ fortsetzen mit {labels}"),"ja"=>format!("「{original}」を次の役割で続ける：{labels}"),_=>format!("Continue “{original}” with {labels}")})
}
