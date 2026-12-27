//! Directional reasoning over lexical source preconditions and an actual
//! hypothetical question guard. A source-described requirement only licenses
//! a necessity implication. Positive possession is never sufficient and
//! negated possession is not an observation of failure.
use super::*;
#[derive(Clone)]
struct Token{id:u64,parent:u64,role:String,pos:String,raw:String,tag:String,span:Value}
fn source_token(n:&Value)->Option<Token>{Some(Token{id:n["tokenId"].as_u64()?,parent:n["predictedParent"].as_u64()?,role:n["predictedDependencyRole"].as_str()?.into(),pos:n["predictedPartOfSpeech"].as_str()?.into(),raw:n["originalText"].as_str()?.into(),tag:n["predictedMorphology"].as_str()?.into(),span:n["originalSpan"].clone()})}
fn guard_token(n:&Value)->Option<Token>{Some(Token{id:n["originalTokenId"].as_u64()?,parent:n["originalParentTokenId"].as_u64()?,role:n["role"].as_str()?.into(),pos:n["originalPartOfSpeech"].as_str()?.into(),raw:n["surface"].as_str()?.into(),tag:n["originalMorphology"].as_str()?.into(),span:n["originalSpan"].clone()})}
fn model(language:&str,memory:u64)->Result<Option<&'static control_language_structure::StructureModel>,String>{if language=="en"{Ok(Some(control_language_structure::embedded::model(memory)?))}else{Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model))}}
fn nominal(tokens:Vec<Token>,role:&Value)->Option<(u64,Vec<Token>)>{
 let root=role["actualRoleHead"]["tokenId"].as_u64()?;let ids=role["sourceRoleScopeTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut out=tokens.into_iter().filter(|n|ids.contains(&n.id)).collect::<Vec<_>>();if out.len()>10||out.len()!=ids.len(){return None;}
 if out.iter().any(|n|n.tag.contains("PronType=Neg")||n.tag.contains("PronType=Tot")||n.tag.contains("PronType=Dem")||n.tag.contains("Poss=Yes")||n.pos=="PRON"||matches!(n.role.as_str(),"acl"|"acl:relcl"|"ccomp"|"xcomp"|"advcl"|"conj")){return None;}
 // Articles and case markers are grammatical scope witnesses, not
 // arbitrary omitted words. Their exact tokens remain in the role receipt.
 let function=out.iter().filter(|n|n.role=="case"&&n.pos=="ADP"||n.role=="det"&&n.tag.contains("PronType=Art")).map(|n|n.id).collect::<BTreeSet<_>>();
 if out.iter().any(|n|function.contains(&n.parent)&&!function.contains(&n.id)){return None;}
 out.retain(|n|!function.contains(&n.id));let r=out.iter_mut().find(|n|n.id==root)?;r.role="root".into();if out.is_empty(){return None;}
 Some((root,out))
}
fn feature<'a>(tag:&'a str,key:&str)->Option<&'a str>{tag.split('|').find_map(|p|p.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v))}
fn source_features(a:&Token,b:&Token)->bool{for f in ["Number","NumType","PronType","Poss"]{if let(Some(x),Some(y))=(feature(&a.tag,f),feature(&b.tag,f)){if x!=y{return false;}}}true}
fn token_alignment(a:&Token,b:&Token,am:&control_language_structure::StructureModel,bm:&control_language_structure::StructureModel,bank:&mut control_language_structure::lexical_scope_semantics::Bank,c:&AtomicBool)->Result<Option<Value>,String>{
 if a.role!=b.role||a.pos!=b.pos||!source_features(a,b){return Ok(None);}
 let proof=|kind:&str|json!({"actualOriginalSourceTokenSpan":a.span,"actualOriginalGuardTokenSpan":b.span,"originalSourceText":a.raw,"originalGuardText":b.raw,"originalInternalNominalRole":a.role,"basis":kind,"lexicalReferenceNotWorldIdentity":true});
 if a.raw.eq_ignore_ascii_case(&b.raw)&&(am.language==bm.language||a.pos=="PROPN"||a.pos=="NUM"){return Ok(Some(proof("exact-original-role-token")));}
 let x=bank.nominal_component_evidence(am,&a.raw,&a.pos,c)?;let y=bank.nominal_component_evidence(bm,&b.raw,&b.pos,c)?;
 let xs=x["actualOriginalSemanticConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let ys=y["actualOriginalSemanticConcepts"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if am.language==bm.language&&x["actualOriginalLemmaForms"].as_array().is_some_and(|v|v.len()==1)&&x["actualOriginalLemmaForms"]==y["actualOriginalLemmaForms"]{let mut p=proof("unique-original-learned-lemma");p["actualOriginalLemmaEvidence"]=json!([x,y]);return Ok(Some(p));}
 if x["completeOriginalSourceSenseMapping"]==true&&y["completeOriginalSourceSenseMapping"]==true&&xs.len()==1&&xs==ys{let mut p=proof("unique-original-shared-semantic-concept");p["actualOriginalConceptEvidence"]=json!([x,y]);return Ok(Some(p));}
 Ok(None)
}
fn tree_alignment(ar:u64,aa:&[Token],br:u64,bb:&[Token],am:&control_language_structure::StructureModel,bm:&control_language_structure::StructureModel,bank:&mut control_language_structure::lexical_scope_semantics::Bank,c:&AtomicBool,budget:&mut usize)->Result<Option<Vec<Value>>,String>{
 if *budget==0{return Ok(None);}*budget-=1;let Some(a)=aa.iter().find(|n|n.id==ar)else{return Ok(None);};let Some(b)=bb.iter().find(|n|n.id==br)else{return Ok(None);};let Some(root)=token_alignment(a,b,am,bm,bank,c)?else{return Ok(None);};
 let ac=aa.iter().filter(|n|n.parent==ar&&n.id!=ar).collect::<Vec<_>>();let bc=bb.iter().filter(|n|n.parent==br&&n.id!=br).collect::<Vec<_>>();if ac.len()!=bc.len(){return Ok(None);}
 let mut pairs=vec![];for x in &ac{let mut options=vec![];for y in &bc{if let Some(proof)=tree_alignment(x.id,aa,y.id,bb,am,bm,bank,c,budget)?{options.push((y.id,proof));}}if options.len()!=1{return Ok(None);}pairs.push(options.remove(0));}
 if pairs.iter().map(|(i,_)|*i).collect::<BTreeSet<_>>().len()!=pairs.len(){return Ok(None);}let mut proof=vec![root];for(_,parts)in pairs{proof.extend(parts);}Ok(Some(proof))
}
fn role_alignment(scope:&Value,srole:&Value,guard:&Value,grole:&Value,sm:&control_language_structure::StructureModel,gm:&control_language_structure::StructureModel,bank:&mut control_language_structure::lexical_scope_semantics::Bank,c:&AtomicBool)->Result<Option<Value>,String>{
 let source=scope["originalScopeGraph"]["originalSourceTokens"].as_array().into_iter().flatten().filter_map(source_token).collect::<Vec<_>>();let current=guard["originalContentTokenWitnesses"].as_array().into_iter().flatten().filter_map(guard_token).collect::<Vec<_>>();
 let Some((ar,a))=nominal(source,srole)else{return Ok(None);};let Some((br,b))=nominal(current,grole)else{return Ok(None);};if a.len()!=b.len(){return Ok(None);}
 let mut budget=64;let Some(proof)=tree_alignment(ar,&a,br,&b,sm,gm,bank,c,&mut budget)?else{return Ok(None);};if proof.len()!=a.len(){return Ok(None);}
 Ok(Some(json!({"actualCompleteOriginalNominalRoleAlignment":proof,"originalSourceRole":srole,"originalGuardRole":grole,"sourceInternalNominalTreePreserved":true,"originalSourceIdentityNotWorldIdentity":true})))
}
pub(super) fn assess(s:&Interaction,composition:&Value,question:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 if question["completeOriginalClauseScope"]!=true||question["possibleGuardMeanings"]!=json!(["conditional-trigger"])||question["guardCombination"]!="all"{return Ok(vec![]);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let qlang=question["originalSourceLanguage"].as_str().unwrap_or("en");let Some(gm)=model(qlang,memory)?else{return Ok(vec![]);};
 let mut bank=control_language_structure::lexical_scope_semantics::Bank::new(memory,768);let mut out=vec![];
 let original_rows=match crate::cognition::workspace::meaning_context::canonical_document_scope_rows(s,composition){Ok(Some(rows))=>rows,Ok(None)=>composition["actualAttributedOperatorScopes"].as_array().cloned().unwrap_or_default(),Err(e)if e.starts_with("E_RESOURCE")=>composition["actualAttributedOperatorScopes"].as_array().cloned().unwrap_or_default(),Err(e)=>return Err(e)};
 for row in original_rows.iter().filter(|r|r["exactSourceOperatorScope"]["alternativeScopeAgreement"]==true){
  for scope in row["exactSourceOperatorScope"]["actualLexicalOperatorScopes"].as_array().into_iter().flatten().filter(|r|r["actualLexicalPreconditionDirection"].is_object()){
   // A source requirement with its own separate guard has not yet been
   // established by this nominal state match; retain other source path.
   if scope["originalScopeGraph"]["scopeEdges"].as_array().is_some_and(|v|v.iter().any(|e|e["actualPredictedAttachment"]=="advcl")){continue;}
   let pre=&scope["actualLexicalPreconditionDirection"];let slang=scope["originalSourceLanguage"].as_str().unwrap_or("en");let Some(sm)=model(slang,memory)?else{continue;};
   for guard in question["originalGuardClauses"].as_array().into_iter().flatten().filter(|r|r["unresolvedDeicticReference"]==false){
    let pred=&guard["originalPredicate"];let node=json!({"surface":pred["originalText"],"partOfSpeech":pred["predictedPartOfSpeech"],"byteSpan":pred["originalSpan"],"relation":pred["predictedDependencyRole"]});
    let categories=bank.categories(gm,&node,&["possession","absence"],c)?;let kinds=control_language_structure::lexical_scope_semantics::force_candidates(&categories,&["possession","absence"]);let [kind]=kinds.as_slice()else{continue;};
    let roles=guard["originalRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);let subject=roles.iter().filter(|r|r["actualRoleHead"]["predictedDependencyRole"]=="nsubj").collect::<Vec<_>>();let object=roles.iter().filter(|r|r["actualRoleHead"]["predictedDependencyRole"]=="obj").collect::<Vec<_>>();let([subject],[object])=(subject.as_slice(),object.as_slice())else{continue;};
    let Some(dep)=role_alignment(scope,&pre["actualDependentSubjectRole"],guard,subject,sm,gm,&mut bank,c)?else{continue;};let Some(prereq)=role_alignment(scope,&pre["actualRequiredObjectRole"],guard,object,sm,gm,&mut bank,c)?else{continue;};
    let pred_id=pred["tokenId"].as_u64();let tokens=guard["originalContentTokenWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut predicate_heads=BTreeSet::new();if let Some(root)=pred_id{predicate_heads.insert(root);}predicate_heads.extend(tokens.iter().filter(|n|n["originalParentTokenId"].as_u64()==pred_id&&n["role"]=="aux").filter_map(|n|n["originalTokenId"].as_u64()));
    if tokens.iter().any(|n|n["originalMorphology"].as_str().is_some_and(|t|t.contains("PronType=Neg")||t.contains("PronType=Tot"))){continue;}let negative=tokens.iter().filter(|n|n["originalParentTokenId"].as_u64().is_some_and(|i|predicate_heads.contains(&i))&&matches!(n["role"].as_str(),Some("advmod"|"neg"))).any(|n|n["originalMorphology"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||matches!((qlang,n["surface"].as_str().unwrap_or("")),("en","not"|"n't")|("fr","pas")|("de","nicht")));
    if kind=="absence"&&negative{continue;}
    let absent=kind=="absence"||kind=="possession"&&negative;
    out.push(json!({"originalSourceReceipt":row["originalSourceReceipt"],"actualCanonicalMeaningExpression":row["actualCanonicalMeaningExpression"],"actualCanonicalSourcePinIdentity":row["actualCanonicalSourcePinIdentity"],"actualOriginalLexicalPrecondition":pre,"actualQuestionHypotheticalGuard":guard,"actualDependentRoleAlignment":dep,"actualPrerequisiteRoleAlignment":prereq,"actualGuardStateLexicalEvidence":categories,"actualGuardLocalPolarityNegative":negative,"sourcePrerequisiteHypotheticallyAbsent":absent,"sourcePrerequisiteHypotheticallyPresent":!absent,"sourceRequirementCannotBeSatisfiedUnderThisHypothesis":absent,"sourceRequirementFulfilledOrSufficient":false,"actualOccurrenceEstablished":false,"actualCurrentKnowledgeRevision":s.knowledge.revision,"externalEffectsAuthorized":false}));
    if out.len()>=8{return Ok(out);}
   }
  }
 }
 Ok(out)
}
pub(super) fn realize(assessment:&Value,language:&str)->Vec<String>{
 let mut out=vec![];for row in assessment["actualLexicalPrerequisiteAssessments"].as_array().into_iter().flatten(){
  let Some(guard)=row["actualQuestionHypotheticalGuard"]["exactOriginalContent"].as_str()else{continue;};
  let required=row["actualOriginalLexicalPrecondition"]["actualRequiredObjectRole"]["actualRoleHead"]["originalText"].as_str().unwrap_or("");
  let dependent=row["actualOriginalLexicalPrecondition"]["actualDependentSubjectRole"]["actualRoleHead"]["originalText"].as_str().unwrap_or("");
  let absent=row["sourcePrerequisiteHypotheticallyAbsent"]==true;
  out.push(match(language,absent){
   ("fr",true)=>format!("Dans l’hypothèse « {guard} », la condition nécessaire « {required} » manque pour « {dependent} » ; l’exigence de la source ne peut donc pas être considérée comme satisfaite."),
   ("fr",false)=>format!("Dans l’hypothèse « {guard} », la condition « {required} » de « {dependent} » est posée, mais cela ne suffit pas à établir la réalisation."),
   ("de",true)=>format!("Unter der Annahme „{guard}“ fehlt die notwendige Voraussetzung „{required}“ für „{dependent}“; die Quellenvorgabe kann damit nicht als erfüllt gelten."),
   ("de",false)=>format!("Unter der Annahme „{guard}“ ist die Voraussetzung „{required}“ für „{dependent}“ gesetzt; die Erfüllung folgt daraus noch nicht."),
   (_,true)=>format!("Under the assumption “{guard}”, the necessary prerequisite “{required}” for “{dependent}” is missing, so the source requirement cannot be treated as satisfied."),
   _=>format!("Under the assumption “{guard}”, the source prerequisite “{required}” for “{dependent}” is present, but that alone does not establish fulfillment.")
  });if out.len()>=3{break;}
 }
 out
}
