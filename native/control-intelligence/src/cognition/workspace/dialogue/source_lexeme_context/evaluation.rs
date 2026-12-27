//! Evaluate the exact owner definition expression as a read-only query under
//! its source-qualified role substitutions. The native reason/query cursors
//! are retained independently of the original ordinary query, whose meaning
//! and lack of direct evidence are never overwritten.
use super::*;
const FIELD:&str="nativeOwnerDefinitionEvaluation";
fn identity(s:&Interaction,definition_witnesses:&Value)->Result<String,String>{digest("control.source-owner-definition-current-query",&json!([s.source,s.text,s.source_text_origin_offset,s.meaning,s.answers,s.time,super::super::super::meaning_context::project_identity(s),definition_witnesses]))}
fn save(s:&mut Interaction,b:&Value)->Result<(),String>{s.discourse[FIELD]=json!({"body":b,"digest":digest("control.source-owner-definition-evaluation",b)?});Ok(())}
fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(FIELD));}
fn projection(s:&Interaction)->query::Projection{match s.meaning["act"].as_str(){Some("count-query")=>query::Projection::DistinctCount,Some("alternative-query")=>query::Projection::GroundedAlternatives,_=>query::Projection::Bindings}}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||!matches!(s.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||read_only_context(&s.meaning)||s.meaning["sourceTypedAnswerConstraint"].is_object()||s.meaning["sourceTypedAnswerConstraints"].is_array(){return Ok(false);}
 let original=atoms(&s.meaning)?;let mut target=vec![];let mut witnesses=vec![];
 for atom in &original{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source owner lexical definition admission".into());}
  let Some(record)=surface_label(s,&atom.predicate).filter(|r|valid(r)&&r["explicitDefinition"]==true)else{target.push(atom.clone());continue;};
  let Some(components)=definition_program::expand(&record,atom)?.or_else(||{
   if !record["actualSourceDefinitionProgram"].is_null()||record["actualDefinitionRoleScopeUnresolved"]==true{return None;}
   let targets=record["definedTargetRelationCandidates"].as_array().into_iter().flatten().filter(|v|v["arity"].as_u64()==Some(atom.arguments.len()as u64)).filter_map(|v|v["targetPredicate"].as_str()).collect::<BTreeSet<_>>();
   let targets=targets.into_iter().collect::<Vec<_>>();let [predicate]=targets.as_slice()else{return None;};Some(vec![Atom{predicate:(*predicate).into(),arguments:atom.arguments.clone(),negative:atom.negative}])
  })else{return Ok(false);};
  if s.meaning["act"]=="alternative-query"&&components.len()!=1{return Ok(false);}
  witnesses.push(json!({"actualOriginalOwnerLexicalAtom":atom,"actualConstituentQueryAtoms":components,"actualOwnerDefinition":record,"originalRoleBindingPreserved":true}));
  for component in components{if !target.contains(&component){target.push(component);}}
 }
 if witnesses.is_empty()||target.is_empty(){return Ok(false);}
 // The same query variable occurrences survive expansion. Never add a
 // definition's internal binder to the projected answer set.
 let vars=|v:&[Atom]|v.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if vars(&original)!=vars(&target){return Ok(false);}
 let witnesses=json!(witnesses);let body=json!({"identity":identity(s,&witnesses)?,"actualOriginalQuery":original,"actualExpandedQuery":target,"actualDefinitionWitnesses":witnesses,"reasonComplete":false,"knowledgeRevision":null,"queryCheckpoint":null,"targetAnswer":null,"realizationIndex":0,"actualSourceRealizations":[]});
 let required=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(&body)?.saturating_mul(8));if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(true);}
 save(s,&body)?;s.phase="source-owner-definition-evaluate".into();s.blocker=Value::Null;Ok(true)
}
fn scope_text(language:&str,status:&str)->&'static str{match(language,status){
 ("fr","supported")=>"Votre définition est satisfaite par les éléments disponibles.",("de","supported")=>"Deine Definition ist durch die vorliegenden Belege erfüllt.",("ja","supported")=>"定義の条件を満たす根拠があります。",
 ("fr","refuted")=>"Au moins une condition de votre définition est contredite.",("de","refuted")=>"Mindestens eine Bedingung deiner Definition wird widerlegt.",("ja","refuted")=>"定義の少なくとも一つの条件に反する根拠があります。",
 ("fr","inconsistent")=>"Les preuves se contredisent pour cette même définition.",("de","inconsistent")=>"Die Belege für dieselbe Definition widersprechen sich.",("ja","inconsistent")=>"同じ定義について証拠が矛盾しています。",
 ("fr",_)=>"Je ne peux pas établir toutes les conditions de cette définition.",("de",_)=>"Ich kann noch nicht alle Bedingungen dieser Definition belegen.",("ja",_)=>"定義のすべての条件はまだ確認できていません。",
 (_,"supported")=>"The evidence satisfies your definition.",(_,"refuted")=>"At least one condition of your definition is contradicted.",(_,"inconsistent")=>"The evidence conflicts under your definition.",_=>"I can't establish all of the conditions in your definition."
}}
fn intro(language:&str)->&'static str{match language{"fr"=>"Selon votre définition :","de"=>"Nach deiner Definition:","ja"=>"あなたの定義では：",_=>"Using your definition:"}}
fn actual_value_label(s:&Interaction,value:&Value)->String{value.as_str().map(|n|scoped_subject_label(s,n)).unwrap_or_else(||value.to_string())}
fn actual_bindings(s:&Interaction,proof:&Value)->Vec<String>{
 let mut unique=BTreeMap::<String,String>::new();for row in proof["solutions"].as_array().into_iter().flatten(){let Some(values)=row["bindings"].as_object()else{continue;};if values.is_empty(){continue;}
  let label=values.iter().map(|(k,v)|if values.len()==1{actual_value_label(s,v)}else{format!("{k}: {}",actual_value_label(s,v))}).collect::<Vec<_>>().join(", ");unique.entry(row["bindings"].to_string()).or_insert(label);}
 unique.into_values().collect()
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let row=s.discourse[FIELD].clone();let mut b=row["body"].clone();if row["digest"]!=digest("control.source-owner-definition-evaluation",&b)?||b["identity"]!=identity(s,&b["actualDefinitionWitnesses"])?{return Err("E_CONTINUATION: source owner definition query changed".into());}
 // Retained source replacement or deletion removes authority for the old
 // definition, regardless of available current target facts.
 let definitions=rows(s);for witness in b["actualDefinitionWitnesses"].as_array().into_iter().flatten(){let record=&witness["actualOwnerDefinition"];if !valid(record)||!definitions.iter().any(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"]){return Err("E_CONTINUATION: owner definition source no longer retained".into());}}
 let queries=decode::<Vec<Atom>>(&b["actualExpandedQuery"],"native owner definition query")?;let mut work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if b["reasonComplete"]!=true{let result=s.knowledge.advance_native(work,memory,&queries,c)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);work=work.saturating_sub(used);experience(s,"language.source-owner-definition-proof-closure",used,None,Value::Null);
  if result["complete"]!=true{save(s,&b)?;s.blocker=json!({"kind":result["suspensionReason"].as_str().unwrap_or("work-grant"),"actualOriginalDefinitionProofProgressRetained":true,"actualProgress":result["progress"]});return Ok(());}
  b["reasonComplete"]=json!(true);b["knowledgeRevision"]=json!(s.knowledge.revision);
 }
 if b["knowledgeRevision"]!=json!(s.knowledge.revision){return Err("E_CONTINUATION: owner definition current proof revision changed".into());}
 if b["targetAnswer"].is_null(){let mut local=grant.clone();local["work"]=json!(work);let result=query::execute(&s.knowledge,&queries,s.time,b.get("queryCheckpoint").filter(|v|!v.is_null()),&local,projection(s),s.meaning.get("excludedBinding").filter(|v|!v.is_null()),c)?;let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);work=work.saturating_sub(used);experience(s,"language.source-owner-definition-proof-query",used,None,Value::Null);
  if result["complete"]!=true{b["queryCheckpoint"]=result["checkpoint"].clone();save(s,&b)?;s.blocker=result["blocker"].clone();return Ok(());}b["queryCheckpoint"]=Value::Null;b["targetAnswer"]=result["answer"].clone();
 }
 let proof=b["targetAnswer"].clone();let status=proof["status"].as_str().unwrap_or("unknown");let bindings=actual_bindings(s,&proof);
 let explain=s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true||matches!(status,"unknown"|"refuted"|"inconsistent");
 let mut candidates=Vec::<(Atom,String)>::new();if explain{for row in proof["conjuncts"].as_array().into_iter().flatten(){for side in ["positive","negative"]{for witness in row[side].as_array().into_iter().flatten(){let atom=decode::<Atom>(&witness["atom"],"actual owner definition constituent proof")?;if atom.validate(true).is_ok()&&!candidates.iter().any(|(a,_)|a==&atom){candidates.push((atom,side.into()));}}}}}
 let mut i=b["realizationIndex"].as_u64().unwrap_or(0)as usize;while let Some((atom,side))=candidates.get(i){
  if work<64{save(s,&b)?;s.blocker=json!({"kind":"primitive-grant","minimumWork":64,"actualOwnerDefinitionProofRetained":true});return Ok(());}if c.load(Ordering::Acquire){save(s,&b)?;s.blocker=json!({"kind":"interrupted"});return Ok(());}
  let mut local=grant.clone();local["work"]=json!(work);let surface=match super::super::realize_document_conclusion(s,&json!(atom),&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{save(s,&b)?;s.blocker=json!({"kind":"primitive-grant","detail":e,"actualOwnerDefinitionProofRetained":true});return Ok(());},Err(e)=>return Err(e)};
  b["actualSourceRealizations"].as_array_mut().ok_or("E_STATE: source owner definition realization")?.push(json!({"actualOriginalProofAtom":atom,"sourcePolarity":side,"actualNativeSurface":surface}));i+=1;b["realizationIndex"]=json!(i);work=work.saturating_sub(64);s.total_work=s.total_work.saturating_add(64);
  let required=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&b)?).saturating_mul(8);if required>memory{save(s,&b)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(());}
 }
 let mut blocks=vec![];if let Some(n)=proof["aggregate"]["count"].as_u64(){blocks.push(format!("{} {n}.",intro(&s.language)));}else if !bindings.is_empty(){blocks.push(format!("{} {}",intro(&s.language),bindings.join(if s.language=="ja"{"、"}else{", "})));}else{blocks.push(scope_text(&s.language,status).to_owned());}
 let surfaces=b["actualSourceRealizations"].as_array().into_iter().flatten().filter_map(|r|r["actualNativeSurface"].as_str()).collect::<Vec<_>>();if !surfaces.is_empty(){blocks.push(surfaces.join(" "));}
 s.answers["sourceOwnerDefinedRelationQuery"]=json!({"actualOwnerDefinitionWitnesses":b["actualDefinitionWitnesses"],"actualOriginalQuery":b["actualOriginalQuery"],"actualExpandedQuery":queries,"actualTargetProof":proof,"actualNativeSurfaceProofConstituents":b["actualSourceRealizations"],"originalSemanticQueryNotReplaced":true,"worldFactsAsserted":false,"absenceIsFalse":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":blocks.join("\n\n"),"basis":"source-owner-executable-definition-current-native-proof"}));clear(s);s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.source-owner-definition-result",1,Some(matches!(status,"supported"|"refuted")),Value::Null);Ok(())
}
