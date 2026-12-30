//! Apply source-disjoint learned conceptual role/polarity transformations
//! to exact core-predication leaves, retaining the actual structured
//! operands. This is a read-only semantic proof projection: no transformed
//! fact is installed and neither lexical similarity nor answer availability
//! selects the interpretation.
use super::*;
#[derive(Clone,Serialize,Deserialize,Default)]
pub(super) struct Agenda{pub complete:bool,pending:Value,rows:Vec<Value>,#[serde(default)] competing:Vec<Value>,source_receipt:Value}
impl Agenda{pub(super) fn has_candidates(&self)->bool{self.complete&&!self.rows.is_empty()}}
fn core(a:&Atom)->Option<(&Value,[Value;2],&Value)>{
 let(p,roles,scope)=atom_fields(a)?;if roles.len()!=2||scope["actualNegationAttachesToRoot"]!=true||!scope["actualFiniteRootMood"].is_null()||["aspectAlternatives","auxiliaryOperators","mandatorySourceModifiers","mandatoryEmbeddedClauseScopes","particleOperators"].iter().any(|k|scope[*k].as_array().is_none_or(|v|!v.is_empty())){return None;}
 let subject=roles.iter().find(|r|r["role"]=="subject")?.clone();let object=roles.iter().find(|r|r["role"]=="object")?.clone();
 // Keep structured descriptions and their restrictions intact. Universal
 // or non-monotone quantified argument scope is not silently inverted.
 for r in [&subject,&object]{if !matches!(r["operand"]["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal"|"definite-description"|"source-bare-description"|"existential-description"|"query-variable")){return None;}}
 Some((p,[subject,object],scope))
}
fn predicate(p:&Value)->Option<(String,String)>{
 let language=p["language"].as_str()?;let lemma=p["lemma"].as_str()?;if lemma.contains(':')||lemma.is_empty(){return None;}
 let ids=p["originalConceptIds"].as_array()?;if ids.len()!=1{return None;}let concept=ids[0].as_str()?.to_owned();
 let key=if language=="en"{lemma.into()}else if matches!(language,"fr"|"de"|"ja"){format!("{language}:{lemma}")}else{return None;};Some((key,concept))
}
fn requalify(p:&Value,concept:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let language=p["language"].as_str().unwrap_or("");let lemma=p["lemma"].as_str().unwrap_or("");
 if language=="en"{let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let ids=bank.original_candidates(lemma,"v",c)?;if ids.len()!=1||!ids.contains_key(concept){return Ok(None);}let Some(frame)=bank.original_verb_role_witness(lemma,concept,2,c)?else{return Ok(None);};return Ok(Some(json!({"actualCurrentOriginalSenseInventory":ids,"actualOriginalScopeCoreGrammaticalFrame":frame,"actualLexicalSenseNotIndependentThematicRoleMapping":true})));}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let inv=bank.source_lemma_evidence(language,lemma,Some("VERB"),c)?;if inv["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}let rows=bank.english_senses(language,lemma,Some("VERB"),c)?;let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();let source=inv["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 if ids.len()!=1||source!=ids||!ids.contains(concept){return Ok(None);}Ok(Some(json!({"actualCurrentOriginalSenseInventory":inv,"actualOriginalScopeInterlingualConceptReceipts":rows,"actualLexicalSenseNotIndependentThematicRoleMapping":true})))
}
fn vars()->Vec<Value>{vec![json!({"var":"source_role_subject"}),json!({"var":"source_role_object"})]}
pub(super) fn advance(s:&Interaction,q:&Atom,p:&mut Agenda,grant:&Value,c:&AtomicBool)->Result<(u64,Value),String>{
 if p.complete{return Ok((0,Value::Null));}let Some((concept,_,_))=core(q)else{p.complete=true;return Ok((0,Value::Null));};let Some((name,sense))=predicate(concept)else{p.complete=true;return Ok((0,Value::Null));};
 if !super::super::super::role_equivalence_learning::has_scoped_contextual_role_evidence(s,&name,2){p.complete=true;return Ok((0,Value::Null));}
 let maximum=grant["work"].as_u64().unwrap_or(0);if maximum==0{return Ok((0,json!({"kind":"renewable-work-grant","actualScopedRoleCompositionRetained":true})));}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=0u64;
 if p.source_receipt.is_null(){let Some(source)=requalify(concept,&sense,memory,c)?else{p.complete=true;return Ok((1,Value::Null));};p.source_receipt=source;work=1;}
 let mut local=grant.clone();local["work"]=json!(maximum.saturating_sub(work));
 let original=Atom{predicate:name,arguments:vars(),negative:q.negative};
 let outcome=super::super::super::role_equivalence_learning::scoped_readonly_projection_with_sense(s,&original,concept["language"].as_str().unwrap_or(&s.language),sense,&mut p.pending,&local,c)?;work=work.saturating_add(outcome["workThisGrant"].as_u64().unwrap_or(0));
 if outcome["state"]!="complete"{return Ok((work,outcome["blocker"].clone()));}
 p.rows=outcome["actualSourceQualifiedConceptCandidates"].as_array().cloned().unwrap_or_default();p.competing=outcome["candidates"].as_array().into_iter().flatten().map(|r|r["atom"].clone()).collect();p.complete=true;Ok((work,Value::Null))
}
/// Select only an invariant projection for this exact target predicate
/// and concept. Conflicting qualified permutations/polarities of the same
/// source meaning are retained as competing rows and cannot support a
/// current truth conclusion.
pub(super) fn match_fact(q:&Atom,f:&Fact,p:&Agenda)->Option<(Atom,Value)>{
 if !p.complete||p.rows.is_empty(){return None;}let(_,roles,scope)=core(q)?;let(target,_,target_scope)=core(&f.atom)?;let(name,sense)=predicate(target)?;
 // The learned law is an equivalence of complete original clauses. Do not
 // commute a polarity flip with broader tense/aspect/modal scope.
 if scope!=target_scope{return None;}
 let mut proposals=BTreeMap::<String,(Atom,Vec<Value>)>::new();let variables=vars();
 for row in &p.rows{if row["actualTargetQualifiedConcept"].as_str()!=Some(sense.as_str())||row["actualAllRoleAndPolarityTransitionsSourcePaired"]!=true{continue;}let a=decode::<Atom>(&row["atom"],"learned semantic role projection").ok()?;if a.predicate!=name||a.arguments.len()!=2{continue;}if p.competing.iter().filter_map(|row|decode::<Atom>(row,"retained competing learned lexical proposition").ok()).any(|other|other.predicate==name&&other!=a){continue;}
  if (q.negative||a.negative||a.negative!=q.negative)&&roles.iter().any(|r|matches!(r["operand"]["mode"].as_str(),Some("existential-description"|"source-bare-description"))){continue;}
  let mut transformed=q.clone();transformed.negative=a.negative;transformed.arguments[0]=target.clone();
  let projected= a.arguments.iter().enumerate().map(|(i,value)|{let original=variables.iter().position(|v|v==value)?;let mut r=roles[original].clone();r["role"]=json!(if i==0{"subject"}else{"object"});Some(r)}).collect::<Option<Vec<_>>>()?;
  if projected[0]["operand"]==projected[1]["operand"]&&roles[0]["operand"]!=roles[1]["operand"]{continue;}let mut projected=projected;projected.sort_by_key(Value::to_string);transformed.arguments[1]["roles"]=json!(projected);
  if transformed.validate(false).is_err(){continue;}let key=transformed.key();proposals.entry(key).or_insert_with(||(transformed,vec![])).1.push(row.clone());}
 if proposals.len()!=1{return None;}let(_, (projection,evidence))=proposals.into_iter().next()?;
 let roots=evidence.iter().flat_map(|row|row["mappingPath"].as_array().into_iter().flatten()).flat_map(|row|["fitSources","heldoutSources"].into_iter().flat_map(|key|row[key].as_array().into_iter().flatten().filter_map(Value::as_str))).map(str::to_owned).collect::<BTreeSet<_>>();
 Some((projection.clone(),json!({"actualLearnedSemanticSourceRoots":roots,"sourceRoots":roots,"actualCurrentOriginalCanonicalPredicate":q.arguments[0],"actualLearnedProjectedScopeAtom":projection,"actualOriginalCompleteLearnedConceptRoleProofs":evidence,"actualCurrentOriginalSourceConceptReplay":p.source_receipt,"actualOriginalTargetSourceFactId":f.id,"actualTargetOriginalCanonicalPredicate":target,"actualAllStructuredRoleOperandsPreserved":true,"actualOriginalScopeExact":true,"actualNoNewWorldFactInstalled":true,"externalEffectsAuthorized":false})))
}
