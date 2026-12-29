//! Realize the actual source component as a small discourse of evidence-backed
//! claims, not a dump of every pairwise geometry edge or model label. Ordered
//! logical arguments, source scope, attribution, and competing worlds survive
//! through the ordinary native semantic realizer and compact surface.
use super::*;
#[path="source_native_role_authority.rs"] mod role_authority;
#[path="source_native_explanation_discourse.rs"] mod source_native_explanation_discourse;
use source_native_explanation_discourse::{Lexicon,Connection};
#[derive(Clone)]struct Move{kind:&'static str,atom:Value,roles:BTreeSet<String>,relations:BTreeSet<String>,witnesses:BTreeSet<String>,worlds:BTreeSet<String>,counter:bool,conditions:BTreeSet<String>,support:Vec<Value>,event_frame:Option<Value>}
fn digest(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn add(out:&mut BTreeMap<String,Move>,kind:&'static str,atom:Value,roles:BTreeSet<String>,relations:BTreeSet<String>,witness:&Value,world:Option<&str>,counter:bool){
 if roles.is_empty()||atom["predicate"].as_str().is_none_or(str::is_empty){return;}let key=digest(&json!([kind,atom]));let m=out.entry(key).or_insert_with(||Move{kind,atom,roles:roles.clone(),relations:BTreeSet::new(),witnesses:BTreeSet::new(),worlds:BTreeSet::new(),counter:false,conditions:BTreeSet::new(),support:Vec::new(),event_frame:None});m.roles.extend(roles);m.relations.extend(relations);m.witnesses.insert(digest(witness));if let Some(w)=world{m.worlds.insert(w.into());}m.counter|=counter;
}
fn source_handle(scene:&Value,id:&str)->String{
 let full=if id.len()==64&&id.bytes().all(|v|v.is_ascii_hexdigit()){id.to_owned()}else{digest(&json!([id,&scene["occurrences"][id]["scope"]]))};
 let mut width=8usize;for(other,_)in scene["occurrences"].as_object().into_iter().flatten(){if other==id||other.len()!=64||!other.bytes().all(|b|b.is_ascii_hexdigit()){continue;}let shared=full.bytes().zip(other.bytes()).take_while(|(a,b)|a==b).count();if shared<full.len(){width=width.max(shared+1);}}
 full[..width.min(full.len())].into()
}
fn role_text(scene:&Value,id:&str)->String{
 let o=&scene["occurrences"][id];let handle=source_handle(scene,id);
 let names=o["sourceCues"].as_array().into_iter().flatten().filter(|v|crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,v)&&v["sourceFacts"].as_array().is_some_and(|a|!a.is_empty())&&v["authority"].as_str().is_some_and(|a|!["hypothesis","conditional","candidate","model","prior"].iter().any(|k|a.contains(k)))).filter_map(|v|v["text"].as_str()).collect::<BTreeSet<_>>();
 if names.len()==1{return format!("{} (source reference {handle})",names.first().unwrap());}
 if let(Some(a),Some(b),Some(units))=(o["sourceInterval"]["start"].as_i64(),o["sourceInterval"]["end"].as_i64(),o["scope"]["units"].as_str()){return format!("source interval {a}–{b} ({units}), reference {handle}");}
 if coord(o).is_some(){format!("source region {handle}")}else{format!("source observation {handle}")}
}
fn atom(p:&str,args:Vec<Value>,negative:bool)->Value{json!({"predicate":p,"arguments":args,"negative":negative})}
fn atom_roles(scene:&Value,a:&Value)->BTreeSet<String>{
 // Native n-ary and functional claims have structured arguments (ordered
 // role lists, state transitions and bound contexts), not only bare IDs.
 // Retain every exact current source occurrence found inside them.
 let mut out=BTreeSet::new();let mut pending=a["arguments"].as_array().into_iter().flatten().collect::<Vec<_>>();
 while let Some(v)=pending.pop(){if crate::cognition::semantic::variable(v).is_some(){continue;}match v{Value::String(id)if valid(&scene["occurrences"][id])=>{out.insert(id.clone());},Value::Array(a)=>pending.extend(a.iter()),Value::Object(o)=>pending.extend(o.values()),_=>{}}}out
}
fn actual_relation_kind(r:&Value)->Option<(&'static str,&'static str)>{let status=r["status"].as_str()?;let source=r["sourceRelation"].as_str().unwrap_or("");let observed=matches!(status,"measured"|"derived");let predicate=match r["relation"].as_str()?{"contains"=>"source_contains","leftOf"=>"left_of","above"=>"above","earlierThan"=>"source_before","overlaps"=>"overlaps","disjoint"=>"disjoint","sourcePart"=>"source_has_part","sourceConnection" if source.contains("directed")&&!source.contains("undirected")=>"source_points_to","sourceConnection"=>"source_connection_direction_unresolved","eventParticipation"=>"source_event_participation","roleRecurrence" if source.contains("panel")=>"conditional_source_role_correspondence","roleRecurrence"=>return None,_=>return None};Some((if observed{"measured"}else{"structural-candidate"},predicate))}
fn surface_atom(scene:&Value,a:&Value)->Value{
 fn surface(scene:&Value,x:&mut Value){if crate::cognition::semantic::variable(x).is_some(){return;}if let Some(id)=x.as_str().filter(|id|valid(&scene["occurrences"][*id])){*x=json!(role_text(scene,id));}
 else if let Some(a)=x.as_array_mut(){for v in a{surface(scene,v);}}
 else if let Some(o)=x.as_object_mut(){for v in o.values_mut(){surface(scene,v);}}}
 let mut b=a.clone();if let Some(args)=b["arguments"].as_array_mut(){for x in args{surface(scene,x);}}b
}
fn term_text(x:&Value)->String{match x{Value::String(s)=>s.clone(),Value::Array(v)=>format!("({})",v.iter().map(term_text).collect::<Vec<_>>().join("; ")),Value::Object(o)=>o.iter().map(|(k,v)|format!("{}: {}",k.replace('_'," "),term_text(v))).collect::<Vec<_>>().join("; "),_=>x.to_string()}}
/// Reuse native typed state-transition argument structure to express an
/// arbitrary observed or predicted mechanism without exposing raw role
/// arrays as JSON or asserting a physical cause.
fn structured_state_transition_surface(a:&Value)->Option<String>{
 let p=a["predicate"].as_str()?;let args=a["arguments"].as_array()?;
 let (prediction,antecedent,consequence)=match p{"source_original_contrastive_state_transition_association"|"source_original_contrastive_state_transition_candidate" if args.len()==6=>(false,4usize,5usize),"source_original_conditional_transition_mechanism_prediction" if args.len()==5=>(true,3usize,4usize),_=>return None};
 if a["negative"]==true{return None;}
 let state=|i:usize|->Option<(String,String,String)>{
  let t=args[i].as_array().filter(|t|t.len()==4)?;let mut predicate=t[0].as_str()?.replace(['_','-']," ");if let Some(literal)=t[1].as_str().filter(|v|!v.is_empty()){predicate.push_str(" for ");predicate.push_str(literal);}
  Some((predicate,term_text(&t[2]),term_text(&t[3])))
 };
 let (p,before,after)=state(antecedent)?;let(q,old,new)=state(consequence)?;
 let first=format!("{} for {} changes from ‘{}’ to ‘{}’ at {}",p,term_text(&args[0]),before,after,term_text(&args[1]));
 if prediction{Some(format!("given that {first}, the conditionally predicted later {} for {} is ‘{}’ rather than the current ‘{}’; its actual later state is not observed",q,term_text(&args[2]),new,old))}
 else{Some(format!("{first}; in the observed sequence, {} for {} then changes from ‘{}’ to ‘{}’ at {}. This is a source-state association, not proof of a physical cause",q,term_text(&args[2]),old,new,term_text(&args[3])))}
}
fn fallback(a:&Value)->String{if let Some(text)=structured_state_transition_surface(a){return text;}let p=a["predicate"].as_str().unwrap_or("relation").replace('_'," ");let args=a["arguments"].as_array().into_iter().flatten().map(term_text).collect::<Vec<_>>();let neg=a["negative"]==true;if args.len()==2{match p.as_str(){"source contains"=>format!("{} {}contains {} in the source projection",args[0],if neg{"does not "}else{""},args[1]),"source points to"=>format!("the depicted connection {}points from {} to {}",if neg{"does not "}else{""},args[0],args[1]),"source connection direction unresolved"=>format!("{} and {} have a possible depicted connection whose direction is unresolved",args[0],args[1]),"source has part"=>format!("{} {}has {} as a represented part",args[0],if neg{"does not "}else{""},args[1]),"instance of"|"type"=>format!("{} {}represents {}",args[0],if neg{"does not "}else{""},args[1]),"source before"=>format!("{} {}precedes {} in the source clock",args[0],if neg{"does not "}else{""},args[1]),"left of"=>format!("{} is {}to the left of {}",args[0],if neg{"not "}else{""},args[1]),"above"=>format!("{} is {}above {}",args[0],if neg{"not "}else{""},args[1]),"overlaps"=>format!("{} {}overlaps {}",args[0],if neg{"does not "}else{""},args[1]),"disjoint"=>format!("{} is {}separate from {}",args[0],if neg{"not "}else{""},args[1]),_=>format!("{} {}has the relation ‘{}’ to {}",args[0],if neg{"does not "}else{""},p,args[1])}}else{format!("{}{} involving {}",if neg{"not "}else{""},p,args.join(", "))}}
/// Reconstruct n-ary source-attributed event meaning only from exact
/// current goal-conditioned premises within one source scope and world.
/// Semantic event IDs remain local abstractions, not physical identity.
fn source_event_frames(moves:&mut BTreeMap<String,Move>,premises:&[Value],scene:&Value,world:Option<&str>,remaining:&mut u64,deferred:&mut usize,c:&AtomicBool)->Result<(),String>{
 use super::super::source_native_event_route_receipt as route;
 let mut groups=BTreeMap::<(String,String,String),(route::Route,Vec<&Value>,bool)>::new();
 for p in premises{let q=&p["actualOriginalCurrentGoalSourcePremise"];let a=&q["actualConditionalInferredAtom"];if !matches!(a["predicate"].as_str(),Some("event_relation"|"event_argument"|"event_grammatical_tense"|"event_grammatical_form"|"event_source_statement")){if *remaining==0{*deferred+=1;continue;}*remaining-=1;add(moves,"native-source-premise",a.clone(),strings(&q["actualBoundSourceOccurrenceIds"]),BTreeSet::new(),p,world,false);continue;}let Some(event)=a["arguments"][0].as_str()else{continue;};
  let routes=if matches!(a["predicate"].as_str(),Some("event_relation"|"event_argument")){route::direct_for(q).into_iter().collect::<Vec<_>>()}else{route::direct_context_routes(q,event)};if routes.is_empty(){*deferred+=1;continue;}
  for r in routes{let key=(digest(&p["actualOriginalScope"]),r.event.clone(),r.id.clone());let entry=groups.entry(key).or_insert_with(||(r.clone(),vec![],false));if entry.0!=r{entry.2=true;}else{entry.1.push(p);}}
 }
 let mut alternatives=BTreeMap::<(String,String),Vec<route::Route>>::new();for ((scope,event,_),(r,_,_)) in &groups{alternatives.entry((scope.clone(),event.clone())).or_default().push(r.clone());}
 for((scope,event,route_id),(route,rows,conflicting_receipt))in groups{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source event discourse".into());}if conflicting_receipt{*deferred+=1;continue;}let mut predicates=BTreeMap::<(String,bool),Vec<&Value>>::new();let mut participants=BTreeMap::<(String,String,bool),Vec<&Value>>::new();let mut context=Vec::new();for p in rows{if *remaining==0{*deferred+=1;continue;}*remaining-=1;let q=&p["actualOriginalCurrentGoalSourcePremise"];let a=&q["actualConditionalInferredAtom"];let negative=a["negative"]==true;match a["predicate"].as_str(){Some("event_relation")=>{if let Some(pred)=a["arguments"][1].as_str(){predicates.entry((pred.into(),negative)).or_default().push(p);}},Some("event_argument")=>{if let(Some(role),Some(id))=(a["arguments"][1].as_str(),a["arguments"][2].as_str()){if valid(&scene["occurrences"][id]){participants.entry((role.into(),id.into(),negative)).or_default().push(p);}}},_=>context.push(p)}}
  // A resource-truncated or conflicting route cannot be presented as a
  // completed n-ary source event. Leave its actual unsatisfied obligation.
  if predicates.keys().cloned().collect::<BTreeSet<_>>()!=route.predicates||participants.keys().cloned().collect::<BTreeSet<_>>()!=route.bindings{*deferred+=1;continue;}
  let roles=participants.keys().map(|(_,id,_)|id.clone()).collect::<BTreeSet<_>>();let other=alternatives.get(&(scope.clone(),event.clone())).map(Vec::as_slice).unwrap_or(&[]);let predicates_compete=predicates.len()>1||other.iter().any(|r|r.id!=route_id&&(r.bindings!=route.bindings||r.predicates!=route.predicates));
  let predicate_opposition=predicates.keys().filter(|(p,sign)|predicates.contains_key(&(p.clone(),!*sign))||other.iter().any(|r|r.predicates.contains(&(p.clone(),!*sign)))).map(|(p,_)|p.clone()).collect::<BTreeSet<_>>();
  for((predicate,negative),evidence)in predicates{let a=atom("event_relation",vec![json!(event),json!(predicate)],negative);let counter=participants.keys().any(|(role,id,sign)|participants.contains_key(&(role.clone(),id.clone(),!*sign))||other.iter().any(|r|r.bindings.contains(&(role.clone(),id.clone(),!*sign))));let key=digest(&json!(["source-event-frame",scope,event,route_id,predicate,negative,participants.keys().collect::<Vec<_>>(),world]));
   let mut witnesses=evidence.iter().map(|p|digest(p)).collect::<BTreeSet<_>>();for ps in participants.values(){witnesses.extend(ps.iter().map(|p|digest(p)));}witnesses.extend(context.iter().map(|p|digest(p)));
   let projected=evidence.iter().any(|p|{let v=&p["actualOriginalCurrentGoalSourcePremise"]["actualOriginalSourceConditionedPremiseWitness"]["actualCanonicalSceneWitness"];v["actualOriginalNativeProjectedEventFrame"].is_object()||v["actualOriginalProjectedObserverRelationWitness"]["actualOriginalNativeProjectedEventFrame"].is_object()});let frame=json!({"actualOriginalSourceEventIdentity":event,"actualOriginalEventFrameProofRouteIdentity":route_id,"actualOriginalEventFrameProofRoutePremiseIds":route.premises,"actualCompleteSelectedEventRouteCoverage":true,"actualProjectedOriginalObservationEventMeaning":projected,"actualOriginalScopeDigest":scope,"actualOriginalAttributedEventPredicate":predicate,"actualOriginalAttributedEventPolarity":negative,"actualConditionalOriginalEventPredicatePremises":evidence,"actualConditionalOriginalEventArgumentPremises":participants.iter().map(|((role,id,negative),w)|json!({"actualOriginalNativeRole":role,"actualOriginalSourceOccurrenceId":id,"actualOriginalRoleNegativePolarity":negative,"actualSourcePremises":w})).collect::<Vec<_>>(),"actualOriginalSourceEventContextPremises":context,"actualCompetingEventPredicateAlternativesRetained":predicates_compete,"originalSourceEventNotObservedPhysicalAction":true});
   let m=moves.entry(key).or_insert_with(||Move{kind:if projected{"native-source-projected-event"}else{"native-source-event"},atom:a,roles:roles.clone(),relations:BTreeSet::new(),witnesses:BTreeSet::new(),worlds:BTreeSet::new(),counter:false,conditions:BTreeSet::new(),support:Vec::new(),event_frame:Some(frame)});m.witnesses.extend(witnesses);m.counter|=counter||predicate_opposition.contains(&predicate);if let Some(w)=world{m.worlds.insert(w.into());}
  }
 }Ok(())
}
fn event_surface(scene:&Value,frame:&Value,lex:&Lexicon,worlds:&BTreeSet<String>)->String{let pred=frame["actualOriginalAttributedEventPredicate"].as_str().unwrap_or("event").replace('_'," ");let mut roles=BTreeMap::<&str,Vec<(&str,String)>>::new();for p in frame["actualConditionalOriginalEventArgumentPremises"].as_array().into_iter().flatten(){let(Some(role),Some(id))=(p["actualOriginalNativeRole"].as_str(),p["actualOriginalSourceOccurrenceId"].as_str())else{continue;};roles.entry(role).or_default().push((id,format!("{}{}",if p["actualOriginalRoleNegativePolarity"]==true{"not "}else{""},lex.reference(scene,id,worlds))));}let role_texts=roles.into_iter().map(|(r,mut x)|{x.sort();x.dedup();let mut labels=Vec::new();for(id,label)in &x{let same=x.iter().filter(|(other,other_label)|other!=id&&other_label==label).count()>0;labels.push(if same{format!("{label} (source reference {})",source_handle(scene,id))}else{label.clone()});}format!("{}: {}",r.replace('_'," "),labels.join(" / "))}).collect::<Vec<_>>();format!("{} {}‘{pred}’ with {}. {}This source-scoped event meaning does not establish a physical action",if frame["actualProjectedOriginalObservationEventMeaning"]==true{"Reviewed source geometry conditionally supports"}else{"An original source describes"},if frame["actualOriginalAttributedEventPolarity"]==true{"not "}else{""},role_texts.join("; "),if frame["actualCompetingEventPredicateAlternativesRetained"]==true{"Other original source event-frame interpretations remain. "}else{""})}
fn surface_present_goals(fits:&[source_native_explanation_discourse::Fit],out:&mut BTreeSet<usize>){for fit in fits.iter().filter(|f|f.is_exact()){if let Some(i)=fit.goal_ordinal(){out.insert(i);}}}
pub(super) fn render(s:&Interaction,scene:&Value,row:&Value,cl:&Clause,focus:&BTreeSet<String>,relevant:&BTreeSet<String>,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<(String,Value),String>{
 let mut moves=BTreeMap::new();let mut worlds=BTreeSet::new();let mut deferred=0usize;
 for w in row["actualOriginalSourceComponentRelationshipWitnesses"].as_array().into_iter().flatten(){let r=&w["actualOriginalSourceRelation"];let(Some((kind,p)),Some(a),Some(b),Some(rid))=(actual_relation_kind(r),r["from"].as_str(),r["to"].as_str(),w["actualOriginalSourceRelationId"].as_str())else{continue;};if *remaining==0{deferred+=1;continue;}*remaining-=1;add(&mut moves,kind,atom(p,vec![json!(a),json!(b)],false),BTreeSet::from([a.into(),b.into()]),BTreeSet::from([rid.into()]),w,None,false);}
 for w in row["actualNativeCompetingSourceInterpretations"].as_array().into_iter().flatten(){let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};let local=wid.ends_with("-context-only");if !local{worlds.insert(wid.to_owned());}let world=(!local).then_some(wid);
 for q in w["actualConditionalSourceSemanticAssignments"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;let h=&q["actualOriginalSourceSemanticHypothesis"];let Some(p)=h["predicate"].as_str()else{continue;};let args=h["subjects"].as_array().cloned().unwrap_or_default();let roles=strings(&h["subjects"]);let mut rels=strings(&h["supportRelations"]);let counter=strings(&h["counterRelations"]);rels.extend(counter.iter().cloned());rels.extend(strings(&q["actualOriginalRelationDependencies"]));add(&mut moves,if h["status"]=="attributed"{"attributed"}else{"semantic-candidate"},atom(p,args,h["negative"]==true),roles,rels,q,world,!counter.is_empty());}
 for q in w["actualConditionalSourceRoleAssignments"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;let(Some(id),Some(p))=(q["actualOriginalSourceOccurrenceId"].as_str(),q["actualConditionalSourceRoleCandidate"]["phrase"].as_str())else{continue;};let candidate=&q["actualConditionalSourceRoleCandidate"];let owner=candidate["authority"]=="owner-attributed-exact-source-role-interpretation-not-observed-class";let qualified=q["actualConditionalIndependentOriginalNativeRuleClassEntailments"].as_array().is_some_and(|a|!a.is_empty());let corroborated=w["actualConditionalSourceSemanticAssignments"].as_array().into_iter().flatten().any(|r|strings(&r["actualSourceOccurrenceIds"]).contains(id));if !owner&&!qualified&&!corroborated&&!focus.contains(id)&&!relevant.contains(id){continue;}let predicate=role_authority::reference_predicate(candidate["authority"].as_str().unwrap_or("")).unwrap_or("instance_of");add(&mut moves,if owner{"attributed"}else{"semantic-candidate"},atom(predicate,vec![json!(id),json!(p)],false),BTreeSet::from([id.into()]),BTreeSet::new(),q,world,false);}
 for q in w["actualOriginalSourceAttributedLiteralProperties"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;let(Some(id),Some(p))=(q["actualCurrentSourcePropertyRoleOccurrenceId"].as_str(),q["actualSourceAttributedNativePredicate"].as_str())else{continue;};let mut args=vec![json!(id)];if let Some(v)=q["actualSourceAttributedNativeClassOrRoleLiteral"].as_str(){args.push(json!(v));}let mut rels=strings(&q["actualRequiredCrossSourceRoleReferenceRelations"]);if let Some(r)=q["actualOriginalSourceClassOrPropertyClaimRelationId"].as_str(){rels.insert(r.into());}add(&mut moves,if q["actualSourceStatementConditionalOrModal"]==true{"modal-attributed"}else{"attributed"},atom(p,args,q["actualSourceAttributedNativeNegativePolarity"]==true),BTreeSet::from([id.into()]),rels,q,world,false);}
 for q in w["actualConditionalSourceLearnedProperties"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;add(&mut moves,"learned-candidate",q["atom"].clone(),atom_roles(scene,&q["atom"]),BTreeSet::new(),q,world,false);}
 for q in w["actualConditionalNativeAlternativeExplanations"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;let a=&q["actualOriginalSourceTargetConditionalAtom"];let roles=atom_roles(scene,a);if roles.is_empty()||a["predicate"].as_str().is_none_or(str::is_empty){continue;}let key=digest(&json!(["hypothetical-explanation",a,digest(q)]));let m=moves.entry(key).or_insert_with(||Move{kind:"hypothetical-explanation",atom:a.clone(),roles,relations:BTreeSet::new(),witnesses:BTreeSet::from([digest(q)]),worlds:BTreeSet::new(),counter:false,conditions:BTreeSet::new(),support:Vec::new(),event_frame:None});if let Some(w)=world{m.worlds.insert(w.into());}{for p in q["actualConditionalExplanationPrerequisites"].as_array().into_iter().flatten(){let premise=&p["actualConditionedPrerequisite"];let state=p["actualConditionalPrerequisiteState"].as_str().unwrap_or("unresolved").replace('-', " ");m.conditions.insert(format!("{} ({state})",fallback(&surface_atom(scene,premise))));}}}
 source_event_frames(&mut moves,w["actualGoalConditionedNativeSourcePremises"].as_array().map(Vec::as_slice).unwrap_or(&[]),scene,world,remaining,&mut deferred,c)?;
 for q in w["actualConditionalNativeKnowledgeProofs"].as_array().into_iter().flatten(){if *remaining==0{deferred+=1;continue;}*remaining-=1;let r=&q["actualOriginalSourceConditionedProof"];let a=&r["actualConditionalInferredAtom"];let kind=if q["actualIndependentNativeKnowledgeSourceRoots"].as_array().is_some_and(|a|!a.is_empty()){"independent-native-inference"}else{"semantic-candidate"};add(&mut moves,kind,a.clone(),atom_roles(scene,a),BTreeSet::new(),q,world,r["actualOpposingProofInSameConditionalWorld"]==true);let key=digest(&json!([kind,a]));if let Some(m)=moves.get_mut(&key){let mut premises=Vec::new();for p in r["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten().map(|p|&p["actualNativeAtom"]).chain(r["actualRelevantAcquiredBackgroundKnowledgeWitnesses"].as_array().into_iter().flatten().map(|p|&p["actualExactAcquiredBackgroundFact"]["atom"])){if p["predicate"].is_string()&&!p["arguments"].as_array().is_none_or(Vec::is_empty)&&!premises.contains(p){premises.push(p.clone());}}if !premises.is_empty(){let support=json!({"actualNativeInferenceProofWorld":world,"actualNativeInferenceBeliefId":r["actualConditionalNativeProofBeliefId"],"actualNativePremiseAtoms":premises});if !m.support.contains(&support){m.support.push(support);}}}}
 }
 let moves=moves.into_values().collect::<Vec<_>>();
 // Compare against every retained current interpretation, including ones
 // with no claim for this component; absence is not agreement.
 worlds.extend(scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str().map(str::to_owned)));
 let participants=moves.iter().flat_map(|m|m.roles.iter().cloned()).collect::<BTreeSet<_>>();
 let mut reference_work=(*remaining/4).max(1).min(*remaining);let before_reference=reference_work;
 let lex=Lexicon::acquire(scene,&participants,&worlds,&mut reference_work,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12,c)?;
 *remaining=remaining.saturating_sub(before_reference.saturating_sub(reference_work));
 let joint_complete=scene["actualJointSceneInference"]["allAlternativeDomainsIndependentlyExcludedAndSolved"]==true&&
     scene["actualJointSceneInference"]["actualAlternativeInterpretationsDeferredFromPresentation"].as_u64().unwrap_or(1)==0;
 let move_refs=moves.iter().collect::<Vec<_>>();
 let fits=moves.iter().map(|m|source_native_explanation_discourse::fits(scene,&lex,cl,m)).collect::<Vec<_>>();
 let mut planning_work=*remaining/4;
 let before_planning=planning_work;
 let plan=source_native_explanation_discourse::plan(&move_refs,&fits,focus,relevant,cl,&mut planning_work,c)?;
 *remaining=remaining.saturating_sub(before_planning.saturating_sub(planning_work));
 let mut text=Vec::<String>::new();let mut receipts=Vec::new();let mut presented_goals=BTreeSet::<usize>::new();let mut reference_receipts=BTreeMap::<String,Value>::new();let mut reference_bytes=0u64;let mut reference_deferred_count=0usize;
 let budget=(cl.text.chars().count().saturating_mul(8).max(900)).min((grant["memoryBytes"].as_u64().unwrap_or(64<<20)/16384).max(512)as usize);
 let mut used=0usize;let mut native_work=(*remaining).min(grant["work"].as_u64().unwrap_or(10000)/12);
 let mut surfaced=BTreeSet::new();
 for item in plan{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source component discourse".into());}
  let m=&moves[item.index];let fit=source_native_explanation_discourse::best(&fits[item.index]);
  let class_subject=m.atom["predicate"]=="instance_of"||m.atom["predicate"]=="type";
  let surface=lex.realize_atom(scene,&m.atom,&m.worlds,class_subject);
  let mut reference_ids=vec![];let mut required_handles=BTreeSet::<String>::new();let mut reference_deferred=false;
  for id in &m.roles{let raw=class_subject&&m.atom["arguments"][0]==*id;let proof=lex.reference_evidence(scene,id,&m.worlds,raw);
      if let(Some(h),Some(t))=(proof["actualStableSourceOccurrenceReference"].as_str(),proof["actualSourceReferentExpression"].as_str()){
          if t.contains(h){required_handles.insert(h.to_owned());}
      }
      let key=digest(&proof);reference_ids.push(key.clone());
      if !reference_receipts.contains_key(&key){let size=crate::cognition::engineering::resident_bytes(&proof)?.saturating_mul(2);if reference_bytes.saturating_add(size)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12{reference_bytes+=size;reference_receipts.insert(key,proof);}else{reference_deferred=true;reference_deferred_count=reference_deferred_count.saturating_add(1);}}
  }
  let mut native=false;let mut presented=false;let mut compact_surface=Value::Null;
  if item.connection!=Connection::Duplicate&&used<budget{
   let mut claim=m.event_frame.as_ref().map(|f|event_surface(scene,f,&lex,&m.worlds)).unwrap_or_else(||fallback(&surface));
   if m.event_frame.is_none()&&native_work>=256&&used+claim.len()<budget&&!m.atom["predicate"].as_str().is_some_and(|p|p.starts_with("source_")){
    let mut local=grant.clone();let amount=native_work.min(1000);native_work-=amount;*remaining=remaining.saturating_sub(amount);local["work"]=json!(amount);
    match crate::cognition::workspace::dialogue::realize_document_conclusion(s,&surface,&local,c){Ok(Some(v))if !v.trim().is_empty()&&required_handles.iter().all(|h|v.contains(h))=>{claim=v;native=true;},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{}}
   }
   let compared_all_worlds=!worlds.is_empty()&&m.worlds==worlds&&joint_complete&&deferred==0&&row["actualSourceComponentSearchComplete"]==true;
   let qualification=match m.kind{
    "measured"=>"The source projection shows",
    "attributed"=>"The original source states",
    "modal-attributed"=>"The source presents a conditional statement",
    "independent-native-inference"=>"Using independently acquired knowledge, this conditionally implies",
    "semantic-candidate"|"learned-candidate"|"structural-candidate"=>"A source-supported interpretation is",
    "native-source-premise"=>"The original source conditionally supports",
    _=>"",
   };
   let prefix=match item.connection{
    Connection::Contrast=>"There is also opposing source evidence: ",
    Connection::Alternative=>"A different retained interpretation is: ",
    Connection::Premise=>"The inference depends on this source-supported premise: ",
    Connection::Context=>"Related source context: ",
    Connection::Answer|Connection::Overview|Connection::Duplicate=>"",
   };
   if m.kind=="hypothetical-explanation"{claim=format!("One possible explanation for {claim} requires {}; this is not established causal proof",if m.conditions.is_empty(){"unresolved prerequisites".into()}else{m.conditions.iter().cloned().collect::<Vec<_>>().join("; ")});}
   else if !qualification.is_empty(){claim=format!("{qualification}: {claim}");}
   if m.counter&&item.connection!=Connection::Contrast{claim.push_str(" (opposing evidence remains)");}
   if !m.worlds.is_empty()&&!compared_all_worlds&&item.connection!=Connection::Alternative{claim.push_str(" (conditional on a retained interpretation)");}
   let mut sentence=format!("{prefix}{}.",claim.trim_end_matches(['.',' ',';']));
   // The actual proof premises are used when explaining a derived conclusion,
   // even when a premise did not have its own selected discourse move.
   if !m.support.is_empty()&&cl.qualified.contains_key(&Need::Consequence){
    let mut seen=BTreeSet::new();
    for proof in &m.support{
      let atoms=proof["actualNativePremiseAtoms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
      let evidence_worlds=proof["actualNativeInferenceProofWorld"].as_str().map(|w|BTreeSet::from([w.to_owned()])).unwrap_or_default();
      let grounds=atoms.iter().filter(|a|!surfaced.contains(&digest(a))).map(|a|fallback(&lex.realize_atom(scene,a,&evidence_worlds,false))).collect::<Vec<_>>();
      if grounds.is_empty()||!seen.insert(digest(&json!(grounds))){continue;}
      let explanation=format!(" {} {}.",if evidence_worlds.is_empty(){"Its native inference uses"}else{"Under a retained interpretation, its native inference uses"},grounds.join("; "));
      if used+sentence.len()+explanation.len()<=budget{sentence.push_str(&explanation);}
    }
   }
   if used.saturating_add(sentence.len()+1)<=budget{
    used+=sentence.len()+1;surface_present_goals(&fits[item.index],&mut presented_goals);
    surfaced.insert(digest(&m.atom));compact_surface=json!(sentence);text.push(sentence);presented=true;
   }else{deferred+=1;}
  }else if item.connection!=Connection::Duplicate{deferred+=1;}
  receipts.push(json!({"actualOriginalNativeSourceAtom":m.atom,"actualOriginalSourceOccurrenceIds":m.roles,
      "actualOriginalSourceRelationIds":m.relations,"actualOriginalSourceWitnessDigests":m.witnesses,
      "actualCompatibleSourceInterpretationIds":m.worlds,
      "actualSameClaimAcrossComparedWorlds":!worlds.is_empty()&&m.worlds==worlds&&joint_complete&&deferred==0&&row["actualSourceComponentSearchComplete"]==true,
      "actualEpistemicDiscourseKind":m.kind,"actualOriginalNativeGoalGeometricAndSemanticFit":fit.receipt(),
      "actualNativeDiscourseConnection":item.connection.label(),"actualNativeInferencePremiseGroups":m.support,"actualOriginalReferentExpressionProofDigests":reference_ids,"actualUniqueSourceReferenceHandlePreservationRequired":required_handles,"actualSourceReferenceProofReceiptDeferred":reference_deferred,
      "actualNativeSurfaceRealizerUsed":native, "actualConclusionInCompactSurface":presented,"actualCompactSourceClaimText":compact_surface,
      "actualOpposingSourceEvidenceRetained":m.counter,"actualConditionalExplanationPrerequisiteSurface":m.conditions,
      "actualOriginalSourceEventFrame":m.event_frame}));
 }
 let unresolved=cl.native["atoms"].as_array().into_iter().flatten().enumerate().filter(|(i,a)|a["arguments"].as_array().is_some_and(|x|!x.is_empty())&&!presented_goals.contains(i)).map(|(_,a)|a.clone()).collect::<Vec<_>>();
 if deferred>0{text.push("Additional distinct source claims remain deferred or in the detailed source proof.".into());}
 Ok((text.join(" "),json!({"actualSourceComponentCommunicativeMoves":receipts,"actualExactNativeSourceReferentExpressionInventory":reference_receipts,"actualSourceReferenceExpressionEvidenceDeferredCount":reference_deferred_count,
     "actualNativeSourceGoalClaimsStillUnresolved":unresolved,
     "actualPresentedNativeGoalAtomOrdinals":presented_goals,
     "actualDeferredDistinctSourceClaims":deferred,"actualOriginalSourceScopePreserved":true,
     "physicalWorldTruthEstablished":false})))
}
