//! Lexical/structural joint recovery for ordinary unfamiliar clauses. Search
//! all source-covered nominal/finite-verb/case boundaries rather than
//! depending on a single native dependency tree. Structural evidence and
//! original verb morphology remain separately inspectable.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn nominal(n:&Value)->bool{matches!(pos(n),"NOUN"|"PROPN"|"PRON"|"DET"|"ADJ"|"NUM")}
fn finite(n:&Value)->bool{pos(n)=="VERB"&&tag(n).contains("VerbForm=Fin")}
fn set(n:&mut Value,head:u64,role:&str){n["head"]=json!(head);n["relation"]=json!(role);}
fn nominal_group(nodes:&[Value],indices:&[usize],root:u64,role:&str,graph:&mut[Value])->Option<(u64,bool)>{
 if indices.is_empty()||indices.iter().any(|i|!nominal(&nodes[*i])){return None;}
 let heads=indices.iter().copied().filter(|i|matches!(pos(&nodes[*i]),"NOUN"|"PROPN"|"PRON")).collect::<Vec<_>>();
 let head=*heads.last()?;let hi=id(&nodes[head])?;let members=indices.iter().filter_map(|i|id(&nodes[*i])).collect::<BTreeSet<_>>();
 let original_role=nodes[head]["head"]==root&&nodes[head]["relation"].as_str().is_some_and(|r|r.split(':').next()==Some(role.split(':').next().unwrap_or(role)));
 set(&mut graph[head],root,role);
 for i in indices.iter().copied().filter(|i|*i!=head){let n=&nodes[i];let observed=n["relation"].as_str().unwrap_or("");
  if n["head"].as_u64().is_some_and(|h|members.contains(&h))&&matches!(observed,"compound"|"flat"|"fixed"|"det"|"amod"|"nummod"|"nmod:poss"){continue;}
  let r=if tag(n).contains("Poss=Yes"){"nmod:poss"}else{match pos(n){"DET"=>"det","ADJ"=>"amod","NUM"=>"nummod","NOUN"|"PROPN"=>"compound",_=>return None,}};
  set(&mut graph[i],hi,r);
 }
 Some((hi,original_role))
}
pub(super) fn candidates(s:&Interaction,model:&control_language_structure::StructureModel,source:&Value,memory:u64,cancel:&AtomicBool,lex:&mut LexicalRecovery,ask:bool)->Result<Vec<Value>,String>{
 if correction_requested(s){return Ok(vec![]);}let Some(nodes)=source["tokens"].as_array()else{return Ok(vec![]);};if nodes.len()<3||nodes.len()>32{return Ok(vec![]);}
 let significant=nodes.iter().enumerate().filter(|(_,n)|pos(n)!="PUNCT").map(|(i,_)|i).collect::<Vec<_>>();
 if significant.len()<3{return Ok(vec![]);}let mut out=vec![];
 for (offset,vi) in significant.iter().copied().enumerate().skip(1){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint source lexical role recovery".into());}let v=&nodes[vi];if !word(v).chars().all(char::is_alphabetic){continue;}
  let mut lexical=lex.verbs(model,word(v),memory,cancel)?;lexical.extend(dialogue::owner_verb_candidates(s,model,word(v),memory,cancel)?);if lexical.is_empty()&&!finite(v){continue;}
  let rid=id(v).ok_or("E_SOURCE: predicate identity")?;
  let mut remaining=significant[..offset].to_vec();let mut tail=significant[offset+1..].to_vec();let mut misc=vec![];let mut aux_seen=false;let mut neg_seen=false;
  // Acquired POS/function role plus exact source auxiliary or polarity
  // marker. No lexical content is dropped to force a candidate.
  remaining.retain(|i|{let n=&nodes[*i];let w=word(n).to_lowercase();if !aux_seen&&matches!(w.as_str(),"do"|"does"|"did")&&(pos(n)=="AUX"||n["relation"]=="aux"){aux_seen=true;misc.push((*i,"aux"));false}else if !neg_seen&&matches!(w.as_str(),"not"|"n't"){neg_seen=true;misc.push((*i,"advmod"));false}else{true}});
  if tail.first().is_some_and(|i|matches!(word(&nodes[*i]).to_lowercase().as_str(),"not"|"n't"))&&!neg_seen{let i=tail.remove(0);neg_seen=true;misc.push((i,"advmod"));}
  if !finite(v)&&!aux_seen&&!(pos(v)=="VERB"||v["head"]==0){continue;}
  let mut fronted=None;
  if ask&&remaining.first().is_some_and(|i|tag(&nodes[*i]).contains("PronType=Int")||tag(&nodes[*i]).contains("PronType=Rel"))&&aux_seen&&remaining.len()>1{
   fronted=Some(remaining.remove(0));
  }
  let mut projected=nodes.clone();set(&mut projected[vi],0,"root");projected[vi]["partOfSpeech"]=json!("VERB");if aux_seen{projected[vi]["tag"]=json!("VerbForm=Fin");}
  let Some((_,subject_supported))=nominal_group(nodes,&remaining,rid,"nsubj",&mut projected)else{continue;};
  let first_case=tail.iter().position(|i|pos(&nodes[*i])=="ADP");let split=first_case.unwrap_or(tail.len());let direct=if let Some(wh)=fronted{if split!=0{continue;}vec![wh]}else{tail[..split].to_vec()};
  let Some((_,object_supported))=nominal_group(nodes,&direct,rid,"obj",&mut projected)else{continue;};
  let mut roles_supported=usize::from(subject_supported)+usize::from(object_supported);let mut cursor=split;let mut valid=true;
  while cursor<tail.len(){let ci=tail[cursor];if pos(&nodes[ci])!="ADP"{valid=false;break;}let end=tail[cursor+1..].iter().position(|i|pos(&nodes[*i])=="ADP").map(|i|cursor+1+i).unwrap_or(tail.len());
   let Some((head,supported))=nominal_group(nodes,&tail[cursor+1..end],rid,"obl",&mut projected)else{valid=false;break;};let case_supported=nodes[ci]["head"]==head&&nodes[ci]["relation"]=="case";roles_supported+=usize::from(supported)+usize::from(case_supported);
   set(&mut projected[ci],head,"case");cursor=end;
  }
  if !valid||neg_seen&&first_case.is_some(){continue;}
  for(i,r)in misc{set(&mut projected[i],rid,r);}for(i,n)in nodes.iter().enumerate().filter(|(_,n)|pos(n)=="PUNCT"){if i+1!=nodes.len(){valid=false;break;}set(&mut projected[i],rid,"punct");}
  if !valid{continue;}
  let g=json!({"root":rid,"tokens":projected});let mut readings=if first_case.is_some(){event_frame_mode(s,model,&g,0,memory,cancel,lex,ask,false)?}else{derive_with_mode(s,model,&g,0,memory,ask,cancel,lex)?};
  for r in &mut readings{let strong=roles_supported>0&&(finite(v)||aux_seen)&&v["partOfSpeech"]=="VERB";r["jointLexicalRoleRecovery"]=json!({"actualOriginalDependency":source,"recoveredSourceRoleGraph":g,"originalRoleCorroborationCount":roles_supported,"originalFinitePredicateTag":v["tag"],"originalPredicateWasVerb":v["partOfSpeech"]=="VERB","allSourceSpansMapped":true,"independentAutomaticAdmission":strong});if !strong{r["sourceTokensCovered"]=Value::Null;}r["structureRank"]=json!(16);}
  out.extend(readings);
 }
 Ok(out)
}
