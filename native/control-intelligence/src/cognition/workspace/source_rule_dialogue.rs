//! Answer an ordinary admitted native relation request from independently
//! qualified source rules, without treating a document, artifact or
//! research source as a new world fact store.
use super::*;
use semantic::meaning_graph::{ContextScope,Expression,MeaningGraph,Qualification,ScopeMode,TermKind};
#[path="source_rule_dialogue_grounding.rs"] mod grounding;
#[derive(Clone)]
struct Role{id:String,value:Value,label:Value,kind:String,pins:BTreeSet<String>,aliases:Vec<(Value,Value)>}
#[derive(Clone)]
struct Predicate{atom:Atom,namespace:String,identity:String,kinds:Vec<String>}
#[derive(Clone)]
struct Candidate{expression:String,query:Atom,grounded:Atom,terms:Vec<String>,bindings:BTreeMap<String,String>,labels:BTreeMap<String,Value>,role_witnesses:Vec<Value>}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source-rule dialogue".into())}else{Ok(())}}
pub(super) fn current_source_proof_inventory(s:&Interaction,plan:Option<&Value>,work:&mut u64,c:&AtomicBool)->Result<Option<(MeaningGraph,Vec<Value>)>,String>{
 let (graph,available)=match super::meaning_context::ordinary_rule_query_graph_with_scene(s,plan,None){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let rows=grounding::inventory(&graph,&available,s,work,c)?;Ok(Some((graph,rows)))
}
fn source_value(graph:&MeaningGraph,id:&str)->Option<Value>{Some(match &graph.terms.get(id)?.term{TermKind::Entity{canonical}=>canonical.clone(),TermKind::Literal{value}|TermKind::Structure{value,..}=>value.clone(),TermKind::Concept{identity,..}|TermKind::Event{identity}=>json!(identity),TermKind::Variable{..}|TermKind::Proposition{..}=>return None})}
fn relation_form(s:&str)->String{s.split(|c:char|c=='-'||c=='_'||c.is_whitespace()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn applies(query:&Atom,predicate:&Predicate)->bool{query.arguments.len()==predicate.kinds.len()&&(query.predicate==predicate.atom.predicate||predicate.atom.predicate.strip_prefix("binary-source:").is_some_and(|relation|super::binary_meaning::relation_accepts(&query.predicate,relation))||predicate.atom.predicate.strip_prefix("source-perceptual:").is_some_and(|relation|relation_form(&query.predicate)==relation_form(relation)))}
fn opaque_role(value:&Value)->bool{value.as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())||v.starts_with("reviewed-")&&v.contains(':'))}
fn role_matches(role:&Role,arg:&Value)->bool{role.value==*arg||role.label==*arg||role.aliases.iter().any(|(label,_)|label==arg)}
fn witnesses(role:&Role,arg:&Value)->Vec<Value>{role.aliases.iter().filter(|(label,_)|arg["var"].is_string()||label==arg).map(|(_,w)|w.clone()).collect()}
fn binding_witnesses(query:&Atom,terms:&[String],roles:&BTreeMap<String,Role>)->Vec<Value>{terms.iter().zip(&query.arguments).flat_map(|(id,arg)|witnesses(&roles[id],arg)).collect()}

fn role_values(row:&Value)->Option<(Vec<String>,Vec<String>,BTreeSet<String>)>{Some((decode(&row["actualExactArgumentTermIds"],"exact source role identifiers").ok()?,decode(&row["actualExactRoleTypes"],"exact source role kinds").ok()?,decode(&row["actualCurrentSourcePinIds"],"actual current source evidence").ok()?))}
fn predicates(rows:&[Value])->Vec<Predicate>{
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for row in rows{let(Ok(atom),Ok(TermKind::Concept{namespace,identity}),Ok(kinds))=(decode::<Atom>(&row["actualExactNativeAtom"],"actual source atom"),decode::<TermKind>(&row["actualPredicateTerm"],"actual source predicate term"),decode::<Vec<String>>(&row["actualExactRoleTypes"],"actual typed source roles"))else{continue;};
  if seen.insert((namespace.clone(),identity.clone(),kinds.clone())){out.push(Predicate{atom,namespace,identity,kinds});}
 }
 out
}
fn query_candidates(graph:&mut MeaningGraph,query:&Atom,predicates:&[Predicate],roles:&BTreeMap<String,Role>,scope:&ContextScope,work:&mut u64,c:&AtomicBool)->Result<Vec<Candidate>,String>{
 let mut out=Vec::new();
 for predicate in predicates.iter().filter(|p|applies(query,p)){
  stop(c)?;let mut assignment=vec![(Vec::<String>::new(),BTreeMap::<String,String>::new(),BTreeMap::<String,Value>::new())];
  for(i,arg)in query.arguments.iter().enumerate(){
   let variable=arg["var"].as_str();let matching=roles.values().filter(|r|(predicate.kinds[i]=="*"||r.kind==predicate.kinds[i])&&(variable.is_some()&&!opaque_role(&r.label)||variable.is_none()&&role_matches(r,arg))).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
   // A constant may not select whichever of several identically named
   // source occurrences happens to yield a desired result.
   if matching.is_empty()||variable.is_none()&&matching.len()!=1{assignment.clear();break;}
   let mut next=Vec::new();for(terms,bindings,labels)in assignment{for id in &matching{stop(c)?;if *work==0{return Ok(vec![]);}*work-=1;
    let mut bindings=bindings.clone();let mut labels=labels.clone();if let Some(var)=variable{if bindings.get(var).is_some_and(|v|v!=id){continue;}bindings.insert(var.into(),id.clone());labels.insert(var.into(),roles[id].label.clone());}
    let mut terms=terms.clone();terms.push(id.clone());next.push((terms,bindings,labels));
   }}assignment=next;
  }
  for(terms,bindings,labels)in assignment{if *work==0{return Ok(vec![]);}*work-=1;
   let args=terms.iter().map(|id|roles[id].value.clone()).collect();let ground=Atom{predicate:predicate.atom.predicate.clone(),arguments:args,negative:query.negative};
   if ground.validate(true).is_err(){continue;}let mut local=scope.clone();local.identity=digest("control.meaning.projected-original-source-rule-query",&json!([scope.identity,query,predicate.namespace,predicate.identity,terms]))?;local.binding_scope=Some(local.identity.clone());
   let pred=graph.add_term(&local,TermKind::Concept{namespace:predicate.namespace.clone(),identity:predicate.identity.clone()})?;
   let pins=terms.iter().flat_map(|id|roles[id].pins.iter().cloned()).collect::<BTreeSet<_>>();if pins.is_empty(){continue;}
   let expression=graph.add_expression(&local,Expression::Atom{atom:ground.clone(),predicate_term:pred,argument_terms:terms.clone()},Qualification::CompetingInterpretation,pins)?;
   let grounded=Atom{predicate:query.predicate.clone(),arguments:terms.iter().zip(&query.arguments).map(|(id,arg)|if arg["var"].is_string(){roles[id].label.clone()}else{arg.clone()}).collect(),negative:query.negative};
   let role_witnesses=binding_witnesses(query,&terms,roles);out.push(Candidate{expression,query:query.clone(),grounded,terms,bindings,labels,role_witnesses});
  }
 }
 let mut seen=BTreeSet::new();out.retain(|candidate|seen.insert(candidate.expression.clone()));
 Ok(out)
}
/// Admit the original open query once per actual typed source predicate.
 /// Variables remain variables until independently derived source tuples
 /// exist. A label that ambiguously names several constant occurrences
 /// cannot take advantage of a learned proof to choose its own identity.
fn query_projections(graph:&mut MeaningGraph,query:&Atom,predicates:&[Predicate],roles:&BTreeMap<String,Role>,scope:&ContextScope,work:&mut u64,c:&AtomicBool)->Result<BTreeMap<String,Vec<String>>,String>{
 let mut out=BTreeMap::new();if !query.arguments.iter().any(|arg|arg["var"].is_string()){return Ok(out);}
 for p in predicates.iter().filter(|p|applies(query,p)&&p.kinds.iter().all(|k|k!="*")){
  stop(c)?;let mut constants=Vec::new();let mut kinds=BTreeMap::new();let mut valid=true;
  for(arg,kind)in query.arguments.iter().zip(&p.kinds){
   if let Some(name)=arg["var"].as_str(){if kinds.insert(name,kind).is_some_and(|prior|prior!=kind){valid=false;break;}constants.push(None);continue;}
   let mut matching=None;for role in roles.values(){stop(c)?;if *work==0{return Ok(BTreeMap::new());}*work-=1;if &role.kind!=kind||!role_matches(role,arg){continue;}if matching.is_some(){valid=false;break;}matching=Some(role.id.clone());}
   if matching.is_none(){valid=false;break;}constants.push(matching);
  }
  if !valid||constants.len()!=query.arguments.len(){continue;}
  let mut local=scope.clone();local.identity=digest("control.meaning.projected-open-original-source-rule-query",&json!([scope.identity,query,p.namespace,p.identity,p.kinds,constants]))?;local.binding_scope=Some(local.identity.clone());
  let mut terms=Vec::new();let mut arguments=Vec::new();let mut pins=BTreeSet::new();
  for((constant,arg),kind)in constants.into_iter().zip(&query.arguments).zip(&p.kinds){
   if let Some(id)=constant{let role=&roles[&id];pins.extend(role.pins.iter().cloned());arguments.push(role.value.clone());terms.push(id);}
   else{let Some(name)=arg["var"].as_str()else{valid=false;break;};let id=graph.add_term(&local,TermKind::Variable{name:name.into(),binder:local.identity.clone()})?;terms.push(id);arguments.push(arg.clone());
    // Free roles remain open; only source pin scope, not a combination of
    // potential role values, is admitted. No candidate tuple is allocated.
    for role in roles.values().filter(|role|&role.kind==kind){pins.extend(role.pins.iter().cloned());}
   }
  }
  if !valid||pins.is_empty(){continue;}
  let pred=graph.add_term(&local,TermKind::Concept{namespace:p.namespace.clone(),identity:p.identity.clone()})?;
  let atom=Atom{predicate:p.atom.predicate.clone(),arguments,negative:query.negative};
  let expr=graph.add_expression(&local,Expression::Atom{atom,predicate_term:pred,argument_terms:terms},Qualification::CompetingInterpretation,pins)?;
  out.insert(expr,p.kinds.clone());
 }Ok(out)
}
fn projected_candidate(graph:&mut MeaningGraph,query:&Atom,pattern:&str,proof:&Value,roles:&BTreeMap<String,Role>,scope:&ContextScope)->Result<Option<Candidate>,String>{
 let Ok(terms)=decode::<Vec<String>>(&proof["actualProjectedSourceTermIds"],"current derived source tuple")else{return Ok(None);};
 let Some(node)=graph.expressions.get(pattern)else{return Ok(None);};let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{return Ok(None);};
 if proof["actualRequestedTypedAtom"]!=pattern||terms.len()!=query.arguments.len()||terms.len()!=argument_terms.len(){return Ok(None);}
 let pred=predicate_term.clone();let pattern_atom=atom.clone();let template=argument_terms.clone();
 let mut bindings=BTreeMap::new();let mut labels=BTreeMap::new();let mut values=Vec::new();let mut pins=BTreeSet::new();
 for((id,arg),template_term)in terms.iter().zip(&query.arguments).zip(&template){
  let Some(role)=roles.get(id)else{return Ok(None);};pins.extend(role.pins.iter().cloned());values.push(role.value.clone());
  if let Some(name)=arg["var"].as_str(){if opaque_role(&role.label)||bindings.get(name).is_some_and(|old|old!=id){return Ok(None);}bindings.insert(name.to_owned(),id.clone());labels.insert(name.to_owned(),role.label.clone());}
  else if id!=template_term||!role_matches(role,arg){return Ok(None);}
 }
 if pins.is_empty(){return Ok(None);}
 let ground=Atom{predicate:pattern_atom.predicate,arguments:values,negative:query.negative};if ground.validate(true).is_err(){return Ok(None);}
 let mut local=scope.clone();local.identity=digest("control.meaning.projected-original-source-rule-query",&json!([scope.identity,&ground,&terms,&pred]))?;local.binding_scope=Some(local.identity.clone());
 let expression=graph.add_expression(&local,Expression::Atom{atom:ground,predicate_term:pred,argument_terms:terms.clone()},Qualification::CompetingInterpretation,pins)?;
 let grounded=Atom{predicate:query.predicate.clone(),arguments:terms.iter().zip(&query.arguments).map(|(id,arg)|if arg["var"].is_string(){roles[id].label.clone()}else{arg.clone()}).collect(),negative:query.negative};
 let role_witnesses=binding_witnesses(query,&terms,roles);
 Ok(Some(Candidate{expression,query:query.clone(),grounded,terms,bindings,labels,role_witnesses}))
}
fn same_current_tuple(graph:&MeaningGraph,a:&Candidate,b:&Candidate)->bool{
 if a.terms!=b.terms{return false;}
 let predicate=|id:&str|{let node=graph.expressions.get(id)?;let Expression::Atom{predicate_term,..}=&node.expression else{return None;};graph.terms.get(predicate_term).map(|t|t.term.clone())};
 predicate(&a.expression).zip(predicate(&b.expression)).is_some_and(|(x,y)|x==y)
}
/// Direct source observations already supply their complete typed argument
/// tuple. Join those tuples rather than expanding every possible entity
/// combination and then looking for a reason to answer.
fn direct_candidates(graph:&MeaningGraph,query:&Atom,predicates:&[Predicate],roles:&BTreeMap<String,Role>,rows:&[&Value],work:&mut u64,c:&AtomicBool)->Result<Vec<Candidate>,String>{
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for row in rows{stop(c)?;if *work==0{return Ok(vec![]);}*work-=1;if row["actualSourceRoleOnly"]==true{continue;}
  let Ok(atom)=decode::<Atom>(&row["actualExactNativeAtom"],"actual original source relation")else{continue;};
  let Ok(pred)=decode::<TermKind>(&row["actualPredicateTerm"],"actual source predicate term")else{continue;};
  let Some((terms,kinds,_))=role_values(row)else{continue;};let Some(predicate)=predicates.iter().find(|p|p.atom.predicate==atom.predicate&&p.kinds==kinds&&pred==(TermKind::Concept{namespace:p.namespace.clone(),identity:p.identity.clone()}))else{continue;};
  if !applies(query,predicate)||terms.len()!=query.arguments.len(){continue;}
  let mut bindings=BTreeMap::<String,String>::new();let mut labels=BTreeMap::new();let mut valid=true;
  for (i,(id,arg)) in terms.iter().zip(&query.arguments).enumerate(){let Some(role)=roles.get(id)else{valid=false;break;};
   if let Some(var)=arg["var"].as_str(){if opaque_role(&role.label){valid=false;break;}if bindings.get(var).is_some_and(|v|v!=id){valid=false;break;}bindings.insert(var.into(),id.clone());labels.insert(var.into(),role.label.clone());}
   else{let matching=roles.values().filter(|r|r.kind==kinds[i]&&role_matches(r,arg)).map(|r|&r.id).collect::<BTreeSet<_>>();if matching.len()!=1||!matching.iter().any(|r|*r==id){valid=false;break;}}
  }
  if !valid||!seen.insert((atom.predicate.clone(),terms.clone())){continue;}
  let Some(expression)=row["actualOriginalAtomExpression"].as_str().filter(|id|graph.expressions.contains_key(*id))else{continue;};
  let grounded=Atom{predicate:query.predicate.clone(),arguments:terms.iter().zip(&query.arguments).map(|(id,arg)|if arg["var"].is_string(){roles[id].label.clone()}else{arg.clone()}).collect(),negative:query.negative};
  let role_witnesses=binding_witnesses(query,&terms,roles);
  out.push(Candidate{expression:expression.into(),query:query.clone(),grounded,terms,bindings,labels,role_witnesses});
 }Ok(out)
}
fn direct_source_case(row:&Value,candidate:&Candidate,graph:&MeaningGraph)->Option<bool>{
 if row["actualSourceRoleOnly"]==true{return None;}
 let node=graph.expressions.get(&candidate.expression)?;let Expression::Atom{atom,predicate_term,..}=&node.expression else{return None;};
 let actual=decode::<Atom>(&row["actualExactNativeAtom"],"original independently admitted atom").ok()?;
 let pred=graph.terms.get(predicate_term)?;
 let original_pred=decode::<TermKind>(&row["actualPredicateTerm"],"exact source predicate identity").ok()?;
 let terms=decode::<Vec<String>>(&row["actualExactArgumentTermIds"],"exact source occurrence identities").ok()?;
 if actual.predicate!=atom.predicate||original_pred!=pred.term||terms!=candidate.terms{return None;}
 Some(row["actualSourcePolarity"].as_bool()?==candidate.query.negative)
}
fn render(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool)->Result<String,String>{
 if let Some(text)=dialogue::realize_document_conclusion(s,&json!(atom),grant,c)?{return Ok(text);}
 let args=atom.arguments.iter().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ");
 Ok(format!("{}{}({})",if atom.negative{"not "}else{""},atom.predicate,args))
}
fn render_proof_leaf(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool,fragments:&mut Vec<Value>)->Result<String,String>{
 if let Some(v)=dialogue::realize_document_conclusion_receipt(s,&json!(atom),grant,c)?{if let Some(text)=v["text"].as_str(){let text=text.to_owned();fragments.push(v);return Ok(text);}}
 let args=atom.arguments.iter().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ");
 Ok(format!("{}{}({})",if atom.negative{"not "}else{""},atom.predicate,args))
}
fn native_proof_statement(graph:&MeaningGraph,id:&str,roles:&BTreeMap<String,Role>,s:&Interaction,grant:&Value,c:&AtomicBool,fragments:&mut Vec<Value>)->Result<Option<String>,String>{
 let Some(n)=graph.expressions.get(id)else{return Ok(None);};
 if let Expression::Atom{atom,argument_terms,..}=&n.expression{
  let mut display=atom.clone();display.predicate=display.predicate.strip_prefix("source-perceptual:").or_else(||display.predicate.strip_prefix("binary-source:")).unwrap_or(&display.predicate).to_owned();
  for(a,t)in display.arguments.iter_mut().zip(argument_terms){if let Some(role)=roles.get(t){*a=role.label.clone();}}
  return render_proof_leaf(s,&display,grant,c,fragments).map(Some);
 }
 Ok(None)
}
fn explanation(graph:&MeaningGraph,p:&Value,roles:&BTreeMap<String,Role>,s:&Interaction,grant:&Value,c:&AtomicBool,fragments:&mut Vec<Value>)->Result<Vec<String>,String>{
 let mut out=Vec::new();let mut premise_ids=BTreeSet::<String>::new();let mut pins=BTreeSet::<String>::new();
 for row in p["actualDirectPositiveSourceExpressions"].as_array().into_iter().flatten().chain(p["actualDirectContrarySourceExpressions"].as_array().into_iter().flatten()){
  let proof=&row["actualOriginalSourceProof"];
  premise_ids.extend(proof["actualTransitiveSourceDependencyExpressionIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  pins.extend(row["actualQualifiedSourcePinIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }
 let inferred=&p["actualIndependentConditionalSourceRuleProof"];
 let mut declarations=Vec::<String>::new();
 for r in inferred["actualAppliedOriginalSourceDeclaredOperators"].as_array().into_iter().flatten().chain(inferred["actualOriginalNecessarySourceConditions"].as_array().into_iter().flatten()){
  let Some(id)=r["actualOriginalSourceDeclarationExpression"].as_str()else{continue;};
  let Some(node)=graph.expressions.get(id)else{continue;};pins.extend(node.source_pins.iter().cloned());
  let raw=if r["actualNecessaryOnlyNotExecutableConverse"]==true{"necessary source condition; not a sufficient cause"}else{"explicitly stated source guard and consequence"};
  if !declarations.contains(&raw.to_owned()){declarations.push(raw.into());}
 }
 for field in ["actualPositiveDerivation","actualContraryDerivation"]{
  premise_ids.extend(inferred[field]["actualOriginalCurrentPremiseExpressionIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  pins.extend(inferred[field]["actualOriginalCurrentSourcePinIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }
 // Explain actual premise propositions, descending only through source
 // observation / explicit attributed wrappers. Never print an inference
 // rule's expected conclusion as if independently observed.
 let mut todo=premise_ids.into_iter().collect::<Vec<_>>();let mut seen=BTreeSet::new();
 while let Some(id)=todo.pop(){stop(c)?;if !seen.insert(id.clone()){continue;}let Some(n)=graph.expressions.get(&id)else{continue;};
  match &n.expression{
   Expression::SourceObservation{content:Some(content),..}|Expression::Attributed{content,..}=>todo.push(content.clone()),
   Expression::All{children}=>todo.extend(children.iter().cloned()),
   Expression::Atom{..}=>if let Some(v)=native_proof_statement(graph,&id,roles,s,grant,c,fragments)?{if !out.contains(&v){out.push(v);}},
   _=>{},
  }
 }
 // Exact original source text is more informative than proof counts.
 // Revalidate document spans and show only current admitted witnesses.
 let docs=s.evidence.selected_document_witnesses()?;
 let mut quotes=BTreeSet::<String>::new();for id in pins{let Some(pin)=graph.sources.get(&id)else{continue;};let (Some(sha),Some(scope),Some([lo,hi]),Some(receipt))=(pin.sha256.as_deref(),pin.scope_digest.as_deref(),pin.original_byte_span,pin.receipt_digest.as_deref())else{continue;};
  if let Some(raw)=docs.iter().find(|(root,h,sc,_)|*root==pin.root&&*h==sha&&sc==scope).and_then(|(_,_,_,text)|text.get(lo as usize..hi as usize)).filter(|raw|asterion_store::persistence::hash(raw.as_bytes())==receipt){
   if !raw.trim().is_empty(){quotes.insert(raw.to_owned());}
  }
 }
 let mut lines=Vec::new();if !declarations.is_empty(){let prefix=match s.language.as_str(){"fr"=>"Déclaration conditionnelle originale :","de"=>"Ursprüngliche bedingte Festlegung:",_=>"Original source specification:"};fragments.push(super::source_speech_expression::generated_source_language_fragment(prefix,if matches!(s.language.as_str(),"fr"|"de"){&s.language}else{"en"}));lines.push(format!("{prefix} {}.",declarations.join("; ")));}if !out.is_empty(){let prefix=match s.language.as_str(){"fr"=>"Prémisses de la preuve :","de"=>"Prämissen des Belegs:","ja"=>"根拠となる命題：",_=>"The proof relies on these source relationships:"};fragments.push(super::source_speech_expression::generated_source_language_fragment(prefix,if matches!(s.language.as_str(),"fr"|"de"|"ja"){&s.language}else{"en"}));lines.push(format!("{prefix} {}",out.join("; ")));}
 if !quotes.is_empty(){let prefix=match s.language.as_str(){"fr"=>"Passages exacts de la source :","de"=>"Genaue Originalstellen:","ja"=>"元の資料の該当箇所：",_=>"Exact original source passages:"};fragments.push(super::source_speech_expression::generated_source_language_fragment(prefix,if matches!(s.language.as_str(),"fr"|"de"|"ja"){&s.language}else{"en"}));lines.push(format!("{prefix} {}",quotes.into_iter().map(|t|format!("“{t}”")).collect::<Vec<_>>().join("; ")));}
 if p["actualDirectContrarySourceExpressions"].as_array().is_some_and(|rows|!rows.is_empty())&&p["actualDirectPositiveSourceExpressions"].as_array().is_some_and(|rows|!rows.is_empty()){
  lines.push(match s.language.as_str(){"fr"=>"Les sources portent des affirmations opposées; aucune n’est effacée par la preuve.","de"=>"Die Quellen machen gegensätzliche Aussagen; keine wird durch den Beleg unterdrückt.",_=>"The original source includes opposing assertions; the proof does not erase either."}.into());
 }
 Ok(lines)
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="query"||s.answers["status"]!="unknown"||s.evidence.is_empty()||s.meaning["coordination"].as_str().is_some_and(|q|q!="conjunction")||s.meaning["excludedBinding"].is_object()||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array(){return Ok(false);}
 let Some((accepted,roots))=super::meaning_context::accepted_query_projection(s)?else{return Ok(false);};let [root]=roots.as_slice()else{return Ok(false);};let Some((force,queries))=accepted.exact_native_query(root)else{return Ok(false);};
 if !matches!(force,semantic::meaning_graph::SpeechForce::Question|semantic::meaning_graph::SpeechForce::Explain)||queries.is_empty()||queries.iter().any(|q|q.validate(false).is_err()||q.predicate.starts_with("event_")||q.arguments.iter().any(|a|a.get("proposition").is_some())){return Ok(false);}
 let expected=atoms(&s.meaning)?;if queries!=expected{return Ok(false);}
 let explain=s.meaning["explain"]==true;let Some((receipt,text))=infer(s,&queries,None,explain,grant,c)?else{return Ok(false);};
 let speech=receipt["actualNativeSourceDiscourseSpeechPresentation"].clone();s.answers=json!({"status":"source-qualified-native-relation-answer","actualOrdinaryNativeSourceRuleAnswer":receipt,"actualNativeDiscourseSpeechPresentation":speech,"closureComplete":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"exact-source-role-binding-native-proof-execution"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
struct SharedInference{
 graph:MeaningGraph,available:BTreeSet<String>,inventory:Vec<Value>,aliases:BTreeMap<String,Vec<(Value,Value)>>,learning_possible:bool,bank:Value,max_bank:u64,
}
fn prepare_inference(s:&Interaction,plan:Option<&Value>,scene:Option<&Value>,grant:&Value,work:&mut u64,c:&AtomicBool)->Result<Option<SharedInference>,String>{
 if *work==0{return Ok(None);}
 let (graph,available)=match super::meaning_context::ordinary_rule_query_graph_with_scene(s,plan,scene){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut inventory=grounding::inventory(&graph,&available,s,work,c)?;
 let aliases=grounding::aliases(&graph,&available,s,work,c)?;
 let declared=graph.declared_source_operator_inventory(&available,&s.knowledge,s.time,work,c)?;
 let declared_possible=!declared.is_empty();
 let bank=super::meaning_context::original_rule_bank(s);let previously_acquired=bank["body"]["slots"].as_array().is_some_and(|slots|slots.iter().any(|r|r["incumbent"].is_object()));
 let learning_possible=graph.sources.iter().filter(|(id,pin)|available.contains(*id)&&pin.sha256.is_some()&&pin.modality!=semantic::meaning_graph::Modality::OwnerUtterance).map(|(_,p)|&p.root).collect::<BTreeSet<_>>().len()>=4;
 if (learning_possible||previously_acquired)&&*work>0{
  let mut learning_work=*work/4;let initial=learning_work;
  let acquired=graph.independently_grounded_source_roles(&available,&s.knowledge,s.time,&mut learning_work,c)?;
  *work=work.saturating_sub(initial.saturating_sub(learning_work));
  let mut used=inventory.iter().map(|r|json!([r["actualOriginalAtomExpression"],r["actualSourcePolarity"]]).to_string()).collect::<BTreeSet<_>>();
  for r in acquired{if used.insert(json!([r["actualOriginalAtomExpression"],r["actualSourcePolarity"]]).to_string()){inventory.push(r);}}
 }
 inventory.extend(declared);
 if inventory.is_empty()||*work==0{return Ok(None);}
 let max_bank=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/64;
 Ok(Some(SharedInference{graph,available,inventory,aliases,learning_possible:learning_possible||declared_possible||previously_acquired,bank,max_bank}))
}
fn infer(s:&mut Interaction,queries:&[Atom],plan:Option<&Value>,explain:bool,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 let mut work=grant["work"].as_u64().unwrap_or(0)/4;
 let Some(mut context)=prepare_inference(s,plan,None,grant,&mut work,c)?else{return Ok(None);};
 let result=resolve_inference(s,queries,explain,grant,&mut context,&mut work,c)?;
 super::meaning_context::remember_ordinary_rule_bank(s,&context.bank)?;Ok(result)
}
fn resolve_inference(s:&Interaction,queries:&[Atom],explain:bool,grant:&Value,context:&mut SharedInference,work:&mut u64,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 let graph=&mut context.graph;let available=&context.available;let inventory=&context.inventory;let aliases=&context.aliases;let learning_possible=context.learning_possible;let bank=&mut context.bank;let max_bank=context.max_bank;
 let known=predicates(&inventory);if !queries.iter().all(|q|known.iter().any(|p|applies(q,p))){return Ok(None);}
 let sources=inventory.iter().filter_map(|row|row["actualOriginalSourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();

 let mut answers=Vec::new();let mut text=Vec::new();
 for root in sources{
  stop(c)?;if *work==0{break;}
  let local=inventory.iter().filter(|r|r["actualOriginalSourceRoot"]==root).collect::<Vec<_>>();
  let mut roles=BTreeMap::<String,Role>::new();let mut scope=None;
  for row in &local{let Some((ids,kinds,pins))=role_values(row)else{continue;};if scope.is_none(){scope=decode::<ContextScope>(&row["actualSourceScope"],"independent exact source scope").ok();}
   for(id,kind)in ids.into_iter().zip(kinds){if kind=="*"{continue;}let Some(value)=source_value(&graph,&id)else{continue;};roles.entry(id.clone()).and_modify(|r|r.pins.extend(pins.iter().cloned())).or_insert(Role{id:id.clone(),value:value.clone(),label:value,kind,pins:pins.clone(),aliases:aliases.get(&id).cloned().unwrap_or_default()});}
  }
  // Existing artifact ontology provides an independently reviewed
  // original label-to-occurrence relation, not a spelling-based identity
  // merge between artifacts.
  for row in &local{let atom=&row["actualExactNativeAtom"];if atom["predicate"]!="binary-source:original-role"{continue;}let Some(ids)=row["actualExactArgumentTermIds"].as_array()else{continue;};let Some(id)=ids.first().and_then(Value::as_str)else{continue;};if let Some(label)=atom["arguments"].get(2).filter(|v|v.is_string()){if let Some(role)=roles.get_mut(id){role.aliases.push((label.clone(),json!({"actualOriginalSourceRoleExpression":row["actualSourceExpression"],"actualSourceRoleLabel":label,"actualOriginalSourceRoleWitness":row})));}}}
  for role in roles.values_mut(){let names=role.aliases.iter().filter_map(|(l,_)|l.as_str()).collect::<BTreeSet<_>>();if names.len()==1{role.label=json!(names.first().unwrap());}}
  let Some(mut scope)=scope else{continue;};if scope.project_identity!=super::meaning_context::project_identity(s){continue;}scope.mode=ScopeMode::SourceAttributed;scope.original_source=Some(root.clone());
  let target=available.iter().filter(|id|graph.sources.get(*id).is_some_and(|pin|pin.root==root)).cloned().collect::<BTreeSet<_>>();if target.is_empty(){continue;}
  let mut clauses=Vec::new();let mut projection_kinds=BTreeMap::new();let mut owners=BTreeMap::<String,Vec<usize>>::new();
  for(i,query)in queries.iter().enumerate(){
   let direct=direct_candidates(&graph,query,&known,&roles,&local,work,c)?;
   let open=query.arguments.iter().any(|a|a["var"].is_string());
   if open&&learning_possible{
    match query_projections(graph,query,&known,&roles,&scope,work,c){Ok(patterns)=>for(id,kinds)in patterns{owners.entry(id.clone()).or_default().push(i);projection_kinds.insert(id,kinds);},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
   }
   let candidates=if !direct.is_empty(){direct}else if learning_possible&&!open{
    match query_candidates(graph,query,&known,&roles,&scope,work,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)}
   }else{vec![]};clauses.push(candidates);
  }
  if clauses.iter().enumerate().any(|(i,c)|c.is_empty()&&!owners.values().any(|v|v.contains(&i))){continue;}
  // Exact ground queries and typed open queries share one source-scoped
  // inference closure. Independent current derived alternatives augment,
  // rather than suppress or replace, direct observation tuples.
  let mut requested=BTreeSet::new();
  if learning_possible&&*work>0{
   for candidate in clauses.iter_mut().flatten(){
    let Some(node)=graph.expressions.get(&candidate.expression)else{continue;};
    let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{continue;};
    let mut ground=atom.clone();ground.negative=candidate.query.negative;
    let pred=predicate_term.clone();let terms=argument_terms.clone();
    let mut sc=scope.clone();sc.identity=digest("control.meaning.projected-original-source-rule-query",&json!([scope.identity,&ground,&terms,&pred]))?;sc.binding_scope=Some(sc.identity.clone());
    let pins=terms.iter().flat_map(|id|roles[id].pins.iter().cloned()).collect::<BTreeSet<_>>();
    match graph.add_expression(&sc,Expression::Atom{atom:ground,predicate_term:pred,argument_terms:terms},Qualification::CompetingInterpretation,pins){
     Ok(id)=>{requested.insert(id.clone());candidate.expression=id;},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e),
    }
   }
  }
  let mut inferred=if !requested.is_empty()||!projection_kinds.is_empty(){let mut learning_work=*work/2;let initial=learning_work;let(result,next_bank)=graph.infer_source_rule_projections_retained(&requested,&projection_kinds,&available,&target,&s.knowledge,s.time,&mut learning_work,c,&bank,max_bank)?;*work=work.saturating_sub(initial.saturating_sub(learning_work));*bank=next_bank;result}else{BTreeMap::new()};
  for(pattern,indices)in owners{
   let Some(projected)=inferred.remove(&pattern)else{continue;};if projected["actualProjectionComplete"]!=true||projected["actualProjectedOnlyFromCurrentClosure"]!=true{continue;}
   // Reopen the whole projected inventory before admitting any new
   // derived rows. Exhausted resources cannot silently select just one
   // among several genuine source-relative bindings.
   let mut pending=Vec::new();let mut complete=true;
   'tuples:for proof in projected["actualProjectedSourceConditionalTuples"].as_array().into_iter().flatten(){for &i in &indices{
    stop(c)?;if *work==0{complete=false;break 'tuples;}*work-=1;
    let candidate=match projected_candidate(graph,&queries[i],&pattern,proof,&roles,&scope){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;break 'tuples;},Err(e)=>return Err(e)};
    pending.push((i,candidate,proof));
   }}
   if !complete{continue;}
   for(i,candidate,proof)in pending{
    let expression=if let Some(existing)=clauses[i].iter().find(|existing|same_current_tuple(graph,existing,&candidate)){existing.expression.clone()}else{let id=candidate.expression.clone();clauses[i].push(candidate);id};
    let mut receipt=proof.clone();receipt["actualOriginalOpenSourceQueryExpression"]=json!(pattern);receipt["actualRequestedTypedAtom"]=json!(expression);inferred.insert(expression,receipt);
   }
  }
  if clauses.iter().any(Vec::is_empty){continue;}
  let mut joint=vec![(BTreeMap::<String,String>::new(),BTreeMap::<String,Value>::new(),Vec::<Value>::new(),false)];
  for candidates in &clauses{
   let mut next=Vec::new();for(bindings,labels,proofs,learned)in joint{for candidate in candidates{stop(c)?;if *work==0{break;}*work-=1;
    if candidate.bindings.iter().any(|(var,id)|bindings.get(var).is_some_and(|old|old!=id)){continue;}
    let inferred_case=inferred.get(&candidate.expression);let mut direct_yes=Vec::new();let mut direct_no=Vec::new();for row in &local{if let Some(yes)=direct_source_case(row,candidate,&graph){let proof=json!({"actualOriginalSourceExpression":row["actualSourceExpression"],"actualOriginalAtomExpression":row["actualOriginalAtomExpression"],"actualOriginalSourceProof":row["actualOrdinarySourceProof"],"actualOriginalSourceProofGrade":row["actualOrdinarySourceProofGrade"],"actualQualifiedSourcePinIds":row["actualCurrentSourcePinIds"],"actualSignedSourcePolarity":row["actualSourcePolarity"]});if yes{direct_yes.push(proof);}else{direct_no.push(proof);}}}
    let yes=!direct_yes.is_empty()||inferred_case.is_some_and(|r|matches!(r["actualSourceInferenceState"].as_str(),Some("conditionally-supported"|"contested")));
    let no=!direct_no.is_empty()||inferred_case.is_some_and(|r|matches!(r["actualSourceInferenceState"].as_str(),Some("conditionally-contrary"|"contested")));
    if !yes&&!no{continue;}
    let mut b=bindings.clone();b.extend(candidate.bindings.clone());let mut labels=labels.clone();labels.extend(candidate.labels.clone());let mut p=proofs.clone();p.push(json!({"actualOriginalQueryAtom":candidate.query,"actualExactSourceGroundedQuery":candidate.grounded,"actualSourceOccurrenceTermIds":candidate.terms,"actualDirectPositiveSourceExpressions":direct_yes,"actualDirectContrarySourceExpressions":direct_no,"actualExactSourceRoleBindingWitnesses":candidate.role_witnesses,"actualIndependentConditionalSourceRuleProof":inferred_case,"sourceSupport":match(yes,no){(true,true)=>"contested",(true,false)=>"conditionally-supported",(false,true)=>"conditionally-contrary",_=>"unknown"}}));next.push((b,labels,p,learned||inferred_case.is_some()));
   }}joint=next;if joint.is_empty(){break;}
  }
  for(bindings,labels,proofs,learned)in joint{if proofs.len()!=queries.len(){continue;}
   let mut statements=Vec::new();let mut fragments=Vec::new();for proof in &proofs{let mut atom=decode::<Atom>(&proof["actualExactSourceGroundedQuery"],"source grounded query")?;let state=proof["sourceSupport"].as_str().unwrap_or("unknown");if state=="conditionally-contrary"{atom.negative=!atom.negative;}let proposition=render_proof_leaf(s,&atom,grant,c,&mut fragments)?;let inferred=&proof["actualIndependentConditionalSourceRuleProof"];let disputed=inferred["actualPositiveDerivation"]["actualExactConflictingPremiseAlternatives"].as_array().is_some_and(|a|!a.is_empty())||inferred["actualContraryDerivation"]["actualExactConflictingPremiseAlternatives"].as_array().is_some_and(|a|!a.is_empty());statements.push(if state=="contested"{format!("The source-conditioned evidence conflicts: {proposition}")}else if disputed{format!("Conditionally, if the disputed original premise is accepted: {proposition}")}else{proposition});}
   if explain{for p in &proofs{statements.extend(explanation(&graph,p,&roles,s,grant,c,&mut fragments)?);}}
   let surface=statements.join("; ");if !text.contains(&surface){text.push(surface.clone());}answers.push(json!({"actualOrdinaryNativeSourceAnswerSurface":surface,"actualNativeSourceAnswerLanguageFragments":fragments,"actualCurrentlyReviewedOriginalSourceRoot":root,"actualJointSourceOccurrenceBindings":bindings,"actualSourceLabels":labels,"actualCompleteConditionalSourceRuleProofs":proofs,"actualLearnedRuleContributed":learned,"worldTruthEstablished":false,"actualProgramExecutionEstablished":false}));
  }
 }

 if answers.is_empty()||text.is_empty(){return Ok(None);}
 let mut receipt=json!({"schema":"asterion.control.ordinary-source-rule-dialogue/1","actualOriginalNativeQueries":queries,"actualIndependentConditionalSourceAnswers":answers,"sourceCoverageComplete":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 if serialized_extent(&receipt)?.saturating_mul(4)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(None);}
 let lead=match s.language.as_str(){"fr"=>"Les preuves des sources originales étayent cette interprétation :","de"=>"Die Belege der Originalquellen stützen diese Interpretation:","ja"=>"元の資料の証拠は、次の解釈を裏付けています：",_=>"The original source evidence supports this interpretation:"};
 let caveat=match s.language.as_str(){"fr"=>"Ce n’est ni une observation directe ni une preuve de vérité dans le monde.","de"=>"Dies ist weder eine direkte Beobachtung noch ein Beweis für tatsächliches Verhalten.","ja"=>"これは直接観測や現実の動作を証明するものではありません。",_=>"This is source-conditioned inference, not a new observation, verified runtime behavior, or established world truth."};
 let final_text=format!("{lead}\n{}\n{caveat}",text.join("\n"));
 let locale=if matches!(s.language.as_str(),"fr"|"de"|"ja"){s.language.as_str()}else{"en"};
 let mut fragments=vec![super::source_speech_expression::generated_source_language_fragment(lead,locale),super::source_speech_expression::generated_source_language_fragment(caveat,locale)];let mut attributed=Vec::new();
 for row in receipt["actualIndependentConditionalSourceAnswers"].as_array().into_iter().flatten(){let surface=&row["actualOrdinaryNativeSourceAnswerSurface"];attributed.push(json!({"text":surface,"origin":row["actualCurrentlyReviewedOriginalSourceRoot"]}));fragments.extend(row["actualNativeSourceAnswerLanguageFragments"].as_array().into_iter().flatten().cloned().map(|mut v|{v["actualFinalSourceSurfaceContainer"]=surface.clone();v}));}
 receipt["actualNativeSourceDiscourseSpeechPresentation"]=super::source_speech_expression::source_explanation_language_map(&final_text,&fragments,&attributed,&json!({"actualOriginalObjectiveSource":s.source})).unwrap_or(Value::Null);
 if serialized_extent(&receipt)?.saturating_mul(4)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{if let Some(obj)=receipt.as_object_mut(){obj.remove("actualNativeSourceDiscourseSpeechPresentation");}}
 Ok(Some((receipt,final_text)))
}
/// Reuse one canonical source graph and one exact proof index for all
/// independently acquired original native clause scopes. A specialized
/// source binding already covering a clause is not repeated; unresolved
/// clauses get the common ordinary reasoning path without inventing a
/// new parse, combining incompatible worlds, or discarding other goals.
pub(super) fn for_prepared_source_clauses(s:&mut Interaction,scene:&Value,prepared:&Value,current:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if scene["schema"]!="asterion.control.native-unified-perceptual-scene/1"||scene["candidateProjectionOnly"]==true||prepared["schema"]!="asterion.control.prepared-original-native-source-goal-scopes/1"||prepared["actualOriginalObjectiveSource"]!=s.source||prepared["actualOriginalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||prepared["actualOriginalIndependentNativeClauseMeaningsNotMerged"]!=true||prepared["newCaptureOrExecutionAuthorized"]!=false{return Ok(None);}
 let clauses=prepared["actualOriginalSourceNativeClauseScopes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut candidates=Vec::<([usize;2],Vec<Atom>,bool)>::new();let mut seen=BTreeSet::new();
 for row in clauses{
  let Ok(span)=decode::<[usize;2]>(&row["actualOriginalObjectiveSpan"],"exact independently admitted source clause scope")else{continue;};
  let Some(raw)=s.text.get(span[0]..span[1]).filter(|t|!t.is_empty())else{continue;};
  if row["actualOriginalObjectiveClause"]!=raw||row["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(raw.as_bytes())||row["actualOriginalNegativeDirective"]==true||row["actualOriginalUnrecognizedScope"]==true{continue;}
  let meaning=&row["actualOriginalNativeClauseMeaning"];if meaning["act"]!="query"||meaning["coordination"].as_str().is_some_and(|q|q!="conjunction")||meaning["excludedBinding"].is_object()||meaning["sourceTypedAnswerConstraint"].is_object()||meaning["sourceTypedAnswerConstraints"].is_array(){continue;}
  let Ok(queries)=atoms(meaning)else{continue;};if queries.is_empty()||queries.iter().any(|q|q.validate(false).is_err()||q.predicate.starts_with("event_")||q.arguments.iter().any(|a|a.get("proposition").is_some())){continue;}
  // Existing complete, jointly typed native source response is stronger
  // than another rendering of the same original query. The common path
  // may supplement genuinely unresolved meaning but not override it.
  let existing=current["actualIndependentSourceObligationAnswers"].as_array().into_iter().flatten().any(|r|r["actualOriginalObjectiveSpan"]==row["actualOriginalObjectiveSpan"]&&r["actualAcquiredObligationKind"]=="native-conjunctive-source-query"&&r["actualSourceObligationState"]=="conditional-source-joint-binding"&&r["actualSourceBindingProofAlternatives"].as_array().is_some_and(|p|!p.is_empty()));
  if existing||!seen.insert((span,serde_json::to_string(&queries).unwrap_or_default())){continue;}
  candidates.push((span,queries,meaning["explain"]==true));
 }
 if candidates.is_empty(){return Ok(None);}
 // Identical native query readings over nested scopes are one semantic
 // obligation, not independent evidence that the user asked twice.
 candidates.sort_by_key(|(span,_,_)|(std::cmp::Reverse(span[1]-span[0]),span[0]));
 let mut chosen=Vec::<([usize;2],Vec<Atom>,bool)>::new();for row in candidates{if chosen.iter().any(|(span,q,e)|span[0]<=row.0[0]&&span[1]>=row.0[1]&&q==&row.1&&*e==row.2){continue;}chosen.push(row);}
 chosen.sort_by_key(|r|r.0);
 let mut work=grant["work"].as_u64().unwrap_or(0)/4;let Some(mut context)=prepare_inference(s,None,Some(scene),grant,&mut work,c)?else{return Ok(None);};
 let mut resolved=Vec::new();let mut deferred=Vec::new();let mut surfaces=BTreeSet::new();let mut lines=Vec::new();let total=chosen.len();
 for(i,(span,queries,explain))in chosen.into_iter().enumerate(){stop(c)?;let mut local=work/(total-i).max(1)as u64;let initial=local;if local==0{deferred.push(json!({"actualOriginalObjectiveSpan":span,"actualOriginalNativeQuery":queries,"state":"resource-deferred"}));continue;};
  let found=resolve_inference(s,&queries,explain,grant,&mut context,&mut local,c)?;work=work.saturating_sub(initial.saturating_sub(local));
  let Some((receipt,_))=found else{deferred.push(json!({"actualOriginalObjectiveSpan":span,"actualOriginalNativeQuery":queries,"state":"not-established-from-admitted-source"}));continue;};
  let mut clauses=Vec::new();for r in receipt["actualIndependentConditionalSourceAnswers"].as_array().into_iter().flatten(){let Some(surface)=r["actualOrdinaryNativeSourceAnswerSurface"].as_str().filter(|v|!v.is_empty())else{continue;};if surfaces.insert(surface.to_owned()){clauses.push(surface.to_owned());}}
  if !clauses.is_empty(){let raw=s.text.get(span[0]..span[1]).unwrap_or("");let prefix=match s.language.as_str(){"fr"=>"Pour","de"=>"Zu","ja"=>"質問",_=>"For"};lines.push(format!("{prefix} “{raw}”: {}",clauses.join("; ")));}
  resolved.push(json!({"actualOriginalObjectiveSpan":span,"actualExactOriginalObjectiveClause":s.text.get(span[0]..span[1]),"actualOriginalNativeSourceQuery":queries,"actualCommonSourceProofAnswer":receipt,"actualCommonSourceAnswerSurface":receipt["actualIndependentConditionalSourceAnswers"].as_array().into_iter().flatten().filter_map(|r|r["actualOrdinaryNativeSourceAnswerSurface"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("; "),"actualOriginalNativeSourceClauseNotReparsed":true}));
 }
 super::meaning_context::remember_ordinary_rule_bank(s,&context.bank)?;
 if resolved.is_empty()||lines.is_empty(){return Ok(None);}
 Ok(Some((json!({"schema":"asterion.control.common-native-source-clause-proof-synthesis/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":prepared["actualOriginalObjectiveSha256"],"actualIndependentlyResolvedOriginalNativeClauseProofs":resolved,"actualOtherUnresolvedNativeClauseScopes":deferred,"actualExistingQualifiedNativeBindingsNotReplaced":true,"actualOriginalClauseScopePreserved":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false}),lines.join("
"))))
}
/// Compare two isolated versions of the same original source model using
/// actual independently admitted typed user counterfactual atoms. This does
/// not change world knowledge, current source facts, or action capability.
pub(super) fn for_native_hypothetical(s:&mut Interaction,canonical:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if s.meaning["act"]!="counterfactual-query"||s.evidence.is_empty()||s.meaning.get("queryExcluded").is_some_and(|v|!v.is_null())||s.meaning["conversationPurposes"].as_array().is_some_and(|v|!v.is_empty()){return Ok(None);}
 let Ok(queries)=decode::<Vec<Atom>>(&canonical["query"],"exact counterfactual source goal")else{return Ok(None);};
 let Ok(assumptions)=decode::<Vec<Atom>>(&canonical["assumptions"],"exact counterfactual source assumptions")else{return Ok(None);};
 let Ok(retract)=decode::<Vec<Atom>>(&canonical["retract"],"exact counterfactual source retractions")else{return Ok(None);};
 if queries.is_empty()||assumptions.is_empty()&&retract.is_empty()||queries.iter().chain(&assumptions).chain(&retract).any(|a|a.validate(true).is_err()){return Ok(None);}
 let mut work=grant["work"].as_u64().unwrap_or(0)/4;let Some(mut context)=prepare_inference(s,None,None,grant,&mut work,c)?else{return Ok(None);};
 let known=predicates(&context.inventory);let roots=context.inventory.iter().filter_map(|r|r["actualOriginalSourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let graph=&mut context.graph;let owner_pins=context.available.iter().filter(|id|graph.sources.get(*id).is_some_and(|p|p.modality==semantic::meaning_graph::Modality::OwnerUtterance&&p.root==s.source)).cloned().collect::<BTreeSet<_>>();if owner_pins.is_empty(){return Ok(None);}
 let mut comparisons=Vec::new();let mut lines=Vec::new();
 for root in roots{stop(c)?;if work==0{break;}
  let mut roles=BTreeMap::<String,Role>::new();let mut scope=None;
  for row in context.inventory.iter().filter(|r|r["actualOriginalSourceRoot"]==root){let Some((ids,kinds,pins))=role_values(row)else{continue;};if scope.is_none(){scope=decode::<ContextScope>(&row["actualSourceScope"],"exact counterfactual source scope").ok();}
   for(id,kind)in ids.into_iter().zip(kinds){if kind=="*"{continue;}let Some(value)=source_value(graph,&id)else{continue;};roles.entry(id.clone()).and_modify(|r|r.pins.extend(pins.iter().cloned())).or_insert(Role{id:id.clone(),value:value.clone(),label:value,kind,pins:pins.clone(),aliases:context.aliases.get(&id).cloned().unwrap_or_default()});}
  }
  let Some(mut scope)=scope else{continue;};if scope.project_identity!=super::meaning_context::project_identity(s){continue;}scope.mode=ScopeMode::SourceAttributed;scope.original_source=Some(root.clone());
  let target=context.available.iter().filter(|id|graph.sources.get(*id).is_some_and(|p|p.root==root)).cloned().collect::<BTreeSet<_>>();if target.is_empty(){continue;}
  let mut groups=Vec::<Vec<Candidate>>::new();for values in [&queries,&assumptions,&retract]{let mut group=Vec::new();for atom in values{
    let candidates=query_candidates(graph,atom,&known,&roles,&scope,&mut work,c)?;if candidates.len()!=1{group.clear();break;}group.push(candidates.into_iter().next().unwrap());
   }groups.push(group);}
  if groups.iter().zip([queries.len(),assumptions.len(),retract.len()]).any(|(a,n)|a.len()!=n){continue;}
  let requested=groups[0].iter().map(|r|r.expression.clone()).collect::<BTreeSet<_>>();let hypothetical=groups[1].iter().map(|r|r.expression.clone()).collect::<BTreeSet<_>>();let removed=groups[2].iter().map(|r|r.expression.clone()).collect::<BTreeSet<_>>();
  for id in hypothetical.iter().chain(&removed){graph.require_source_dependencies(id,&owner_pins)?;}
  let empty=BTreeSet::new();let mut branch_work=work/3;let initial=branch_work;
  let (factual,bank)=graph.hypothetical_source_rule_branch(&requested,&context.available,&target,&s.knowledge,s.time,&mut branch_work,c,&context.bank,context.max_bank,&empty,&empty,false)?;work=work.saturating_sub(initial.saturating_sub(branch_work));
  let mut branch_work=work/2;let initial=branch_work;let (alternative,_)=graph.hypothetical_source_rule_branch(&requested,&context.available,&target,&s.knowledge,s.time,&mut branch_work,c,&bank,context.max_bank,&hypothetical,&removed,canonical["replaceOpposites"]==true)?;work=work.saturating_sub(initial.saturating_sub(branch_work));
  context.bank=bank;
  if !requested.iter().all(|id|factual.contains_key(id)&&alternative.contains_key(id)){continue;}
  if !factual.values().chain(alternative.values()).any(|p|p["actualAppliedOriginalSourceDeclaredOperators"].as_array().is_some_and(|a|!a.is_empty())||p["actualAppliedIndependentlyQualifiedRules"].as_array().is_some_and(|a|!a.is_empty())){continue;}
  for candidate in &groups[0]{let actual=&factual[&candidate.expression];let alt=&alternative[&candidate.expression];let proposition=render(s,&candidate.grounded,grant,c)?;let status=|p:&Value|match p["actualSourceInferenceState"].as_str().unwrap_or("unknown"){"conditionally-supported"=>"supported under the source specification","conditionally-contrary"=>"explicitly opposed in the source model","contested"=>"conflicting source proof alternatives",_=>"not established"};lines.push(format!("{proposition}: before the hypothetical change, {}; with the stated change, {}.",status(actual),status(alt)));}
  comparisons.push(json!({"actualOriginalSourceRoot":root,"actualExactNativeSourceQueries":queries,"actualOriginalSourceAssumptions":assumptions,"actualOriginalSourceRetractions":retract,"actualFactualSourceProof":factual,"actualAlternativeSourceProof":alternative,"actualOriginalSourceModelNotModified":true,"physicalCausalIdentificationEstablished":false}));
 }
 super::meaning_context::remember_ordinary_rule_bank(s,&context.bank)?;if comparisons.is_empty(){return Ok(None);}
 Ok(Some((json!({"schema":"asterion.control.native-original-source-model-counterfactual/1","actualIndependentSourceModelBranchComparisons":comparisons,"actualOriginalSourceFactsNotModified":true,"actualHypotheticalNotObservation":true,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false}),format!("Within the independently retained original source specification: {} These are conditional source-model consequences, not predicted physical outcomes.",lines.join(" ")))))
}
/// The document/research path owns an independent reading of the original
/// request, not the lexical retrieval terms or an inferred desired answer.
/// Keep the existing source response when no complete relation is admitted.
pub(super) fn for_original_source_question(s:&mut Interaction,plan:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !s.text.trim_end().ends_with(['?','？'])||s.evidence.is_empty(){return Ok(None);}
 if plan.is_some_and(|p|p["schema"]!="asterion.control.source-scoped-document-discourse/1"||p["originalRequest"]!=s.text||p["externalEffectsAuthorized"]!=false){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let work=grant["work"].as_u64().unwrap_or(0);
 if memory<control_language_structure::embedded::required_memory()||work<(s.text.chars().count()as u64).saturating_mul(64){return Ok(None);}
 let reading=match document_open_reading_in_language(&s.text,&s.source,&s.model,None,true,Some(&s.language),memory,c){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if reading["actualSource"]!=s.source||reading["meaning"]["act"]!="query"||reading["externalEffectsAuthorized"]!=false{return Ok(None);}
 let queries=atoms(&reading["meaning"])?;if queries.iter().any(|q|q.predicate.starts_with("event_")||q.arguments.iter().any(|a|a.get("proposition").is_some())){return Ok(None);}
 let Some((mut receipt,text))=infer(s,&queries,plan,reading["meaning"]["explain"]==true,grant,c)?else{return Ok(None);};
 receipt["actualIndependentOriginalNativeQueryReading"]=reading;Ok(Some((receipt,text)))
}
