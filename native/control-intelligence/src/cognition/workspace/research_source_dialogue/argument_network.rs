//! Source-document argument graph. Every premise or rule comes from an
//! exact original semantic passage. A separate bounded native closure and
//! independent certificate verification support conditional consequences,
//! explicit opposing conclusions and open proof obligations. Nothing from
//! this local argument graph is stored as factual or execution authority.
use super::*;

fn row_scope(r:&Value)->Option<Value>{
 let source=r["source"]["sourceId"].as_str()?;let pin=r["source"]["sourceSha256"].as_str()?;let text=r["originalSpan"].as_str()?;let a=r["sourceSpan"][0].as_u64()?;let b=r["sourceSpan"][1].as_u64()?;
 if source.is_empty()||pin.len()!=64||b.checked_sub(a)!=Some(text.len()as u64)||r["originalSpanSha256"].as_str()!=Some(sha(text).as_str())||r["claimTruthEstablished"]!=false{return None;}
 Some(json!({"source":r["source"],"sourceSpan":r["sourceSpan"],"originalSpan":text,"originalSpanSha256":r["originalSpanSha256"],"candidateObjectiveFacets":r["candidateObjectiveFacets"],"sourceAuthorshipNotVerifiedTruth":true}))
}
fn atom(v:&Value,ground:bool)->Option<Atom>{decode::<Atom>(v,"original source argument atom").ok().filter(|a|a.validate(ground).is_ok())}
/// Same original native question admission for reading selection and final
/// proof replay. No uncompiled quantifier, event or typed constraint is
/// silently substituted by a simpler lexical query.
/// A foreign original question does not require the unrelated English
/// structural resident allocation merely to enter its native read path.
pub(super) fn original_query_memory(request:&Value,available:u64)->R<u64>{
    let original=request["objective"].as_str().unwrap_or("");
    let hint=request["objectiveLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"));
    let minimum=control_language_structure::language_id_runtime::minimum_memory()?;
    let identifier_memory=if minimum<=available/2{(available/4).max(minimum)}else{available/4};
    let observed=match control_language_structure::language_id_runtime::identify(original,identifier_memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
    let language=observed["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&observed["relativeSourceEvidenceQualified"]==true&&observed["sourceEvidenceQualified"]==true).or(hint).unwrap_or("en");
    if language!="en"{
        return Ok(control_language_structure::multilingual_pack::required_memory(language)?.ok_or("E_SCOPE: original research language structure")?.saturating_mul(2));
    }
    Ok(control_language_structure::embedded::required_memory())
}
pub(super) fn original_query_atoms(reading:&Value,source:&Value)->Vec<Atom>{
    let meaning=&reading["meaning"];
    let queries=decode::<Vec<Atom>>(&meaning["atoms"],"exact research question").unwrap_or_default();
    let admitted=reading["actualSource"]==*source&&reading["sharedStructuralInterpreter"]==true&&reading["actualCompleteOriginalSourceReading"]==true&&reading["externalEffectsAuthorized"]==false&&meaning["act"]=="query"&&
        meaning["coordination"].as_str().is_none_or(|v|v=="conjunction")&&
        !meaning["sourceTypedAnswerConstraint"].is_object()&&!meaning["sourceTypedAnswerConstraints"].is_array()&&
        !queries.is_empty()&&queries.iter().all(|q|q.validate(false).is_ok()&&!q.predicate.starts_with("event_")&&!q.arguments.iter().any(|a|a.get("proposition").is_some()))&&
        super::super::query::validate_exclusion(&queries,meaning.get("excludedBinding")).is_ok();
    if admitted{queries}else{vec![]}
}

fn render_atom(a:&Atom,memory:u64,c:&AtomicBool,budget:&mut usize)->R<String>{
 if *budget>0&&a.validate(true).is_ok()&&(1..=2).contains(&a.arguments.len())&&!a.predicate.contains(':')&&!a.predicate.starts_with("event_"){
  *budget-=1;let model=match control_language_structure::embedded::model(memory){Ok(m)=>Some(m),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};
  if let Some(model)=model{
   if let Some(subject)=a.arguments[0].as_str(){
    let mut roles=vec![json!({"role":"subject","value":a.arguments[0],"display":subject})];
    if let Some(object)=a.arguments.get(1){if let Some(display)=object.as_str(){roles.push(json!({"role":if a.predicate=="be"{"complement"}else{"object"},"value":object,"display":display}));}}
    if roles.len()==a.arguments.len(){let frame=json!({"predicate":a.predicate,"roles":roles,"negative":a.negative,"tense":"present","subjectPerson":"3","subjectNumber":Value::Null,"speechAct":"assert","semanticAtom":a,"sourceSemanticRolesExact":true});
     if let Ok(Some(r))=control_language_structure::compositional_surface::realize(model,&frame,memory/3,c){if let Some(text)=r["text"].as_str().filter(|x|!x.is_empty()){return Ok(text.trim_end_matches(['.','!','?']).to_owned());}}
    }
   }
  }
 }
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
fn proof(state:&ReasonState,index:usize,origins:&BTreeMap<String,Value>)->Option<Value>{
 let b=state.beliefs.get(index)?.as_ref()?;let mut facets=BTreeSet::new();let mut sources=BTreeSet::new();
 for key in b.bases.iter().chain(b.rules_used.iter()){
  let origin=origins.get(key)?;facets.extend(origin["candidateObjectiveFacets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));sources.insert(key.clone());
 }
 Some(json!({"rootBeliefSlot":index,"actualVerifiedCanonicalProofRoot":true,"actualOriginalPassageWitnessIds":sources,"sourceRoots":b.sources,"candidateObjectiveFacets":facets,
    "allActualSourcePremisesConditional":true,"causalIdentificationEstablished":false}))
}
/// Project an exact query over the already certified original-source closure.
/// A binding spanning unrelated source scopes is retained as a proposal,
/// not as a verified identity of similarly named entities.
fn project_original_query(state:&ReasonState,origins:&BTreeMap<String,Value>,reading:&Value,queries:&[Atom],answer:&Value,request:&Value)->R<Value>{
 let by_id=state.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().map(|b|(b.id.as_str(),i))).collect::<BTreeMap<_,_>>();
 let witness=|e:&Value|->Option<(Value,BTreeSet<String>)>{
    let index=*by_id.get(e["belief"].as_str()?)?;let b=state.beliefs[index].as_ref()?;
    if e["atom"]!=json!(b.atom)||e["sources"]!=json!(b.sources)||b.bases.is_empty(){return None;}
    let mut scopes=BTreeSet::new();for key in b.bases.iter().chain(&b.rules_used){let source=&origins.get(key)?["source"];
       let id=source["sourceId"].as_str().filter(|v|!v.is_empty())?;let pin=source["sourceSha256"].as_str().filter(|v|v.len()==64)?;let scope=source["sourceScopeDigest"].as_str().filter(|v|!v.is_empty())?;
       scopes.insert(json!([id,pin,scope]).to_string());
    }Some((proof(state,index,origins)?,scopes))
 };
 let mut scoped=Vec::new();let mut independent_context_unresolved=Vec::new();let mut invalid=0usize;
 for row in answer["conditionalSolutions"].as_array().into_iter().flatten(){
    let Ok(bindings)=decode::<Bindings>(&row["bindings"],"exact original research bindings")else{invalid+=1;continue;};
    let Some(evidence)=row["evidence"].as_array().filter(|v|v.len()==queries.len())else{invalid+=1;continue;};
    let mut scopes=BTreeSet::new();let mut routes=vec![];let mut propositions=vec![];let mut valid=true;
    for(q,e)in queries.iter().zip(evidence){let wanted=semantic::substitute_atom(q,&bindings)?;
       if wanted.validate(true).is_err()||e["atom"]!=json!(wanted){valid=false;break;}
       let Some((route,sc))=witness(e)else{valid=false;break;};scopes.extend(sc);routes.push(route);propositions.push(wanted);
    }
    let mut contrary=vec![];for e in row["contraryEvidence"].as_array().into_iter().flatten(){let Some((route,sc))=witness(e)else{valid=false;break;};contrary.push(json!({"actualOppositeAtom":e["atom"],"actualOriginalProofRoute":route,"exactSourceScopes":sc}));}
    if !valid||scopes.is_empty(){invalid+=1;continue;}
    let projected=json!({"actualExactBindings":bindings,"actualGroundedPropositions":propositions,"actualOriginalProofRoutes":routes,"exactSourceScopes":scopes,"actualContrarySourceProofs":contrary,"actualAllProofWitnessesWithinOneExactScope":scopes.len()==1,"sourceEntityIdentityIndependentlyEstablished":false,"sourceTruthIndependentlyEstablished":false});
    if scopes.len()==1{scoped.push(projected);}else{independent_context_unresolved.push(projected);}
 }
 // An explicitly opposing ground proposition answers a source-relative
 // polar question. Open-variable opposites never refute an existential.
 let mut opposite=vec![];
 for(q,summary)in queries.iter().zip(answer["conjuncts"].as_array().into_iter().flatten()){
    if q.arguments.iter().any(|a|!semantic::variables(a).is_empty()){continue;}
    for e in summary["conditional"].as_array().into_iter().flatten().filter(|e|e["supportsRequestedPolarity"]==false){if e["atom"]!=json!(q.opposite()){invalid+=1;continue;}if let Some((route,scopes))=witness(e){opposite.push(json!({"actualOppositeAtom":e["atom"],"actualOriginalProofRoute":route,"exactSourceScopes":scopes}));}else{invalid+=1;}}
 }
 let has_scoped=!scoped.is_empty();let has_unresolved=!independent_context_unresolved.is_empty();
 let exact=answer["closureComplete"]==true&&invalid==0&&has_scoped&&!has_unresolved&&opposite.is_empty()&&scoped.iter().all(|r|r["actualContrarySourceProofs"].as_array().is_some_and(Vec::is_empty));
 Ok(json!({"schema":"asterion.control.original-research-query-projection/1","actualOriginalObjectiveSource":request["objectiveSource"],"actualOriginalObjectiveSha256":sha(request["objective"].as_str().unwrap_or("")),"actualOriginalNativeQuestionReading":reading,"actualOriginalQuestionAtoms":queries,"actualScopedOriginalQueryResults":scoped,"actualCrossScopeIdentityUnresolved":independent_context_unresolved,"actualExplicitGroundOpposition":opposite,"actualInvalidOriginalQueryWitnesses":invalid,"actualExactSourceRelativeResult":exact,"actualQueryClosureComplete":answer["closureComplete"],"actualSourceTruthIndependentlyEstablished":false,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false}))
}
/// A partial proof search is a persistent join, not a repeatedly rebuilt
/// cartesian product. Bindings may omit a premise to expose exactly what
/// is still needed. The same indexed native beliefs serve both polarities.
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct MissingCursor{
 rule_id:String,premise:usize,old:usize,slot:usize,preserved_old:bool,
 bindings:Vec<Bindings>,expanded:BTreeMap<String,Bindings>,expanded_bytes:u64,
 candidate:usize,rows:Vec<Value>,row_bytes:u64,
 #[serde(default)] gap:Option<GapCursor>,
}
impl MissingCursor{
 fn new(rule:&Rule)->Self{Self{rule_id:rule.id.clone(),premise:0,old:0,slot:0,preserved_old:false,bindings:vec![Bindings::new()],expanded:BTreeMap::new(),expanded_bytes:0,candidate:0,rows:vec![],row_bytes:0,gap:None}}
 fn insert(&mut self,bindings:Bindings,retained:u64,memory:u64)->R<bool>{
    let key=serde_json::to_string(&bindings).map_err(|e|e.to_string())?;if self.expanded.contains_key(&key){return Ok(true);}
    let bytes=(key.len()as u64).saturating_mul(16).saturating_add(128);
    if retained.saturating_add(self.expanded_bytes).saturating_add(bytes)>memory{return Ok(false);}
    self.expanded_bytes=self.expanded_bytes.saturating_add(bytes);self.expanded.insert(key,bindings);Ok(true)
 }
 fn blocker(memory:bool,required:u64)->Value{if memory{json!({"kind":"memory","minimumMemoryBytes":required,"actualPartialOriginalPremiseBindingRetained":true})}else{json!({"kind":"renewable-work-grant","minimumWork":required,"actualPartialOriginalPremiseBindingRetained":true})}}
 fn advance(&mut self,state:&ReasonState,rule:&Rule,origins:&BTreeMap<String,Value>,memory:u64,work:&mut u64,c:&AtomicBool)->R<Option<Value>>{
    if self.rule_id!=rule.id||self.premise>rule.premises.len()||self.old>self.bindings.len()||self.candidate>self.bindings.len(){return Err("E_INTEGRITY: original missing-premise cursor changed".into());}
    let mut retained=super::super::serialized_extent(&self.bindings)?.saturating_mul(8).saturating_add(self.row_bytes);
    if retained.saturating_add(self.expanded_bytes)>memory{return Ok(Some(Self::blocker(true,retained.saturating_add(self.expanded_bytes))));}
    while self.premise<rule.premises.len(){
      stop(c)?;if *work==0{return Ok(Some(Self::blocker(false,1)));}
      if self.old>=self.bindings.len(){
        self.bindings=std::mem::take(&mut self.expanded).into_values().collect();self.expanded_bytes=0;self.premise+=1;self.old=0;self.slot=0;self.preserved_old=false;
        retained=super::super::serialized_extent(&self.bindings)?.saturating_mul(8).saturating_add(self.row_bytes);continue;
      }
      let old=self.bindings[self.old].clone();
      if !self.preserved_old{*work-=1;if !self.insert(old.clone(),retained,memory)?{return Ok(Some(Self::blocker(true,memory.saturating_mul(2))));}self.preserved_old=true;continue;}
      let partial=semantic::substitute_atom(&rule.premises[self.premise],&old)?;
      let Some(slot)=state.next_query_candidate(&partial,self.slot)else{self.old+=1;self.slot=0;self.preserved_old=false;*work-=1;continue;};
      *work-=1;
      if let Some(b)=state.beliefs.get(slot).and_then(Option::as_ref){let mut next=old;
        if semantic::unify_atom(&rule.premises[self.premise],&b.atom,&mut next)?&&!self.insert(next,retained,memory)?{return Ok(Some(Self::blocker(true,memory.saturating_mul(2))));}
      }
      self.slot=slot.saturating_add(1);
    }
    while self.candidate<self.bindings.len(){
      stop(c)?;if *work==0{return Ok(Some(Self::blocker(false,1)));}
      let bindings=&self.bindings[self.candidate];
      if self.gap.is_none(){*work-=1;let head=semantic::substitute_atom(&rule.conclusion,bindings)?;if head.validate(true).is_err(){self.candidate+=1;continue;}self.gap=Some(GapCursor::new(head));}
      if let Some(mut blocker)=self.gap.as_mut().unwrap().advance(state,rule,bindings,memory.saturating_sub(retained),work,c)?{if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(retained.saturating_add(n));}return Ok(Some(blocker));}
      if let Some(row)=self.gap.as_ref().unwrap().row(rule,origins,bindings){
        let bytes=super::super::serialized_extent(&row)?.saturating_mul(8).saturating_add(128);
        if retained.saturating_add(bytes)>memory{return Ok(Some(Self::blocker(true,retained.saturating_add(bytes))));}
        self.row_bytes=self.row_bytes.saturating_add(bytes);retained=retained.saturating_add(bytes);self.rows.push(row);
      }
      self.gap=None;
      self.candidate+=1;
    }
    Ok(None)
 }
}
/// A partially checked grounding retains the exact current predicate scan,
/// including contrary witnesses. Even a very small repeated physical grant
/// advances it rather than rescanning an arbitrarily large witness set.
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct GapCursor{
 head:Atom,premise:usize,current:Option<Atom>,from:usize,yes:Vec<usize>,no:Vec<usize>,
 support:Vec<Value>,contrary:Vec<Value>,gaps:Vec<Atom>,unbound:Vec<Atom>,retained_bytes:u64,
}
impl GapCursor{
 fn new(head:Atom)->Self{Self{head,premise:0,current:None,from:0,yes:vec![],no:vec![],support:vec![],contrary:vec![],gaps:vec![],unbound:vec![],retained_bytes:0}}
 fn reserve(&mut self,bytes:u64,memory:u64)->bool{if self.retained_bytes.saturating_add(bytes)>memory{false}else{self.retained_bytes=self.retained_bytes.saturating_add(bytes);true}}
 fn advance(&mut self,state:&ReasonState,rule:&Rule,bindings:&Bindings,memory:u64,work:&mut u64,c:&AtomicBool)->R<Option<Value>>{
    if self.premise>rule.premises.len()||self.head!=semantic::substitute_atom(&rule.conclusion,bindings)?{return Err("E_INTEGRITY: original gap grounding changed".into());}
    if self.retained_bytes>memory{return Ok(Some(MissingCursor::blocker(true,self.retained_bytes)));}
    while self.premise<rule.premises.len(){
      stop(c)?;if *work==0{return Ok(Some(MissingCursor::blocker(false,1)));}*work-=1;
      if self.current.is_none(){let atom=semantic::substitute_atom(&rule.premises[self.premise],bindings)?;
         let bytes=super::super::serialized_extent(&atom)?.saturating_mul(8).saturating_add(64);if !self.reserve(bytes,memory){return Ok(Some(MissingCursor::blocker(true,memory.saturating_mul(2).max(bytes))));}
         if atom.validate(true).is_err(){self.unbound.push(atom);self.premise+=1;continue;}self.current=Some(atom);self.from=0;
      }
      let atom=self.current.as_ref().unwrap();
      if let Some(slot)=state.next_query_candidate(atom,self.from){
         if let Some(b)=state.beliefs.get(slot).and_then(Option::as_ref){let yes=b.atom==*atom;let no=b.atom==atom.opposite();if yes||no{if !self.reserve(32,memory){return Ok(Some(MissingCursor::blocker(true,memory.saturating_mul(2).max(32))));}if yes{self.yes.push(slot);}if no{self.no.push(slot);}}}
         self.from=slot.saturating_add(1);continue;
      }
      // All witnesses for this exact instantiated premise were scanned.
      let atom=self.current.as_ref().unwrap();let mut support=None;let mut contrary=None;
      if !self.yes.is_empty(){support=Some(json!({"atom":atom,"actualConditionalWitnessSlots":self.yes}));}
      if !self.no.is_empty(){contrary=Some(json!({"atom":atom,"actualContraryConditionalWitnessSlots":self.no,"alsoSupported":!self.yes.is_empty()}));}
      let bytes=super::super::serialized_extent(&json!([support,contrary]))?.saturating_mul(8);if !self.reserve(bytes,memory){return Ok(Some(MissingCursor::blocker(true,memory.saturating_mul(2).max(bytes))));}
      if let Some(row)=support{self.support.push(row);}if let Some(row)=contrary{self.contrary.push(row);}
      if self.yes.is_empty()&&self.no.is_empty(){self.gaps.push(self.current.take().unwrap());}else{self.current=None;}
      self.yes.clear();self.no.clear();self.from=0;self.premise+=1;
    }Ok(None)
 }
 fn row(&self,rule:&Rule,origins:&BTreeMap<String,Value>,bindings:&Bindings)->Option<Value>{
    if self.support.is_empty()||self.gaps.is_empty()&&self.contrary.is_empty()&&self.unbound.is_empty(){return None;}
    Some(json!({"originalRuleId":rule.id,"originalRuleSource":origins.get(&rule.id),"candidateConclusion":self.head,"actualSharedBindings":bindings,"supportedConditionalPremises":self.support,"contraryAttributedPremises":self.contrary,"unestablishedGroundPremises":self.gaps,"unboundPremiseQueries":self.unbound,"failedOrMissingPremiseNotConclusionRefutation":true,"worldFactsAsserted":false}))
 }
}
fn render_with_grant(a:&Atom,memory:u64,work:&mut u64,c:&AtomicBool)->R<String>{
 let mut budget=usize::from(*work>=1024);if budget>0{*work-=1024;}render_atom(a,memory,c,&mut budget)
}

/// The argument explanation cursor advances through the actual certified
/// proof inventory. Renewed physical grants continue the next unprocessed
/// belief group or premise binding without replaying prior projections.
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct ProjectionCursor{
 slot:usize,groups:BTreeMap<String,Vec<usize>>,keys:Option<Vec<String>>,group:usize,
 consequences:Vec<Value>,contradictions:Vec<Value>,gaps:Vec<Value>,paragraphs:Vec<String>,
 rule:usize,missing:Option<MissingCursor>,gap_surface:usize,retained_bytes:u64,
}
impl ProjectionCursor{
 fn reserve(&mut self,bytes:u64,memory:u64)->bool{if self.retained_bytes.saturating_add(bytes)>memory{false}else{self.retained_bytes=self.retained_bytes.saturating_add(bytes);true}}
 fn memory_blocker(memory:u64)->Value{json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualIncrementalSourceArgumentProjectionRetained":true})}
 fn work_blocker(n:u64)->Value{json!({"kind":"renewable-work-grant","minimumWork":n.max(1),"actualIncrementalSourceArgumentProjectionRetained":true})}
 fn advance(&mut self,state:&ReasonState,origins:&BTreeMap<String,Value>,memory:u64,work:&mut u64,c:&AtomicBool)->R<Option<Value>>{
    if self.slot>state.beliefs.len()||self.rule>state.rules.len()||self.gap_surface>self.gaps.len()||self.keys.as_ref().is_some_and(|k|self.group>k.len()){return Err("E_INTEGRITY: source argument projection cursor".into());}
    if self.retained_bytes>memory{return Ok(Some(Self::memory_blocker(memory)));}
    while self.slot<state.beliefs.len(){stop(c)?;if *work==0{return Ok(Some(Self::work_blocker(1)));}*work-=1;
       if let Some(b)=state.beliefs[self.slot].as_ref(){let key=b.atom.key();let bytes=if self.groups.contains_key(&key){32}else{(key.len()as u64).saturating_mul(8).saturating_add(128)};
          if !self.reserve(bytes,memory){return Ok(Some(Self::memory_blocker(memory)));}self.groups.entry(key).or_default().push(self.slot);
       }self.slot+=1;
    }
    if self.keys.is_none(){let bytes=self.groups.keys().map(|k|(k.len()as u64).saturating_mul(8).saturating_add(32)).fold(0u64,u64::saturating_add);
       if !self.reserve(bytes,memory){return Ok(Some(Self::memory_blocker(memory)));}self.keys=Some(self.groups.keys().cloned().collect());}
    while self.group<self.keys.as_ref().unwrap().len(){stop(c)?;
       let key=self.keys.as_ref().unwrap()[self.group].clone();let ids=&self.groups[&key];let b=state.beliefs[ids[0]].as_ref().ok_or("E_INTEGRITY: source argument proof slot")?;
       let opposite_key=b.atom.opposite().key();let opposite=if key<opposite_key{self.groups.get(&opposite_key).map(Vec::as_slice).unwrap_or(&[])}else{&[]};
       let cost=(ids.iter().chain(opposite).filter_map(|i|state.beliefs[*i].as_ref()).map(|b|b.bases.len().saturating_add(b.rules_used.len()).saturating_add(1)as u64).fold(1,u64::saturating_add)).saturating_mul(2);
       if *work<cost{return Ok(Some(Self::work_blocker(cost)));}*work-=cost;
       let mut rows=vec![];let mut texts=vec![];
       let mut contradiction=None;let mut consequence=None;
       if !opposite.is_empty(){let first=ids.iter().filter_map(|i|proof(state,*i,origins)).collect::<Vec<_>>();let second=opposite.iter().filter_map(|i|proof(state,*i,origins)).collect::<Vec<_>>();
          if !first.is_empty()&&!second.is_empty(){let label=render_with_grant(&b.atom,memory,work,c)?;texts.push(format!("The attributed argument supports a proposition and its opposite: {label}. The source contradiction remains unresolved."));contradiction=Some(json!({"firstProposition":b.atom,"oppositeProposition":b.atom.opposite(),"firstActualProofRoutes":first,"oppositeActualProofRoutes":second,"samePhysicalContextEstablished":false,"conflictNotSilentlyResolved":true}));}
       }
       for i in ids{let Some(p)=state.beliefs[*i].as_ref()else{continue;};if p.rule.is_some(){if let Some(route)=proof(state,*i,origins){rows.push(route);}}}
       if !rows.is_empty(){let cross=rows.iter().any(|r|r["sourceRoots"].as_array().is_some_and(|v|v.len()>1));let label=render_with_grant(&b.atom,memory,work,c)?;texts.push(format!("If the attributed premises and recorded implication are accepted, they jointly entail {label}. {}",if cross{"The argument draws on more than one selected source."}else{"This is a conditional source consequence."}));consequence=Some(json!({"conditionalConclusion":b.atom,"actualVerifiedRuleProofRoutes":rows,"crossSourcePremiseOrRuleSupport":cross,"sourceIndependenceNotEstablished":true,"physicalOrDocumentClaimTruthEstablished":false}));}
       let bytes=super::super::serialized_extent(&json!([contradiction,consequence,texts]))?.saturating_mul(8);
       if !self.reserve(bytes,memory){return Ok(Some(Self::memory_blocker(memory)));}if let Some(r)=contradiction{self.contradictions.push(r);}if let Some(r)=consequence{self.consequences.push(r);}self.paragraphs.extend(texts);self.group+=1;
    }
    while self.rule<state.rules.len(){stop(c)?;if self.missing.is_none(){self.missing=Some(MissingCursor::new(&state.rules[self.rule]));}
       let available=memory.saturating_sub(self.retained_bytes);if available==0{return Ok(Some(Self::memory_blocker(memory)));}
       if let Some(mut blocker)=self.missing.as_mut().unwrap().advance(state,&state.rules[self.rule],origins,available,work,c)?{if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(self.retained_bytes.saturating_add(n));}return Ok(Some(blocker));}
       let bytes=self.missing.as_ref().unwrap().row_bytes;if !self.reserve(bytes,memory){return Ok(Some(Self::memory_blocker(memory)));}
       let mut rows=self.missing.take().unwrap().rows;rows.sort_by_key(|r|(r["unboundPremiseQueries"].as_array().map(Vec::len).unwrap_or(0),r["unestablishedGroundPremises"].as_array().map(Vec::len).unwrap_or(0),std::cmp::Reverse(r["supportedConditionalPremises"].as_array().map(Vec::len).unwrap_or(0))));
       rows.dedup_by(|a,b|a["candidateConclusion"]==b["candidateConclusion"]&&a["unestablishedGroundPremises"]==b["unestablishedGroundPremises"]&&a["contraryAttributedPremises"]==b["contraryAttributedPremises"]);self.gaps.extend(rows);self.rule+=1;
    }
    while self.gap_surface<self.gaps.len(){stop(c)?;if *work==0{return Ok(Some(Self::work_blocker(1)));}*work-=1;
       let row=&self.gaps[self.gap_surface];let mut text=vec![];
       if let Some(target)=atom(&row["candidateConclusion"],true){let target=render_with_grant(&target,memory,work,c)?;let mut needs=vec![];for a in row["unestablishedGroundPremises"].as_array().into_iter().flatten().filter_map(|r|atom(r,true)){needs.push(render_with_grant(&a,memory,work,c)?);}if !needs.is_empty(){text.push(format!("To establish {target} through that source rule, investigate whether {}.",needs.join("; ")));}if row["contraryAttributedPremises"].as_array().is_some_and(|v|!v.is_empty()){text.push(format!("Some attributed premises required for {target} have contrary source evidence, so that route is unresolved."));}}
       let bytes=super::super::serialized_extent(&text)?.saturating_mul(8);if !self.reserve(bytes,memory){return Ok(Some(Self::memory_blocker(memory)));}self.paragraphs.extend(text);self.gap_surface+=1;
    }Ok(None)
 }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cursor{
    schema:String,original_reading_pin:String,state:Option<ReasonState>,origins:BTreeMap<String,Value>,
    row:usize,atom:usize,facts:Vec<Fact>,rules:Vec<Rule>,retained_bytes:u64,
    closure_ready:bool,verification:Option<Value>,proof_receipt:Option<Value>,
    #[serde(default)] original_query_reading:Option<Value>,
    #[serde(default)] original_query_checkpoint:Option<Value>,
    #[serde(default)] original_query_projection:Option<Value>,
    #[serde(default)] original_query_answer:Option<Value>,
    #[serde(default)] projection:ProjectionCursor,
}
fn reading_pin(readings:&[Value])->R<String>{
    asterion_store::operative::digest_serialized_array_pair("control.original-research-argument-readings","readings",readings,"scope",&[] as &[Value]).map_err(|e|e.to_string())
}
impl Cursor{
    pub(super) fn new(readings:&[Value])->R<Self>{Ok(Self{schema:"asterion.control.original-source-argument-cursor/1".into(),original_reading_pin:reading_pin(readings)?,state:None,origins:BTreeMap::new(),row:0,atom:0,facts:vec![],rules:vec![],retained_bytes:0,closure_ready:false,verification:None,proof_receipt:None,original_query_reading:None,original_query_checkpoint:None,original_query_projection:None,original_query_answer:None,projection:ProjectionCursor::default()})}
    pub(super) fn retain_original_query_reading(&mut self,reading:Value){
        if self.original_query_reading.is_none(){self.original_query_reading=Some(reading);}
    }
    pub(super) fn validate(&self,readings:&[Value])->R<()>{
        if self.schema!="asterion.control.original-source-argument-cursor/1"||self.original_reading_pin!=reading_pin(readings)?||self.row>readings.len(){return Err("E_REVISION: original argument proof source changed".into());}
        if let Some(state)=&self.state{state.validate_resume()?;}
        Ok(())
    }
}
/// Source premises, closure, and independent certificate replay are each
/// renewable. The working inventory uses physical memory, not fixed counts
/// of facts, rules, beliefs or original proof depth.
pub(super) fn advance(cursor:&mut Cursor,readings:&[Value],request:&Value,memory:u64,work:&mut u64,c:&AtomicBool)->R<(Option<Value>,Option<Value>)>{
 cursor.validate(readings)?;
 while cursor.row<readings.len(){
  stop(c)?;if *work==0{return Ok((None,Some(json!({"kind":"renewable-work-grant","actualOriginalArgumentAdmissionRetained":true}))));}*work-=1;
  let r=&readings[cursor.row];let Some(scope)=row_scope(r)else{cursor.row+=1;cursor.atom=0;continue;};let Some(root)=r["source"]["sourceId"].as_str()else{cursor.row+=1;cursor.atom=0;continue;};
  let atoms=r["atoms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if cursor.atom<atoms.len(){if let Some(a)=atom(&atoms[cursor.atom],true){
   let id=sha(&json!(["original-source-argument-fact",scope,a]).to_string());if !cursor.origins.contains_key(&id){
    let bytes=super::super::serialized_extent(&scope)?.saturating_add(super::super::serialized_extent(&a)?).saturating_mul(8).saturating_add(512);
    if cursor.retained_bytes.saturating_add(bytes)>memory/3{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":cursor.retained_bytes.saturating_add(bytes).saturating_mul(3),"actualOriginalArgumentAdmissionRetained":true}))));}
    cursor.retained_bytes=cursor.retained_bytes.saturating_add(bytes);cursor.facts.push(Fact{id:id.clone(),atom:a,epistemic:Epistemic::Hypothesis,sources:vec![root.into()],valid:Interval::default()});cursor.origins.insert(id,scope);
   }
  }cursor.atom+=1;continue;}
  if r["conditionalReading"]["act"]=="rule"{
   if let Some(conclusion)=atom(&r["conditionalReading"]["conclusion"],false){
    let premises=decode::<Vec<Atom>>(&r["conditionalReading"]["premises"],"original conditional source argument").unwrap_or_default();
    if !premises.is_empty()&&premises.iter().all(|a|a.validate(false).is_ok()){
     let id=sha(&json!(["original-source-argument-rule",scope,premises,conclusion]).to_string());if !cursor.origins.contains_key(&id){
      let rule=Rule{id:id.clone(),premises,conclusion,sources:vec![root.into()],epistemic:Epistemic::Hypothesis};
      if semantic::validate_rule(&rule).is_ok(){
       let bytes=super::super::serialized_extent(&scope)?.saturating_add(super::super::serialized_extent(&rule)?).saturating_mul(8).saturating_add(512);
       if cursor.retained_bytes.saturating_add(bytes)>memory/3{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":cursor.retained_bytes.saturating_add(bytes).saturating_mul(3),"actualOriginalArgumentAdmissionRetained":true}))));}
       cursor.retained_bytes=cursor.retained_bytes.saturating_add(bytes);cursor.rules.push(rule);cursor.origins.insert(id,scope);
      }
     }
    }
   }
  }
  cursor.row+=1;cursor.atom=0;
 }
 if cursor.state.is_none(){
    if cursor.facts.is_empty(){return Ok((Some(Value::Null),None));}
    cursor.state=Some(ReasonState::new(std::mem::take(&mut cursor.facts),std::mem::take(&mut cursor.rules))?);
 }
 let state=cursor.state.as_mut().unwrap();
 if !cursor.closure_ready{
    let Some(closure_memory)=memory.checked_sub(cursor.retained_bytes).filter(|n|*n>0)else{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":cursor.retained_bytes.saturating_add(1),"actualArgumentAdmissionRetained":true}))));};
    let closure=state.advance_native(*work,closure_memory,&[],c)?;
    *work=work.saturating_sub(closure["progress"]["workThisGrant"].as_u64().unwrap_or(0));
    if closure["complete"]==true{cursor.closure_ready=true;}else{
        if closure["state"]=="blocked"{return Ok((Some(json!({"schema":"asterion.control.original-document-argument-network/1","actualRuleClosureComplete":false,"actualOriginalNativeClosureBlocker":closure,"sourceClaimsNotWorldFacts":true,"externalEffectsAuthorized":false})),None));}
        let kind=if closure["suspensionReason"]=="memory-grant"{"memory"}else{"renewable-work-grant"};return Ok((None,Some(json!({"kind":kind,"actualSourceArgumentClosureRetained":true,"detail":closure["suspensionReason"]}))));
    }
 }
 if cursor.proof_receipt.is_none(){
    let held=state.exact_wire_extent()?.saturating_mul(8).saturating_add(cursor.retained_bytes);
    let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1),"actualArgumentClosureRetained":true}))));};
    let verification_extent=if let Some(cp)=&cursor.verification{super::super::serialized_extent(cp)?.saturating_mul(8)}else{state.exact_wire_extent()?.saturating_mul(8)};
    if verification_extent>available{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(verification_extent),"actualArgumentClosureRetained":true,"actualIndependentReplayCursorRetained":cursor.verification.is_some()}))));}
    let verify=if let Some(cp)=&cursor.verification{json!({"operation":"cognition.semantic.verify","checkpoint":cp,"workGrant":*work,"memoryBytes":available})}else{json!({"operation":"cognition.semantic.verify","facts":state.bases,"rules":state.rules,"beliefs":state.beliefs,"workGrant":*work,"memoryBytes":available})};
    let result=semantic::execute_cancelable(&verify,c)?;*work=work.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
    if result["verified"]!=true{
        if result["state"]=="blocked"{return Ok((Some(json!({"schema":"asterion.control.original-document-argument-network/1","actualRuleClosureComplete":false,"actualIndependentSourceProofBlocker":result["blocker"],"sourceClaimsNotWorldFacts":true,"externalEffectsAuthorized":false})),None));}
        cursor.verification=Some(result["checkpoint"].clone());let mut blocker=result["blocker"].clone();if !blocker.is_object(){blocker=json!({"kind":"renewable-work-grant"});}if let Some(need)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(need.saturating_add(held));}return Ok((None,Some(blocker)));
    }
    cursor.verification=None;cursor.proof_receipt=Some(json!({"verified":true,"complete":result["complete"],"state":result["state"],"beliefs":result["beliefs"],"derived":result["derived"],"progress":result["progress"],"scope":result["scope"],"sourceTruthIndependentlyEstablished":false,"actualCertificateInputRevision":state.revision}));
 }
 // Reuse the independently replayed closure for the original question.
 // General argument enumeration is not a substitute for answering it.
 if cursor.original_query_projection.is_none(){
    let held=state.exact_wire_extent()?.saturating_mul(8).saturating_add(cursor.retained_bytes);
    let available=memory.saturating_sub(held);
    if cursor.original_query_reading.is_none(){
        let source=request["objectiveSource"].as_str().filter(|v|!v.is_empty());
        let objective=request["objective"].as_str().filter(|v|!v.is_empty());
        if let (Some(source),Some(objective))=(source,objective){
            // No punctuation or domain vocabulary decides whether this is a
            // question: use the same native semantic interpretation as an
            // ordinary document interaction, once per current original.
            let charge=(objective.chars().count()as u64).saturating_mul(64).max(64);
            let need=original_query_memory(request,available)?;
            if *work<charge||available<need{return Ok((None,Some(json!({"kind":if available<need{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":held.saturating_add(need),"minimumWork":charge,"actualOriginalVerifiedArgumentClosureRetained":true}))));}
            *work-=charge;
            let bootstrap=super::super::super::language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),c)?;
            let read=super::super::document_open_reading_in_language(objective,source,&bootstrap["model"],None,true,request["objectiveLanguage"].as_str(),available,c);
            match read{
                Ok(Some(r))=>cursor.original_query_reading=Some(r),
                Ok(None)=>cursor.original_query_reading=Some(Value::Null),
                Err(e)if e.starts_with("E_RESOURCE")=>return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalVerifiedArgumentClosureRetained":true})))),
                Err(e)=>return Err(e),
            }
        }else{cursor.original_query_reading=Some(Value::Null);}
    }
    let reading=cursor.original_query_reading.as_ref().unwrap();
    // Only the native query engine's explicit conjunction and exclusion
    // semantics are projected here. Uncompiled operators stay unresolved.
    let meaning=&reading["meaning"];
    let queries=original_query_atoms(reading,&request["objectiveSource"]);
    if !queries.is_empty(){
        let query_memory=available.saturating_sub(super::super::serialized_extent(reading)?.saturating_mul(8));
        if query_memory==0||*work==0{return Ok((None,Some(json!({"kind":if query_memory==0{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":memory.saturating_mul(2),"minimumWork":1,"actualOriginalQueryReadingRetained":true}))));}
        if cursor.original_query_answer.is_none(){
        let result=super::super::query::execute(state,&queries,None,cursor.original_query_checkpoint.as_ref(),&json!({"work":*work,"memoryBytes":query_memory}),super::super::query::Projection::SourceConditional,meaning.get("excludedBinding"),c)?;
        *work=work.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
        if result["complete"]!=true{
            stop(c)?;cursor.original_query_checkpoint=Some(result["checkpoint"].clone());let mut blocker=result["blocker"].clone();if !blocker.is_object(){blocker=json!({"kind":"renewable-work-grant"});}
            if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(held.saturating_add(n));}return Ok((None,Some(blocker)));
        }
        cursor.original_query_checkpoint=None;cursor.original_query_answer=Some(result["answer"].clone());
        }
        let answer=cursor.original_query_answer.as_ref().unwrap();
        let rows=answer["conditionalSolutions"].as_array().into_iter().flatten().map(|r|r["evidence"].as_array().map_or(0,Vec::len)+r["contraryEvidence"].as_array().map_or(0,Vec::len)).sum::<usize>();
        let cost=(state.beliefs.len().saturating_add(rows).saturating_add(queries.len())as u64).saturating_mul(4).max(1);
        let required=super::super::serialized_extent(answer)?.saturating_mul(16);
        if *work<cost||query_memory<required{return Ok((None,Some(json!({"kind":if query_memory<required{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":held.saturating_add(required).saturating_add(super::super::serialized_extent(reading)?.saturating_mul(8)),"minimumWork":cost,"actualCompletedNativeQueryRetained":true}))));}
        *work-=cost;cursor.original_query_projection=Some(project_original_query(state,&cursor.origins,reading,&queries,answer,request)?);cursor.original_query_answer=None;
    }else{cursor.original_query_projection=Some(json!({"state":"unresolved-native-original-query-representation","actualOriginalQueryReading":reading,"worldTruthEstablished":false,"externalEffectsAuthorized":false}));}
 }
 let proof_receipt=cursor.proof_receipt.as_ref().unwrap();
 let final_inventory_extent=state.exact_wire_extent()?.saturating_mul(8).saturating_add(cursor.retained_bytes).saturating_add(super::super::serialized_extent(&cursor.original_query_projection)?.saturating_mul(8));
 if final_inventory_extent.saturating_mul(2)>memory{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":final_inventory_extent.saturating_mul(2),"actualOriginalVerifiedArgumentClosureRetained":true}))));}
 let origins=&cursor.origins;
 let question=cursor.original_query_projection.as_ref().unwrap_or(&Value::Null);
 // When the original, fully interpreted question has an exact attributed
 // answer, enumerating every unrelated source consequence is not required.
 // The complete certified closure remains available for follow-up reasoning.
 let direct_question=question["actualExactSourceRelativeResult"]==true&&question["actualOriginalNativeQuestionReading"]["meaning"]["explain"]!=true&&request["originalRequestContract"]["candidateObligations"].as_array().is_some_and(|v|v.len()==1);
 let projection_complete=!direct_question;let missing_complete=!direct_question;
 if !direct_question{
    let available=memory.saturating_sub(final_inventory_extent.saturating_mul(2));
    if available==0{return Ok((None,Some(json!({"kind":"memory","minimumMemoryBytes":final_inventory_extent.saturating_mul(2).saturating_add(1024),"actualOriginalVerifiedArgumentClosureRetained":true}))));}
    if let Some(mut blocker)=cursor.projection.advance(state,origins,available,work,c)?{if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(final_inventory_extent.saturating_mul(2).saturating_add(n));}return Ok((None,Some(blocker)));}
 }
 let projection=std::mem::take(&mut cursor.projection);let consequences=projection.consequences;let contradictions=projection.contradictions;let gaps=projection.gaps;let paragraphs=projection.paragraphs;
 if consequences.is_empty()&&contradictions.is_empty()&&gaps.is_empty()&&cursor.original_query_projection.as_ref().is_none_or(|p|p["actualScopedOriginalQueryResults"].as_array().is_none_or(Vec::is_empty)&&p["actualExplicitGroundOpposition"].as_array().is_none_or(Vec::is_empty)&&p["actualCrossScopeIdentityUnresolved"].as_array().is_none_or(Vec::is_empty)){return Ok((Some(Value::Null),None));}
 Ok((Some(json!({"schema":"asterion.control.original-document-argument-network/1","originalConditionalFactCount":state.bases.len(),"originalConditionalRuleCount":state.rules.len(),"independentNativeCertificateReplay":proof_receipt,"actualRuleClosureComplete":state.complete(),"boundedSourceClosure":{"actualClosureWork":state.work,"beliefCount":state.beliefs.len(),"omittedOriginalRows":0},"actualCanonicalProofNodeInventory":state.beliefs,"actualOriginalQuestionProjection":cursor.original_query_projection,"actualOriginalPassageWitnessInventory":origins,"actualAllConditionalConsequencesProjected":projection_complete,"actualMissingPremiseSearchComplete":missing_complete,"actualProjectionPhysicallyDeferred":false,"actualNonRequestedArgumentExpansionDeferred":direct_question,"actualIndependentQuestionProofReusedWithoutUnrelatedClosureProjection":direct_question,"actualConditionalConsequences":consequences,"actualContradictoryArgumentRoutes":contradictions,"sourcePremiseInvestigationCandidates":gaps,"paragraphs":paragraphs,"sourceClaimsNotWorldFacts":true,"originalSourceObjectiveFacetTraceNotFulfillment":true,"externalEffectsAuthorized":false})),None))
}
