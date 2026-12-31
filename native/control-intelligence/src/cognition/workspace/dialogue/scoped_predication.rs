//! Complete source-owned finite predication with compositional operand
//! descriptions, clause qualifiers, tense and sentential negation. The
//! native relation is an attributed scoped proposition, never a flattened
//! assertion that every participant, embedded clause or event occurred.
use super::*;
#[path="scoped_predication/evaluation.rs"] pub(super) mod evaluation;
#[path="scoped_predication/revision.rs"] mod revision;
#[path="scoped_predication/revision_alignment.rs"] mod revision_alignment;
#[path="scoped_predication/historical_revision.rs"] mod historical_revision;
#[path="scoped_predication/revision_choice.rs"] mod revision_choice;
#[path="scoped_predication/concept_projection.rs"] mod concept_projection;
#[path="scoped_predication/surface.rs"] pub(super) mod surface;
#[path="scoped_predication/canonical_surface.rs"] mod canonical_surface;
#[path="scoped_predication/nested_query.rs"] mod nested_query;
#[path="scoped_predication/nominal_coordination.rs"] pub(super) mod nominal_coordination;
#[path="scoped_predication/operand_semantics.rs"] mod operand_semantics;
#[path="scoped_predication/relative_query.rs"] pub(super) mod relative_query;
pub(super) fn native_surface_order_roots(s:&Interaction)->BTreeSet<String>{canonical_surface::roots(s)}
pub(super) fn surviving_native_surface_orders(s:&Interaction,removed:&BTreeSet<String>)->Value{canonical_surface::surviving(s,removed)}
const PREDICATE:&str="source_scoped_predication";
const SCHEMA:&str="asterion.control.complete-source-scoped-predication/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn tag(n:&Value)->&str{n["tag"].as_str().unwrap_or("")}
fn span(n:&Value)->Option<(usize,usize)>{Some((n["byteSpan"][0].as_u64()?.try_into().ok()?,n["byteSpan"][1].as_u64()?.try_into().ok()?))}
fn feature<'a>(tag:&'a str,key:&str)->Option<&'a str>{tag.split('|').find_map(|r|r.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v))}
fn normalized(value:&str)->String{value.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn words(forms:&BTreeMap<String,Value>)->Vec<String>{let actual=forms.iter().filter(|(_,r)|r["basis"]!="exact-original-surface").map(|(w,_)|w.clone()).collect::<BTreeSet<_>>();if actual.is_empty(){forms.keys().cloned().collect()}else{actual.into_iter().collect()}}
fn lexical_identity(language:&str,forms:&BTreeMap<String,Value>)->Value{json!({"language":language,"alternatives":words(forms)})}
fn nonempty(v:&Value)->bool{v.as_array().is_some_and(|v|!v.is_empty())}
type ResolvedReference=Option<Result<(Value,Value),Value>>;
// Distinct source-native resolution paths may independently support a
// referent. Agreement is useful evidence; competing entities or unfinished
// class search remain explicit, never a preferred answer-based selection.
fn merge_nominal_readings(first:ResolvedReference,second:ResolvedReference)->ResolvedReference{
 if first.is_none(){return second;}if second.is_none(){return first;}let mut candidates=BTreeMap::<String,(Value,Vec<Value>)>::new();let mut gaps=vec![];let mut original_failures=vec![];
 for reading in [first,second].into_iter().flatten(){match reading{Ok((entity,witness))=>{let key=entity.to_string();let row=candidates.entry(key).or_insert((entity,vec![]));if !row.1.contains(&witness){row.1.push(witness);}},Err(witness)=>{original_failures.push(witness.clone());let incomplete=witness["actualDescriptionResourceGap"].is_string()||witness["actualAllEligibleClassMembersPreserved"]==false;let options=witness["options"].as_array().cloned().unwrap_or_default();let mut known=0;for(name,proof)in witness["sourceWitnesses"].as_object().into_iter().flat_map(|m|m.iter()){let entity=proof.get("entity").cloned().unwrap_or_else(||json!(name));let row=candidates.entry(entity.to_string()).or_insert((entity,vec![]));if !row.1.contains(proof){row.1.push(proof.clone());}known+=1;}if incomplete||options.len()>known{gaps.push(witness);}}}}
 if candidates.len()==1&&gaps.is_empty(){let (_, (entity,witnesses))=candidates.into_iter().next().unwrap();let mut proof=witnesses.first().cloned().unwrap_or(Value::Null);if witnesses.len()>1&&proof.is_object(){proof["actualIndependentCompatibleSourceReferenceWitnesses"]=json!(witnesses);}return Some(Ok((entity,proof)));}
 Some(Err(json!({"kind":"joint-source-nominal-reference-ambiguity","options":candidates.values().map(|(v,_)|v).collect::<Vec<_>>(),"actualSourceReferenceCandidateWitnesses":candidates,"actualUnresolvedSourceReferenceSearches":gaps,"actualOriginalIndependentReferenceFailures":original_failures,"actualDistinctEligibleEntitiesPreserved":true})))
}
#[derive(Default)]struct ReferenceMemo{rows:BTreeMap<String,ResolvedReference>,extent:u64,hits:u64,misses:u64}
type SharedReferenceMemo=std::rc::Rc<std::cell::RefCell<ReferenceMemo>>;
#[derive(Clone)]struct Clause{roles:Vec<Value>,scope:Value,negative:bool,root:u64,all_semantic_qualifiers_known:bool,complex:bool}
struct Composer<'a>{s:&'a Interaction,text:&'a str,surface_replay:bool,desired_scope:bool,model:&'a control_language_structure::StructureModel,pack:Option<&'a control_language_structure::multilingual_pack::Pack>,nodes:&'a [Value],index:BTreeMap<u64,usize>,children:BTreeMap<u64,Vec<u64>>,covered:BTreeSet<u64>,active:BTreeSet<u64>,forms:BTreeMap<u64,BTreeMap<String,Value>>,witnesses:Vec<Value>,reference_memo:Option<SharedReferenceMemo>,query_binders:BTreeMap<u64,nested_query::Binder>,memory:u64,remaining:u64,ask:bool,repair_end:Option<usize>,repair_witness:Value,c:&'a AtomicBool}
impl Composer<'_>{
 fn node(&self,i:u64)->Option<Value>{self.index.get(&i).and_then(|offset|self.nodes.get(*offset)).cloned()}
 fn kids(&self,i:u64)->Vec<u64>{self.children.get(&i).cloned().unwrap_or_default()}
 fn claim(&mut self,i:u64)->Result<bool,String>{if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: original scoped predication".into());}if self.remaining==0{return Err("E_RESOURCE: original scoped predication work grant".into());}self.remaining-=1;let Some(n)=self.node(i)else{return Ok(false);};let Some((a,b))=span(&n)else{return Ok(false);};if a>=b||self.text.get(a..b)!=n["surface"].as_str(){return Ok(false);}Ok(self.covered.insert(i))}
 fn forms(&mut self,i:u64)->Result<BTreeMap<String,Value>,String>{if let Some(row)=self.forms.get(&i){return Ok(row.clone());}let n=self.node(i).ok_or("E_SOURCE: scoped source token")?;let mut forms=source_lexical_forms::token_forms(self.model,&n,self.memory)?;
  if let Some(pack)=self.pack.filter(|_|matches!(pos(&n),"VERB"|"AUX")&&(feature(tag(&n),"VerbForm")==Some("Fin")||feature(tag(&n),"Tense").is_some()&&feature(tag(&n),"Mood").is_some())){
   let raw=n["surface"].as_str().unwrap_or("").to_lowercase();let mood=feature(tag(&n),"Mood").map(|v|if v=="Int"{"Ind"}else{v});
   match control_language_structure::multilingual_surface::finite_role_candidates(&pack.surface,&raw,pack.finite_source_lemmas.get(&raw),feature(tag(&n),"Person"),feature(tag(&n),"Number"),feature(tag(&n),"Tense"),mood,self.memory/2,self.c){
    Ok(rows)=>{for row in rows{if let Some(lemma)=row["lemma"].as_str(){let item=forms.entry(lemma.into()).or_insert_with(||json!({"basis":"native-source-qualified-finite-paradigm","actualOriginalSurface":n["surface"],"sourceSemanticRevision":self.model.revision}));if item["basis"]=="exact-original-surface"{item["basis"]=json!("native-source-qualified-finite-paradigm");}let domain=item.as_object_mut().ok_or("E_STATE: source finite lexical record")?.entry("actualSourceQualifiedFiniteParadigmAlternatives").or_insert_with(||json!([]));if let Some(v)=domain.as_array_mut(){if !v.contains(&row){v.push(row);}}}}},
    Err(e) if e.starts_with("E_RESOURCE")=>self.witnesses.push(json!({"actualOriginalFiniteMorphologySourceDeferred":true,"actualOriginalToken":n,"reason":e,"lemmaOrScopeNotRefuted":true})),Err(e)=>return Err(e),
   }
  }self.forms.insert(i,forms.clone());Ok(forms)}
 fn source_span(&self,ids:&BTreeSet<u64>)->Option<Value>{let mut a=usize::MAX;let mut b=0usize;for i in ids{let(x,z)=span(&self.node(*i)?)?;a=a.min(x);b=b.max(z);}if a>=b||self.text.get(a..b).is_none(){None}else{Some(json!([a,b]))}}
 fn exact_tree(&mut self,i:u64,skip:&BTreeSet<u64>)->Result<Option<Value>,String>{if skip.contains(&i){return Ok(None);}if !self.active.insert(i)||!self.claim(i)?{return Ok(None);}let n=self.node(i).unwrap();let forms=self.forms(i)?;let identity=lexical_identity(&self.model.language,&forms);let mut children=vec![];for k in self.kids(i){if skip.contains(&k){continue;}let Some(row)=self.exact_tree(k,skip)?else{return Ok(None);};children.push(row);}self.active.remove(&i);children.sort_by_key(Value::to_string);
  let mut canonical=json!({"relation":rel(&n),"partOfSpeech":pos(&n),"lexicalIdentity":identity,"sourceGrammaticalFeatures":tag(&n).split('|').skip(1).filter(|v|v.starts_with("Polarity=")||v.starts_with("Mood=")||v.starts_with("Tense=")||v.starts_with("Aspect=")||v.starts_with("Number=")||v.starts_with("Case=")||v.starts_with("PronType=")).collect::<Vec<_>>(),"children":children});if let Some(b)=self.query_binders.get(&i).filter(|b|b.path.len()>1&&b.interrogative==i){canonical["actualRequestedNestedRole"]=json!({"var":b.variable});}self.witnesses.push(json!({"actualOriginalModifierToken":n,"actualSourceLexicalForms":forms,"actualCanonicalModifier":canonical}));Ok(Some(canonical))
 }
 fn resolved_reference(&self,node:&Value,raw:&str,slot:usize,pronoun:bool)->Result<ResolvedReference,String>{
  // Exact original source token/role and unchanged owned context only.
  // Cache alternatives and unresolved references too, but never across
  // a changed utterance, project, native revision or correction.
  let mut anchors=json!(self.nodes.iter().filter(|n|pos(n)=="PROPN"&&n["id"]!=node["id"]&&matches!(rel(n).split(':').next(),Some("nsubj"|"obj"|"iobj"|"obl"))&&id(n).is_some_and(|i|self.kids(i).iter().all(|k|self.node(*k).is_some_and(|v|matches!(rel(&v).split(':').next(),Some("punct"|"case")))))).filter_map(|n|n["surface"].as_str().map(|name|json!({"entity":normalized(name),"actualOriginalIndependentRoleToken":n}))).collect::<Vec<_>>());
  let key=digest("control.scoped-native-request-local-reference",&json!([self.s.source,self.s.source_text_origin_offset,asterion_store::persistence::hash(self.text.as_bytes()),self.s.knowledge.revision,self.model.revision,super::super::meaning_context::project_identity(self.s),node,raw,slot,self.ask,pronoun,anchors,node["head"].as_u64().and_then(|i|self.node(i))]))?;
  if let Some(cache)=&self.reference_memo{let mut cache=cache.borrow_mut();if let Some(row)=cache.rows.get(&key).cloned(){cache.hits=cache.hits.saturating_add(1);return Ok(row);}}

  if pronoun{if let Some(target)=id(node){anchors=super::referent_context::role_context::qualify(self.s,self.model,self.nodes,target,self.text,&anchors,self.memory,Some(self.c));}}

  let value=if pronoun{if self.model.language=="en"{role_discourse::resolve_original_occurrence_scoped_cancelable(self.s,node,slot,&anchors,Some(self.c)).or_else(||role_discourse::pronoun_resolution(self.s,raw,slot,self.ask)).map(|r|r.map(|w|(w["entity"].clone(),w)))}else if let Some(pack)=self.pack{multilingual_references::resolve_in_source_scoped_cancelable(self.s,node,&pack.surface,slot,self.text,&anchors,Some(self.c))}else{None}}
   else{role_discourse::nominal_resolution(self.s,raw,slot,self.ask).map(|r|r.map(|w|(w["entity"].clone(),w)))};
  if let Some(cache)=&self.reference_memo{let mut cache=cache.borrow_mut();cache.misses=cache.misses.saturating_add(1);let extent=crate::cognition::workspace::serialized_extent(&value)?.saturating_mul(8).saturating_add(128);if cache.extent.saturating_add(extent)<=self.memory/16{cache.extent=cache.extent.saturating_add(extent);cache.rows.insert(key,value.clone());}}
  Ok(value)
 }
 /// A prior nominal description is a genuine discourse referent even
 /// when it is not a named scalar world entity. Re-open the exact live
 /// source fact and preserve its complete typed operand. A grammatical
 /// number alone never selects a description across unrelated topics.
 fn descriptive_reference(&mut self,node:&Value,slot:usize,resolution:&ResolvedReference)->Result<Option<(Value,Value)>,String>{
  if slot>1||!registered_utterance(&self.s.source)||self.surface_replay{return Ok(None);}
  if matches!(resolution,Some(Ok(_)))||matches!(resolution,Some(Err(v))if v["options"].as_array().is_some_and(|v|!v.is_empty())){return Ok(None);}
  let form=node["surface"].as_str().unwrap_or("").to_lowercase();let declared_person=feature(tag(node),"Person");let declared_number=feature(tag(node),"Number");
  let inventory=if let Some(pack)=self.pack{&pack.surface}else if self.model.language=="en"{control_language_structure::compositional_surface::original_surface_inventory()?}else{return Ok(None);};
  let mut profiles=BTreeSet::<(String,String)>::new();
  for(key,count)in inventory["pronounProfiles"][&form].as_object().into_iter().flatten(){let Some((person,number))=key.split_once(':')else{continue;};if count.as_u64().unwrap_or(0)>0&&declared_person.is_none_or(|x|x==person)&&declared_number.is_none_or(|x|x==number){profiles.insert((person.into(),number.into()));}}
  if profiles.is_empty()||profiles.iter().any(|(person,_)|person!="3"){return Ok(None);}
  let requested_numbers=profiles.iter().filter(|(_,n)|matches!(n.as_str(),"Sing"|"Plur")).map(|(_,n)|n.clone()).collect::<BTreeSet<_>>();
  let role=if slot==0{"subject"}else{"object"};
  if !matches!((role,rel(node).split(':').next()),("subject",Some("nsubj"))|("object",Some("obj"))){return Ok(None);}
  let root_forms=if let Some(root)=node["head"].as_u64().filter(|v|self.index.contains_key(v)){self.forms(root)?}else{BTreeMap::new()};
  let prefix_end=super::exact_source_slice_offset(self.s,self.text).and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).or_else(||self.repair_end.filter(|v|self.text==self.s.text&&*v>0));
  let prefix=prefix_end.and_then(|z|self.s.text.get(..z)).unwrap_or("");
  let mut topic_forms=BTreeMap::<String,Value>::new();
  for word in prefix.split(|c:char|!c.is_alphabetic()).filter(|v|!v.is_empty()){
   if self.remaining==0{return Ok(None);}self.remaining-=1;
   let forms=source_lexical_forms::surface_forms(self.model,word,self.memory)?;
   for(lemma,proof)in forms{topic_forms.entry(lemma).or_insert_with(||json!({"actualOriginalTopicWord":word,"actualOriginalFormEvidence":proof}));}
  }
  let mut inter=control_language_structure::interlingual_bank::Bank::new(self.memory/2);
  let mut english=control_language_structure::lexical_knowledge::Bank::new(self.memory/2);
  let mut candidates=BTreeMap::<(String,String), (Value,Value)>::new();
  for record in self.s.discourse["groundedDiscourseHistory"].as_array().into_iter().flatten(){
   let Some(source)=record["utteranceSource"].as_str().filter(|v|registered_utterance(v)&&*v!=self.s.source)else{continue;};
   for item in record["atoms"].as_array().into_iter().flatten(){
    if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: scoped descriptive antecedent".into());}if self.remaining==0{return Ok(None);}self.remaining-=1;
    let Ok(atom)=decode::<Atom>(&item["atom"],"live source descriptive antecedent")else{continue;};
    if atom.predicate!=PREDICATE{continue;}let Some(frame)=atom.arguments.get(1)else{continue;};let Some(predicate)=atom.arguments.first()else{continue;};
    let prior_language=predicate["language"].as_str().unwrap_or("");
    for witness in item["witnesses"].as_array().into_iter().flatten(){
     let Some(fact)=self.s.knowledge.bases.iter().find(|f|witness["id"]==f.id&&witness["atom"]==json!(f.atom)&&f.atom==atom&&witness["sources"]==json!(f.sources)&&f.sources.iter().any(|v|v==source)&&f.valid.contains(self.s.time)&&!f.epistemic.conditional())else{continue;};
     for prior in frame["roles"].as_array().into_iter().flatten().filter(|r|r["role"]==role){
      let operand=&prior["operand"];if !operand["mode"].as_str().is_some_and(|m|m.ends_with("description"))||!operand["term"].is_object(){continue;}
      if operand["grammaticalNumber"].as_str().is_some_and(|n|!requested_numbers.is_empty()&&!requested_numbers.contains(n)){continue;}
      let predicate_match=prior_language==self.model.language&&predicate["lemma"].as_str().is_some_and(|lemma|root_forms.contains_key(lemma));
      let mut topics=Vec::<Value>::new();
      for old in operand["head"]["alternatives"].as_array().into_iter().flatten().filter_map(Value::as_str){
       for(lemma,witness)in &topic_forms{
        if self.remaining==0{return Ok(None);}self.remaining-=1;
        if prior_language==self.model.language&&lemma==old{topics.push(witness.clone());continue;}
        if prior_language==self.model.language||!matches!(prior_language,"en"|"fr"|"de"|"ja"){continue;}
        match super::cross_context_correction::nominal_equivalence_between_measured(&self.model.language,prior_language,lemma,old,&mut inter,&mut english,&mut self.remaining,self.c){
         Ok(Some(alignment))=>topics.push(json!({"actualOriginalTopicForm":witness,"actualIndependentNominalAlignment":alignment})),
         Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)
        }
       }
      }
      if !predicate_match&&topics.is_empty(){continue;}
      let receipt=json!({"actualIndependentlyRetainedScopedDescriptionReference":true,"actualOriginalPronoun":node,"actualOriginalPronounProfiles":profiles,"actualOriginalRequestedNumberAlternatives":requested_numbers,"actualOriginalDescriptionNumber":operand["grammaticalNumber"],"actualDescriptionNumberNotIndependentlyEstablished":operand["grammaticalNumber"].is_null(),"actualExactOriginalSourceFactId":fact.id,"actualExactOriginalSourceAtom":fact.atom,"actualOriginalLiveDescriptionOperand":operand,"actualSameOriginalPredicateProven":predicate_match,"actualOriginalExplicitTopicAlignments":topics,"actualOriginalTopicPrefix":prefix,"referenceSources":fact.sources,"actualNoWorldEntityIdentityInvented":true});
      candidates.entry((fact.id.clone(),role.into())).or_insert((operand.clone(),receipt));
     }
    }
   }
  }
  if candidates.len()!=1{return Ok(None);}
  Ok(candidates.into_values().next())
 }
 fn nominal(&mut self,i:u64,outer_cases:&BTreeSet<u64>,slot:usize)->Result<Option<Value>,String>{if nominal_coordination::applies(self,i,outer_cases){return nominal_coordination::compose(self,i,outer_cases,slot);}let Some(n)=self.node(i)else{return Ok(None);};if !matches!(pos(&n),"NOUN"|"PROPN"|"PRON"|"NUM"|"ADJ"|"ADV"){return Ok(None);}if !self.claim(i)?{return Ok(None);}let before=self.covered.clone();let forms=self.forms(i)?;let mut descriptors=vec![];let mut simple_ids=BTreeSet::from([i]);let mut interrogative=self.ask&&(tag(&n).contains("PronType=Int")||tag(&n).contains("Mood=Int"));let mut definiteness=None::<String>;let mut nontrivial=false;
  for child in self.kids(i){if outer_cases.contains(&child){continue;}let t=self.node(child).unwrap();let relation=rel(&t).split(':').next().unwrap_or("");if relation=="punct"{if !self.claim(child)?{return Ok(None);}continue;}if relation=="det"&&feature(tag(&t),"Definite").is_some()&&!tag(&t).contains("Polarity=Neg")&&!tag(&t).contains("PronType=Int")&&self.kids(child).is_empty(){if !self.claim(child)?{return Ok(None);}definiteness=feature(tag(&t),"Definite").map(str::to_owned);simple_ids.insert(child);continue;}
   if relation=="det"&&tag(&t).contains("PronType=Int")&&self.ask&&self.kids(child).is_empty(){if !self.claim(child)?{return Ok(None);}interrogative=true;simple_ids.insert(child);continue;}
   if !matches!(relation,"compound"|"flat"|"fixed"|"det"|"amod"|"nummod"|"nmod"|"acl"|"appos"|"case"|"advmod"|"conj"|"cc"){return Ok(None);}
   let start=self.covered.clone();let Some(descriptor)=self.exact_tree(child,&BTreeSet::new())?else{return Ok(None);};let child_ids=self.covered.difference(&start).copied().collect::<BTreeSet<_>>();if matches!(relation,"flat"|"fixed")&&pos(&n)=="PROPN"{simple_ids.extend(child_ids);}else{nontrivial=true;}descriptors.push(descriptor);
  }
  let mut ids=self.covered.difference(&before).copied().collect::<BTreeSet<_>>();ids.insert(i);let Some(source_span)=self.source_span(&ids)else{return Ok(None);};let a=source_span[0].as_u64().unwrap()as usize;let b=source_span[1].as_u64().unwrap()as usize;let raw=self.text.get(a..b).unwrap_or("");let lexical=lexical_identity(&self.model.language,&forms);descriptors.sort_by_key(Value::to_string);
  let mut reference=Value::Null;let mut mode="source-description";let mut value=Value::Null;
  if interrogative{let binder=self.query_binders.get(&i);if binder.is_none()&&!self.query_binders.is_empty(){return Ok(None);}mode="query-variable";value=json!({"var":binder.map(|b|b.variable.as_str()).unwrap_or("answer")});}
  else if pos(&n)=="PRON"&&self.surface_replay{
   let surface=n["surface"].as_str().unwrap_or("").to_lowercase();
   let actual_person=feature(tag(&n),"Person");let actual_number=feature(tag(&n),"Number");
   let mut interpretations=BTreeSet::<(String,String)>::new();
   if let Some(pack)=self.pack{
    let original=control_language_structure::source_morphosyntax::token_profiles(pack,&n,self.memory/4)?;
    for (profile,count) in pack.surface["pronounProfiles"][&surface].as_object().into_iter().flatten(){let Some((person,number))=profile.split_once(':')else{continue;};if count.as_u64().unwrap_or(0)==0||actual_person.is_some_and(|p|p!=person)||actual_number.is_some_and(|v|v!=number){continue;}
     if let Some(original)=&original{if !original["actualOriginalRoleCompatibleProfiles"].as_array().is_some_and(|v|v.iter().any(|r|r["relation"].as_str().is_some_and(|v|v.split(':').next()==rel(&n).split(':').next())&&r["features"]["Person"].as_str().is_some_and(|v|v.split(',').any(|p|p==person))&&r["features"]["Number"].as_str().is_some_and(|v|v.split(',').any(|p|p==number)))){continue;}}
     interpretations.insert((person.into(),number.into()));
    }
   }else if let (Some(p),Some(n))=(actual_person,actual_number){interpretations.insert((p.into(),n.into()));}
   else if self.model.language=="en"{
    let inventory=control_language_structure::compositional_surface::original_surface_inventory()?;
    for (profile,count) in inventory["pronounProfiles"][&surface].as_object().into_iter().flatten(){let Some((person,number))=profile.split_once(':')else{continue;};if count.as_u64().unwrap_or(0)==0||actual_person.is_some_and(|p|p!=person){continue;}let number=if number=="_"&&person=="2"&&actual_number.is_none(){"Sing"}else{number};if matches!(person,"1"|"2")&&actual_number.is_none_or(|n|n==number){interpretations.insert((person.into(),number.into()));}}
   }
   if interpretations.len()!=1{return Ok(None);}let (person,number)=interpretations.into_iter().next().unwrap();
   if !matches!(person.as_str(),"1"|"2")||number!="Sing"{return Ok(None);}
   value=json!(if person=="1"{"you"}else{"i"});reference=json!({"actualGeneratedSpeakerPerspective":true,"actualGeneratedOriginalGrammaticalRole":n,"actualGeneratedOriginalPerson":person,"actualGeneratedOriginalNumber":number,"actualReversibleSpeakerAddresseeMapping":true});mode="source-resolved-entity";
  }
  else if pos(&n)=="PRON"{let surface=n["surface"].as_str().unwrap_or("");let resolved=self.resolved_reference(&n,surface,slot,true)?;if let Some((operand,witness))=self.descriptive_reference(&n,slot,&resolved)?{let envelope=json!({"actualCanonicalOperand":operand,"actualOriginalRoleHead":n,"actualOriginalRoleSourceSpan":source_span,"actualOriginalRoleTokenIds":ids,"actualReferenceWitness":witness,"actualSourceRoleDescriptionNotUnqualifiedIdentity":true});self.witnesses.push(envelope.clone());return Ok(Some(envelope));}if let Some(Ok((entity,witness)))=resolved{value=entity;reference=witness;mode="source-resolved-entity";}else if self.model.language=="en"&&matches!(feature(tag(&n),"Person"),Some("1"|"2")){let Ok(entity)=open_frame_term(self.s,surface,slot,self.ask)else{return Ok(None);};value=entity;reference=json!({"actualOriginalParticipantPerspective":true,"actualSourcePronounPerson":feature(tag(&n),"Person"),"actualOriginalSourcePronoun":n});mode="source-resolved-entity";}else{return Ok(None);}}
  else if pos(&n)=="PROPN"{let mut name=simple_ids.iter().filter_map(|id|self.node(*id)).filter(|n|pos(n)!="DET").collect::<Vec<_>>();name.sort_by_key(|r|span(r).map(|v|v.0));let name=name.iter().filter_map(|n|n["surface"].as_str()).collect::<Vec<_>>().join(" ");if name.is_empty(){return Ok(None);}value=json!(normalized(&name));mode="named-entity";}
  else if pos(&n)=="NUM"{let raw=n["surface"].as_str().unwrap_or("");value=serde_json::from_str::<Value>(raw).ok().filter(Value::is_number).unwrap_or_else(||json!(normalized(raw)));mode="source-literal";}
  else if !self.surface_replay&&pos(&n)=="NOUN"{
   let demonstrative=self.kids(i).iter().filter_map(|k|self.node(*k)).any(|t|rel(&t)=="det"&&feature(tag(&t),"PronType")==Some("Dem"));if demonstrative&&definiteness.is_none(){definiteness=Some("Def".into());}let referential=definiteness.as_deref()==Some("Def")||demonstrative;
   let ordinary=if self.model.language=="en"&&!nontrivial{self.resolved_reference(&n,&raw.to_lowercase(),slot,false)?}else if self.model.language!="en"&&referential{self.pack.and_then(|pack|multilingual_references::resolve_nominal(self.s,self.nodes,&n,&pack.surface,slot,self.text,raw,&source_span,&ids,Some(self.c),true))}else{None};
   let alias=if referential{let actual_slot=super::semantic_context::native_role_slot(rel(&n)).unwrap_or(slot);super::semantic_context::scoped_nominal_alias_resolution(self.s,raw,&self.model.language,actual_slot,&source_span).map(|r|r.map(|w|(w["entity"].clone(),w)))}else{None};
   match merge_nominal_readings(ordinary,alias){Some(Ok((entity,witness)))=>{value=entity;reference=witness;mode="source-resolved-entity";},Some(Err(witness))=>{reference=witness;},None=>{}}
  }
  if value.is_null(){if definiteness.as_deref()==Some("Ind"){mode="existential-description";}else if definiteness.as_deref()==Some("Def"){mode="definite-description";}else{mode="source-bare-description";}value=json!({"descriptionHead":lexical,"descriptionConstraints":descriptors});}
  let semantic_head=if matches!(mode,"named-entity"|"source-resolved-entity"|"source-literal")||mode=="query-variable"&&pos(&n)=="PRON"{Value::Null}else{lexical.clone()};let operand=json!({"mode":mode,"term":value,"head":semantic_head,"constraints":descriptors,"display":raw,"grammaticalNumber":if self.surface_replay&&reference["actualGeneratedSpeakerPerspective"]==true{reference["actualGeneratedOriginalNumber"].clone()}else{json!(feature(tag(&n),"Number"))},"actualNominalHeadPartOfSpeech":pos(&n)});
  let envelope=json!({"actualCanonicalOperand":operand,"actualOriginalRoleHead":n,"actualOriginalRoleSourceSpan":source_span,"actualOriginalRoleTokenIds":ids,"actualReferenceWitness":reference,"actualSourceRoleDescriptionNotUnqualifiedIdentity":mode.ends_with("description")});self.witnesses.push(envelope.clone());Ok(Some(envelope))
 }
 fn negative_scope(&mut self,markers:&[u64])->Result<Option<(bool,Value)>,String>{if markers.is_empty(){return Ok(Some((false,Value::Null)));}let language=self.model.language.as_str();let rows=markers.iter().filter_map(|i|self.node(*i)).collect::<Vec<_>>();let source=rows.iter().filter_map(|n|n["surface"].as_str().map(str::to_lowercase)).collect::<BTreeSet<_>>();let qualified=if language=="en"{rows.len()==1&&rows.iter().all(|n|rel(n)=="neg"||tag(n).contains("Polarity=Neg")||matches!(n["surface"].as_str(),Some("not"|"n't")))}else if language=="fr"{source.contains("pas")&&source.iter().all(|v|matches!(v.as_str(),"pas"|"ne"|"n'"))}else if language=="de"{rows.len()==1&&rows.iter().all(|n|tag(n).contains("Polarity=Neg")&&self.pack.is_some_and(|p|p.surface["negativeForms"].get(n["surface"].as_str().unwrap_or("").to_lowercase().as_str()).is_some()))}else{rows.len()==1&&rows.iter().all(|n|tag(n).contains("Polarity=Neg"))};if !qualified{return Ok(None);}for &i in markers{if !self.claim(i)?{return Ok(None);}}Ok(Some((true,json!({"actualOriginalNegationTokens":rows,"actualSententialNegationScopeOnly":true}))))}
 fn clause(&mut self,root:u64)->Result<Option<Clause>,String>{let Some(n)=self.node(root)else{return Ok(None);};if pos(&n)!="VERB"||tag(&n).contains("Mood=Imp")&&!self.desired_scope||!self.active.insert(root)||!self.claim(root)?{return Ok(None);}let root_mood=feature(tag(&n),"Mood").filter(|v|!matches!(*v,"Ind"|"Int")).map(str::to_owned);if root_mood.is_some()&&!self.ask&&!self.desired_scope{return Ok(None);}let mut roles=vec![];let mut auxiliary=vec![];let mut modifiers=vec![];let mut nested=vec![];let mut particles=vec![];let mut negative_markers=vec![];let mut tense=BTreeSet::new();let mut aspect=BTreeSet::new();let mut finite=tag(&n).contains("VerbForm=Fin")||feature(tag(&n),"Tense").is_some()&&feature(tag(&n),"Mood")==Some("Ind");if let Some(t)=feature(tag(&n),"Tense"){tense.insert(t.to_owned());}if let Some(t)=feature(tag(&n),"Aspect"){aspect.insert(t.to_owned());}let mut complex=root_mood.is_some();let mut all_known=true;let passive=self.kids(root).iter().filter_map(|i|self.node(*i)).any(|t|rel(&t)=="nsubj:pass"||rel(&t)=="aux:pass");
  for child in self.kids(root){let t=self.node(child).unwrap();let relation=rel(&t);let primary=relation.split(':').next().unwrap_or("");let surface=t["surface"].as_str().unwrap_or("").to_lowercase();match primary{
   "punct"=>{if !self.claim(child)?{return Ok(None);}},
   "aux"=>{if !self.claim(child)?||!self.kids(child).is_empty(){return Ok(None);}finite|=tag(&t).contains("VerbForm=Fin")||feature(tag(&t),"Tense").is_some();if let Some(v)=feature(tag(&t),"Tense"){tense.insert(v.to_owned());}if let Some(v)=feature(tag(&t),"Aspect"){aspect.insert(v.to_owned());}let forms=self.forms(child)?;let actual=words(&forms);let do_support=self.model.language=="en"&&actual.iter().any(|v|v=="do")&&!passive;let pass_support=relation=="aux:pass";if !do_support&&!pass_support{complex=true;auxiliary.push(json!({"operator":lexical_identity(&self.model.language,&forms),"actualMorphologicalAspect":feature(tag(&t),"Aspect"),"actualMood":feature(tag(&t),"Mood")}));}self.witnesses.push(json!({"actualOriginalAuxiliary":t,"actualSourceLexicalForms":forms,"actualGrammaticalSupportOnly":do_support||pass_support}));},
   "compound" if relation=="compound:prt"=>{if !self.claim(child)?||!self.kids(child).is_empty(){return Ok(None);}let forms=self.forms(child)?;particles.push(lexical_identity(&self.model.language,&forms));complex=true;},
   "neg"|"advmod" if relation=="neg"||tag(&t).contains("Polarity=Neg")||self.pack.is_some_and(|p|p.surface["negativeForms"].get(&surface).is_some())||self.model.language=="en"&&matches!(surface.as_str(),"not"|"n't")=>{if !self.kids(child).is_empty(){return Ok(None);}negative_markers.push(child);},
   "nsubj"|"obj"|"iobj"|"obl"=>{let mut cases=BTreeSet::new();let mut case_terms=vec![];for k in self.kids(child){let v=self.node(k).unwrap();if rel(&v)=="case"{if !self.claim(k)?||!self.kids(k).is_empty(){return Ok(None);}cases.insert(k);let forms=self.forms(k)?;case_terms.push(lexical_identity(&self.model.language,&forms));}}
    let role=if relation=="nsubj:pass"{"object".into()}else if passive&&relation=="obl:agent"{"subject".into()}else{match primary{"nsubj"=>"subject".into(),"obj"=>"object".into(),"iobj"=>"indirect-object".into(),_=>{complex=true;format!("{}:{}",if relation=="obl:tmod"{"temporal"}else if relation=="obl:loc"{"location"}else{"oblique"},json!(case_terms))}}};if !cases.is_empty()&&primary!="obl"{return Ok(None);}let Some(operand)=self.nominal(child,&cases,if role=="subject"{0}else{1})?else{return Ok(None);};complex|=nonempty(&operand["actualCanonicalOperand"]["constraints"])||nominal_coordination::group(&operand["actualCanonicalOperand"]).is_some();roles.push(json!({"role":role,"operand":operand["actualCanonicalOperand"],"sourceWitness":operand}));},
   "advmod"|"discourse"=>{let Some(tree)=self.exact_tree(child,&BTreeSet::new())?else{return Ok(None);};if self.repair_end.is_some_and(|end|span(&t).is_some_and(|(_,b)|b<=end)){self.witnesses.push(json!({"actualBoundedOwnerRepairOperator":self.repair_witness,"actualOriginalRepairMarkerTree":tree,"repairOperatorNotPropositionModifier":true}));}else{modifiers.push(tree);complex=true;all_known=false;}},
   "ccomp"|"xcomp"|"advcl"|"csubj"|"conj"=>{let Some(tree)=self.exact_tree(child,&BTreeSet::new())?else{return Ok(None);};nested.push(json!({"role":relation,"actualEmbeddedSourceScope":tree,"embeddedWorldTruthNotAsserted":true}));complex=true;all_known=false;},
   _=>return Ok(None),
  }}
  let Some((negative,negation))=self.negative_scope(&negative_markers)?else{return Ok(None);};self.active.remove(&root);if !finite&&!(self.desired_scope&&matches!(feature(tag(&n),"VerbForm"),Some("Inf"|"Ger"|"Part")))||roles.is_empty()||!roles.iter().any(|r|r["role"]=="subject")&&!passive{return Ok(None);}complex|=roles.len()!=2||negative&&!modifiers.is_empty();let variables=roles.iter().flat_map(|r|semantic::variables(&r["operand"]["term"])).collect::<BTreeSet<_>>();if !self.ask&&!variables.is_empty(){return Ok(None);}if self.ask{let actual=roles.iter().flat_map(|r|semantic::variables(&r["operand"]["term"])).chain(nested.iter().flat_map(semantic::variables)).chain(modifiers.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();let overt=self.query_binders.values().map(|b|b.variable.clone()).collect::<BTreeSet<_>>();if !overt.is_subset(&actual)||roles.iter().filter(|r|r["operand"]["mode"]=="query-variable").count()>variables.len(){return Ok(None);}}
  let mut canonical_roles=roles.iter().map(|r|json!({"role":r["role"],"operand":r["operand"]})).collect::<Vec<_>>();canonical_roles.sort_by_key(Value::to_string);let mut scope=json!({"tenseAlternatives":tense,"aspectAlternatives":aspect,"auxiliaryOperators":auxiliary,"mandatorySourceModifiers":modifiers,"mandatoryEmbeddedClauseScopes":nested,"particleOperators":particles,"actualNegationAttachesToRoot":true});if let Some(mood)=root_mood{scope["actualFiniteRootMood"]=json!(mood);}self.witnesses.push(json!({"actualOriginalClauseRoot":n,"actualCompleteSourceRoleWitnesses":roles,"actualOriginalNegationQualification":negation,"actualCanonicalPassiveRoleAlternation":passive,"actualEmbeddedScopesNotWorldFacts":true}));Ok(Some(Clause{roles:canonical_roles,scope,negative,root,all_semantic_qualifiers_known:all_known,complex}))
 }
}

fn role_anchors(language:&str,lemma:&str,senses:&[Value],ids:&BTreeSet<String>,english:&mut control_language_structure::lexical_knowledge::Bank,memory:u64,c:&AtomicBool)->Result<BTreeSet<String>,String>{let mut out=BTreeSet::new();let Some(concept)=ids.first().filter(|_|ids.len()==1)else{return Ok(out);};if language=="en"{if english.original_verb_role_witness(lemma,concept,2,c)?.is_some(){out.insert(lemma.into());}return Ok(out);}let members=senses.iter().filter(|r|r["englishSourceSynset"].as_str()==Some(concept.as_str())).flat_map(|r|r["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(|v|v.to_lowercase().replace('_'," ")).collect::<BTreeSet<_>>();for member in members{if c.load(Ordering::Acquire){return Err("E_CANCELLED: scoped native role orientation".into());}let lookup=match control_language_structure::parallel_argument_runtime::lookup(language,lemma,&member,memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};let Some(rows)=lookup else{continue;};let documents=rows["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten().filter_map(|row|{let has=|role:&str|row["roles"].as_array().into_iter().flatten().any(|r|r["sourceRole"]==role&&r["targetRole"]==role&&(r["independentAnchor"].is_object()||r["independentIdentityWitness"].is_object()));if has("nsubj")&&has("obj"){row["document"].as_str()}else{None}}).collect::<BTreeSet<_>>();if documents.len()>=2&&english.original_verb_role_witness(&member,concept,2,c)?.is_some(){out.insert(member);}}Ok(out)}
struct Lexical{english:control_language_structure::lexical_knowledge::Bank,foreign:control_language_structure::interlingual_bank::Bank,memo:BTreeMap<(String,String,bool),Value>,frame_domains:BTreeMap<String,BTreeMap<String,Value>>,reference_memo:SharedReferenceMemo,memory:u64}
impl Lexical{fn new(memory:u64)->Self{Self{english:control_language_structure::lexical_knowledge::Bank::new(memory/4),foreign:control_language_structure::interlingual_bank::Bank::new(memory/3),memo:BTreeMap::new(),frame_domains:BTreeMap::new(),reference_memo:Default::default(),memory}}
 fn predicate(&mut self,language:&str,lemma:&str,binary_core:bool,c:&AtomicBool)->Result<Value,String>{let key=(language.into(),lemma.into(),binary_core);if let Some(row)=self.memo.get(&key){return Ok(row.clone());}let mut ids=BTreeSet::new();let mut source=vec![];let mut original_inventory=Value::Null;let complete=if language=="en"{for (id,_)in self.english.original_candidates(lemma,"v",c)?{ids.insert(id.clone());if let Some(v)=self.english.original_concept(&id,c)?{source.push(v);}}!ids.is_empty()}else{original_inventory=self.foreign.source_lemma_evidence(language,lemma,Some("VERB"),c)?;for v in self.foreign.english_senses(language,lemma,Some("VERB"),c)?{if let Some(id)=v["englishSourceSynset"].as_str(){ids.insert(id.into());source.push(v);}}let mapped=original_inventory["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();!ids.is_empty()&&ids==mapped&&original_inventory["originalUnmappedSourceSenseRows"].as_array().is_some_and(|v|v.is_empty())};let anchors=if binary_core&&complete{role_anchors(language,lemma,&source,&ids,&mut self.english,self.memory,c)?}else{BTreeSet::new()};let row=json!({"canonical":{"language":language,"lemma":lemma,"originalConceptIds":ids,"independentlyQualifiedCanonicalCoreRoleMembers":anchors},"actualOriginalLexicalConceptWitnesses":source,"actualOriginalForeignPredicateInventory":original_inventory,"actualOriginalPredicateSenseInventoryComplete":complete,"actualPartialOriginalPredicateLexicalKnowledge":!complete&&!ids.is_empty(),"sourceLexicalMeaningKnown":!ids.is_empty(),"actualCoreRoleOrientationNotGuessed":true});self.memo.insert(key,row.clone());Ok(row)}
}
pub(super) fn canonical_key(atom:&Atom)->String{let mut a=atom.clone();if let Some(predicate)=a.arguments.get_mut(0).and_then(Value::as_object_mut){predicate.remove("independentlyQualifiedCanonicalCoreRoleMembers");}if let Some(frame)=a.arguments.get_mut(1){if let Some(o)=frame.as_object_mut(){o.remove("actualOriginalSourceClauseDisplay");o.remove("actualSourceEventIdentity");o.remove("actualOriginalScopedTemporalDependencies");}if let Some(roles)=frame["roles"].as_array_mut(){for r in roles.iter_mut(){if let Some(operand)=r["operand"].as_object_mut(){operand.remove("display");operand.remove("actualNominalHeadPartOfSpeech");if matches!(operand.get("mode").and_then(Value::as_str),Some("named-entity"|"source-resolved-entity")){operand.insert("mode".into(),json!("exact-entity"));}}}roles.sort_by_key(Value::to_string);}}a.key()}

fn reference_roots(value:&Value,out:&mut BTreeSet<String>){match value{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"ownerSource"|"utteranceSource"|"referenceSources"|"sourceRoots"|"actualSourceRoots"|"supportSources"){for source in v.as_array().into_iter().flatten().filter_map(Value::as_str).chain(v.as_str()){if registered_utterance(source){out.insert(source.into());}}}if v.is_array()||v.is_object(){reference_roots(v,out);}},Value::Array(a)=>for v in a{reference_roots(v,out);},_=>{}}}
/// Original source valency supports a nonfinite complement independently
/// of the dependency hypothesis. A positive lexical frame is not proof of
/// a world event or universal verb sense, and an absent frame is unknown.
fn source_complement_frame_evidence(composer:&mut Composer<'_>,lex:&mut Lexical,c:&AtomicBool)->Result<Vec<Value>,String>{
 if composer.model.language!="en"{return Ok(vec![]);}
 let mut out=vec![];
 let eligible=composer.nodes.iter().filter(|n|rel(n)=="xcomp"&&pos(n)=="VERB"&&matches!(feature(tag(n),"VerbForm"),Some("Ger"|"Inf"))).cloned().collect::<Vec<_>>();
 for child in eligible{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original complement frame evidence".into());}
  let Some(child_id)=id(&child)else{continue;};let Some(parent_id)=child["head"].as_u64()else{continue;};let Some(parent)=composer.node(parent_id)else{continue;};
  let Some((a,z))=span(&child)else{continue;};let Some((p,q))=span(&parent)else{continue;};
  if pos(&parent)!="VERB"||q>a{continue;}
  let Some(form)=feature(tag(&child),"VerbForm")else{continue;};
  let mut admissible=true;
  for n in composer.kids(child_id).into_iter().filter_map(|i|composer.node(i)){
   let r=rel(&n).split(':').next().unwrap_or("");
   if matches!(r,"nsubj"|"csubj")||(r=="mark"&&!(form=="Inf"&&n["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("to")))){admissible=false;break;}
  }
  if !admissible{continue;}
  let suffix=if form=="Ger"{"-ger"}else{"-inf"};let parent_forms=composer.forms(parent_id)?;
  let mut domains=vec![];
  for lemma in words(&parent_forms){
   if !lex.frame_domains.contains_key(&lemma){
    let rows=match lex.english.original_verb_frame_domains(&lemma,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
    lex.frame_domains.insert(lemma.clone(),rows);
   }
   for (concept,domain) in &lex.frame_domains[&lemma]{
    if domain["originalFrameCodes"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|code|code.ends_with(suffix)){
     domains.push(json!({"actualOriginalParentLemma":lemma,"actualOriginalParentConcept":concept,"actualOriginalSourceFrameDomain":domain}));
    }
   }
  }
  if !domains.is_empty(){out.push(json!({"actualOriginalChildSpan":[a,z],"actualOriginalParentSpan":[p,q],"actualOriginalChildToken":child,"actualOriginalParentToken":parent,"actualOriginalSourceComplementMorphology":form,"actualOriginalSourceVerbFrameWitnesses":domains,"actualNoIndependentChildSubjectOrAdverbialMarker":true,"actualOriginalFrameSupportNotWorldTruth":true}));}
 }
 Ok(out)
}
fn candidate_graph_mode(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,g:&Value,rank:usize,grant:&Value,lex:&mut Lexical,repair:&Value,allow_simple:bool,desired_scope:bool,c:&AtomicBool)->Result<Vec<Value>,String>{let Some(nodes)=g["tokens"].as_array().filter(|v|!v.is_empty())else{return Ok(vec![]);};let roots=nodes.iter().filter(|r|r["head"]==0&&pos(r)=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(vec![]);};let Some(root_id)=id(root)else{return Ok(vec![]);};let ask=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|tag(n).contains("Mood=Int"));let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(i,n)in nodes.iter().enumerate(){let Some(id)=id(n)else{return Ok(vec![]);};if index.insert(id,i).is_some(){return Ok(vec![]);}if let Some(head)=n["head"].as_u64().filter(|v|*v!=0){children.entry(head).or_default().push(id);}}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut composer=Composer{s,text:&s.text,surface_replay:false,desired_scope,model,pack,nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),forms:BTreeMap::new(),witnesses:vec![],reference_memo:Some(lex.reference_memo.clone()),query_binders:nested_query::binders(nodes,ask),memory,remaining:grant["work"].as_u64().unwrap_or(0),ask,repair_end:repair["originalDelimitedScopeStart"].as_u64().and_then(|v|usize::try_from(v).ok()),repair_witness:repair.clone(),c};let Some(clause)=composer.clause(root_id)?else{return Ok(vec![]);};if composer.covered.len()!=nodes.len()||!clause.complex&&!allow_simple{return Ok(vec![]);}let forms=composer.forms(clause.root)?;let surface=root["surface"].as_str().unwrap_or("");let lexical_forms=words(&forms);let binary_core=clause.roles.iter().any(|r|r["role"]=="subject")&&clause.roles.iter().any(|r|r["role"]=="object");let mut qualified=vec![];for lemma in lexical_forms{let row=lex.predicate(&model.language,&lemma,binary_core,c)?;if row["sourceLexicalMeaningKnown"]==true{qualified.push((lemma,row));}}
 if qualified.is_empty(){let raw=surface.to_lowercase();let row=lex.predicate(&model.language,&raw,binary_core,c)?;qualified.push((raw,row));}
 let complement_frames=source_complement_frame_evidence(&mut composer,lex,c)?;let mut candidates=vec![];for(_,predicate)in qualified{let a=Atom{predicate:PREDICATE.into(),arguments:vec![predicate["canonical"].clone(),json!({"roles":clause.roles,"scope":clause.scope,"actualOriginalSourceClauseDisplay":s.text})],negative:clause.negative};if a.validate(!ask).is_err(){continue;}let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":[a],"composition":SCHEMA,"actualSourceScopedPredication":{"schema":SCHEMA,"actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualOriginalNativeModelRevision":model.revision,"actualOriginalClauseRoot":root,"actualOriginalLexicalPredicateWitness":predicate,"actualOriginalRootMorphology":forms,"actualSourceCoveredTokenIds":composer.covered,"actualOriginalTypedRoleAndModifierWitnesses":composer.witnesses,"actualOriginalScopedInterrogativeRoles":nested_query::receipt(&composer.query_binders),"actualOriginalComplementFrameWitnesses":complement_frames,"actualRequestLocalSourceReferenceSolutionCache":{"reused":lex.reference_memo.borrow().hits,"independentlyAcquired":lex.reference_memo.borrow().misses,"actualCurrentSourceScopeOnly":true},"actualOriginalCanonicalScopedAtom":a,"actualCompleteOriginalSourceTokenCoverage":true,"actualLexicalMeaningKnown":predicate["sourceLexicalMeaningKnown"],"actualAllDeepModifierMeaningsQualified":clause.all_semantic_qualifiers_known,"actualNoUnqualifiedBinaryProjection":true,"actualEmbeddedPropositionsNotAsserted":true,"actualNoEventOccurrenceIndependentlyAsserted":true,"actualOwnerSourceAttributed":true,"actualDesiredContentScopeNotWorldFact":desired_scope,"actualSourceRepairOperator":repair,"externalEffectsAuthorized":false}});
  // An unmarked competing graph must retain the exact original
  // token roles too. Otherwise the common temporal comparison cannot
  // distinguish an absent dependency from a wrong nominal attachment.
  if !ask&&!desired_scope{meaning["actualSourceScopedPredication"]["actualOriginalTemporalTokenAttachments"]=json!(nodes.iter().map(|n|json!({"id":n["id"],"head":n["head"],"relation":n["relation"],"partOfSpeech":n["partOfSpeech"],"byteSpan":n["byteSpan"],"surface":n["surface"]})).collect::<Vec<_>>());}
  if !ask&&!desired_scope&&nodes.iter().any(|n|rel(n)=="mark")&&nodes.iter().any(|n|rel(n).starts_with("advcl")){meaning["actualSourceScopedPredication"]["actualPendingOriginalTemporalScopeGraph"]=json!({"schema":g["schema"],"originalSha256":g["originalSha256"],"originalByteCount":g["originalByteCount"],"modelRevision":g["modelRevision"],"language":g["language"],"root":g["root"],"tokens":g["tokens"],"frames":g["frames"],"questionPunctuation":g["questionPunctuation"]});}
  if !ask&&!repair.is_null(){meaning["actualIndependentSourceCorrectionReplacement"]=json!(true);}
  // The actual source role receipts remain available to common meaning
  // graph and discourse without converting descriptions to individuals.
  let roles=composer.witnesses.iter().filter_map(|row|row["actualCompleteSourceRoleWitnesses"].as_array()).flatten().map(|r|json!({"role":r["role"],"entity":r["operand"]["term"],"originalText":r["sourceWitness"]["actualOriginalRoleSourceSpan"].as_array().and_then(|p|p.first()?.as_u64().zip(p.get(1)?.as_u64())).and_then(|(a,b)|s.text.get(a as usize..b as usize)).unwrap_or_else(||r["operand"]["display"].as_str().unwrap_or("")),"sourceSpan":r["sourceWitness"]["actualOriginalRoleSourceSpan"],"originalSourceSpan":r["sourceWitness"]["actualOriginalRoleSourceSpan"],"sourceHeadTag":r["sourceWitness"]["actualOriginalRoleHead"]["tag"],"sourceHeadSurface":r["sourceWitness"]["actualOriginalRoleHead"]["surface"],"actualSourceScopedOperand":r["sourceWitness"]})).collect::<Vec<_>>();meaning["sourceRoleParticipants"]=json!(roles);let mut roots=BTreeSet::new();for witness in &composer.witnesses{reference_roots(&witness["actualReferenceWitness"],&mut roots);}if !roots.is_empty(){meaning["clarifiedBy"]=json!({"kind":"source-scoped-predication-reference","source":s.source,"referenceSources":roots});}if g["actualQualifiedRoleSearchEvidence"].is_object(){meaning["actualNativeRoleConditionedGrammarProposal"]=g["actualQualifiedRoleSearchEvidence"].clone();}if g["actualMarkedSubordinateScopeProjectionEvidence"].is_object(){meaning["actualOriginalMarkedSubordinateScopeRecovery"]=g["actualMarkedSubordinateScopeProjectionEvidence"].clone();}candidates.push(json!({"meaning":meaning,"actualOriginalScopeStructureRank":rank,"actualCompleteSourceCoverage":true,"actualOwnerScopedPredicationCandidate":true}));}
 Ok(candidates)
}
fn candidate_graph(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,g:&Value,rank:usize,grant:&Value,lex:&mut Lexical,repair:&Value,allow_simple:bool,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut rows=candidate_graph_mode(s,model,pack,g,rank,grant,lex,repair,allow_simple,false,c)?;
 if let Some(projected)=control_language_structure::discourse::focused_relative_predication(model,&s.text,g){
  let proof=&projected["actualOriginalFocusedRelativePredicateProjection"];
  for mut row in candidate_graph_mode(s,model,pack,&projected,rank,grant,lex,repair,true,false,c)?{
   let receipt=&mut row["meaning"]["actualSourceScopedPredication"];let covered=receipt["actualSourceCoveredTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
   let grammar=proof["actualOriginalGrammaticalFocusTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let all=proof["actualAllOriginalTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
   if !covered.is_disjoint(&grammar)||covered.union(&grammar).copied().collect::<BTreeSet<_>>()!=all{continue;}
   receipt["actualOriginalProjectedPredicateTokenIds"]=json!(covered);receipt["actualSourceCoveredTokenIds"]=json!(all);receipt["actualOriginalFocusedRelativePredicateProjection"]=proof.clone();
   // This is the same scoped proposition and source-role identity used
   // elsewhere. Retain the pragmatic focus as source evidence, not a new
   // global exclusivity claim or a fabricated owner correction.
   row["meaning"]["actualOriginalFocusedPredication"]=proof.clone();rows.push(row);
  }
 }
 Ok(rows)
}
/// Independently admitted original volitional/controller structure may
/// supply a nonfinite desired predicate, not a finite observed event.
/// Actual original roles and source tokens still undergo the same
/// complete scoped semantic composition.
pub(super) fn composed_desired_goal_leaf(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,grant:&Value,allow_simple:bool,c:&AtomicBool)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut lex=Lexical::new(memory);
 candidate_graph_mode(s,model,pack,graph,rank,grant,&mut lex,&Value::Null,allow_simple,true,c)
}
/// A projected original clause owns exact token spans in its parent
/// utterance. This is the same finite predicate interpretation used by
/// ordinary turns, not a separately trained or phrase-based reader.
pub(super) fn composed_leaf(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,work:u64,memory:u64,allow_simple:bool,c:&AtomicBool)->Result<Vec<Value>,String>{
 let grant=json!({"work":work,"memoryBytes":memory});let mut lex=Lexical::new(memory);
 let mut rows=candidate_graph(s,model,pack,graph,rank,&grant,&mut lex,&Value::Null,allow_simple,c)?;
 let spans=graph["tokens"].as_array().into_iter().flatten().map(|n|json!({"actualOriginalTokenId":n["id"],"actualOriginalByteSpan":n["byteSpan"],"actualOriginalSurface":n["surface"]})).collect::<Vec<_>>();
 for row in &mut rows{row["meaning"]["actualSourceScopedPredication"]["actualIndependentProjectedOriginalClauseTokens"]=json!(spans);row["meaning"]["actualSourceScopedPredication"]["actualComposedParentOriginalSource"]=json!(s.source);row["meaning"]["actualSourceScopedPredication"]["actualNoIndependentWorldAssertionFromGuard"]=json!(true);}
 Ok(rows)
}
pub(super) fn actual_scoped_goal_role_revision(prior:&Atom,replacement:&Atom)->Option<Value>{if prior.predicate==PREDICATE&&replacement.predicate==PREDICATE{revision::slots(prior,replacement)}else{None}}
pub(super) fn scoped_atom_neutral_key(a:&Atom)->String{canonical_key(a)}
/// Within the same attributed original utterance, an argument's exact
/// source-bound, childless attributive descriptor is not a new event
/// merely because the acquired grammar tagged it ADJ instead of VERB.
/// Never use this projection across independent original sources or for
/// finite/nested event predicates. The raw competing source witnesses are
/// retained in the chosen reading.
fn source_local_scoped_identity(atom:&Atom)->String{
 fn lexical_descriptor(v:&mut Value){
  if v["relation"]=="amod"&&matches!(v["partOfSpeech"].as_str(),Some("ADJ"|"VERB"))&&v["children"].as_array().is_some_and(Vec::is_empty)&&v["sourceGrammaticalFeatures"].as_array().is_some_and(Vec::is_empty)&&v["lexicalIdentity"].is_object(){
   v["partOfSpeech"]=json!("source-attributive-lexeme");
  }
 }
 fn marker_categories(v:&mut Value){
  if let Some(o)=v.as_object_mut(){
   if o.get("relation")==Some(&json!("mark"))&&matches!(o.get("partOfSpeech").and_then(Value::as_str),Some("ADP"|"SCONJ"))&&o.get("lexicalIdentity").is_some_and(Value::is_object){o.insert("partOfSpeech".into(),json!("source-clause-marker"));}
   for child in o.values_mut(){marker_categories(child);}
   if let Some(a)=o.get_mut("children").and_then(Value::as_array_mut){a.sort_by_key(Value::to_string);}
  }else if let Some(a)=v.as_array_mut(){for x in a{marker_categories(x);}}
 }
 let mut projected=atom.clone();if let Some(frame)=projected.arguments.get_mut(1){marker_categories(frame);if let Some(roles)=frame["roles"].as_array_mut(){for role in roles{
  if let Some(operand)=role.get_mut("operand"){
   if let Some(operands)=operand.get_mut("constraints").and_then(Value::as_array_mut){for descriptor in operands{lexical_descriptor(descriptor);}}
   if let Some(operands)=operand.get_mut("term").and_then(|v|v.get_mut("descriptionConstraints")).and_then(Value::as_array_mut){for descriptor in operands{lexical_descriptor(descriptor);}}
  }
 }}}
 canonical_key(&projected)
}
/// Eliminate only a competing source attachment contradicted by a positive
/// complement frame for the *same* original child and parent occurrence.
/// Preserve the alternative and its raw exact source graph. Other semantic
/// differences (role, polarity, reference, operator, arguments) remain
/// independently competing interpretations.
fn source_frame_preferred_readings(rows:Vec<Value>)->Result<Vec<Value>,String>{
 fn replace_unique(v:&mut Value,old:&Value,new:&Value)->usize{
  if v==old{*v=new.clone();return 1;}
  if let Some(o)=v.as_object_mut(){return o.values_mut().map(|x|replace_unique(x,old,new)).sum();}
  if let Some(a)=v.as_array_mut(){return a.iter_mut().map(|x|replace_unique(x,old,new)).sum();}
  0
 }
 fn hypothetical(row:&Value,frames:&[Value])->Result<Option<String>,String>{
  let mut atoms=decode::<Vec<Atom>>(&row["meaning"]["atoms"],"original competing scoped source")?;
  let Some(atom)=atoms.first_mut()else{return Ok(None);};let Some(frame)=atom.arguments.get_mut(1)else{return Ok(None);};
  let source=&row["meaning"]["actualSourceScopedPredication"];
  let witnesses=source["actualOriginalTypedRoleAndModifierWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let mut changed=false;
  for evidence in frames{
   let candidates=witnesses.iter().filter(|w|w["actualOriginalModifierToken"]["byteSpan"]==evidence["actualOriginalChildSpan"]&&w["actualOriginalModifierToken"]["relation"]=="advcl").collect::<Vec<_>>();
   let [w]=candidates.as_slice()else{continue;};
   let child=&w["actualOriginalModifierToken"];let parent_id=&child["head"];
   let parent=witnesses.iter().map(|w|&w["actualOriginalModifierToken"]).chain(std::iter::once(&source["actualOriginalClauseRoot"])).find(|x|x["id"]==*parent_id);
   if !parent.is_some_and(|x|x["byteSpan"]==evidence["actualOriginalParentSpan"]){continue;}
   let old=&w["actualCanonicalModifier"];if !old.is_object()||old["children"].as_array().into_iter().flatten().any(|r|matches!(r["relation"].as_str(),Some("mark"|"nsubj"|"csubj"))){continue;}
   let mut new=old.clone();new["relation"]=json!("xcomp");
   let count=replace_unique(frame,old,&new);if count!=1{return Ok(None);}changed=true;
  }
  Ok(changed.then(||source_local_scoped_identity(atom)))
 }
 let mut rows=rows;let mut preferred=BTreeMap::<usize,Vec<Value>>::new();let mut excluded=BTreeSet::new();
 for i in 0..rows.len(){
  if rows[i]["meaning"]["actualSourceScopedPredication"]["actualOriginalComplementFrameWitnesses"].as_array().is_some_and(|v|!v.is_empty()){continue;}
  let mut matches=BTreeMap::<String,usize>::new();
  for(j,supported)in rows.iter().enumerate(){
   if i==j{continue;}let frames=supported["meaning"]["actualSourceScopedPredication"]["actualOriginalComplementFrameWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);if frames.is_empty(){continue;}
   let atoms=decode::<Vec<Atom>>(&supported["meaning"]["atoms"],"original confirmed frame candidate")?;let Some(a)=atoms.first()else{continue;};
   let key=source_local_scoped_identity(a);
   if hypothetical(&rows[i],frames)?.as_ref()==Some(&key){
    let repair_a=&rows[i]["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"];
    let repair_b=&supported["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"];
    if repair_a==repair_b{matches.entry(key).or_insert(j);}
   }
  }
  if matches.len()==1{let j=*matches.values().next().unwrap();excluded.insert(i);preferred.entry(j).or_default().push(json!({"actualOriginalCompetingAttachment":rows[i],"actualSameSourceFrameReadingPreferredByPositiveLexicalEvidence":true,"actualWorldOccurrenceNotEstablished":true}));}
 }
 for(j,alternatives)in preferred{rows[j]["meaning"]["actualSourceScopedPredication"]["actualOriginalSourceFrameResolvedAlternatives"]=json!(alternatives);}
 Ok(rows.into_iter().enumerate().filter_map(|(i,row)|(!excluded.contains(&i)).then_some(row)).collect())
}
/// A named role and an unqualified bare description of the same original
/// token occurrence need not be two different events. Prefer positive
/// proper-name grammar only within this utterance, retaining raw readings.
fn source_named_role_preferred_readings(rows:Vec<Value>)->Result<Vec<Value>,String>{
 let mut rows=rows;let mut excluded=BTreeSet::<usize>::new();let mut proofs=BTreeMap::<usize,Vec<Value>>::new();
 for i in 0..rows.len(){
  let original=decode::<Vec<Atom>>(&rows[i]["meaning"]["atoms"],"original named-role source reading")?;let Some(atom)=original.first()else{continue;};let Some(roles)=atom.arguments.get(1).and_then(|f|f["roles"].as_array())else{continue;};
  if !roles.iter().any(|r|r["operand"]["mode"]=="source-bare-description"&&r["operand"]["constraints"].as_array().is_some_and(Vec::is_empty)){continue;}
  let current=&rows[i]["meaning"]["sourceRoleParticipants"];let mut equivalent=BTreeMap::<String,usize>::new();
  for(j,other)in rows.iter().enumerate(){if i==j{continue;}
   let candidate=decode::<Vec<Atom>>(&other["meaning"]["atoms"],"original positive named-role source reading")?;let Some(preferred)=candidate.first()else{continue;};let Some(other_roles)=preferred.arguments.get(1).and_then(|f|f["roles"].as_array())else{continue;};
   let mut projected=atom.clone();let Some(projected_roles)=projected.arguments.get_mut(1).and_then(|f|f["roles"].as_array_mut())else{continue;};let mut changed=false;
   for r in projected_roles{let role=r["role"].clone();let operand=&r["operand"];if operand["mode"]!="source-bare-description"||!operand["constraints"].as_array().is_some_and(Vec::is_empty){continue;}
    let matches=other_roles.iter().filter(|v|v["role"]==role&&v["operand"]["mode"]=="named-entity"&&v["operand"]["display"]==operand["display"]&&v["operand"]["constraints"].as_array().is_some_and(Vec::is_empty)).collect::<Vec<_>>();let [named]=matches.as_slice()else{continue;};
    let source=current.as_array().into_iter().flatten().filter(|v|v["role"]==role&&v["originalText"]==operand["display"]).collect::<Vec<_>>();let [source]=source.as_slice()else{continue;};
    let exact=other["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten().filter(|v|v["role"]==role&&v["sourceSpan"]==source["sourceSpan"]&&v["sourceHeadSurface"]==source["sourceHeadSurface"]&&v["sourceHeadTag"].as_str().is_some_and(|t|t.starts_with("PROPN"))).count();if exact!=1{continue;}
    r["operand"]=named["operand"].clone();changed=true;
   }
   if changed&&source_local_scoped_identity(&projected)==source_local_scoped_identity(preferred)&&rows[i]["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"]==other["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"]{equivalent.entry(source_local_scoped_identity(preferred)).or_insert(j);}
  }
  if equivalent.len()==1{let j=*equivalent.values().next().unwrap();excluded.insert(i);proofs.entry(j).or_default().push(rows[i].clone());}
 }
 for(j,raw)in proofs{rows[j]["meaning"]["actualSourceScopedPredication"]["actualOriginalNamedRoleResolvedAlternatives"]=json!(raw);}
 Ok(rows.into_iter().enumerate().filter_map(|(i,row)|(!excluded.contains(&i)).then_some(row)).collect())
}
/// Reuse the common independently acquired connective meaning of the
/// selected complete proposition. Keep exact source event spans, not a
/// flattened assertion that either event occurred.
fn attach_scoped_temporal_dependencies(s:&Interaction,row:&mut Value,language:&str,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let Some(graph)=row["meaning"]["actualSourceScopedPredication"].as_object_mut().and_then(|r|r.remove("actualPendingOriginalTemporalScopeGraph"))else{return Ok(());};
 // Retain original grammar evidence even if this particular reading
 // cannot independently compose a temporal operator. The alternative
 // arbitrator must distinguish a missing proof from a conflicting role.
 row["meaning"]["actualSourceScopedPredication"]["actualOriginalTemporalTokenAttachments"]=json!(graph["tokens"].as_array().into_iter().flatten().map(|n|json!({"id":n["id"],"head":n["head"],"relation":n["relation"],"partOfSpeech":n["partOfSpeech"],"byteSpan":n["byteSpan"],"surface":n["surface"]})).collect::<Vec<_>>());
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(()),Err(e)=>return Err(e)}}else{let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(());}; &pack.model};
 let scope=match super::super::source_requested_operation::semantic_scope_for_graph(s,model,&graph,0,memory/4,true,c){Ok(scope)=>scope,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SCOPE")=>{row["meaning"]["actualSourceScopedPredication"]["actualOriginalTemporalDependencyAcquisitionDeferred"]=json!(e);return Ok(());},Err(e)=>return Err(e)};
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(());};let index=nodes.iter().filter_map(|n|Some((id(n)?,n))).collect::<BTreeMap<_,_>>();
 let mut children=BTreeMap::<u64,Vec<u64>>::new();for n in nodes{if let(Some(i),Some(h))=(id(n),n["head"].as_u64().filter(|v|*v!=0)){children.entry(h).or_default().push(i);}}
 let describe=|root:u64,exclude:&BTreeSet<u64>|->Option<Value>{let mut stack=vec![root];let mut ids=BTreeSet::new();let mut spans=vec![];while let Some(i)=stack.pop(){if exclude.contains(&i)||!ids.insert(i){continue;}let n=index.get(&i)?;if pos(n)=="PUNCT"{continue;}let(a,b)=span(n)?;if s.text.get(a..b)!=n["surface"].as_str(){return None;}spans.push((a,b));stack.extend(children.get(&i).into_iter().flatten().copied());}spans.sort();let start=spans.first()?.0;let end=spans.last()?.1;if spans.windows(2).any(|p|p[0].1>p[1].0||s.text.get(p[0].1..p[1].0).is_none_or(|v|!v.trim().is_empty())){return None;}Some(json!({"actualOriginalEventRootId":root,"actualOriginalEventSourceSpan":[start,end],"actualOriginalEventSourceText":s.text.get(start..end)?,"actualOriginalEventTokenIds":ids}))};
 let mut dependencies=vec![];
 for edge in scope["scopeEdges"].as_array().into_iter().flatten(){let Some(proposals)=edge["actualCompositionalRelationScopeAlternatives"].as_array()else{continue;};let [proposal]=proposals.as_slice()else{continue;};if !matches!(proposal["kind"].as_str(),Some("main-before-subordinate"|"subordinate-before-main")){continue;}
  let(Some(early),Some(late),Some(parent),Some(child))=(proposal["earlierClause"].as_u64(),proposal["laterClause"].as_u64(),edge["parentClauseTokenId"].as_u64(),edge["childClauseTokenId"].as_u64())else{continue;};
  let mut exclude_markers=BTreeSet::new();let markers=edge["originalOperatorMarkers"].as_array().map(Vec::as_slice).unwrap_or(&[]);if markers.is_empty(){continue;}
  for marker in markers{for id in marker["actualCompositionalSourceOperatorReading"]["actualOriginalMarkerExpression"]["actualOriginalMarkerTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64){exclude_markers.insert(id);}}
  if exclude_markers.is_empty(){continue;}let mut matrix_exclude=exclude_markers.clone();matrix_exclude.insert(child);
  let Some(matrix)=describe(parent,&matrix_exclude)else{continue;};let Some(subordinate)=describe(child,&exclude_markers)else{continue;};let(earlier,later)=if early==parent&&late==child{(matrix,subordinate)}else if early==child&&late==parent{(subordinate,matrix)}else{continue;};
  dependencies.push(json!({"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSource":s.source,"actualEarlierSourceEvent":earlier,"actualLaterSourceEvent":later,"actualNecessaryTemporalPrecedence":proposal["actualNecessaryTemporalPrecedence"]==true,"actualOriginalMatrixClauseTokenId":parent,"actualOriginalSubordinateClauseTokenId":child,"actualOriginalQualifiedMarkerTokenIds":exclude_markers,"actualSourceCompositionalRelation":proposal,"actualOriginalOperatorRoles":markers,"actualBothEventOccurrencesUnasserted":true,"actualSufficiencyNotEstablished":true}));
 }
 if dependencies.is_empty(){return Ok(());}let atom=&mut row["meaning"]["atoms"][0];atom["arguments"][1]["actualOriginalScopedTemporalDependencies"]=json!(dependencies);let native=decode::<Atom>(atom,"actual temporal source-scoped proposition")?;native.validate(true)?;row["meaning"]["actualSourceScopedPredication"]["actualOriginalCanonicalScopedAtom"]=json!(native);Ok(())
}
fn source_temporal_scope_preferred_readings(mut rows:Vec<Value>)->Result<Vec<Value>,String>{
 let mut supported=BTreeMap::<String,Vec<usize>>::new();
 for(i,row)in rows.iter().enumerate(){let scoped=&row["meaning"]["actualSourceScopedPredication"];if scoped["actualLexicalMeaningKnown"]!=true{continue;}
  let atoms=decode::<Vec<Atom>>(&row["meaning"]["atoms"],"exact original temporal scope")?;let Some(atom)=atoms.first()else{continue;};let Some(frame)=atom.arguments.get(1)else{continue;};let dependencies=frame["actualOriginalScopedTemporalDependencies"].as_array();
  let Some(dependencies)=dependencies.filter(|v|v.iter().any(|p|p["actualNecessaryTemporalPrecedence"]==true))else{continue;};
  // Only an independently acquired exact necessary marker reading can
  // prefer this scope. Direction, root/role identity, and every explicit
  // dependency stay in the identity rather than relying on parser rank.
  let mut exact=dependencies.iter().map(|p|json!([p["actualEarlierSourceEvent"]["actualOriginalEventSourceSpan"],p["actualLaterSourceEvent"]["actualOriginalEventSourceSpan"],p["actualNecessaryTemporalPrecedence"]]).to_string()).collect::<Vec<_>>();exact.sort();
  let key=json!([source_local_scoped_identity(atom),exact,scoped["actualSourceRepairOperator"]]).to_string();supported.entry(key).or_default().push(i);
 }
 if supported.len()!=1{return Ok(rows);}
 let accepted=supported.into_values().next().unwrap();
 // A different independently proved temporal interpretation or deferred
 // source proof is not excluded. An unmarked source parse is excluded
 // only where the other original fully mapped marked reading established
 // necessity and both original event spans.
 let dependencies=&rows[accepted[0]]["meaning"]["atoms"][0]["arguments"][1]["actualOriginalScopedTemporalDependencies"];
 let marker_ids=dependencies.as_array().into_iter().flatten().flat_map(|d|d["actualOriginalQualifiedMarkerTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<BTreeSet<_>>();
 let subordinate=dependencies.as_array().into_iter().flatten().filter_map(|d|d["actualOriginalSubordinateClauseTokenId"].as_u64()).collect::<BTreeSet<_>>();
 let marker_roots=dependencies.as_array().into_iter().flatten().flat_map(|d|d["actualOriginalOperatorRoles"].as_array().into_iter().flatten().filter_map(|r|r["originalMarker"]["tokenId"].as_u64())).collect::<BTreeSet<_>>();
 let mut retained=accepted.iter().copied().collect::<BTreeSet<_>>();let mut rejected=Vec::new();
 for(i,r)in rows.iter().enumerate(){if retained.contains(&i){continue;}let scoped=&r["meaning"]["actualSourceScopedPredication"];
  if scoped["actualOriginalTemporalDependencyAcquisitionDeferred"].is_string(){retained.insert(i);continue;}
  // Another independently proved necessary reading is real counterevidence.
  // A weaker temporal relation is not such evidence when its missing
  // modifier is demonstrably consumed by a participant.
  if r["meaning"]["atoms"][0]["arguments"][1]["actualOriginalScopedTemporalDependencies"].as_array().is_some_and(|v|v.iter().any(|d|d["actualNecessaryTemporalPrecedence"]==true)){retained.insert(i);continue;}
  // Require a concrete conflict in the alternative's original occurrence
  // roles: it consumes the proven connective as a participant descriptor,
  // or treats the explicitly marked subordinate event as the matrix root.
  let wrong_role=r["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten().any(|role|role["actualSourceScopedOperand"]["actualOriginalRoleTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).any(|id|marker_ids.contains(&id)));
  let wrong_matrix=scoped["actualOriginalClauseRoot"]["id"].as_u64().is_some_and(|id|subordinate.contains(&id));
  let wrong_marker_attachment=scoped["actualOriginalTemporalTokenAttachments"].as_array().into_iter().flatten().any(|n|n["id"].as_u64().is_some_and(|id|marker_roots.contains(&id))&&matches!(n["relation"].as_str(),Some("case"|"obj"|"nsubj"|"nmod"|"amod"|"compound")));
  if wrong_role||wrong_matrix||wrong_marker_attachment{rejected.push(json!({"actualOriginalAlternative":r,"actualQualifiedMarkerConsumedByParticipant":wrong_role,"actualMarkedSubordinateMisreadAsMatrix":wrong_matrix,"actualOriginalQualifiedClauseMarkerMisattachedAsNominalRelation":wrong_marker_attachment}));}else{retained.insert(i);}
 }
 if !rejected.is_empty(){rows[accepted[0]]["meaning"]["actualSourceScopedPredication"]["actualOriginalNecessaryScopeDisambiguatedAlternatives"]=json!(rejected);}
 Ok(rows.into_iter().enumerate().filter_map(|(i,r)|retained.contains(&i).then_some(r)).collect())
}
/// A complete source noun phrase must not become an opaque proper name
/// or numerical literal merely because alternative POS paths produced
/// different categories. Independently acquired common-noun evidence and
/// original determiner grammar can arbitrate only the same source occurrence,
/// not replace a genuine named or numeric referent or change other scope.
fn source_nominal_category_arbitration(mut rows:Vec<Value>,language:&str,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 if rows.len()<2{return Ok(rows);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);let mut lexical=BTreeMap::<String,bool>::new();
 let mut excluded=BTreeSet::<usize>::new();let mut proofs=BTreeMap::<usize,Vec<Value>>::new();
 let definite_marker=|operand:&Value|operand["constraints"].as_array().is_some_and(|r|r.iter().any(|d|d["relation"]=="det"&&d["partOfSpeech"]=="DET"&&d["sourceGrammaticalFeatures"].as_array().is_some_and(|f|f.iter().any(|v|matches!(v.as_str(),Some("PronType=Art"|"Definite=Def"|"PronType=Dem"))))));
 for i in 0..rows.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original nominal category arbitration".into());}
  let atoms=decode::<Vec<Atom>>(&rows[i]["meaning"]["atoms"],"original competing nominal category")?;let Some(atom)=atoms.first()else{continue;};let Some(roles)=atom.arguments.get(1).and_then(|f|f["roles"].as_array())else{continue;};let mut candidates=BTreeMap::<String,usize>::new();
  for(j,other)in rows.iter().enumerate(){if i==j{continue;}let target=decode::<Vec<Atom>>(&other["meaning"]["atoms"],"positive original nominal category")?;let Some(preferred)=target.first()else{continue;};let Some(other_roles)=preferred.arguments.get(1).and_then(|f|f["roles"].as_array())else{continue;};if roles.len()!=other_roles.len(){continue;}
   let mut projected=atom.clone();let Some(projected_roles)=projected.arguments.get_mut(1).and_then(|f|f["roles"].as_array_mut())else{continue;};let mut changed=false;
   for r in projected_roles{
    let role=r["role"].clone();let original=&r["operand"];
    let matching=other_roles.iter().filter(|v|v["role"]==role&&v["operand"]["display"]==original["display"]&&v["operand"]["mode"].as_str().is_some_and(|x|x.ends_with("description"))&&v["operand"]["actualNominalHeadPartOfSpeech"]=="NOUN"&&v["operand"]["head"].is_object()&&definite_marker(&v["operand"])).collect::<Vec<_>>();
    let [proposal]=matching.as_slice()else{continue;};let target=&proposal["operand"];if target==original{continue;}
    let current=rows[i]["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten().filter(|v|v["role"]==role&&v["originalText"]==original["display"]).collect::<Vec<_>>();let [current]=current.as_slice()else{continue;};
    let matching=other["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten().filter(|v|v["role"]==role&&v["sourceSpan"]==current["sourceSpan"]&&v["sourceHeadSurface"]==current["sourceHeadSurface"]&&v["sourceHeadTag"].as_str().is_some_and(|t|t.starts_with("NOUN"))).collect::<Vec<_>>();let [witness]=matching.as_slice()else{continue;};
    let Some(head)=witness["sourceHeadSurface"].as_str().filter(|v|v.chars().next().is_some_and(char::is_lowercase))else{continue;};
    if current["actualSourceScopedOperand"]["actualReferenceWitness"].is_object()&&current["actualSourceScopedOperand"]["actualReferenceWitness"]!=json!({}){continue;}
    let known=if let Some(value)=lexical.get(head){*value}else{
     let mut found=false;for lemma in target["head"]["alternatives"].as_array().into_iter().flatten().filter_map(Value::as_str){
      let acquired=if language=="en"{english.original_candidates(lemma,"n",c).map(|v|!v.is_empty())}else{foreign.english_senses(language,lemma,Some("NOUN"),c).map(|v|!v.is_empty())};
      match acquired{Ok(true)=>{found=true;break;},Ok(false)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
     }lexical.insert(head.to_owned(),found);found
    };if !known{continue;}
    let mode=original["mode"].as_str().unwrap_or("");
    let categories=if mode=="named-entity"||mode=="source-literal"&&!original["term"].is_number()&&head.parse::<f64>().is_err(){
      original["constraints"]==target["constraints"]
    }else if mode.ends_with("description")&&language=="en"{
      // The exact canonical English articles have no possessive-pronoun
      // reading. Preserve all other lexical modifiers and require the
      // only conflict to be this actual grammatical attachment.
      let mut corrected=original["constraints"].clone();let Some(list)=corrected.as_array_mut()else{continue;};let mut repair=false;
      for d in list.iter_mut(){if d["relation"]!="nmod:poss"{continue;}let Some(words)=d["lexicalIdentity"]["alternatives"].as_array()else{continue;};
       if words.len()!=1||!matches!(words[0].as_str(),Some("the"|"a"|"an")){continue;}
       let exact=target["constraints"].as_array().into_iter().flatten().filter(|v|v["relation"]=="det"&&v["partOfSpeech"]=="DET"&&v["lexicalIdentity"]==d["lexicalIdentity"]&&v["children"]==d["children"]).collect::<Vec<_>>();if let [article]=exact.as_slice(){*d=(**article).clone();repair=true;}
      }list.sort_by_key(Value::to_string);let mut expected=target["constraints"].as_array().cloned().unwrap_or_default();expected.sort_by_key(Value::to_string);repair&&*list==expected
    }else{false};
    if categories{r["operand"]=target.clone();changed=true;}
   }
   if changed&&source_local_scoped_identity(&projected)==source_local_scoped_identity(preferred)&&rows[i]["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"]==other["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"]{candidates.entry(source_local_scoped_identity(preferred)).or_insert(j);}
  }
  if candidates.len()==1{let j=*candidates.values().next().unwrap();excluded.insert(i);proofs.entry(j).or_default().push(rows[i].clone());}
 }
 for(j,witnesses)in proofs{rows[j]["meaning"]["actualSourceScopedPredication"]["actualOriginalCommonNounCategoryDisambiguatedAlternatives"]=json!(witnesses);}
 Ok(rows.into_iter().enumerate().filter_map(|(i,r)|(!excluded.contains(&i)).then_some(r)).collect())
}
fn admit_candidates(s:&mut Interaction,rows:Vec<Value>,language:&str,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !super::original_grammar_permitted(s,language){return Ok(false);}
 // An unknown predicate may retain its actual grammatical hypothesis and
 // acquire a concept later; it cannot yet become an established assertion,
 // correction, or native query. Continue the common source process.
 if !rows.is_empty()&&rows.iter().all(|r|r["meaning"]["actualSourceScopedPredication"]["actualLexicalMeaningKnown"]!=true){
  s.interpretations=json!({"actualOriginalOpaqueScopedCandidates":rows,"actualOriginalSource":s.source,"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalPredicateMeaningStillUnresolved":true,"actualOriginalUnknownConceptNotAsserted":true});return Ok(false);
 }
 let mut rows=source_nominal_category_arbitration(source_named_role_preferred_readings(source_frame_preferred_readings(rows)?)?,language,grant,c)?;if rows.is_empty(){return Ok(false);}
 // The marked-clause meaning used to be attached only *after* unique
 // selection, so it could never resolve the erroneous top-level scope.
 // Qualify temporal relation evidence before comparing these alternatives.
 if rows.len()>1&&rows.iter().any(|r|r["meaning"]["actualSourceScopedPredication"]["actualPendingOriginalTemporalScopeGraph"].is_object()){
  let count=rows.len();let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(4096)/count.max(1)as u64);
  for row in &mut rows{attach_scoped_temporal_dependencies(s,row,language,&local,c)?;}
  rows=source_temporal_scope_preferred_readings(rows)?;
 }
 rows.sort_by_key(|r|r["actualOriginalScopeStructureRank"].as_u64().unwrap_or(u64::MAX));let mut neutral=BTreeMap::<String,Value>::new();for row in rows{let atom=decode::<Vec<Atom>>(&row["meaning"]["atoms"],"actual source scoped predication candidate")?;let Some(a)=atom.first()else{continue;};let repair=&row["meaning"]["actualSourceScopedPredication"]["actualSourceRepairOperator"];let key=json!([source_local_scoped_identity(a),!repair.is_null(),repair["originalDelimitedScopeStart"]]).to_string();if let Some(prior)=neutral.get_mut(&key){let pin=asterion_store::persistence::hash(row.to_string().as_bytes());let proofs=prior.as_object_mut().expect("native scoped candidate object").entry("actualEquivalentOriginalSourceMeaningProofs").or_insert_with(||json!([]));if let Some(items)=proofs.as_array_mut(){if !items.iter().any(|r|r["actualOriginalReadingSha256"]==pin){items.push(json!({"actualOriginalReadingSha256":pin,"actualExactEquivalentOriginalReading":row}));}}}else{neutral.insert(key,row);}}if !neutral.is_empty()&&neutral.values().all(|r|r["meaning"]["actualIndependentSourceCorrectionReplacement"]==true&&r["meaning"]["actualSourceScopedPredication"]["actualLexicalMeaningKnown"]==true){for row in neutral.values_mut(){attach_scoped_temporal_dependencies(s,row,language,grant,c)?;}return revision::begin(s,neutral.into_values().collect(),language);}if neutral.len()>1{
 let alternatives=neutral.into_values().collect::<Vec<_>>();
 s.language=language.into();s.interpretations=json!(alternatives);
 s.meaning=json!({"act":"source-conversation-clarification","actualSourceScopedPredicationAmbiguous":true,"actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualCompetingCompleteOriginalReadings":alternatives.len(),"actualNoScopeSelected":true});
 s.answers=json!({"status":"ambiguous","actualCompetingOriginalSourceScopes":alternatives.iter().map(|r|&r["meaning"]["atoms"]).collect::<Vec<_>>(),"closureComplete":false,"absenceIsFalse":false});
 let options=alternatives.iter().enumerate().map(|(i,row)|{let a=&row["meaning"]["atoms"][0];let frame=&a["arguments"][1];let roles=frame["roles"].as_array().into_iter().flatten().map(|r|format!("{}: {}",r["role"].as_str().unwrap_or(""),r["operand"]["display"].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ");format!("{}. {} [{}; {}]",i+1,a["arguments"][0]["lemma"].as_str().unwrap_or(""),roles,frame["scope"].to_string())}).collect::<Vec<_>>();
 let lead=match language{"fr"=>"Plusieurs lectures de cette phrase restent possibles. Pouvez-vous préciser la portée ou reformuler ?","de"=>"Mehrere Lesarten des Satzes bleiben möglich. Können Sie den Geltungsbereich genauer beschreiben?","ja"=>"文の解釈が複数あります。対象や範囲を明確にして言い換えていただけますか？",_=>"There are multiple possible readings of that sentence. Could you clarify the intended participants or scope?"};
 // Keep full original typed candidate witnesses in interpretations rather
 // than printing native JSON or selecting the highest ranked guess.
 s.answers["actualScopeAlternativeDescriptions"]=json!(options);
 s.responses.push(json!({"text":lead,"basis":"source-scoped-predication-ambiguity"}));s.phase="blocked".into();s.pending=None;s.blocker=json!({"kind":"clarification","actualOriginalSourceScopeAlternatives":true});return Ok(true);
 }if neutral.is_empty(){return Ok(false);}let mut row=neutral.into_values().next().unwrap();attach_scoped_temporal_dependencies(s,&mut row,language,grant,c)?;if row["meaning"]["actualSourceScopedPredication"]["actualLexicalMeaningKnown"]!=true{s.interpretations=json!({"actualOriginalOpaqueScopedCandidates":[row],"actualOriginalSource":s.source,"actualOriginalPredicateMeaningStillUnresolved":true,"actualOriginalUnknownConceptNotAsserted":true});return Ok(false);}s.meaning=row["meaning"].clone();s.interpretations=json!([row]);s.language=language.into();s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;Ok(true)}
/// A grammatical nominal coordination in an examined original reading is
/// a reason to try exact scoped composition before a weaker orthographic
/// fallback turns the full coordinated noun phrase into a single name.
pub(super) fn has_original_nominal_coordination(graph:&Value)->bool{
 let Some(nodes)=graph["tokens"].as_array()else{return false;};nodes.iter().any(|n|rel(n).split(':').next()==Some("conj")&&matches!(pos(n),"NOUN"|"PROPN"|"PRON"|"NUM"|"ADJ")&&nodes.iter().any(|p|p["id"]==n["head"]&&matches!(pos(p),"NOUN"|"PROPN"|"PRON"|"NUM"|"ADJ")))
}
/// A finite passive predicate with multiple original case-marked roles
/// must not be reduced to the older two-argument open predicate. These
/// are independently observed grammatical structures, not subject terms
/// or a special intent vocabulary. The full composer still validates all
/// source tokens and preserves unresolved semantic alternatives.
pub(super) fn has_original_multirole_passive(graph:&Value)->bool{
 let Some(nodes)=graph["tokens"].as_array()else{return false;};let roots=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="VERB"&&tag(n).contains("VerbForm=Part")).collect::<Vec<_>>();let [root]=roots.as_slice()else{return false;};let Some(id)=id(root)else{return false;};
 let patient=nodes.iter().filter(|n|n["head"]==id&&rel(n)=="nsubj:pass").count();let auxiliary=nodes.iter().filter(|n|n["head"]==id&&rel(n)=="aux:pass"&&tag(n).contains("VerbForm=Fin")).count();let marked=nodes.iter().filter(|n|n["head"]==id&&rel(n).starts_with("obl")&&nodes.iter().any(|m|m["head"]==n["id"]&&rel(m)=="case")).count();patient==1&&auxiliary==1&&marked>=2
}
/// Reuse already acquired native original English structures only after
/// incumbent ordinary exact source interpretations have not succeeded.
pub(super) fn admit_existing(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!super::original_grammar_permitted(s,&model.language){return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if grant["work"].as_u64().unwrap_or(0)==0||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let mut lex=Lexical::new(memory);let repair=super::cross_context_correction::factorized_marker(s,&model.language,grant,c)?.unwrap_or(Value::Null);let mut rows=vec![];let mut recovered=vec![];
 let graphs=std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|v|&v["graph"])).collect::<Vec<_>>();
 let mut source_projections=BTreeMap::new();for(rank,g)in graphs.iter().enumerate(){if let Some(p)=control_language_structure::discourse::recover_marked_subordinate_projection(model,&s.text,g)?{source_projections.insert(rank,p);}}
 let count=graphs.len().saturating_add(source_projections.len()).max(1);let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(0)/(count as u64));
 for(rank,g)in graphs.into_iter().enumerate(){
  if let Some(projected)=source_projections.get(&rank){
   match candidate_graph(s,model,None,projected,rank,&local,&mut lex,&repair,true,c){Ok(mut v)=>recovered.append(&mut v),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}
  }
  // The exact source-scoped carrier is also available for simple complete
  // propositions when the incumbent ordinary acquisition failed.
  match candidate_graph(s,model,None,g,rank,&local,&mut lex,&repair,true,c){Ok(mut v)=>rows.append(&mut v),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}
 }
 if recovered.is_empty(){return admit_candidates(s,rows,&model.language,grant,c);}
 // Keep competing actual source event attachments. The explicitly marked
 // finite clausal operator is not a nominal description of the matrix
 // object. Preserve the unrecovered original structural alternatives as
 // provenance, rather than silently deleting them or declaring event truth.
 let mut other=vec![];
 for row in rows{
  let nested=&row["meaning"]["atoms"][0]["arguments"][1]["scope"]["mandatoryEmbeddedClauseScopes"];
  if nested.as_array().is_some_and(|v|v.iter().any(|r|r["role"]=="advcl")){recovered.push(row);}else{other.push(row);}
 }
 let alternatives=other.iter().map(|r|json!({"actualOriginalUnrecoveredMeaning":r["meaning"],"actualOriginalStructureRank":r["actualOriginalScopeStructureRank"],"actualOriginalExactAlternativeDigest":asterion_store::persistence::hash(r.to_string().as_bytes())})).collect::<Vec<_>>();if let Some(row)=recovered.first_mut(){row["actualOriginalUnrecoveredNominalAttachmentAlternatives"]=json!(alternatives);}
 admit_candidates(s,recovered,&model.language,grant,c)
}
/// Actual independently qualified foreign source grammar, not projection
/// through an English rephrasing. Existing simple foreign roles retain
/// priority; long scoped clauses use the same semantic carrier.
pub(super) fn foreign_fallback(s:&mut Interaction,selection:&automatic_language::Selection,grant:&Value,c:&AtomicBool)->Result<bool,String>{if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if grant["work"].as_u64().unwrap_or(0)==0||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}let mut lex=Lexical::new(memory);let mut all=vec![];let mut admitted_languages=BTreeSet::new();for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de"|"ja")){let Some(pack)=(match control_language_structure::multilingual_pack::get(language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)})else{continue;};let g=control_language_structure::analyze(&pack.model,&s.text,memory,c)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&s.text,6,8,memory/4,c)?;let repair=super::cross_context_correction::factorized_marker(s,language,grant,c)?.unwrap_or(Value::Null);let count=lattice["hypotheses"].as_array().map(Vec::len).unwrap_or(0).saturating_add(1);let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(0)/(count as u64).saturating_mul(selection.languages.len().max(1)as u64));for(rank,graph)in std::iter::once(&g).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|v|&v["graph"])).enumerate(){let rows=match candidate_graph(s,&pack.model,Some(pack),graph,rank,&local,&mut lex,&repair,false,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};for mut row in rows{let predicate=&row["meaning"]["actualSourceScopedPredication"]["actualOriginalLexicalPredicateWitness"]["canonical"];let lemma=predicate["lemma"].as_str().unwrap_or("");let witness=automatic_language::lexical_witness(selection,language,lemma,"VERB",grant,c)?;let witness=witness.or_else(||(selection.explicit||selection.evidence["bestCandidate"]==*language&&selection.evidence["relativeSourceEvidenceQualified"]==true&&selection.evidence["sourceEvidenceQualified"]==true).then(||json!({"actualQualifiedSurroundingSourceLanguage":selection.evidence,"opaqueLemmaNotLanguageEvidence":true})));if let Some(witness)=witness{row["meaning"]["sourceLanguageIdentification"]=witness;all.push(row);admitted_languages.insert(language.clone());}}}}
 if admitted_languages.len()!=1||automatic_language::english_source_conflict(s,selection,grant,c)?{return Ok(false);}admit_candidates(s,all,admitted_languages.first().unwrap(),grant,c)
}
/// A query can compare source-scoped topic descriptions without asserting
/// their universal or individual identity. Strict original lexical proof
/// remains separate from a conditional overlapping sense.
pub(super) fn retained_topic_identity(source:&Value,requested:&Value,memory:u64,c:&AtomicBool)->Result<Option<(Value,bool)>,String>{
 if source["language"]==requested["language"]{let shared=source["alternatives"].as_array().into_iter().flatten().filter(|v|requested["alternatives"].as_array().is_some_and(|r|r.contains(v))).cloned().collect::<Vec<_>>();return Ok((!shared.is_empty()).then(||(json!({"actualMatchedOriginalTopicLexemes":shared,"actualNoWorldEntityIdentityInferred":true}),false)));}
 let mut banks=concept_projection::Banks::new(memory);if let Some(proof)=banks.exact_tree_lexical(source,requested,"NOUN",c)?{return Ok(Some((proof,false)));}
 Ok(banks.conditional_nominal_identity(source,requested,c)?.map(|p|(p,true)))
}
/// Compare complete source-bound role descriptions using the same native
/// operand and qualifier join as ordinary scoped queries and corrections.
/// This is source-topic correspondence, not an asserted physical identity.
pub(super) fn retained_property_topic_operand(source:&Value,requested:&Value,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut banks=concept_projection::Banks::new(memory);let mut join=operand_semantics::Join::start(source,requested,&Bindings::new(),operand_semantics::Mode::Query);
 let descriptive=|o:&Value|o["mode"].as_str().is_some_and(|v|v.ends_with("description"));let mut exact=vec![];
 loop{if *work==0{return Ok(None);}*work-=1;if c.load(Ordering::Acquire){return Err("E_CANCELLED: original complete topic correspondence".into());}
  match join.step(&mut banks,c){
   Ok(operand_semantics::Progress::Pending)=>{},
   Ok(operand_semantics::Progress::Absent)=>break,
   Ok(operand_semantics::Progress::Proved{bindings,identity_unresolved,scope_unresolved,proofs})=>{
    if bindings.is_empty()&&!scope_unresolved&&(!identity_unresolved||descriptive(source)&&descriptive(requested)){exact.push(json!({"actualOriginalCompleteTopicOperandProof":proofs,"actualPhysicalReferentIdentityEstablished":!identity_unresolved}));}
   },Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)
  }
  if crate::cognition::engineering::serialized_resident_bytes(&join)?.saturating_mul(2)>memory/2{return Ok(None);}
 }
 if !exact.is_empty(){return Ok(Some(json!({"actualCompleteOriginalSourceTopicRoleCorrespondences":exact,"actualOriginalQualifierScopePreserved":true,"actualNoWorldEntityIdentityInferred":true})));}

 // A compound nominal may be an independently lexicalized concept in one
 // language and a single word in another. Only exact full phrase lexical
 // identity is admitted; arbitrary adjectives or omitted modifiers cannot
 // be silently discarded to create a match.
 let phrase=|o:&Value|->Option<Value>{
  if !descriptive(o){return None;}let language=o["head"]["language"].as_str()?;let constraints=o["constraints"].as_array()?;
  if constraints.iter().any(|r|!matches!(r["relation"].as_str(),Some("det"|"compound"|"flat"|"amod"))||r["children"].as_array().is_none_or(|v|!v.is_empty())){return None;}
  let display=o["display"].as_str()?.trim();let mut parts=display.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
  if constraints.iter().any(|r|r["relation"]=="det"&&r["partOfSpeech"]=="DET"){
   let article=parts.first()?.as_str();let article_known=match language{"en"=>matches!(article,"the"|"a"|"an"),"fr"=>matches!(article,"le"|"la"|"les"|"un"|"une"|"des"),"de"=>matches!(article,"der"|"die"|"das"|"den"|"dem"|"des"|"ein"|"eine"),_=>false};
   if !article_known{return None;}parts.remove(0);
  }
  let raw=parts.join(" ");if raw.is_empty()||parts.len()==1&&constraints.iter().any(|r|r["relation"]!="det"){return None;}
  Some(json!({"language":language,"alternatives":[raw]}))
 };
 let(Some(a),Some(b))=(phrase(source),phrase(requested))else{return Ok(None);};
 if let Some((proof,false))=retained_topic_identity(&a,&b,memory,c)?{return Ok(Some(json!({"actualExactOriginalLexicalizedTopicPhraseCorrespondence":proof,"actualCompleteSourceAndRequestedNominalPhrases":[a,b],"actualOriginalAllNonArticleQualifierWordsRetained":true,"actualNoWorldEntityIdentityInferred":true})));}
 Ok(None)
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{evaluation::advance(s,grant,c)}
pub(super) fn revision_active(s:&Interaction)->bool{revision::active(s)}
pub(super) fn advance_revision(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{revision::advance(s,grant,c)}
pub(super) fn historical_scoped_witness_live(s:&Interaction,w:&Value)->Result<bool,String>{historical_revision::witness_live(s,w)}
pub(super) fn historical_scoped_witness_live_in(passages:&[Value],w:&Value)->Result<bool,String>{historical_revision::witness_live_in(passages,w)}
pub(super) fn historical_scoped_revision_receipt(s:&Interaction,add:&[Fact])->Result<Option<Value>,String>{historical_revision::current_receipt(s,add)}
pub(super) fn scoped_correction_choice_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{revision_choice::begin(s,grant,c)}
pub(super) fn scoped_choice_active(s:&Interaction)->bool{revision_choice::active(s)}
pub(super) fn advance_scoped_choice(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{revision_choice::advance(s,grant,c)}
pub(super) fn scoped_choice_roots(s:&Interaction)->BTreeSet<String>{revision_choice::roots(s)}
pub(super) fn surviving_scoped_choice(s:&Interaction,removed:&BTreeSet<String>)->Value{revision_choice::surviving(s,removed)}
pub(super) fn confirmed_scoped_choice_live(s:&Interaction)->Result<bool,String>{revision_choice::source_authorized(s,&s.meaning["actualSourceScopedPredication"])}

/// The incumbent event graph has already independently acquired the same
/// finite source predicate and its participants. Preserve a matching exact
/// scoped occurrence alongside that event graph, not a timeless binary
/// proposition. Future ordinary queries may use the same scoped carrier.
pub(super) fn project_positive_event(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,lemma:&str,lexical:&Value,event:&Value,memory:u64,c:&AtomicBool)->Result<Option<Atom>,String>{let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&pos(r)=="VERB").and_then(id)else{return Ok(None);};let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(i,n)in nodes.iter().enumerate(){let Some(id)=id(n)else{return Ok(None);};if index.insert(id,i).is_some(){return Ok(None);}if let Some(head)=n["head"].as_u64().filter(|v|*v!=0){children.entry(head).or_default().push(id);}}let local=json!({"memoryBytes":memory,"work":(nodes.len()as u64).saturating_mul(4).max(1)});let repair=if super::super::open_dialogue::correction_requested(s){super::cross_context_correction::factorized_marker(s,&model.language,&local,c)?.unwrap_or(Value::Null)}else{Value::Null};let mut composer=Composer{s,text:&s.text,surface_replay:false,desired_scope:false,model,pack:None,nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),forms:BTreeMap::new(),witnesses:vec![],reference_memo:None,query_binders:nested_query::binders(nodes,false),memory,remaining:(nodes.len()as u64).saturating_mul(4).max(1),ask:false,repair_end:repair["originalDelimitedScopeStart"].as_u64().and_then(|v|usize::try_from(v).ok()),repair_witness:repair,c};let Some(clause)=composer.clause(root)?else{return Ok(None);};if clause.negative||composer.covered.len()!=nodes.len(){return Ok(None);}let ids=lexical["originalSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let predicate=json!({"language":model.language,"lemma":lemma,"originalConceptIds":ids,"independentlyQualifiedCanonicalCoreRoleMembers":[]});let atom=Atom{predicate:PREDICATE.into(),arguments:vec![predicate,json!({"roles":clause.roles,"scope":clause.scope,"actualOriginalSourceClauseDisplay":s.text,"actualSourceEventIdentity":event})],negative:false};atom.validate(true)?;Ok(Some(atom))}
/// A completed, unsupported incumbent simple ordinary inquiry can reuse
/// richer previously attributed source scopes without broadening the
/// original request. The source is re-read independently with its actual
/// language grammar; an exact predicate candidate must occur in the already
/// authorized native scoped source knowledge.
pub(super) fn bridge_unknown_query(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if s.meaning["act"]!="query"||s.answers["status"]!="unknown"||s.meaning["actualSourceScopedPredication"].is_object()||read_only_context(&s.meaning)||s.answers["reviewedSourceQuery"].is_object()||["excludedBinding","sourceTypedAnswerConstraint","purposeExplanation","relativeConjunction","actualOriginalContextOperation"].iter().any(|k|!s.meaning[*k].is_null())||!s.knowledge.bases.iter().any(|f|f.atom.predicate==PREDICATE&&!f.epistemic.conditional()&&f.valid.contains(s.time)){return Ok(false);}let language=s.language.clone();if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if grant["work"].as_u64().unwrap_or(0)==0||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{let Some(pack)=pack else{return Ok(false);};&pack.model};let g=control_language_structure::analyze(model,&s.text,memory,c)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,c)?;let mut lex=Lexical::new(memory);let mut rows=vec![];let count=lattice["hypotheses"].as_array().map(Vec::len).unwrap_or(0).saturating_add(1);let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(0)/(count as u64));
 for(rank,g)in std::iter::once(&g).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){let v=match candidate_graph(s,model,pack,g,rank,&local,&mut lex,&Value::Null,true,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};for mut row in v{if row["meaning"]["act"]!="query"{continue;}let a=&row["meaning"]["atoms"][0]["arguments"][0];if !s.knowledge.bases.iter().filter(|f|f.atom.predicate==PREDICATE&&!f.epistemic.conditional()&&f.valid.contains(s.time)).any(|f|f.atom.arguments.first().is_some_and(|p|evaluation::predicate_identity(p,a).is_some()||p["language"]!=a["language"]&&p["originalConceptIds"].as_array().into_iter().flatten().any(|id|a["originalConceptIds"].as_array().is_some_and(|ids|ids.contains(id))))){continue;}row["meaning"]["actualOriginalIncumbentScopedQueryBridge"]=json!({"actualEarlierNativeQueryMeaning":s.meaning,"actualEarlierNativeQueryReceipt":s.answers,"actualOriginalSourceTextPreserved":true,"actualNoNewQueryAuthority":true});rows.push(row);}}
 admit_candidates(s,rows,&language,grant,c)
}

/// Independently recover the exact operand of an original nonfinite
/// conversational fragment using the same scoped nominal composer as a
/// full clause. Framing punctuation/connectors/case do not become an
/// invented predicate. The fragment may later constrain a context hole.
pub(super) fn contextual_fragment_operand(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 contextual_fragment_operand_inner(s,model,pack,graph,rank,grant,c,false)
}
/// Only an independently validated pending owner clarification supplies
/// this contextual reply framing. It does not invent a predicate.
pub(super) fn contextual_goal_reply_operand(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{contextual_fragment_operand_inner(s,model,pack,graph,rank,grant,c,true)}
fn contextual_fragment_operand_inner(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,grant:&Value,c:&AtomicBool,explicit_contextual_reply:bool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};if nodes.iter().any(|n|matches!(pos(n),"VERB"|"AUX")){return Ok(None);}
 let roots=nodes.iter().filter(|n|n["head"]==0).collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};let Some(root_id)=id(root)else{return Ok(None);};
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|tag(n).contains("Mood=Int")||tag(n).contains("PronType=Int"));
 let nominal_kind=|n:&Value|matches!(pos(n),"NOUN"|"PROPN"|"PRON"|"NUM"|"ADJ"|"ADV");
 let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(i,n)in nodes.iter().enumerate(){let Some(id)=id(n)else{return Ok(None);};if index.insert(id,i).is_some(){return Ok(None);}if let Some((a,b))=span(n){if a>=b||s.text.get(a..b)!=n["surface"].as_str(){return Ok(None);}}else{return Ok(None);}if let Some(parent)=n["head"].as_u64().filter(|v|*v!=0){children.entry(parent).or_default().push(id);}}
 let mut framing=BTreeSet::<u64>::new();let mut cases=BTreeSet::<u64>::new();let mut head=root_id;
 if matches!(pos(root),"ADP"|"CCONJ")||pos(root)=="PRON"&&tag(root).contains("PronType=Int"){
  let candidates=children.get(&root_id).into_iter().flatten().filter_map(|i|nodes.get(*index.get(i)?)).filter(|n|nominal_kind(n)&&matches!(rel(n).split(':').next(),Some("obl"|"obj"|"nmod"|"dep"|"conj"))).filter(|n|pos(root)!="PRON"||id(n).is_some_and(|i|children.get(&i).into_iter().flatten().filter_map(|k|nodes.get(*index.get(k)?)).any(|k|rel(k)=="case"))).collect::<Vec<_>>();
  if let [n]=candidates.as_slice(){head=id(n).ok_or("E_SCOPE: fragment nominal head")?;framing.insert(root_id);if pos(root)=="ADP"{cases.insert(root_id);}}
  else if !nominal_kind(root){return Ok(None);}
 }
 let head_node=&nodes[index[&head]];if !nominal_kind(head_node){return Ok(None);}let head_start=span(head_node).map(|v|v.0).unwrap_or(0);
 let mut excluded=BTreeSet::new();for k in children.get(&head).into_iter().flatten(){let n=&nodes[index[k]];if rel(n)=="case"{framing.insert(*k);cases.insert(*k);excluded.insert(*k);}else if matches!(rel(n).split(':').next(),Some("cc"|"discourse"))&&span(n).is_some_and(|(_,b)|b<=head_start){framing.insert(*k);excluded.insert(*k);}}
 let continuation=framing.iter().filter_map(|i|nodes.get(index[i])).any(|n|pos(n)=="CCONJ"||tag(n).contains("PronType=Dem")||pos(n)=="PRON"&&tag(n).contains("PronType=Int"));
 if !question&&!continuation&&!explicit_contextual_reply{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);
 let mut composer=Composer{s,text:&s.text,surface_replay:false,desired_scope:false,model,pack,nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),forms:BTreeMap::new(),witnesses:vec![],reference_memo:None,query_binders:BTreeMap::new(),memory,remaining:work,ask:question,repair_end:None,repair_witness:Value::Null,c};
 let mut framing_rows=vec![];let mut case_terms=vec![];for i in &framing{let Some(n)=composer.node(*i)else{return Ok(None);};if !composer.claim(*i)?{return Ok(None);}let forms=composer.forms(*i)?;let lexical=lexical_identity(&model.language,&forms);if cases.contains(i){case_terms.push(lexical.clone());}framing_rows.push(json!({"actualOriginalFragmentFrameToken":n,"actualOriginalFramingLexicalIdentity":lexical,"actualOriginalOperation":super::composed_scope::original_operator(&model.language,&n),"actualFramingNotIndependentWorldPredicate":true}));}
 let Some(mut operand)=composer.nominal(head,&excluded,0)?else{return Ok(None);};for n in nodes.iter().filter(|n|pos(n)=="PUNCT"){if let Some(i)=id(n){if !composer.covered.contains(&i)&&!composer.claim(i)?{return Ok(None);}}}
 if composer.covered.len()!=nodes.len(){return Ok(None);}let original_display=operand["actualCanonicalOperand"]["display"].as_str().unwrap_or("").trim_end_matches(['?','？','.','。','!','！',',']).trim().to_owned();if !original_display.is_empty(){operand["actualCanonicalOperand"]["display"]=json!(original_display);}
 let forms=composer.forms(head)?;let lexical=lexical_identity(&model.language,&forms);let mut roots=BTreeSet::new();for witness in &composer.witnesses{reference_roots(&witness["actualReferenceWitness"],&mut roots);}
 Ok(Some(json!({"actualOriginalFragmentSource":s.source,"actualOriginalFragmentSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalFragmentAbsoluteSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualOriginalLanguage":model.language,"actualOriginalNativeModelRevision":model.revision,"actualOriginalIndependentStructureRank":rank,"actualCompleteOriginalFragmentCoverage":true,"actualOriginalQuestionForce":question,"actualOriginalContinuationFraming":continuation,"actualExplicitSourceBoundGoalClarificationContext":explicit_contextual_reply,"actualOriginalFragmentFramingTokens":framing_rows,"actualOriginalCaseRoleMarkers":case_terms,"actualOriginalHeadLexicalIdentity":lexical,"actualOriginalFragmentOperand":operand["actualCanonicalOperand"],"actualOriginalFragmentOperandWitness":operand,"actualOriginalTypedRoleAndQualifierWitnesses":composer.witnesses,"actualOriginalReferencedSourceRoots":roots,"actualNoPredicateOrActionAuthorityInvented":true,"workThisFragment":work.saturating_sub(composer.remaining)})))
}
