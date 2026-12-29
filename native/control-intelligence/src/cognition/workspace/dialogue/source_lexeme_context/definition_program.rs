//! A source owner lexical definition is a scoped, executable semantic
//! expression, not a new unconditional fact or a string substitution.
//! Roles are bound by the exact original grammatical definition; constituent
//! predicates require independently acquired original role-frame witnesses.
use super::*;
const PROGRAM_SCHEMA:&str="asterion.control.source-owner-definition-program/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn token<'a>(nodes:&'a[Value],i:u64)->Option<&'a Value>{nodes.iter().find(|r|id(r)==Some(i))}
fn children<'a>(nodes:&'a[Value],i:u64)->impl Iterator<Item=&'a Value>{nodes.iter().filter(move|r|r["head"].as_u64()==Some(i))}
fn ids(v:&Value)->Option<BTreeSet<u64>>{v["tokens"].as_array()?.iter().map(Value::as_u64).collect()}
fn root(nodes:&[Value],set:&BTreeSet<u64>)->Option<u64>{let roots=nodes.iter().filter(|n|id(n).is_some_and(|i|set.contains(&i))&&n["head"].as_u64().is_some_and(|i|!set.contains(&i))).collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};id(root)}
fn neutral_infinitive(n:&Value)->bool{n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf")||t.contains("VerbForm=Fin")&&!t.contains("Tense=Past")&&!t.contains("Mood=Imp"))}
fn nominal(nodes:&[Value],head:u64,set:&BTreeSet<u64>,text:&str)->Option<Value>{
 let mut agenda=vec![head];let mut covered=BTreeSet::new();let mut lexical=vec![];let mut definite=false;let mut indefinite=false;
 while let Some(i)=agenda.pop(){if !set.contains(&i)||!covered.insert(i){return None;}let n=token(nodes,i)?;let pos=n["partOfSpeech"].as_str()?;let tag=n["tag"].as_str().unwrap_or("");
  if pos=="DET"{if tag.contains("Definite=Ind")||tag.contains("PronType=Ind"){indefinite=true;}if tag.contains("Definite=Def"){definite=true;}}
  else if pos!="PUNCT"{if !matches!(pos,"NOUN"|"PROPN"|"PRON"|"SYM"|"ADJ"|"NUM"|"X"){return None;}lexical.push((n["byteSpan"][0].as_u64()?,text.get(n["byteSpan"][0].as_u64()?as usize..n["byteSpan"][1].as_u64()?as usize)?.to_lowercase()));}
  for child in children(nodes,i){if id(child).is_some_and(|j|!set.contains(&j))&&child["partOfSpeech"]=="PUNCT"{continue;}if !matches!(role(child),"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"punct"){return None;}agenda.push(id(child)?);}
 }
 lexical.sort();let head_node=token(nodes,head)?;let pos=head_node["partOfSpeech"].as_str()?;let tag=head_node["tag"].as_str().unwrap_or("");
 let label=lexical.into_iter().map(|(_,v)|v).collect::<Vec<_>>().join(" ");if label.is_empty(){return None;}
 let explicit_symbol=pos=="SYM"||pos=="X"&&head_node["surface"].as_str().is_some_and(|v|v.starts_with('$')&&v.len()>1);
 let broad_indefinite=pos=="PRON"&&tag.contains("PronType=Ind");
 Some(json!({"label":label,"sourceTokens":covered,"head":head_node,"indefinite":indefinite||broad_indefinite,"definite":definite,"explicitSymbol":explicit_symbol,"broadIndefinitePronoun":broad_indefinite,"commonNoun":pos=="NOUN"}))
}
fn explicit_roles(nodes:&[Value],head:u64,set:&BTreeSet<u64>,text:&str)->Option<[Option<Value>;2]>{
 let mut result=[None,None];for n in children(nodes,head){let slot=match role(n){"nsubj" if n["relation"]=="nsubj"=>0,"obj"=>1,_=>continue};if result[slot].is_some(){return None;}result[slot]=Some(nominal(nodes,id(n)?,set,text)?);}
 Some(result)
}
fn source_verb(s:&Interaction,model:&control_language_structure::StructureModel,node:&Value,language:&str,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool,memory:u64)->Result<Option<Value>,String>{
 let surface=node["surface"].as_str().unwrap_or("");let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
 let mut candidates=BTreeMap::<String,Vec<Value>>::new();
 if language=="en"{for form in forms{for (synset,_) in english.original_candidates(&form,"v",c)?{if let Some(w)=super::super::interlingual_dialogue::english_role_witness(english,&form,&synset,c)?{candidates.entry(form.clone()).or_default().push(w);}}}}
 else if let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?{for form in forms{let count=pack.surface["rootTransitivePredicates"][&form].as_u64().unwrap_or(0);if count>0{candidates.entry(format!("{language}:{form}")).or_default().push(json!({"actualOriginalSourceLemma":form,"actualOriginalTransitiveRoleObservations":count,"sourceFitSha256":pack.surface["fitSha256"],"sourceInventoryRevision":pack.surface["revision"]}));}}}
 // The source is itself an explicit owner terminology definition. A
 // unique earlier owner-defined term used here is an actual conceptual
 // reference, not a new lexical synonym or a guessed underlying fact.
 // Retain original ordinary lexical possibilities separately.
 let owner=super::verb_candidates(s,model,surface,memory,c)?.into_iter().filter(|row|{
  let record=&row["ownerLexicalSource"];record["explicitDefinition"]==true&&record["actualSourceDefinitionProgram"]["arity"]==2&&record["language"]==language
 }).collect::<Vec<_>>();
 if let [row]=owner.as_slice(){let record=&row["ownerLexicalSource"];let Some(predicate)=record["semanticPredicate"].as_str()else{return Ok(None);};
  let reference=json!({"semanticPredicate":predicate,"originalDefinitionSource":record["originalSource"],"originalDefinitionDigest":record["digest"],"originalDefinitionLanguage":language,"actualSourceRoleArity":2,"actualOriginalOwnerConceptReference":true});
  return Ok(Some(json!({"predicate":predicate,"actualOriginalSourceRoleFrameWitnesses":[{"actualPriorOwnerDefinitionReference":reference,"actualCurrentSourceMorphology":row["morphology"],"actualCurrentOriginalGrammaticalRoleToken":node}],"actualOwnerDefinedConstituentRef":reference,"actualCompetingOrdinaryLexicalRoleFrames":candidates,"actualOwnerDefinitionScopeSelectedByExplicitMetaDefinition":true,"actualOriginalPredicateToken":node,"nativeRoleFrameNotWorldFact":true})));
 }else if !owner.is_empty(){return Ok(None);}
 // A grammatical role attestation does not disambiguate source polysemy.
 // Different native predicate identities remain competing definitions.
 if candidates.len()!=1{return Ok(None);}let (predicate,witnesses)=candidates.into_iter().next().unwrap();
 Ok(Some(json!({"predicate":predicate,"actualOriginalSourceRoleFrameWitnesses":witnesses,"actualOriginalPredicateToken":node,"nativeRoleFrameNotWorldFact":true})))
}
fn var(i:usize)->Value{json!({"var":format!("defined_role_{i}")})}
fn class_guard(language:&str,role:&Value,slot:usize)->Option<Atom>{
 if role["commonNoun"]!=true||role["indefinite"]!=true{return None;}let label=role["label"].as_str()?;
 if label.is_empty(){return None;}
 let class=if language=="en"{format!("{} {label}",if label.starts_with(['a','e','i','o','u']){"an"}else{"a"})}else{format!("{language}:class:{label}")};
 Some(Atom{predicate:"be".into(),arguments:vec![var(slot),json!(class)],negative:false})
}
/// Compile exact original clause coverage to a conjunctive semantic program.
/// Implicit role sharing is admitted only for a pure infinitival lexical
/// definition whose every constituent has the same independently witnessed
/// binary native role frame. Explicit roles use exact source label identity.
pub(super) fn compile(s:&Interaction,record:&Value,model:&control_language_structure::StructureModel,language:&str,memory:u64,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=record["originalStructure"]["tokens"].as_array()else{return Ok(None);};let Some(label_ids)=ids(&record["labelSourceSpan"])else{return Ok(None);};let Some(body_ids)=ids(&record["definitionBody"])else{return Ok(None);};let Some(body_root)=root(nodes,&body_ids)else{return Ok(None);};
 let Some(body_node)=token(nodes,body_root)else{return Ok(None);};if !neutral_infinitive(body_node){return Ok(None);}
 let label_root=root(nodes,&label_ids).and_then(|i|token(nodes,i));
 let explicit=label_root.filter(|n|n["partOfSpeech"]=="VERB").and_then(|n|explicit_roles(nodes,id(n)?,&label_ids,&s.text)).filter(|r|r.iter().all(Option::is_some));
 let mut constraints=Vec::<Atom>::new();let mut label_roles=vec![];let mut semantic_label=record["lexicalLabel"].as_str().unwrap_or("").to_owned();
 if let Some(roles)=&explicit{
  let Some(node)=label_root else{return Ok(None);};let mut forms=BTreeSet::from([node["surface"].as_str().unwrap_or("").to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(node["surface"].as_str().unwrap_or("")));}
  let prior=super::rows(s);let known=forms.iter().filter(|f|prior.iter().any(|r|r["lexicalLabel"]==f.as_str()&&r["partOfSpeech"]=="verb"&&super::lexical_language(r)==language)).collect::<Vec<_>>();
  semantic_label=if let [one]=known.as_slice(){(**one).clone()}else if forms.len()==1{forms.into_iter().next().unwrap()}else{return Ok(None);};
  for (slot,source) in roles.iter().enumerate(){let Some(source)=source else{return Ok(None);};let binding=source["explicitSymbol"]==true||source["indefinite"]==true;
   // A definite or proper-named role is an exact fixed participant, not
   // authorization to universalize the relation to every other participant.
   let fixed=if binding{Value::Null}else{let raw=source["label"].as_str().unwrap_or("");if source["head"]["partOfSpeech"]=="PRON"||raw.is_empty(){return Ok(None);}json!(raw)};
   let guard=if binding{class_guard(language,source,slot)}else{None};if let Some(atom)=&guard{constraints.push(atom.clone());}
   label_roles.push(json!({"slot":slot,"actualOriginalRole":source,"binding":if binding{"variable"}else{"fixed"},"fixedValue":fixed,"actualOriginalClassGuard":guard}));
  }
 }else{
  // No role-bearing label clause: an explicit infinitive or an already
  // acquired owner relation can define the common abstract lexical roles.
  let declared=record["partOfSpeech"]=="verb"||super::rows(s).iter().any(|r|r["lexicalLabel"]==semantic_label&&r["partOfSpeech"]=="verb"&&super::lexical_language(r)==language);
  if !declared{return Ok(None);}
  for slot in 0..2{label_roles.push(json!({"slot":slot,"binding":"variable","actualImplicitCommonSourceLexicalRole":true}));}
 }
 if semantic_label.is_empty()||explicit.is_some()&&label_roles[0]["actualOriginalRole"]["label"]==label_roles[1]["actualOriginalRole"]["label"]{return Ok(None);}
 let mut covered=BTreeSet::new();let mut todo=vec![(body_root,None::<[Value;2]>)];let mut constituents=Vec::new();let mut operators=Vec::new();let mut connective_kinds=BTreeSet::new();
 while let Some((head,inherited))=todo.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source lexical definition".into());}let Some(node)=token(nodes,head)else{return Ok(None);};if !neutral_infinitive(node)||!body_ids.contains(&head)||!covered.insert(head){return Ok(None);}
  let Some(roles)=explicit_roles(nodes,head,&body_ids,&s.text)else{return Ok(None);};
  let mut args=[Value::Null,Value::Null];for slot in 0..2{
   if let Some(term)=&roles[slot]{let Some(used)=term["sourceTokens"].as_array()else{return Ok(None);};covered.extend(used.iter().filter_map(Value::as_u64));
    let matches=label_roles.iter().filter(|r|r["actualOriginalRole"]["label"]==term["label"]&&!term["label"].is_null()).collect::<Vec<_>>();
    if let [r]=matches.as_slice(){let Some(source_slot)=r["slot"].as_u64()else{return Ok(None);};args[slot]=var(source_slot as usize);}
    else if !matches.is_empty()||term["head"]["partOfSpeech"]=="PRON"||term["indefinite"]==true||term["explicitSymbol"]==true{return Ok(None);}
    else{let Some(label)=term["label"].as_str()else{return Ok(None);};if label.is_empty(){return Ok(None);}args[slot]=json!(label);}
   }else if explicit.is_none()&&roles.iter().all(Option::is_none){args[slot]=var(slot);}
   else if slot==0&&inherited.is_some(){args[slot]=inherited.as_ref().unwrap()[0].clone();}
   else{return Ok(None);}
  }
  let mut negative=false;
  for n in children(nodes,head){let Some(i)=id(n)else{return Ok(None);};if !body_ids.contains(&i){continue;}match role(n){
   "nsubj"|"obj"=>{},
   "conj"=>{let markers=children(nodes,i).filter(|r|role(r)=="cc"&&body_ids.contains(&id(r).unwrap_or(0))).collect::<Vec<_>>();let [marker]=markers.as_slice()else{return Ok(None);};let Some(kind)=super::super::composed_scope::original_operator(language,marker).filter(|v|matches!(*v,"all"|"any"))else{return Ok(None);};connective_kinds.insert(kind);operators.push((*marker).clone());todo.push((i,Some(args.clone())));},
   "cc" if super::super::composed_scope::original_operator(language,n).is_some_and(|v|matches!(v,"all"|"any"))=>{covered.insert(i);},
   "mark" if n["partOfSpeech"]=="PART"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf"))||n["surface"]=="to"&&language=="en"=>{covered.insert(i);},
   "advmod"|"neg" if n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||language=="en"&&n["surface"]=="not"=>{if negative{return Ok(None);}negative=true;covered.insert(i);},
   "punct" if n["surface"]==","||n["surface"]=="."=>{covered.insert(i);},
   _=>return Ok(None)
  }}
  let Some(witness)=source_verb(s,model,node,language,english,c,memory)?else{return Ok(None);};let Some(predicate)=witness["predicate"].as_str()else{return Ok(None);};
  let atom=Atom{predicate:predicate.into(),arguments:args.into_iter().collect(),negative};if atom.validate(false).is_err(){return Ok(None);}
  constituents.push(json!({"template":atom,"actualOriginalRoleFrame":witness,"actualRoleSource":roles,"actualPredicateSourceSpan":node["byteSpan"]}));
 }
 if covered!=body_ids||constituents.is_empty()||connective_kinds.len()>1{return Ok(None);}let operator=connective_kinds.iter().next().copied().unwrap_or("all");
 constituents.sort_by_key(|r|r["actualPredicateSourceSpan"][0].as_u64());
 let mut atoms=constraints.clone();for row in &constituents{atoms.push(decode::<Atom>(&row["template"],"owner lexical definition constituent")?);}
 if ![0,1].iter().all(|i|atoms.iter().any(|a|a.arguments.contains(&var(*i)))){return Ok(None);}
 let owner_refs=constituents.iter().filter_map(|row|row["actualOriginalRoleFrame"]["actualOwnerDefinedConstituentRef"].as_object().map(|_|row["actualOriginalRoleFrame"]["actualOwnerDefinedConstituentRef"].clone())).collect::<Vec<_>>();
 let program=json!({"schema":PROGRAM_SCHEMA,"actualConstituentOwnerDefinitionRefs":owner_refs,"language":language,"actualLexicalLabel":semantic_label,"arity":2,"originalRoleBindings":label_roles,"actualOriginalConstituents":constituents,"actualOriginalConjunctionOperators":operators,"actualRoleClassConditions":constraints,"semanticExpression":{"operator":operator,"atoms":atoms},"actualAllConstituentSourceTokensCovered":true,"actualOriginalDefinitionSource":s.source,"actualOriginalOwnerUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 Ok(Some(program))
}
pub(super) fn semantic_key(program:&Value)->Value{json!([program["actualLexicalLabel"],program["arity"],program["actualConstituentOwnerDefinitionRefs"],program["originalRoleBindings"].as_array().into_iter().flatten().map(|r|json!([r["binding"],r["fixedValue"],r["actualOriginalClassGuard"]])).collect::<Vec<_>>(),program["semanticExpression"]])}
#[derive(Clone)]pub(super) struct Expansion{pub atoms:Vec<Atom>,pub operator:String,pub guard_count:usize,pub guarded_negation:bool}
pub(super) fn expand_scoped(record:&Value,original:&Atom)->Result<Option<Expansion>,String>{
 let p=&record["actualSourceDefinitionProgram"];if p["schema"]!=PROGRAM_SCHEMA||p["actualOriginalDefinitionSource"]!=record["originalSource"]||p["actualOriginalOwnerUtteranceSha256"]!=asterion_store::persistence::hash(record["originalOwnerUtterance"].as_str().unwrap_or("").as_bytes())||p["actualAllConstituentSourceTokensCovered"]!=true||p["arity"].as_u64()!=Some(original.arguments.len()as u64){return Ok(None);}
 let Some(operator)=p["semanticExpression"]["operator"].as_str().filter(|v|matches!(*v,"all"|"any"))else{return Ok(None);};let roles=p["originalRoleBindings"].as_array().ok_or("E_INTEGRITY: owner lexical definition bound roles")?;let mut bindings=Bindings::new();
 for r in roles{let slot=r["slot"].as_u64().ok_or("E_INTEGRITY: lexical role slot")?as usize;let Some(value)=original.arguments.get(slot)else{return Ok(None);};if r["binding"]=="fixed"&&value!=&r["fixedValue"]{return Ok(None);}bindings.insert(format!("defined_role_{slot}"),value.clone());}
 let mut atoms=decode::<Vec<Atom>>(&p["semanticExpression"]["atoms"],"owner lexical definition")?;let guards=decode::<Vec<Atom>>(&p["actualRoleClassConditions"],"original definition role guards")?;if atoms.len()<=guards.len()||atoms[..guards.len()]!=guards{return Ok(None);}
 let body_operator=if original.negative{if operator=="all"{"any"}else{"all"}}else{operator};
 // The class guards delimit the original role domain; do not infer a
 // negative relation merely because a participant falls outside it.
 if original.negative{for atom in &mut atoms[guards.len()..]{atom.negative=!atom.negative;}}
 for atom in &mut atoms{*atom=semantic::substitute_atom(atom,&bindings)?;if atom.validate(false).is_err(){return Ok(None);}}
 let body_operator=if atoms.len()-guards.len()==1{"all"}else{body_operator};Ok(Some(Expansion{atoms,operator:body_operator.into(),guard_count:guards.len(),guarded_negation:original.negative&&!guards.is_empty()}))
}
/// Existing flat proof consumers must never treat an alternative or a
/// domain-restricted negation as a conjunction of dependency leaves.
pub(super) fn expand(record:&Value,original:&Atom)->Result<Option<Vec<Atom>>,String>{Ok(expand_scoped(record,original)?.filter(|v|v.operator=="all"&&!v.guarded_negation).map(|v|v.atoms))}
