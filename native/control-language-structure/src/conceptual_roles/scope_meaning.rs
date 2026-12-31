//! Source-grounded pragmatic demand and inter-clause meaning. The exact
//! original grammatical operator occurrence, argument role, attachment,
//! conceptual source alternatives and qualifier composition travel together.
//! No operator lookup selects an answer, establishes private owner intent,
//! asserts causal/temporal truth, or authorizes an external action.
use super::*;

fn rid(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn norm(text:&str)->String{text.replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
// These are language-independent semantic operator primitives. Their
// original English aliases are only lexical anchors for independently
// sourced concept/parallel evidence; ordinary foreign lexical labels are
// never classified by a per-language intent dictionary.
fn anchor(value:&str,domain:&str)->BTreeSet<String>{
 let value=norm(value);let rows:&[&str]=match (domain,value.as_str()){
  ("relation","if"|"provided that"|"on condition that"|"conditional"|"condition")=>&["conditional-trigger"],
  ("relation","unless"|"except if"|"exception")=>&["exception-condition"],
  ("relation","when"|"whenever")=>&["temporal-association","conditional-trigger"],
  ("relation","before"|"prior to")=>&["main-before-subordinate"],
  ("relation","after"|"following")=>&["subordinate-before-main"],
  ("relation","because"|"for the reason that"|"reason"|"explanation"|"cause")=>&["subordinate-reported-explanation"],
  ("relation","since"|"as")=>&["subordinate-reported-explanation","temporal-association"],
  ("relation","while"|"simultaneously")=>&["temporal-overlap"],
  ("relation","although"|"though"|"despite")=>&["reported-contrast"],
  ("relation","in order to"|"so as to"|"so that"|"purpose"|"intention"|"intent"|"aim"|"objective")=>&["subordinate-intended-purpose"],
  ("relation","therefore"|"thus"|"result"|"consequence")=>&["reported-result-or-consequence"],
  ("relation","until"|"till")=>&["temporal-end-boundary"],
  ("relation","from"|"since then")=>&["temporal-start-boundary"],
  ("relation","by"|"no later than")=>&["possible-temporal-upper-bound"],
  ("demand","why"|"what for"|"reason"|"explanation")=>&["demand-reported-explanation","demand-intended-purpose"],
  ("demand","purpose"|"intention"|"aim"|"objective")=>&["demand-intended-purpose"],
  ("demand","when"|"time"|"date"|"occasion")=>&["demand-temporal-relation"],
  ("demand","duration"|"how long")=>&["demand-duration"],
  ("demand","frequency"|"how often")=>&["demand-frequency"],
  ("demand","where"|"whereabouts"|"place"|"location")=>&["demand-spatial-relation"],
  ("demand","how"|"in what way"|"manner"|"method"|"means"|"procedure")=>&["demand-method-or-manner"],
  ("demand","how many"|"how much"|"quantity"|"amount"|"number")=>&["demand-quantity"],
  ("demand","who"|"whom"|"whose"|"person")=>&["demand-participant-identity"],
  ("demand","what"|"which")=>&["demand-original-role-value"],
  ("demand","ability"|"capability"|"capacity")=>&["demand-capability"],
  ("demand","permission"|"authorization"|"authority")=>&["demand-authority-or-permitted-scope"],
  ("qualifier","only"|"solely"|"exclusively"|"alone")=>&["exclusive-restriction"],
  ("qualifier","not"|"never"|"negation")=>&["negative-operator"],
  ("qualifier","even"|"still"|"despite")=>&["concessive-or-emphatic-qualification"],
  ("modal","can"|"could"|"able"|"ability"|"capable"|"capability"|"possible"|"capacity")=>&["possible-capacity-or-possibility"],
  ("modal","may"|"permission"|"permitted"|"allowed")=>&["possible-permission-or-possibility"],
  ("modal","must"|"necessary"|"obligation"|"required")=>&["possible-necessity-or-obligation"],
  ("modal","want"|"wish"|"desire"|"intend"|"aim"|"seek")=>&["possible-volitional-purpose"],
  ("temporal-content","time"|"date"|"day"|"hour"|"period"|"duration"|"tomorrow"|"yesterday"|"today"|"now"|"deadline")=>&["temporal-value-concept"],_=>&[]};
 rows.iter().map(|v|(*v).to_owned()).collect()
}
#[derive(Default)]
struct Reading{families:BTreeSet<String>,witnesses:Vec<Value>,unresolved:Vec<Value>}
impl Reading{
 fn add(&mut self,values:BTreeSet<String>,evidence:Value){if values.is_empty(){self.unresolved.push(evidence);}else{self.families.extend(values.clone());self.witnesses.push(json!({"candidateSemanticOperatorFamilies":values,"actualOriginalLexicalOrStructuralWitness":evidence}));}}
 fn unique(&self)->Option<&str>{if self.unresolved.is_empty()&&self.families.len()==1{self.families.first().map(String::as_str)}else{None}}
 fn value(&self)->Value{json!({"candidateSemanticOperatorFamilies":self.families,"actualSourceOperatorWitnesses":self.witnesses,"actualUnresolvedOperatorSenseAlternatives":self.unresolved,"actualCompleteSourceOperatorMeaningNotEstablished":true})}
}
fn lexical_operator(model:&StructureModel,node:&Value,phrase:Option<&str>,domain:&str,bank:&mut Lexicon,c:&AtomicBool)->Result<Reading>{
 let raw=node["surface"].as_str().unwrap_or("");let part=pos(node);let mut result=Reading::default();let mut forms=BTreeSet::<String>::from([norm(raw)]);
 if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw).into_iter().map(|v|norm(&v)));}if let Some(phrase)=phrase{forms.insert(norm(phrase));}
 for form in forms.iter().filter(|v|!v.is_empty()){
  cancelled(c)?;
  if model.language=="en"{let kinds=anchor(form,domain);if !kinds.is_empty(){result.add(kinds,json!({"actualOriginalCanonicalOperatorAnchor":form,"actualSourceOperatorTokenId":rid(node),"actualOriginalGrammaticalAttachment":node["relation"],"sourceLanguageAlreadyCanonicalAnchor":true}));}}
  let lexical_parts=match part{"VERB"|"AUX"=>vec!["v"],"NOUN"|"PROPN"=>vec!["n"],"ADJ"=>vec!["a"],"ADV"=>vec!["r"],"SCONJ"|"ADP"|"PART"=>vec!["r"],_=>vec![]};
  for lexical_pos in lexical_parts{for row in bank.concepts_with_mode(&model.language,form,lexical_pos,form.contains(' '),c)?{
    let mut families=BTreeSet::new();for member in row["actualOriginalEnglishConceptMembers"].as_array().into_iter().flatten().filter_map(Value::as_str){families.extend(anchor(member,domain));}
    result.add(families,json!({"actualOriginalOperatorLexicalSense":row,"actualExactSourceTokenId":rid(node),"sourceLexicalConceptNotGrammaticalMeaningEstablished":true}));
  }}
  if model.language!="en"&&!form.contains(' '){
   // Only the independently reviewed original-document-disjoint direct
   // parallel evidence is a proposal for a previously unfamiliar operator.
   // The actual source marker role and full clause graph are still required.
   let parallel=match crate::parallel_lexical_bank::lookup(&model.language,"en",form,None){Ok(v)=>v,Err(e)if e.starts_with("E_SOURCE")||e.starts_with("E_LANGUAGE")||e.starts_with("E_RESOURCE")=>{result.unresolved.push(json!({"actualSourceOperatorForm":form,"reason":e}));continue;},Err(e)=>return Err(e)};
   for row in parallel["candidates"].as_array().into_iter().flatten(){let Some(target)=row["targetLemma"].as_str()else{continue;};let Some([path])=row["sourceAlignmentPath"].as_array().map(Vec::as_slice)else{continue;};if path["originalDocumentDisjoint"]!=true||path["heldoutSupport"].as_u64().unwrap_or(0)==0{continue;}
    let source_pos=row["sourcePartOfSpeech"].as_str().unwrap_or("");let role_compatible=source_pos==part||matches!(source_pos,"SCONJ"|"ADV"|"ADP"|"PART")&&matches!(part,"SCONJ"|"ADV"|"ADP"|"PART");
    let kinds=if role_compatible{anchor(target,domain)}else{BTreeSet::new()};result.add(kinds,json!({"actualOriginalParallelOperatorReading":row,"actualOriginalFunctionRoleCompatible":role_compatible,"actualCurrentOriginalSourceOperatorTokenId":rid(node),"originalParallelMeaningNotAllSensesIdentity":true}));
   }
  }
 }
 if result.families.is_empty()&&result.unresolved.is_empty(){result.unresolved.push(json!({"actualOriginalOperatorFormDomain":forms,"actualOriginalFunctionToken":node,"reason":"source operator concept remains unestablished"}));}
 Ok(result)
}
fn source_node<'a>(nodes:&BTreeMap<u64,&'a Value>,id:Option<u64>)->Option<&'a Value>{nodes.get(&id?).copied()}
fn marker_phrase(nodes:&BTreeMap<u64,&Value>,root:u64,text:&str,offset:u64)->Value{
 let mut ids=BTreeSet::new();let mut pending=vec![root];while let Some(i)=pending.pop(){if !ids.insert(i){continue;}pending.extend(nodes.iter().filter(|(_,r)|r["head"].as_u64()==Some(i)&&matches!(rel(r),"fixed"|"compound"|"advmod"|"mark"|"case"|"neg")).map(|(i,_)|*i));}
 let mut spans=ids.iter().filter_map(|i|nodes.get(i).and_then(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize,*i)))).collect::<Vec<_>>();spans.sort();
 let contiguous=spans.windows(2).all(|p|p[0].1<=p[1].0&&text.get(p[0].1..p[1].0).is_some_and(|v|v.chars().all(char::is_whitespace)));
 let phrase=if contiguous{spans.first().zip(spans.last()).and_then(|(a,b)|text.get(a.0..b.1))}else{None};
 json!({"actualMarkerRootTokenId":root,"actualOriginalMarkerTokenIds":ids,"actualOriginalMarkerComponentSpans":spans.iter().map(|(a,b,i)|json!({"tokenId":i,"originalSpan":[*a as u64+offset,*b as u64+offset],"originalText":text.get(*a..*b),"actualParent":nodes[i]["head"],"actualGrammaticalRole":nodes[i]["relation"]})).collect::<Vec<_>>(),"actualExactContiguousMarkerPhrase":phrase,"actualDiscontinuousMarkerScopeRetained":!contiguous})
}
fn relation_scope(kind:&str,parent:u64,child:u64)->Value{match kind{
 "conditional-trigger"=>json!({"kind":kind,"conditionClause":child,"qualifiedOutcomeClause":parent,"actualGuardIsNotActionAuthority":true}),
 "necessary-condition"=>json!({"kind":kind,"necessaryClause":child,"dependentClause":parent,"sufficiencyNotEstablished":true}),
 "exception-condition"=>json!({"kind":kind,"exceptionClause":child,"qualifiedOutcomeClause":parent,"oppositeWorldTruthNotEstablished":true}),
 "subordinate-intended-purpose"=>json!({"kind":kind,"actionOrMatrixClause":parent,"intendedResultClause":child,"purposeIsNotObservedOutcome":true}),
 "subordinate-reported-explanation"=>json!({"kind":kind,"reportedReasonClause":child,"explainedClause":parent,"physicalCausalIdentificationNotEstablished":true}),
 "main-before-subordinate"=>json!({"kind":kind,"earlierClause":parent,"laterClause":child,"clockTimeNotEstablished":true}),
 "subordinate-before-main"=>json!({"kind":kind,"earlierClause":child,"laterClause":parent,"clockTimeNotEstablished":true}),
 _=>json!({"kind":kind,"matrixClause":parent,"subordinateClause":child,"actualOriginalSemanticQualificationNotWorldFact":true})}}
fn marker_reading(model:&StructureModel,nodes:&BTreeMap<u64,&Value>,marker:&Value,text:&str,offset:u64,bank:&mut Lexicon,c:&AtomicBool)->Result<Value>{
 let Some(root)=marker["originalMarker"]["tokenId"].as_u64()else{return Ok(Value::Null);};let Some(node)=nodes.get(&root).copied()else{return Ok(Value::Null);};if rel(node)!="mark"{return Ok(Value::Null);}
 let expression=marker_phrase(nodes,root,text,offset);let mut reading=lexical_operator(model,node,expression["actualExactContiguousMarkerPhrase"].as_str(),"relation",bank,c)?;
 for v in marker["candidateOperatorMeanings"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|*v!="unclassified-subordinate-scope"){reading.add(BTreeSet::from([v.to_owned()]),json!({"actualOriginalIndependentlyObservedGrammarOperatorCandidate":v,"actualOriginalMarker":marker["originalMarker"]}));}
 let mut qualifiers=vec![];let mut exclusive=false;let mut negative=false;let mut unresolved=false;
 for i in expression["actualOriginalMarkerTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter(|i|*i!=root){let Some(child)=nodes.get(&i).copied()else{continue;};
  // Fixed connective components take their meaning jointly in the original
  // phrase. Independent modifier/operator tokens preserve their attachment
  // and may modify the relationship instead of negating either proposition.
  if matches!(rel(child),"fixed"|"compound"|"mark"|"case"){continue;}
  let q=lexical_operator(model,child,None,"qualifier",bank,c)?;let attached=child["head"].as_u64()==Some(root);let prior=child["byteSpan"][1].as_u64().zip(node["byteSpan"][0].as_u64()).is_some_and(|(b,a)|b<=a);
  if attached&&prior&&q.unique()==Some("exclusive-restriction"){exclusive=true;}else if attached&&(rel(child)=="neg"||tag(child).contains("Polarity=Neg")||q.unique()==Some("negative-operator")){negative=true;}else{unresolved=true;}
  qualifiers.push(json!({"actualOriginalQualifierToken":child,"actualQualifierMeaning":q.value(),"actualExactMarkerAttachment":attached,"qualifierNotClauseTruth":true}));
 }
 let direct_known=marker["candidateOperatorMeanings"].as_array().is_some_and(|v|v.iter().any(|k|k!="unclassified-subordinate-scope"&&k!="coordination-scope-unresolved"));let mut composed=reading.families.clone();if !direct_known&&(!reading.unresolved.is_empty()||composed.is_empty()){composed.insert("unclassified-subordinate-scope".into());}if exclusive&&!negative&&!unresolved&&composed.iter().all(|v|matches!(v.as_str(),"conditional-trigger"|"necessary-condition"))&&!composed.is_empty(){composed=BTreeSet::from(["necessary-condition".into()]);}
 Ok(json!({"actualOriginalMarkerExpression":expression,"actualUncomposedOperatorMeaning":reading.value(),"actualOriginalModifierScopes":qualifiers,"actualComposedOperatorFamilies":composed,"actualQualifiedExclusiveMarkerScope":exclusive,"actualNegatedRelationshipNotClauseTruth":negative,"actualUnresolvedMarkerModifierScope":unresolved,"actualNoAutomaticReverseImplication":true,"actualMeaningNotSelectedByAnswerOutcome":true}))
}
/// Derive owner-directed outcome hypotheses from the actual source
/// proposition and participant control, rather than treating an addressed
/// participant, a wish, or a lexical operation as a command by itself.
/// First-person source volition with a uniquely addressed complement
/// controller is productive across lexical concepts and languages.
fn controlled_outcomes(model:&StructureModel,graph:&Value,nodes:&BTreeMap<u64,&Value>,scope:&Value,bank:&mut Lexicon,c:&AtomicBool)->Result<Vec<Value>>{
 let mut out=vec![];
 let clauses=scope["clauses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let exact=|id:u64|scope["originalSourceTokens"].as_array().into_iter().flatten().find(|r|r["tokenId"].as_u64()==Some(id)).cloned().unwrap_or(Value::Null);
 let role_person=|node:&Value,person:&str|pos(node)=="PRON"&&tag(node).contains(person);
 for edge in scope["scopeEdges"].as_array().into_iter().flatten(){
   cancelled(c)?;
   if !matches!(edge["actualPredictedAttachment"].as_str(),Some("xcomp"|"ccomp")){continue;}
   let(Some(parent),Some(child))=(edge["parentClauseTokenId"].as_u64(),edge["childClauseTokenId"].as_u64())else{continue;};
   let(Some(matrix),Some(target))=(nodes.get(&parent).copied(),nodes.get(&child).copied())else{continue;};
   if matrix["head"]!=0||pos(matrix)!="VERB"||pos(target)!="VERB"||tag(matrix).contains("Mood=Cnd")||tag(matrix).contains("Tense=Past"){continue;}
   let Some(frame)=clauses.iter().find(|v|v["clauseTokenId"].as_u64()==Some(child))else{continue;};
   let matrix_roles=nodes.values().copied().filter(|n|n["head"].as_u64()==Some(parent)).collect::<Vec<_>>();
   let subjects=matrix_roles.iter().copied().filter(|n|matches!(rel(n),"nsubj"|"csubj")).collect::<Vec<_>>();
   let [requester]=subjects.as_slice()else{continue;};
   if !role_person(requester,"Person=1"){continue;}
   // Reported/conditional/negative or interrogative intentions remain
   // propositions rather than admitted new requested operations.
   let nonpositive=|n:&Value|tag(n).contains("Polarity=Neg")||tag(n).contains("Mood=Cnd")||rel(n)=="neg";
   if nonpositive(matrix)||matrix_roles.iter().any(|n|nonpositive(n))||
      graph["frames"].as_array().into_iter().flatten().any(|f| f["head"].as_u64()==Some(parent)&&f["questionPunctuation"]==true)||
      graph["root"].as_u64()==Some(parent)&&graph["questionPunctuation"]==true{continue;}
   let target_roles=nodes.values().copied().filter(|n|n["head"].as_u64()==Some(child)).collect::<Vec<_>>();
   let target_subjects=target_roles.iter().copied().filter(|n|matches!(rel(n),"nsubj"|"csubj")).collect::<Vec<_>>();
   let explicit=if let [subject]=target_subjects.as_slice(){role_person(subject,"Person=2").then_some(*subject)}else{None};
   let implicit=if target_subjects.is_empty()&&edge["actualPredictedAttachment"]=="xcomp"{
     let objects=matrix_roles.iter().copied().filter(|n|matches!(rel(n),"obj"|"iobj")).collect::<Vec<_>>();
     if let [controller]=objects.as_slice(){if role_person(controller,"Person=2")&&frame["possibleImplicitControllerSourceRoles"].as_array().into_iter().flatten().any(|v|v["tokenId"].as_u64()==rid(controller)){Some(*controller)}else{None}}else{None}
   }else{None};
   let Some(controller)=explicit.or(implicit)else{continue;};
   if nonpositive(target)||target_roles.iter().any(|n|nonpositive(n)){continue;}
   let meaning=lexical_operator(model,matrix,None,"modal",bank,c)?;
   if !meaning.families.contains("possible-volitional-purpose")||meaning.families.iter().any(|v|v!="possible-volitional-purpose"){continue;}
   let(Some(requester_id),Some(controller_id))=(rid(requester),rid(controller))else{continue;};
   let evidence=[exact(parent),exact(child),exact(requester_id),exact(controller_id)];
   if evidence.iter().any(Value::is_null){continue;}
   out.push(json!({"actualOriginalOwnerVolitionalClauseTokenId":parent,"actualOriginalAddressedOutcomeClauseTokenId":child,
      "actualOriginalVolitionalPredicate":evidence[0],"actualOriginalOutcomePredicate":evidence[1],
      "actualOriginalRequesterRole":evidence[2],"actualOriginalAddressedControllerRole":evidence[3],
      "actualOriginalVolitionalConceptAlternatives":meaning.value(),"actualOriginalComplementScope":edge,
      "actualAddressedControllerIsExplicit":explicit.is_some(),"actualDirectFirstPersonVolitionalOutcomeCandidate":true,
      "actualExpressedDesireMayStillBeNonDirective":true,"actualOriginalOutcomeNotYetFulfilled":true,"externalEffectsAuthorized":false}));
 }
 Ok(out)
}
fn role_demand(node:&Value)->Option<&'static str>{match rel(node){"nsubj"|"csubj"|"obj"|"iobj"=>Some("demand-original-role-value"),"det"|"amod"=>Some("demand-nominal-restriction-or-choice"),"nummod"=>Some("demand-quantity"),"obl" if node["relation"]=="obl:tmod"=>Some("demand-temporal-relation"),"obl" if node["relation"]=="obl:loc"=>Some("demand-spatial-relation"),"obl"=>Some("demand-original-oblique-role-value"),_=>None}}
pub(super) fn enrich(model:&StructureModel,graph:&Value,text:&str,offset:u64,scope:&mut Value,bank:&mut Lexicon,c:&AtomicBool)->Result<()>{
 let nodes=graph["tokens"].as_array().ok_or("E_SCOPE: original pragmatic intent tokens")?.iter().filter_map(|n|Some((rid(n)?,n))).collect::<BTreeMap<_,_>>();let source=hash(text.as_bytes());
 let mut edges=Vec::<Value>::new();let mut marker_records=BTreeMap::<u64,Value>::new();
 if let Some(rows)=scope["scopeEdges"].as_array_mut(){for edge in rows{cancelled(c)?;let(Some(parent),Some(child))=(edge["parentClauseTokenId"].as_u64(),edge["childClauseTokenId"].as_u64())else{continue;};let mut meanings=BTreeSet::<String>::new();let mut readings=vec![];
  if let Some(markers)=edge["originalOperatorMarkers"].as_array_mut(){for marker in markers{let reading=marker_reading(model,&nodes,marker,text,offset,bank,c)?;if reading.is_null(){continue;}
   for family in reading["actualComposedOperatorFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str){meanings.insert(family.into());}
   marker["actualOriginalUncomposedMarkerAlternatives"]=marker["candidateOperatorMeanings"].clone();marker["actualCompositionalSourceOperatorReading"]=reading.clone();
   // Existing consumers that know exact one-to-one marker scope remain
   // conservative when the new original evidence introduces ambiguity.
   if reading["actualNegatedRelationshipNotClauseTruth"]!=true&&reading["actualUnresolvedMarkerModifierScope"]!=true&&reading["actualComposedOperatorFamilies"].as_array().is_some_and(|v|!v.is_empty()){
    marker["candidateOperatorMeanings"]=reading["actualComposedOperatorFamilies"].clone();
   }
   if let Some(id)=marker["originalMarker"]["tokenId"].as_u64(){marker_records.insert(id,json!({"reading":reading,"candidates":marker["candidateOperatorMeanings"],"uncomposed":marker["actualOriginalUncomposedMarkerAlternatives"]}));}
   readings.push(reading);
  }}
  if meanings.is_empty()&&edge["actualPredictedAttachment"].as_str().is_some_and(|v|v.starts_with("advcl")){
   if let Some(n)=nodes.get(&child){if tag(n).contains("VerbForm=Inf")&&!nodes.values().any(|q|q["head"].as_u64()==Some(child)&&matches!(rel(q),"nsubj"|"csubj")){
    meanings.insert("possible-purpose-or-result-adjunct".into());readings.push(json!({"actualOriginalInfinitivalAdjunct":n,"actualMatrixClauseTokenId":parent,"possiblePurposeOrResultNotSelected":true,"noImplicitControllerIdentityAssumed":true}));
   }}
  }
  let exclusive_temporal=meanings.len()==1&&meanings.iter().all(|k|matches!(k.as_str(),"main-before-subordinate"|"subordinate-before-main"))&&readings.iter().any(|r|r["actualQualifiedExclusiveMarkerScope"]==true&&r["actualNegatedRelationshipNotClauseTruth"]==false&&r["actualUnresolvedMarkerModifierScope"]==false);
  let proposals=meanings.iter().map(|k|{let mut result=relation_scope(k,parent,child);if exclusive_temporal{result["actualNecessaryTemporalPrecedence"]=json!(true);result["actualPrerequisiteClause"]=result["earlierClause"].clone();result["actualDependentClause"]=result["laterClause"].clone();result["actualSufficiencyNotEstablished"]=json!(true);result["actualOccurrenceNotEstablished"]=json!(true);}result}).collect::<Vec<_>>();edge["actualCompositionalRelationScopeAlternatives"]=json!(proposals);edges.push(json!({"actualParentClauseTokenId":parent,"actualChildClauseTokenId":child,"actualOriginalAttachmentPath":edge["attachmentPathTokenIds"],"actualCompositionalRelationScopeAlternatives":proposals,"actualOriginalOperatorMeaningWitnesses":readings,"actualAllCompetingInterpretationsRetained":true}));
 }}
 // The clauses and inter-clause edges describe the same original marker
 // occurrence. Keep their source-qualified annotations synchronized.
 if let Some(clauses)=scope["clauses"].as_array_mut(){for clause in clauses{if let Some(markers)=clause["originalClauseMarkers"].as_array_mut(){for marker in markers{if let Some(row)=marker["originalMarker"]["tokenId"].as_u64().and_then(|i|marker_records.get(&i)){marker["actualCompositionalSourceOperatorReading"]=row["reading"].clone();marker["actualOriginalUncomposedMarkerAlternatives"]=row["uncomposed"].clone();marker["candidateOperatorMeanings"]=row["candidates"].clone();}}}}}
 let mut demands=vec![];let mut typed_modals=BTreeMap::<u64,Vec<Value>>::new();let mut wh_clauses=BTreeSet::<u64>::new();
 for witness in scope["operatorWitnesses"].as_array().into_iter().flatten(){cancelled(c)?;let families=witness["candidateOperatorFamilies"].as_array().map(Vec::as_slice).unwrap_or(&[]);let clause=witness["nearestClauseTokenId"].as_u64();let Some(node)=witness["originalOperator"]["tokenId"].as_u64().and_then(|i|nodes.get(&i).copied())else{continue;};
  if families.iter().any(|v|v=="modal-or-auxiliary"){
   let reading=lexical_operator(model,node,None,"modal",bank,c)?;if let Some(id)=clause{if !reading.families.is_empty(){typed_modals.entry(id).or_default().push(json!({"actualOriginalModalToken":witness["originalOperator"],"actualModalMeaningAlternatives":reading.value(),"actualModalForceNotExecutionAuthority":true}));}}
  }
 }
 for witness in scope["operatorWitnesses"].as_array().into_iter().flatten(){cancelled(c)?;if !witness["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|x|x=="interrogative")){continue;}
  let clause=witness["nearestClauseTokenId"].as_u64();let Some(node)=witness["originalOperator"]["tokenId"].as_u64().and_then(|i|nodes.get(&i).copied())else{continue;};if let Some(id)=clause{wh_clauses.insert(id);}
  let mut reading=lexical_operator(model,node,None,"demand",bank,c)?;
  if let Some(family)=role_demand(node){reading.add(BTreeSet::from([family.into()]),json!({"actualIndependentSourceInterrogativeDependencyRole":node["relation"],"actualOriginalClauseAttachment":witness["attachmentPathTokenIds"]}));}
  // Degree/quantity is a separate demand from method. A numerical
  // restriction must bear its own actual source attachment.
  if let Some(parent)=source_node(&nodes,node["head"].as_u64()){if pos(parent)=="NUM"||tag(parent).contains("NumType=")||rel(node)=="nummod"{reading.add(BTreeSet::from(["demand-quantity".into()]),json!({"actualOriginalInterrogativeQuantityHost":parent,"sourceAttachmentNotNumericAnswer":true}));}}
  let modals=clause.and_then(|id|typed_modals.get(&id)).cloned().unwrap_or_default();
  let modal_capability=modals.iter().any(|m|m["actualModalMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|x|x=="possible-capacity-or-possibility")));
  if modal_capability{reading.add(BTreeSet::from(["demand-capability-or-method-scope".into()]),json!({"actualOriginalSameClauseModalScope":modals,"actualCapacityNotPermissionOrExecutionEstablished":true}));}
  demands.push(json!({"actualOriginalDemandOccurrence":witness["originalOperator"],"actualOriginalDemandAttachmentPath":witness["attachmentPathTokenIds"],"actualNearestOriginalClauseTokenId":clause,"actualOriginalDemandRole":node["relation"],"actualDemandMeaningAlternatives":reading.value(),"actualOriginalSameClauseModalForceAlternatives":modals,"actualPriorObjectiveReferenceMayBeRequired":clause.is_none(),"actualDoesNotReclassifyOtherOriginalObligations":true,"actualDemandAnswerNotEstablished":true}));
 }
 // The acquired parser can miss an interrogative morphological tag.
 // Recover a separate possible demand only when the exact original
 // question clause and grammatical role are present AND the source
 // lexical/parallel operator reading gives an actual demand family.
 let known_tokens=demands.iter().filter_map(|r|r["actualOriginalDemandOccurrence"]["tokenId"].as_u64()).collect::<BTreeSet<_>>();
 for clause in scope["clauses"].as_array().into_iter().flatten(){
  let Some(root)=clause["clauseTokenId"].as_u64()else{continue;};let question=graph["frames"].as_array().into_iter().flatten().any(|f|f["head"].as_u64()==Some(root)&&f["questionPunctuation"]==true)||graph["questionPunctuation"]==true&&nodes.get(&root).is_some_and(|n|n["head"]==0);if !question{continue;}
  for id in clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64){cancelled(c)?;if known_tokens.contains(&id){continue;}let Some(n)=nodes.get(&id).copied()else{continue;};if !matches!(pos(n),"ADV"|"PRON"|"DET")||!matches!(rel(n),"advmod"|"nsubj"|"obj"|"obl"|"det"|"root"){continue;}
   let reading=lexical_operator(model,n,None,"demand",bank,c)?;if reading.families.is_empty(){continue;}
   let source_span=scope["originalSourceTokens"].as_array().into_iter().flatten().find(|r|r["tokenId"]==json!(id)).cloned().unwrap_or(Value::Null);if source_span.is_null(){continue;}
   wh_clauses.insert(root);demands.push(json!({"actualOriginalDemandOccurrence":source_span,"actualNearestOriginalClauseTokenId":root,"actualOriginalDemandRole":n["relation"],"actualDemandMeaningAlternatives":reading.value(),"actualRecoveredInterrogativeDemandFromSourceRoleEvidence":true,"actualInterrogativeMorphologyNotIndependentlyEstablished":true,"actualPriorObjectiveReferenceMayBeRequired":false,"actualDemandAnswerNotEstablished":true}));
  }
 }
 // A source fragment can carry a genuine independent demand even
 // without an original predicate. Bind it to an explicit earlier scope
 // requirement instead of turning “why?” into a new factual objective.
 let already=demands.iter().filter_map(|r|r["actualOriginalDemandOccurrence"]["tokenId"].as_u64()).collect::<BTreeSet<_>>();
 let unassigned=scope["unassignedOriginalTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let short_fragment=nodes.values().filter(|n|!matches!(pos(n),"PUNCT"|"PART"|"INTJ")).count()==1;
 if graph["questionPunctuation"]==true||short_fragment{for row in unassigned{cancelled(c)?;let Some(id)=row["tokenId"].as_u64()else{continue;};if already.contains(&id){continue;}let Some(n)=nodes.get(&id).copied()else{continue;};if !matches!(pos(n),"ADV"|"PRON"|"DET"|"X"){continue;}
  let reading=lexical_operator(model,n,None,"demand",bank,c)?;if reading.families.is_empty(){continue;}
  demands.push(json!({"actualOriginalDemandOccurrence":row,"actualNearestOriginalClauseTokenId":Value::Null,"actualOriginalDemandRole":n["relation"],"actualDemandMeaningAlternatives":reading.value(),"actualPriorObjectiveReferenceMayBeRequired":true,"actualUnanchoredPragmaticDemandNotFreshGoal":true,"actualDemandAnswerNotEstablished":true}));
 }}
 for clause in scope["clauses"].as_array().into_iter().flatten(){let Some(root)=clause["clauseTokenId"].as_u64()else{continue;};if wh_clauses.contains(&root){continue;}
  let is_question=graph["frames"].as_array().into_iter().flatten().any(|f|f["head"].as_u64()==Some(root)&&f["questionPunctuation"]==true)||graph["questionPunctuation"]==true&&nodes.get(&root).is_some_and(|n|n["head"]==0);if !is_question{continue;}
  let modals=typed_modals.get(&root).cloned().unwrap_or_default();let addressee=clause["argumentRoleWitnesses"].as_array().into_iter().flatten().any(|r|r["actualRoleHead"]["predictedDependencyRole"].as_str().is_some_and(|v|v.starts_with("nsubj"))&&r["actualRoleHead"]["predictedMorphology"].as_str().is_some_and(|v|v.contains("Person=2")));
  let mut candidates=BTreeSet::from(["demand-truth-or-status-qualification".to_owned()]);if !modals.is_empty(){candidates.insert("demand-capability-authority-or-modal-condition".into());if addressee{candidates.insert("possible-indirect-requested-outcome".into());}}
  demands.push(json!({"actualOriginalDemandOccurrence":clause["predicate"],"actualNearestOriginalClauseTokenId":root,"actualDemandMeaningAlternatives":{"candidateSemanticOperatorFamilies":candidates,"actualOriginalSameClauseModalForceAlternatives":modals,"actualNoIndirectDirectiveExecutionAuthority":true},"actualOriginalSecondPersonRoleCandidate":addressee,"actualQuestionForceNotImperative":true}));
 }
 let mut qualifiers=vec![];
 for clause in scope["clauses"].as_array().into_iter().flatten(){let Some(root)=clause["clauseTokenId"].as_u64()else{continue;};for role in clause["argumentRoleWitnesses"].as_array().into_iter().flatten(){let Some(head)=role["actualRoleHead"]["tokenId"].as_u64()else{continue;};let Some(n)=nodes.get(&head).copied()else{continue;};if n["relation"]!="obl:tmod"&&rel(n)!="obl"{continue;}
  let mut case_readings=vec![];let head_meaning=lexical_operator(model,n,None,"temporal-content",bank,c)?;let temporal=n["relation"]=="obl:tmod"||head_meaning.unique()==Some("temporal-value-concept");let mut possible_temporal_marker=false;
  for marker in nodes.values().filter(|v|v["head"].as_u64()==Some(head)&&matches!(rel(v),"case"|"mark")){let reading=lexical_operator(model,marker,None,"relation",bank,c)?;possible_temporal_marker|=reading.families.iter().any(|k|k.contains("temporal")||k.contains("before"));case_readings.push(json!({"actualOriginalQualifierMarker":marker,"actualSourceTemporalRelationAlternatives":reading.value()}));}
  if temporal||possible_temporal_marker{qualifiers.push(json!({"actualQualifiedClauseTokenId":root,"actualOriginalTemporalRole":role,"actualOriginalTemporalOperatorReadings":case_readings,"actualIndependentTemporalRoleOrContentQualified":temporal,"actualTemporalMarkerOnlyAlternative":possible_temporal_marker&&!temporal,"actualOriginalTemporalHeadMeaning":head_meaning.value(),"actualClockTimeOrDeadlineNotYetIndependentlyGrounded":true,"actualOriginalTemporalScopeNotSiblingDirective":true}));}
 }}
 let addressed_outcomes=controlled_outcomes(model,graph,&nodes,scope,bank,c)?;
 scope["actualScopedPragmaticDemandGraph"]=json!({"schema":"asterion.control.source-scoped-pragmatic-demand-graph/1","actualOriginalSourceSha256":source,"sourceLanguage":model.language,"sourceStructureRevision":model.revision,"actualOriginalSourceOffset":offset,"actualInterClauseMeaningCandidates":edges,"actualExactIndependentDemandOccurrences":demands,"actualTemporalQualifierScopes":qualifiers,"actualOriginalAddressedVolitionalOutcomeCandidates":addressed_outcomes,"actualNoContextualAnswerOrExternalEffectInferred":true,"actualUnresolvedScopeAlternativesPreserved":true,"actualStructuralRequestForceRevalidationRequired":true,"meaningEstablished":false,"externalEffectsAuthorized":false});Ok(())
}

/// Bind only to actual accepted original structural request force. A
/// lexical demand inside an embedded question can be the content of a
/// matrix directive (“explain why …”), not an independent request to
/// manipulate its participants or to answer every subordinate clause.
pub(super) fn bind_request_force(contract:&mut Value)->Result<()>{
 let scope=&contract["originalStructuralScopeGraph"];let Some(rows)=scope["actualScopedPragmaticDemandGraph"]["actualExactIndependentDemandOccurrences"].as_array()else{return Ok(());};
 if scope["originalSourceSha256"]!=contract["originalSha256"]||scope["actualScopedPragmaticDemandGraph"]["actualOriginalSourceSha256"]!=contract["originalSha256"]{return Err("E_SCOPE: pragmatic demand original request contract identity".into());}
 let obligations=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let force=obligations.iter().filter_map(|row|Some((row["clauseId"].as_u64()?,crate::discourse::original_clause_request_force(contract,row)))).collect::<BTreeMap<_,_>>();
 let parents=scope["scopeEdges"].as_array().into_iter().flatten().filter_map(|r|Some((r["childClauseTokenId"].as_u64()?,(r["parentClauseTokenId"].as_u64()?,r.clone())))).collect::<BTreeMap<_,_>>();
 let mut bound=vec![];
 for row in rows{let mut result=row.clone();let Some(clause)=row["actualNearestOriginalClauseTokenId"].as_u64()else{result["actualIndependentOwnerRequestForceCandidate"]=json!(false);result["actualContextualReadOnlyDemandMayNeedPriorObjective"]=json!(true);bound.push(result);continue;};
  let original=force.get(&clause).cloned().unwrap_or(Value::Null);let independent=original["actualStructuralRequestForce"]=="structural-interrogative"&&original["actualPositiveOriginalRequestForceCandidate"]==true;
  result["actualOriginalStructuralRequestForce"]=original;result["actualIndependentOwnerRequestForceCandidate"]=json!(independent);
  if !independent{
   let mut seen=BTreeSet::<u64>::new();let mut path=vec![];let mut at=clause;
   while seen.insert(at){let Some((parent,edge))=parents.get(&at)else{break;};let relation=edge["actualPredictedAttachment"].as_str().unwrap_or("");
    // Complement/content and actual source-dependent question association
    // can connect to a primary request. Condition, time, relative and
    // arbitrary conjunction must not be silently promoted into demands.
    if !matches!(relation.split(':').next().unwrap_or(""),"ccomp"|"xcomp"|"csubj"){break;}
    path.push(json!({"actualChildClauseTokenId":at,"actualParentClauseTokenId":parent,"actualOriginalAttachmentPath":edge["attachmentPathTokenIds"],"actualOriginalDependencyRelation":relation}));
    if let Some(owner)=force.get(parent).filter(|r|r["actualPositiveOriginalRequestForceCandidate"]==true){result["actualEmbeddedDemandContentOfOriginalPrimaryRequestCandidate"]=json!({"actualPrimaryRequestClauseTokenId":parent,"actualOriginalPrimaryRequestForce":owner,"actualOriginalEmbeddedContentPath":path,"actualEmbeddedQuestionNotIndependentDirective":true});break;}
    at=*parent;
   }
  }
  result["actualPragmaticDemandDoesNotAuthorizeEffects"]=json!(true);bound.push(result);
 }
 let graph=&mut contract["originalStructuralScopeGraph"]["actualScopedPragmaticDemandGraph"];graph["actualExactIndependentDemandOccurrences"]=json!(bound);graph["actualOriginalSharedRequestForceReconciled"]=json!(true);graph["actualStructuralRequestForceRevalidationRequired"]=json!(false);Ok(())
}
