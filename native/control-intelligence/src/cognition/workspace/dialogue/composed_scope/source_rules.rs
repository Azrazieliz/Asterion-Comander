//! An ordinary owner conditional declaration retains its actual complete
//! source meaning. Executable ground implications are a separate native
//! proof projection; no hypothetical or disjunctive consequence becomes
//! a global factual observation.
use super::*;
const FIELD:&str="sourceComposedConditionalDeclarations";
const SCHEMA:&str="asterion.control.source-composed-conditional-declaration/1";
fn pin(row:&Value)->Result<String,String>{let mut body=row.clone();body.as_object_mut().map(|m|m.remove("digest"));digest("control.source-composed-conditional-original",&body)}
fn original_current(s:&Interaction,row:&Value)->bool{
 if row["schema"]!=SCHEMA||row["digest"].as_str()!=pin(row).ok().as_deref()||row["projectScope"]!=json!(super::super::super::meaning_context::project_identity(s)){return false;}
 let Some(source)=row["originalSource"].as_str().filter(|v|registered_utterance(v))else{return false;};
 let Some(text)=row["actualOriginalSourceText"].as_str()else{return false;};
 if row["actualOriginalSourceTextSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return false;}
 let ordinal=row["actualOriginalSourceOffset"].as_u64().unwrap_or(u64::MAX);
 let history=conversation_graph::entries(s);
 let Some(roots)=row["sourceRoots"].as_array()else{return false;};
 for root in roots{let Some(root)=root.as_str()else{return false;};if !registered_utterance(root){return false;}if root==source||root==s.source{continue;}if !history.iter().any(|e|e["originalSource"]==root)&&!s.knowledge.bases.iter().any(|f|f.sources.iter().any(|v|v==root)){return false;}}
 if source==s.source&&ordinal==s.source_text_origin_offset&&text==s.text{return true;}
 history.iter().any(|entry|entry["originalSource"]==source&&entry["originalText"]==text&&entry["originalUtteranceByteSpan"][0].as_u64()==Some(ordinal))
}
fn records(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|original_current(s,r)).cloned().collect()}
fn reference_roots(value:&Value,out:&mut BTreeSet<String>){match value{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"referenceSources"|"sourceRoots"|"actualOriginalSourceRoots"|"ownerSource"|"utteranceSource"|"supportSources"){for source in v.as_array().into_iter().flatten().filter_map(Value::as_str).chain(v.as_str()){if registered_utterance(source){out.insert(source.into());}}}if v.is_array()||v.is_object(){reference_roots(v,out);}},Value::Array(a)=>for v in a{reference_roots(v,out);},_=>{}}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for row in records(s){out.extend(row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(records(s).into_iter().filter(|r|r["sourceRoots"].as_array().is_some_and(|roots|roots.iter().all(|v|v.as_str().is_some_and(|source|!removed.contains(source))))).collect::<Vec<_>>())}
/// The exact native logical projection excludes original utterance
/// display/occurrence labels only. Every meaning-bearing role, restrictive
/// modifier, polarity and temporal/mood operator remains present.
pub(super) fn normalize(a:&Atom)->Option<Atom>{
 if a.predicate!="source_scoped_predication"{return Some(a.clone());}
 let mut out=a.clone();if out.arguments.len()!=2{return None;}
 let predicate=out.arguments[0].as_object_mut()?;predicate.remove("independentlyQualifiedCanonicalCoreRoleMembers");
 if predicate.get("lemma")?.as_str()?.is_empty(){return None;}
 let frame=out.arguments[1].as_object_mut()?;frame.remove("actualOriginalSourceClauseDisplay");frame.remove("actualSourceEventIdentity");
 let roles=frame.get_mut("roles")?.as_array_mut()?;
 for role in roles.iter_mut(){let v=role["operand"].as_object_mut()?;let mode=v.get("mode")?.as_str()?;
  if !matches!(mode,"named-entity"|"source-resolved-entity"|"source-literal"|"existential-description"){return None;}
  if matches!(mode,"named-entity"|"source-resolved-entity"){v.insert("mode".into(),json!("exact-entity"));}
  v.remove("display");v.remove("actualNominalHeadPartOfSpeech");
 }
 roles.sort_by_key(Value::to_string);out.validate(true).ok()?;Some(out)
}
pub(super) fn normalized_or_original(a:&Atom)->Atom{normalize(a).unwrap_or_else(||a.clone())}
fn consequences(expr:&Expr)->Option<Vec<Atom>>{match expr{
 Expr::Ground{atoms,..}=>Some(atoms.clone()),Expr::All{children,..}=>{let mut all=vec![];for child in children{all.extend(consequences(child)?);}Some(all)},
 Expr::Not{child,..}=>{let a=consequences(child)?;let [a]=a.as_slice()else{return None;};Some(vec![a.opposite()])},_=>None
}}
fn compile(s:&Interaction,expression:&Expr,roots:&BTreeSet<String>,grant:&Value)->Result<Vec<Rule>,String>{
 let Expr::Given{guard,then,..}=expression else{return Ok(vec![]);};let mut work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(branches)=guard_branches(guard,false,&mut work,memory/4)?else{return Ok(vec![]);};let Some(outputs)=consequences(then)else{return Ok(vec![]);};
 let mut rules=vec![];for branch in branches{if branch.is_empty(){continue;}
  let Some(premises)=branch.iter().map(normalize).collect::<Option<Vec<_>>>()else{continue;};
  if premises.iter().any(|a|a.validate(true).is_err()||premises.contains(&a.opposite())){continue;}
  for output in &outputs{let Some(conclusion)=normalize(output)else{continue;};if conclusion.validate(true).is_err(){continue;}
   let id=digest("control.owner-composed-source-conditional-rule",&json!([s.source,s.source_text_origin_offset,expression.semantic_key(),premises,conclusion]))?;
   rules.push(Rule{id,premises:premises.clone(),conclusion,sources:roots.iter().cloned().collect(),epistemic:Epistemic::Trusted});
  }
 }
 rules.sort_by(|a,b|a.id.cmp(&b.id));rules.dedup_by(|a,b|a.id==b.id);Ok(rules)
}
pub(super) fn declare(s:&mut Interaction,expressions:Vec<Expr>,language:String,grant:&Value)->Result<bool,String>{
 // A declaration is only a single invariant complete original source
 // conditional expression. Competing readings remain ordinary ambiguity.
 if !registered_utterance(&s.source)||expressions.len()!=1||!matches!(expressions.first(),Some(Expr::Given{..})){return Ok(false);}
 let expression=&expressions[0];let mut roots=BTreeSet::from([s.source.clone()]);reference_roots(&json!(expression),&mut roots);
 let rules=match compile(s,expression,&roots,grant){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let mut value=json!({"schema":SCHEMA,"originalSource":s.source,"actualOriginalSourceOffset":s.source_text_origin_offset,"actualOriginalSourceText":s.text,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalLanguage":language,"projectScope":super::super::super::meaning_context::project_identity(s),"actualOriginalCompleteConditionalExpression":expression,"actualNativeGroundConditionalProjectionRules":rules,"sourceRoots":roots,"actualSourceAttributedConditionalNotPhysicalCausalLaw":true,"actualNoHypotheticalWorldFactsAsserted":true});
 value["digest"]=json!(pin(&value)?);let mut records=records(s);records.retain(|r|!(r["originalSource"]==s.source&&r["actualOriginalSourceOffset"].as_u64()==Some(s.source_text_origin_offset)));records.insert(0,value.clone());s.discourse[FIELD]=json!(records);
 s.language=language;s.meaning=json!({"act":"source-composed-conditional-declaration","composition":SCHEMA,"actualOriginalScopes":expressions,"actualOriginalSourceConditionalDeclaration":value,"actualCompleteOriginalSourceTokenCoverage":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-conditional-declaration-retained","actualOriginalConditionalDeclaration":value,"actualExecutableSourceScopedRuleCount":rules.len(),"actualConditionalSourceMeaningRetained":true,"worldFactsAsserted":false,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false});
 let text=match(s.language.as_str(),rules.is_empty()){("fr",false)=>"J’ai retenu cette condition et sa conséquence. Je les utiliserai ensemble, sans supposer que la condition est déjà réalisée.",("de",false)=>"Ich habe die Bedingung und ihre Folge festgehalten. Ich setze nicht voraus, dass die Bedingung schon erfüllt ist.",("ja",false)=>"条件とその帰結を関連づけて保持します。条件が既に成立しているとは仮定しません。",(_,false)=>"I've retained that condition and its consequence together; I won't assume the condition has already occurred.",("fr",true)=>"J’ai retenu la condition telle qu’elle est énoncée. Certains éléments restent à préciser avant d’en tirer une conclusion.",("de",true)=>"Ich habe die Bedingung wie angegeben festgehalten. Für eine Schlussfolgerung müssen noch einige Elemente geklärt werden.",("ja",true)=>"述べられた条件を保持しました。結論を導くには、まだ明確にすべき要素があります。",_=>"I've retained the condition as stated. Some elements still need clarification before I can infer a consequence."};
 s.responses.push(json!({"text":text,"basis":"actual-original-source-conditional-relation"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
fn signature(a:&Atom)->(String,usize,bool){(a.predicate.clone(),a.arguments.len(),a.negative)}
pub(super) fn verified(s:&Interaction,grant:&Value)->Result<Vec<Rule>,String>{
 let mut work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut all=BTreeMap::<String,Rule>::new();
 for row in records(s){let expression=decode::<Expr>(&row["actualOriginalCompleteConditionalExpression"],"original retained conditional scope")?;
  // Exact retained record pins and the original source scope are verified.
  // The actual compiled rules are checked against their literal original
  // premises/conclusions before being admitted to an isolated branch.
  let Some(stored)=row["actualNativeGroundConditionalProjectionRules"].as_array()else{continue;};
  let Expr::Given{guard,then,..}=&expression else{continue;};let Some(conclusions)=consequences(then)else{continue;};
  let Some(branches)=guard_branches(guard,false,&mut work,memory/4)?else{continue;};
  let allowed_outputs=conclusions.iter().filter_map(normalize).collect::<Vec<_>>();let allowed_branches=branches.iter().filter_map(|b|b.iter().map(normalize).collect::<Option<Vec<_>>>()).collect::<Vec<_>>();
  let source=row["originalSource"].as_str().unwrap_or("");let ordinal=row["actualOriginalSourceOffset"].as_u64().unwrap_or(0);
  let sources=row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  for value in stored{let rule=decode::<Rule>(value,"actual retained native ground conditional projection")?;
   if rule.epistemic.conditional()||!allowed_outputs.contains(&rule.conclusion)||!allowed_branches.contains(&rule.premises)||rule.sources.iter().cloned().collect::<BTreeSet<_>>()!=sources||rule.id!=digest("control.owner-composed-source-conditional-rule",&json!([source,ordinal,expression.semantic_key(),rule.premises,rule.conclusion]))?{return Err("E_INTEGRITY: retained original conditional rule projection changed".into());}
   all.insert(rule.id.clone(),rule);
  }
 }
 Ok(all.into_values().collect())
}
pub(super) fn select(all:&[Rule],original:&BTreeSet<(String,usize,bool)>)->Vec<Rule>{
 let mut demands=original.clone();let mut selected=BTreeMap::new();
 loop{let mut changed=false;for rule in all{if selected.contains_key(&rule.id)||!demands.contains(&signature(&rule.conclusion))&&!demands.contains(&signature(&rule.conclusion.opposite())){continue;}selected.insert(rule.id.clone(),rule.clone());for a in &rule.premises{demands.insert(signature(a));demands.insert(signature(&a.opposite()));}changed=true;}if !changed{break;}}
 selected.into_values().collect()
}
pub(super) fn relevant_for(s:&Interaction,a:&Atom)->bool{
 if s.discourse[FIELD].as_array().is_none_or(Vec::is_empty){return false;}let records=records(s);if records.is_empty(){return false;}
 let (signatures,_)=super::super::discourse_hypothetical::source_scope(s,std::slice::from_ref(a),&[]);
 records.iter().any(|r|r["actualNativeGroundConditionalProjectionRules"].as_array().into_iter().flatten().any(|rule|decode::<Atom>(&rule["conclusion"],"retained exact source conditional head").ok().is_some_and(|a|signatures.contains(&signature(&a))||signatures.contains(&signature(&a.opposite()))))||!original_core_signatures(r).is_disjoint(&signatures))
}

fn original_atoms(expr:&Expr,negate:bool,out:&mut Vec<Atom>){match expr{
 Expr::Ground{atoms,..}=>out.extend(atoms.iter().map(|a|if negate{a.opposite()}else{a.clone()})),
 Expr::All{children,..}|Expr::Any{children,..}=>for child in children{original_atoms(child,negate,out)},
 Expr::Not{child,..}=>original_atoms(child,!negate,out),_=>{}
}}
pub(super) fn original_guard_atom(s:&Interaction,rule:&Rule,premise:&Atom)->Option<Atom>{
 let record=rule_receipt(s,&rule.id)?;let expression=decode::<Expr>(&record["actualOriginalOwnerConditionalExpression"],"original conditional role guarded source").ok()?;
 let Expr::Given{guard,..}=expression else{return None;};let mut atoms=vec![];original_atoms(&guard,false,&mut atoms);
 let mut matched=atoms.into_iter().filter(|a|normalize(a).as_ref()==Some(premise)).collect::<Vec<_>>();matched.sort_by_key(Atom::key);matched.dedup();if matched.len()==1{matched.pop()}else{None}
}
pub(super) fn rule_receipt(s:&Interaction,id:&str)->Option<Value>{for row in records(s){if let Some(rule)=row["actualNativeGroundConditionalProjectionRules"].as_array().into_iter().flatten().find(|r|r["id"]==id){return Some(json!({"actualOriginalOwnerConditionalRule":rule,"actualOriginalOwnerConditionalExpression":row["actualOriginalCompleteConditionalExpression"],"actualOriginalOwnerConditionalSource":row["originalSource"],"actualOriginalOwnerConditionalSourceSha256":row["actualOriginalSourceTextSha256"],"actualOriginalOwnerConditionalSourceLanguage":row["actualOriginalLanguage"],"actualOriginalOwnerConditionalSourceRoots":row["sourceRoots"],"actualRecordDigest":row["digest"],"actualLogicalImplicationNotPhysicalCausalIdentification":true}));}}None}
pub(super) fn current_pin(s:&Interaction)->Result<String,String>{digest("control.retained-source-conditional-rule-scope",&json!(records(s).iter().map(|r|r["digest"].clone()).collect::<Vec<_>>()))}
/// Scheduling index only: these edges identify prior inquiries whose
/// current proof may change. The actual isolated proof evaluator still
/// independently reconstructs and validates original owner rule scope.
pub(super) fn dependency_edges(s:&Interaction)->Vec<(Atom,Atom)>{let mut out=vec![];for record in records(s){for row in record["actualNativeGroundConditionalProjectionRules"].as_array().into_iter().flatten(){let Ok(rule)=decode::<Rule>(row,"retained conditional scheduling dependencies")else{continue;};if rule.epistemic.conditional(){continue;}for premise in rule.premises{out.push((premise,rule.conclusion.clone()));}}}out}
pub(super) fn available(s:&Interaction)->bool{!records(s).is_empty()}

/// Only exact plain current core roles can inhabit the same meaning as a
/// flat native relation. Never discard an aspect, modal, temporal, nested,
/// descriptive, quantified or arbitrary unknown lexical restriction.
fn flat_core_shape(a:&Atom)->Option<(&Value,Vec<Value>)>{
 if a.predicate!="source_scoped_predication"||a.validate(true).is_err(){return None;}
 let [predicate,frame]=a.arguments.as_slice()else{return None;};let scope=&frame["scope"];
 if scope["actualNegationAttachesToRoot"]!=true||!scope["actualFiniteRootMood"].is_null()||["aspectAlternatives","auxiliaryOperators","mandatorySourceModifiers","mandatoryEmbeddedClauseScopes","particleOperators"].iter().any(|key|scope[*key].as_array().is_none_or(|v|!v.is_empty())){return None;}
 let tense=scope["tenseAlternatives"].as_array()?;if !tense.is_empty()&&tense.iter().any(|v|v!="Pres"){return None;}
 let roles=frame["roles"].as_array()?;if roles.len()!=2{return None;}let mut arguments=vec![];
 for name in ["subject","object"]{let r=roles.iter().find(|r|r["role"]==name)?;let operand=&r["operand"];
  if !matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal"))||!operand["head"].is_null()||operand["constraints"].as_array().is_none_or(|v|!v.is_empty())||!operand["term"].is_string()&&!operand["term"].is_number()&&!operand["term"].is_boolean(){return None;}arguments.push(operand["term"].clone());
 }Some((predicate,arguments))
}
fn flat_candidate_predicates(a:&Atom)->Vec<String>{
 let Some((predicate,_))=flat_core_shape(a)else{return vec![];};let Some(lemma)=predicate["lemma"].as_str().filter(|v|!v.is_empty()&&!v.contains(':'))else{return vec![];};let Some(language)=predicate["language"].as_str()else{return vec![];};
 let mut names=BTreeSet::<String>::new();if language=="en"{names.insert(lemma.into());}else if matches!(language,"fr"|"de"|"ja"){names.insert(format!("{language}:{lemma}"));}
 for member in predicate["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str){if !member.is_empty()&&!member.contains(':'){names.insert(member.into());}}names.into_iter().collect()
}
/// Source-candidate retrieval only. A matching flat signature can justify
/// a proof search, but only actual lexical and role replay can supply its
/// source adapter. This does not equate any source entity or rule.
fn original_core_signatures(row:&Value)->BTreeSet<(String,usize,bool)>{
 let Ok(expression)=decode::<Expr>(&row["actualOriginalCompleteConditionalExpression"],"original retained conditional core scope")else{return BTreeSet::new();};
 let Expr::Given{guard,then,..}=expression else{return BTreeSet::new();};let mut atoms=vec![];original_atoms(&guard,false,&mut atoms);original_atoms(&then,false,&mut atoms);
 atoms.iter().flat_map(|a|flat_candidate_predicates(a).into_iter().flat_map(move|p|[(p.clone(),2,a.negative),(p,2,!a.negative)])).collect()
}
fn lexical_flat_labels(a:&Atom,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,memory:u64,c:&AtomicBool)->Result<Vec<(String,Value)>,String>{
 let Some((predicate,_))=flat_core_shape(a)else{return Ok(vec![]);};let Some(lemma)=predicate["lemma"].as_str().filter(|v|!v.is_empty()&&!v.contains(':'))else{return Ok(vec![]);};
 let Some(language)=predicate["language"].as_str()else{return Ok(vec![]);};let Some(ids)=predicate["originalConceptIds"].as_array()else{return Ok(vec![]);};let [sense]=ids.as_slice()else{return Ok(vec![]);};let Some(sense)=sense.as_str()else{return Ok(vec![]);};
 let english_inventory=|bank:&mut control_language_structure::lexical_knowledge::Bank,word:&str|->Result<Option<Value>,String>{let inv=bank.original_candidates(word,"v",c)?;if inv.len()!=1||!inv.contains_key(sense){return Ok(None);}let Some(frame)=bank.original_verb_role_witness(word,sense,2,c)?else{return Ok(None);};Ok(Some(json!({"actualExactOriginalSenseInventory":inv,"actualOriginalCompleteVerbRoleWitness":frame})))};
 let mut qualified=vec![];
 if language=="en"{if let Some(proof)=english_inventory(english,lemma)?{qualified.push((lemma.to_owned(),proof));}}
 else if matches!(language,"fr"|"de"|"ja"){
  let inv=foreign.source_lemma_evidence(language,lemma,Some("VERB"),c)?;if inv["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(vec![]);}
  let observed=inv["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
  let entries=foreign.english_senses(language,lemma,Some("VERB"),c)?;let senses=entries.iter().filter_map(|r|r["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();
  if observed!=senses||senses.len()!=1||!senses.contains(sense){return Ok(vec![]);}
  qualified.push((format!("{language}:{lemma}"),json!({"actualExactOriginalForeignSenseInventory":inv,"actualOriginalForeignRoleIdentity":entries,"actualOriginalSourceSubjectObjectOrderPreserved":true})));
  // A different source language needs actual paired argument-role
  // evidence, not merely the same bilingual dictionary concept.
  for member in predicate["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str){
   let Some(target)=english_inventory(english,member)?else{continue;};
   let rows=match control_language_structure::parallel_argument_runtime::lookup(language,lemma,member,memory/4){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>return Err(e)};
   let events=rows["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten().filter(|row|{let role=|name:&str|row["roles"].as_array().into_iter().flatten().any(|r|r["sourceRole"]==name&&r["targetRole"]==name&&(r["independentAnchor"].is_object()||r["independentIdentityWitness"].is_object()));role("nsubj")&&role("obj")}).cloned().collect::<Vec<_>>();
   let documents=events.iter().filter_map(|r|r["document"].as_str()).collect::<BTreeSet<_>>();if documents.len()<2{continue;}
   qualified.push((member.into(),json!({"actualOriginalForeignSenseInventory":inv,"actualOriginalForeignConcepts":entries,"actualExactTargetRoleInventory":target,"actualIndependentParallelSourceArgumentRoles":events,"actualSourceDocumentDisjointOrientation":true})));
  }
 }
 Ok(qualified)
}

/// Produce local, provenance-preserving inference edges between a source
/// declaration's exact scoped core and independently established flat
/// representations. The original source rule remains intact. These adapters
/// never enter the factual rule catalog and are selected only by the
/// native backward proof cone.
pub(super) fn verified_with_core_adapters(s:&Interaction,targets:&[Atom],grant:&Value,c:&AtomicBool)->Result<(Vec<Rule>,BTreeMap<String,Value>),String>{
 let mut rules=verified(s,grant)?;let mut proof=BTreeMap::new();if rules.is_empty(){return Ok((rules,proof));}let (mut demanded,_)=super::super::discourse_hypothetical::source_scope(s,targets,&[]);
 // The potential predicate cone is widened before expensive lexical
 // requalification. A declaration whose flat head is demanded can depend
 // on another scoped declaration that in turn needs a different flat
 // core. Structural candidates here are scheduling evidence only.
 let records=records(s);loop{let size=demanded.len();for row in &records{
  let possible=original_core_signatures(row);let stored=row["actualNativeGroundConditionalProjectionRules"].as_array().into_iter().flatten().filter_map(|r|decode::<Rule>(r,"retained source rule dependency").ok()).collect::<Vec<_>>();
  if possible.is_disjoint(&demanded)&&!stored.iter().any(|r|demanded.contains(&signature(&r.conclusion))||demanded.contains(&signature(&r.conclusion.opposite()))){continue;}
  demanded.extend(possible);for r in stored{for a in r.premises.iter().chain(std::iter::once(&r.conclusion)){demanded.insert(signature(a));demanded.insert(signature(&a.opposite()));}}
 }if demanded.len()==size{break;}}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);let mut memo=BTreeMap::<String,Vec<(String,Value)>>::new();let mut extent=0u64;let mut added=BTreeMap::new();
 let owners=records.iter().flat_map(|row|row["actualNativeGroundConditionalProjectionRules"].as_array().into_iter().flatten().filter_map(move|r|r["id"].as_str().map(|id|(id,(row,r))))).collect::<BTreeMap<_,_>>();
 for r in &rules{
  let Some((row,actual))=owners.get(r.id.as_str()).copied()else{continue;};
  let owner=json!({"actualOriginalOwnerConditionalRule":actual,"actualOriginalOwnerConditionalExpression":row["actualOriginalCompleteConditionalExpression"],"actualOriginalOwnerConditionalSource":row["originalSource"],"actualOriginalOwnerConditionalSourceSha256":row["actualOriginalSourceTextSha256"],"actualOriginalOwnerConditionalSourceLanguage":row["actualOriginalLanguage"],"actualOriginalOwnerConditionalSourceRoots":row["sourceRoots"],"actualRecordDigest":row["digest"],"actualLogicalImplicationNotPhysicalCausalIdentification":true});let Ok(expr)=decode::<Expr>(&owner["actualOriginalOwnerConditionalExpression"],"verified source condition original core")else{continue;};let Expr::Given{guard,then,..}=expr else{continue;};let mut guards=vec![];let mut outputs=vec![];original_atoms(&guard,false,&mut guards);original_atoms(&then,false,&mut outputs);
  let related=demanded.contains(&signature(&r.conclusion))||demanded.contains(&signature(&r.conclusion.opposite()))||guards.iter().chain(&outputs).any(|a|flat_candidate_predicates(a).into_iter().any(|name|demanded.contains(&(name.clone(),2,a.negative))||demanded.contains(&(name,2,!a.negative))));if !related&&!demanded.iter().any(|(predicate,_,_)|predicate=="source_scoped_predication"){continue;}
  for(original,is_guard)in guards.into_iter().map(|a|(a,true)).chain(outputs.into_iter().map(|a|(a,false))){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact source core condition adapters".into());}
   let Some(scoped)=normalize(&original)else{continue;};if (is_guard&&!r.premises.contains(&scoped))||(!is_guard&&r.conclusion!=scoped){continue;}
   if flat_candidate_predicates(&original).is_empty(){continue;}
   let Some((predicate,arguments))=flat_core_shape(&original)else{continue;};let key=predicate.to_string();if !memo.contains_key(&key){let labels=lexical_flat_labels(&original,&mut english,&mut foreign,memory,c)?;extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&labels)?.saturating_mul(8));memo.insert(key.clone(),labels);}
   for(name,lexical)in &memo[&key]{
    // Only the immutable lexical/role qualification is reused. Each
    // different owner source operand and its actual polarity are rebound
    // from the exact complete original scoped core.
    let flat=Atom{predicate:name.clone(),arguments:arguments.clone(),negative:original.negative};
    let witness=json!({"actualOriginalScopedCore":original,"actualQualifiedCoreLexicalRoleProof":lexical,"actualPlainCurrentPredicateOnly":true,"actualExactIdentityOperandsAndSourcePolarityPreserved":true,"actualNoModalTenseAspectOrDescriptionRestrictionDiscarded":true});
    let (premise,conclusion)=if is_guard{(&flat,&scoped)}else{(&scoped,&flat)};let id=digest("control.exact-local-source-condition-core-adapter",&json!([r.id,premise,conclusion,witness]))?;
    if added.contains_key(&id){continue;}
    let rule=Rule{id:id.clone(),premises:vec![premise.clone()],conclusion:conclusion.clone(),sources:r.sources.clone(),epistemic:Epistemic::Trusted};
    let receipt=json!({"actualSourceConditionalCoreAdapter":rule,"actualOriginalOwnerConditionalRuleId":r.id,"actualOriginalOwnerConditionalSourceProof":owner,"actualIndependentSourceCoreMeaningProof":witness,"actualSourceScopedPredicatePreserved":scoped,"actualExactFlatPredicate":flat,"actualOrientation":if is_guard{"flat-current-relation-to-exact-guard"}else{"exact-derived-consequence-to-flat-current-relation"},"actualNoWorldFactsAsserted":true});
    extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(8));if extent>memory/3{return Err(format!("E_RESOURCE: native source condition core adapters require {} bytes",extent.saturating_mul(3)));}proof.insert(id.clone(),receipt);added.insert(id,rule);
   }
  }
 }
 rules.extend(added.into_values());Ok((rules,proof))
}

/// Validate a single demanded existing scoped/plain core adapter, rather
/// than regenerating all possible source adapters on terminal publication.
pub(super) fn validate_local_adapter(s:&Interaction,rule:&Rule,receipt:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if receipt["actualSourceConditionalCoreAdapter"]!=json!(rule)||receipt["actualNoWorldFactsAsserted"]!=true||rule.epistemic!=Epistemic::Trusted{return Ok(false);}
 let Some(owner_id)=receipt["actualOriginalOwnerConditionalRuleId"].as_str()else{return Ok(false);};let Some(owner)=rule_receipt(s,owner_id)else{return Ok(false);};if owner!=receipt["actualOriginalOwnerConditionalSourceProof"]{return Ok(false);}let original_rule=decode::<Rule>(&owner["actualOriginalOwnerConditionalRule"],"original retained owner conditional adapter rule")?;
 let expression=decode::<Expr>(&owner["actualOriginalOwnerConditionalExpression"],"original scoped conditional adapter expression")?;let Expr::Given{guard,then,..}=expression else{return Ok(false);};let witness=&receipt["actualIndependentSourceCoreMeaningProof"];let original=decode::<Atom>(&witness["actualOriginalScopedCore"],"exact source adapter scoped role")?;let Some(scoped)=normalize(&original)else{return Ok(false);};let flat=decode::<Atom>(&receipt["actualExactFlatPredicate"],"exact source adapter flat role")?;let Some((_,arguments))=flat_core_shape(&original)else{return Ok(false);};if flat.arguments!=arguments||flat.negative!=original.negative||receipt["actualSourceScopedPredicatePreserved"]!=json!(scoped)||rule.sources!=original_rule.sources{return Ok(false);}
 let mut guards=vec![];let mut outputs=vec![];original_atoms(&guard,false,&mut guards);original_atoms(&then,false,&mut outputs);let (premise,conclusion)=if receipt["actualOrientation"]=="flat-current-relation-to-exact-guard"{if !guards.contains(&original)||!original_rule.premises.contains(&scoped){return Ok(false);}(&flat,&scoped)}else if receipt["actualOrientation"]=="exact-derived-consequence-to-flat-current-relation"{if !outputs.contains(&original)||original_rule.conclusion!=scoped{return Ok(false);}(&scoped,&flat)}else{return Ok(false);};
 if rule.premises!=vec![premise.clone()]||rule.conclusion!=*conclusion||rule.id!=digest("control.exact-local-source-condition-core-adapter",&json!([owner_id,premise,conclusion,witness]))?{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);let lexical=lexical_flat_labels(&original,&mut english,&mut foreign,memory,c)?;
 Ok(witness["actualPlainCurrentPredicateOnly"]==true&&witness["actualExactIdentityOperandsAndSourcePolarityPreserved"]==true&&witness["actualNoModalTenseAspectOrDescriptionRestrictionDiscarded"]==true&&lexical.iter().any(|(name,proof)|name==&flat.predicate&&proof==&witness["actualQualifiedCoreLexicalRoleProof"]))
}
