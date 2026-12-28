//! Ordinary owner statements are discourse updates, not prompts to echo.
//! Discover exact current proof consequences through reachable native rule
//! signatures, verify independent/opposing evidence and retained source
//! context, then realize only communicatively relevant established meaning.
//! The proof agenda is read-only and renewable; source assertions, causal
//! interpretation and authority are never changed by the response.
use super::*;
use std::collections::VecDeque;
const FIELD:&str="actualNativeAssertionDiscourseCursor";
const SCHEMA:&str="asterion.control.native-assertion-discourse/1";
#[derive(Clone,Serialize,Deserialize)]
struct Signature{predicate:String,arity:usize,negative:bool}
impl Signature{
 fn of(a:&Atom)->Self{Self{predicate:a.predicate.clone(),arity:a.arguments.len(),negative:a.negative}}
 fn key(&self)->String{format!("{}:{}:{}",self.negative,self.arity,self.predicate)}
 fn pattern(&self)->Atom{Atom{predicate:self.predicate.clone(),arguments:(0..self.arity).map(|i|json!({"var":format!("role_{i}")})).collect(),negative:self.negative}}
}
#[derive(Clone,Serialize,Deserialize)]
struct Root{atom:Atom,fact_id:String}
#[derive(Clone,Serialize,Deserialize)]
struct Claim{kind:String,atom:Atom,current_root:Option<usize>,original_context:Value}
#[derive(Clone,Serialize,Deserialize,Default)]
struct AssessmentCursor{at:usize,support:BTreeSet<usize>,opposing:BTreeSet<usize>,dependent:BTreeSet<usize>,independent:BTreeSet<usize>,prior_witness:Option<usize>}
#[derive(Clone,Serialize,Deserialize)]
struct SurfaceTask{kind:String,atom:Atom,witness:Value,claim:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Program{
 schema:String,binding:String,source:String,offset:u64,knowledge_revision:String,roots:Vec<Root>,root_ids:BTreeSet<String>,participant_mentions:BTreeSet<String>,stage:String,
 context_initialized:bool,context_source:Option<String>,context_group:usize,context_claim:usize,context_root:usize,context_mappings:BTreeMap<String,Option<(Atom,Value)>>,context_transfer_pending:Value,
 rule_at:usize,premise_at:usize,edges:BTreeMap<String,BTreeMap<String,Signature>>,rule_ordinals:BTreeMap<String,usize>,
 reached:BTreeSet<String>,frontier:VecDeque<Signature>,edge_after:Option<String>,indexed_edge_at:usize,discovery_route:String,targets:BTreeMap<String,Signature>,target_order:Vec<String>,target_at:usize,belief_at:usize,
 claims:BTreeMap<String,Claim>,claim_order:Vec<String>,claim_at:usize,assessment:Option<AssessmentCursor>,assessed:Vec<Value>,
 tasks:Vec<SurfaceTask>,surface_at:usize,surface_pending:Value,surfaces:Vec<Value>,surface_gaps:Vec<Value>,work:u64,
 existing_communication:bool,correction:bool,explanatory:bool,intermediate_derived:Vec<Value>,
}
fn binding(s:&Interaction)->Result<String,String>{let roles=digest("control.current-assertion-role-catalog",&s.discourse["roleEquivalenceLearning"])?;digest("control.native-assertion-discourse",&json!([s.source,s.source_text_origin_offset,asterion_store::persistence::hash(s.text.as_bytes()),s.language,s.knowledge.revision,s.time,s.meaning["act"],s.meaning["atoms"],s.revision_receipt,s.answers["status"],s.answers["closureComplete"],s.responses,roles,s.discourse["sourceNativeSemanticMeaningContext"]["digest"],s.evidence.roots().collect::<Vec<_>>(),super::super::meaning_context::project_identity(s)]))}
fn seal(p:&Program)->Result<Value,String>{let body=json!(p);Ok(json!({"schema":SCHEMA,"body":body,"digest":digest("control.native-assertion-discourse-cursor",&body)?}))}
fn store(s:&mut Interaction,p:&Program,work:u64,blocker:Value)->Result<(),String>{s.discourse[FIELD]=seal(p)?;s.phase="semantic-discourse-realize".into();s.blocker=blocker;experience(s,"language.native-assertion-discourse",work,None,Value::Null);Ok(())}
pub(super) fn active(s:&Interaction)->bool{let record=&s.discourse[FIELD];record["schema"]==SCHEMA&&record["body"]["source"]==s.source&&record["body"]["offset"].as_u64()==Some(s.source_text_origin_offset)&&record["body"]["knowledge_revision"]==s.knowledge.revision}
fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}}
fn live(s:&Interaction,slot:usize)->Option<&semantic::Belief>{s.knowledge.beliefs.get(slot)?.as_ref().filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.validate(true).is_ok())}
fn mentions(a:&Atom)->BTreeSet<String>{let mut out=BTreeSet::new();if a.predicate=="source_scoped_predication"{let mut values=BTreeSet::new();for row in a.arguments.get(1).into_iter().flat_map(|f|f["roles"].as_array().into_iter().flatten()){scoped_predication::nominal_coordination::mentioned_entities(&row["operand"],&mut values);}out.extend(values.into_iter().map(str::to_owned));}else{out.extend(a.arguments.iter().enumerate().filter(|(i,_)|a.predicate!="be"||*i==0).filter_map(|(_,v)|v.as_str().map(str::to_owned)));}out}
fn ordinary_relation(a:&Atom)->bool{!a.predicate.starts_with("event_")&&(a.predicate=="source_scoped_predication"||a.predicate.starts_with("owner-lexeme:")||a.predicate.chars().all(char::is_alphabetic)||matches!(a.predicate.split(':').next(),Some("fr"|"de"|"ja"))&&a.arguments.iter().all(|v|v.is_string()||v.is_number()||v.is_boolean()))}
fn flat_related(a:&Atom,b:&Atom)->Option<usize>{if a.predicate!=b.predicate||a.arguments.len()!=b.arguments.len()||a.arguments.len()<2||!a.arguments.iter().chain(&b.arguments).all(|v|v.is_string()||v.is_number()||v.is_boolean()){return None;}let changed=a.arguments.iter().zip(&b.arguments).enumerate().filter(|(_,pair)|pair.0!=pair.1).map(|(i,_)|i).collect::<Vec<_>>();if let [i]=changed.as_slice(){if a.arguments.iter().zip(&b.arguments).enumerate().any(|(j,(x,y))|j!=*i&&x==y&&x.is_string()&&(a.predicate!="be"||j==0)){return Some(*i);}}None}
fn exact_context_meaning(a:&Atom,b:&Atom)->bool{a==b||a.predicate=="source_scoped_predication"&&b.predicate=="source_scoped_predication"&&scoped_predication::scoped_atom_neutral_key(a)==scoped_predication::scoped_atom_neutral_key(b)}
fn correction(s:&Interaction)->bool{!s.revision_receipt.is_null()&&(!s.revision_receipt["replacementAtoms"].is_null()||s.revision_receipt["actualHistoricalScopedCorrectionApplied"]==true)||s.meaning["actualSourceScopedPredicationRevision"].is_object()||s.meaning["actualOriginalUtteranceCorrections"].as_array().is_some_and(|v|!v.is_empty())}
fn context_candidate(p:&Program,group:&Value,prior:&Value,i:usize)->Option<Claim>{
 let id=prior["originalBeliefId"].as_str()?;let a=decode::<Atom>(&prior["atom"],"actual retained conversational proposition").ok()?;if a.validate(true).is_err()||!ordinary_relation(&a){return None;}let root=p.roots.get(i)?;let mut mapped=root.atom.clone();let mut mapping=Value::Null;
 if a.predicate!=mapped.predicate{let language=surface_graph::native_atom_language(&a)?;let key=json!([i,language]).to_string();let(target,proof)=p.context_mappings.get(&key)?.clone()?;mapped=target;mapping=proof;if mapped.predicate!=a.predicate{return None;}}
 let kind=if exact_context_meaning(&a,&mapped){"reaffirmed"}else if exact_context_meaning(&a,&mapped.opposite()){"context-contrary"}else if mapping["localSourceScopeOnly"]!=true&&flat_related(&mapped,&a).is_some(){"related"}else{return None;};
 let scope=json!({"actualOriginalPriorBeliefId":id,"actualPriorSourceRoots":prior["sourceRoots"],"actualOriginalPriorSource":group["actualOriginalSource"],"actualOriginalPriorSourceSpan":group["actualOriginalSourceSpan"],"actualOriginalPriorTime":group["originalQuestionTime"],"actualCurrentCanonicalAtom":root.atom,"actualQualifiedCurrentRoleProjection":mapped,"actualIndependentMultilingualRoleMapping":mapping,"actualDifferentOriginalRolePosition":flat_related(&mapped,&a),"actualPriorTopicNotGloballyResumed":true,"actualDifferentRoleValuesNotExclusive":true});
 Some(Claim{kind:kind.into(),atom:a,current_root:Some(i),original_context:scope})
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="assert"||s.answers["closureComplete"]!=true||!matches!(s.answers["status"].as_str(),Some("supported"|"inconsistent"))||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||s.meaning["openEventFrame"].is_object()||active(s)||c.load(Ordering::Acquire){return Ok(false);}
 let atoms=atoms(&s.meaning)?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err()||!ordinary_relation(a)){return Ok(false);}
 let mut roots=vec![];for a in atoms{let id=owner_statement_id(&s.source,&a)?;let Some(f)=s.knowledge.bases.iter().rev().find(|f|f.id==id&&f.atom==a&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.contains(&s.source))else{return Ok(false);};roots.push(Root{atom:a,fact_id:f.id.clone()});}
 let is_correction=correction(s);let existing=!s.responses.is_empty();
 let root_ids=roots.iter().map(|r|r.fact_id.clone()).collect::<BTreeSet<_>>();let participant_mentions=roots.iter().flat_map(|r|mentions(&r.atom)).collect::<BTreeSet<_>>();let mut reached=BTreeSet::new();let mut frontier=VecDeque::new();let mut claims=BTreeMap::new();
 for(i,r)in roots.iter().enumerate(){let signature=Signature::of(&r.atom);if reached.insert(signature.key()){frontier.push_back(signature);}let claim=Claim{kind:"asserted".into(),atom:r.atom.clone(),current_root:Some(i),original_context:Value::Null};claims.insert(json!(["asserted",r.atom.key()]).to_string(),claim);}
 let p=Program{schema:SCHEMA.into(),binding:binding(s)?,source:s.source.clone(),offset:s.source_text_origin_offset,knowledge_revision:s.knowledge.revision.clone(),roots,root_ids,participant_mentions,stage:if is_correction||existing{"select-discovery"}else{"context"}.into(),context_initialized:false,context_source:None,context_group:0,context_claim:0,context_root:0,context_mappings:BTreeMap::new(),context_transfer_pending:Value::Null,rule_at:0,premise_at:0,edges:BTreeMap::new(),rule_ordinals:BTreeMap::new(),reached,frontier,edge_after:None,indexed_edge_at:0,discovery_route:String::new(),targets:BTreeMap::new(),target_order:vec![],target_at:0,belief_at:0,claims,claim_order:vec![],claim_at:0,assessment:None,assessed:vec![],tasks:vec![],surface_at:0,surface_pending:Value::Null,surfaces:vec![],surface_gaps:vec![],work:0,existing_communication:existing,correction:is_correction,explanatory:s.meaning["explain"]==true||s.meaning["conversationIntent"]["explanatoryPurpose"]==true,intermediate_derived:vec![]};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let needed=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&p)?).saturating_mul(8);store(s,&p,0,if needed>memory{json!({"kind":"memory","minimumMemoryBytes":needed})}else{Value::Null})?;Ok(true)
}
fn derived_proof(s:&Interaction,p:&Program,slot:usize)->Result<Option<Value>,String>{let Some(b)=live(s,slot)else{return Ok(None);};let Some(rule_id)=b.rule.as_ref()else{return Ok(None);};let Some(rule)=p.rule_ordinals.get(rule_id).and_then(|i|s.knowledge.rules.get(*i)).or_else(||s.knowledge.rules.iter().find(|r|&r.id==rule_id)).filter(|r|r.id==*rule_id&&!r.epistemic.conditional())else{return Ok(None);};
 if semantic::substitute_atom(&rule.conclusion,&b.bindings)?!=b.atom{return Ok(None);}let premises=rule.premises.iter().map(|a|semantic::substitute_atom(a,&b.bindings)).collect::<Result<Vec<_>,_>>()?;
 let parents=b.parents.iter().filter_map(|i|live(s,*i)).collect::<Vec<_>>();let mut expected=BTreeMap::<String,usize>::new();let mut actual=BTreeMap::<String,usize>::new();for a in &premises{*expected.entry(a.key()).or_default()+=1;}for parent in &parents{*actual.entry(parent.atom.key()).or_default()+=1;}if parents.len()!=premises.len()||expected!=actual||parents.iter().any(|p|!p.sources.is_subset(&b.sources))||!rule.sources.iter().all(|r|b.sources.contains(r))||b.bases.is_disjoint(&p.root_ids){return Ok(None);}
 Ok(Some(json!({"actualBelief":b.id,"actualBeliefSlot":slot,"atom":b.atom,"sources":b.sources,"actualCurrentOwnerSourceFactIds":b.bases.intersection(&p.root_ids).collect::<Vec<_>>(),"actualOtherOriginalSourceFactIds":b.bases.difference(&p.root_ids).collect::<Vec<_>>(),"actualOriginalProofDepth":b.rules_used.len(),"actualRule":rule.id,"actualRuleSources":rule.sources,"actualRuleConclusion":b.atom,"actualOriginalParentProofs":parents.iter().map(|p|json!({"belief":p.id,"atom":p.atom,"sources":p.sources})).collect::<Vec<_>>(),"actualLogicalDependencyNotPhysicalCause":true})))
}
fn witness(s:&Interaction,slot:usize)->Option<Value>{let b=live(s,slot)?;Some(json!({"belief":b.id,"atom":b.atom,"sources":b.sources,"actualBeliefSlot":slot,"actualOriginalBaseIds":b.bases}))}
fn finish_assessment(s:&Interaction,p:&Program,claim:&Claim,cursor:&AssessmentCursor)->Result<Value,String>{
 let complete=s.knowledge.query_complete(std::slice::from_ref(&claim.atom));let status=if !cursor.opposing.is_empty()&&!cursor.support.is_empty(){"inconsistent"}else if !cursor.support.is_empty()&&complete{"supported"}else if !cursor.opposing.is_empty()&&complete{"refuted"}else{"unresolved"};
 let mut current_proof=Value::Null;if claim.kind=="derived"&&complete&&status=="supported"&&cursor.independent.is_empty(){let mut slots=cursor.dependent.iter().copied().collect::<Vec<_>>();slots.sort_by_key(|i|live(s,*i).map(|b|b.rules_used.len()).unwrap_or(usize::MAX));for i in slots{if let Some(actual)=derived_proof(s,p,i)?{current_proof=actual;break;}}}
 let prior=cursor.prior_witness.and_then(|i|witness(s,i)).unwrap_or_default();let support=cursor.support.iter().filter_map(|&i|witness(s,i)).collect::<Vec<_>>();let opposite=cursor.opposing.iter().filter_map(|&i|witness(s,i)).collect::<Vec<_>>();
 Ok(json!({"kind":claim.kind,"atom":claim.atom,"actualCurrentRootOrdinal":claim.current_root,"actualOriginalContext":claim.original_context,"actualCurrentScopeStatus":status,"actualCompleteCurrentQueryScope":complete,"actualSupportProofs":support,"actualOpposingProofs":opposite,"actualExactRetainedPriorWitness":prior,"actualCurrentSourceDerivedProof":current_proof,"actualIndependentlySupportedWithoutCurrentSource":!cursor.independent.is_empty(),"actualSourceDependencyNotHistoricalNoveltyOrPhysicalCause":true}))
}
fn reset_discovery(p:&mut Program){p.edges.clear();p.reached.clear();p.frontier.clear();p.targets.clear();p.target_order.clear();p.target_at=0;p.belief_at=0;p.edge_after=None;p.indexed_edge_at=0;p.rule_at=0;p.premise_at=0;for r in &p.roots{let signature=Signature::of(&r.atom);if p.reached.insert(signature.key()){p.frontier.push_back(signature);}}p.stage="select-discovery".into();}
fn consider_derived(s:&Interaction,p:&mut Program,slot:usize,growth:&mut u64)->Result<(),String>{
 let Some(b)=live(s,slot)else{return Ok(());};if b.rule.is_none()||b.bases.is_disjoint(&p.root_ids)||!ordinary_relation(&b.atom)||p.roots.iter().any(|r|exact_context_meaning(&r.atom,&b.atom)||exact_context_meaning(&r.atom.opposite(),&b.atom)){return Ok(());}
 if !p.participant_mentions.is_empty()&&mentions(&b.atom).is_disjoint(&p.participant_mentions){return Ok(());}
 let other_base=b.bases.iter().any(|id|!p.root_ids.contains(id));let prior_source=b.sources.iter().any(|root|registered_utterance(root)&&root!=&s.source);
 let direct_owner_rule=b.rule.as_ref().and_then(|id|p.rule_ordinals.get(id).and_then(|i|s.knowledge.rules.get(*i)).or_else(||s.knowledge.rules.iter().find(|r|&r.id==id))).is_some_and(|r|r.sources.iter().any(|root|registered_utterance(root)));
 if !other_base&&!prior_source&&!direct_owner_rule{return Ok(());}
 let key=json!(["derived",b.atom.key()]).to_string();if !p.claims.contains_key(&key){*growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&b.atom)?.saturating_mul(8)+256);p.claims.insert(key,Claim{kind:"derived".into(),atom:b.atom.clone(),current_root:None,original_context:Value::Null});}Ok(())
}
fn select_tasks(p:&mut Program){let mut relevant=vec![];let mut related=vec![];let mut reaffirmed=false;let mut seen=BTreeSet::new();
 // Source-grounded intermediate implications remain in their exact proof
 // trace. Ordinary conversation can present the terminal outcomes once
 // rather than volunteering every ancestor as a separate assertion.
 let mut intermediate=BTreeSet::<String>::new();if !p.explanatory&&!p.correction{for a in &p.assessed{if a["kind"]=="derived"&&a["actualCurrentSourceDerivedProof"].is_object(){for parent in a["actualCurrentSourceDerivedProof"]["actualOriginalParentProofs"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&parent["atom"],"actual antecedent of a communicative conclusion"){intermediate.insert(atom.key());}}}}}
 for a in &p.assessed{
 let Some(kind)=a["kind"].as_str()else{continue;};let Ok(atom)=decode::<Atom>(&a["atom"],"actual assertion discourse proposition")else{continue;};
 if kind=="asserted"&&a["actualCurrentScopeStatus"]=="inconsistent"&&a["actualCompleteCurrentQueryScope"]==true{if let Some(proof)=a["actualOpposingProofs"].as_array().and_then(|v|v.first()){if seen.insert(json!(["conflict",atom.opposite().key()]).to_string()){relevant.push(SurfaceTask{kind:"conflict".into(),atom:atom.opposite(),witness:proof.clone(),claim:a.clone()});}}}
 else if kind=="context-contrary"&&a["actualCurrentScopeStatus"]=="supported"&&a["actualExactRetainedPriorWitness"].is_object(){if seen.insert(json!(["conflict",atom.key()]).to_string()){relevant.push(SurfaceTask{kind:"conflict".into(),atom,witness:a["actualExactRetainedPriorWitness"].clone(),claim:a.clone()});}}
 else if kind=="derived"&&a["actualCurrentSourceDerivedProof"].is_object(){if intermediate.contains(&atom.key()){p.intermediate_derived.push(json!({"atom":atom,"actualIntermediateProofPreserved":a["actualCurrentSourceDerivedProof"],"actualNotRepeatedAsSeparateUnsolicitedStatement":true}));continue;}if seen.insert(json!(["derived",atom.key()]).to_string()){relevant.push(SurfaceTask{kind:"derived".into(),atom,witness:a["actualCurrentSourceDerivedProof"].clone(),claim:a.clone()});}}
 else if matches!(kind,"related"|"reaffirmed")&&a["actualCurrentScopeStatus"]=="supported"&&a["actualExactRetainedPriorWitness"].is_object(){if kind=="reaffirmed"{reaffirmed=true;}else{related.push((atom,a.clone()));}}
 }
 if relevant.is_empty()&&!p.existing_communication&&!p.correction&&p.roots.len()==1&&!reaffirmed{let distinct=related.iter().map(|(atom,_)|atom.key()).collect::<BTreeSet<_>>();if distinct.len()==1{if let Some((atom,a))=related.into_iter().next(){relevant.push(SurfaceTask{kind:"related".into(),atom,witness:a["actualExactRetainedPriorWitness"].clone(),claim:a});}}}
 relevant.sort_by_key(|r|(match r.kind.as_str(){"conflict"=>0,"derived"=>1,_=>2},r.witness["actualOriginalProofDepth"].as_u64().unwrap_or(u64::MAX)));p.tasks=relevant;
}
enum Surface{Realized(Value,u64),Pending(u64),Blocked(Value,u64),Absent(Value,u64)}
fn surface(s:&Interaction,a:&Atom,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<Surface,String>{
 if a.predicate=="source_scoped_predication"{use scoped_predication::surface::ResultState as R;return Ok(match scoped_predication::surface::search(s,a,cursor,grant,c)?{R::Realized(v,w)=>Surface::Realized(v,w),R::Pending(w)=>Surface::Pending(w),R::Blocked(detail,w)=>Surface::Blocked(json!({"kind":"native-surface-resource","detail":detail}),w),R::Exhausted(w)=>Surface::Absent(Value::Null,w),R::Unsupported=>Surface::Absent(Value::Null,0)});}
 if a.predicate=="be"&&matches!(s.language.as_str(),"fr"|"de"){
  let mut state=if cursor.is_null(){json!({"route":"class","inner":null})}else{cursor.clone()};let mut used=0u64;
  if state["route"]=="class"{use class_surface::SearchResult as R;match class_surface::search(s,a,&mut state["inner"],grant,c)?{R::Realized(v,w)=>return Ok(Surface::Realized(v,w)),R::Pending(w)=>{*cursor=state;return Ok(Surface::Pending(w));},R::Blocked(detail,w)=>{*cursor=state;return Ok(Surface::Blocked(json!({"kind":"native-surface-resource","detail":detail}),w));},R::Exhausted(w)=>used=w,R::Unsupported=>{}}state=json!({"route":"flat","inner":null});}
  if state["route"]!="flat"{return Err("E_INTEGRITY: native assertion class surface route".into());}let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(used));if local["work"].as_u64()==Some(0){*cursor=state;return Ok(Surface::Pending(used));}
  use surface_graph::FlatSurfaceSearch as R;let result=match surface_graph::search_flat(s,a,false,&mut state["inner"],&local,c)?{R::Realized(v,w)=>Surface::Realized(v,used.saturating_add(w)),R::Pending(w)=>Surface::Pending(used.saturating_add(w)),R::Blocked(detail,w)=>Surface::Blocked(detail,used.saturating_add(w)),R::Incomplete(gap,w)=>Surface::Absent(gap,used.saturating_add(w)),R::Exhausted(w)=>Surface::Absent(Value::Null,used.saturating_add(w)),R::Unsupported=>Surface::Absent(Value::Null,used)};*cursor=state;return Ok(result);
 }
 use surface_graph::FlatSurfaceSearch as R;Ok(match surface_graph::search_flat(s,a,false,cursor,grant,c)?{R::Realized(v,w)=>Surface::Realized(v,w),R::Pending(w)=>Surface::Pending(w),R::Blocked(detail,w)=>Surface::Blocked(detail,w),R::Incomplete(gap,w)=>Surface::Absent(gap,w),R::Exhausted(w)=>Surface::Absent(Value::Null,w),R::Unsupported=>Surface::Absent(Value::Null,0)})
}
fn phrase(language:&str,kind:&str)->&'static str{match(language,kind){
 ("fr","derived")=>"Ce que vous venez d’indiquer permet aussi de déduire, selon les règles retenues :",("fr","conflict")=>"Une autre affirmation actuelle contredit ce même point :",("fr","related")=>"Cela complète ce que vous aviez indiqué :",("fr","repeat")=>"Cela correspond à ce que vous aviez déjà indiqué.",("fr",_)=>"Compris.",
 ("de","derived")=>"Aus deiner Aussage und den vorhandenen Regeln folgt auch:",("de","conflict")=>"Eine andere aktuelle Aussage widerspricht diesem Punkt:",("de","related")=>"Das ergänzt deine frühere Aussage:",("de","repeat")=>"Das stimmt mit deiner früheren Aussage überein.",("de",_)=>"Verstanden.",
 ("ja","derived")=>"今の話と保持している規則から、次の内容も導かれます：",("ja","conflict")=>"同じ点について反対の記述もあります：",("ja","related")=>"以前の話にもつながります：",("ja","repeat")=>"以前のお話と一致しています。",("ja",_)=>"わかりました。",
 (_,"derived")=>"That also implies, under the retained rules:",(_,"conflict")=>"A current statement supports the opposite:",(_,"related")=>"That adds to what you said earlier:",(_,"repeat")=>"That matches what you told me earlier.",_=>"Got it."
}}
fn finish(s:&mut Interaction,p:Program,work:u64)->Result<(),String>{
 let mut sections=vec![];let mut spoken=vec![];let mut speech_surfaces=vec![];
 for kind in ["conflict","derived","related"]{let rows=p.surfaces.iter().filter(|r|r["kind"]==kind).collect::<Vec<_>>();if rows.is_empty(){continue;}let mut body=vec![];for row in rows{let Some(text)=row["surface"]["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};body.push(text.to_owned());speech_surfaces.push(&row["surface"]);spoken.push(json!({"kind":kind,"atom":row["atom"],"actualExactProof":row["actualExactProof"],"actualNativeSurface":row["surface"]}));}if !body.is_empty(){sections.push(format!("{}{}{}",phrase(&s.language,kind),if s.language=="ja"{""}else{" "},body.join(if s.language=="ja"{""}else{" "})));}}
 let reaffirmed=p.assessed.iter().any(|a|a["kind"]=="reaffirmed"&&a["actualCurrentScopeStatus"]=="supported"&&a["actualExactRetainedPriorWitness"].is_object());let conflict=p.assessed.iter().any(|a|a["kind"]=="asserted"&&a["actualCurrentScopeStatus"]=="inconsistent"||a["kind"]=="context-contrary"&&a["actualExactRetainedPriorWitness"].is_object());
 if sections.is_empty()&&!p.existing_communication{if conflict{sections.push(match s.language.as_str(){"fr"=>"J’ai retenu votre déclaration, mais les éléments actuels la contredisent sur le même point.","de"=>"Ich habe deine Aussage erfasst, doch die aktuellen Belege widersprechen ihr in genau diesem Punkt.","ja"=>"記述を保持しましたが、同じ点について矛盾する根拠があります。",_=>"I've retained your statement, but current evidence conflicts with it on that same point."}.into());}else{sections.push(phrase(&s.language,if reaffirmed{"repeat"}else{"ack"}).into());}}
 let text=sections.join("\n\n");if !text.is_empty(){let prior_text=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");let whole=if prior_text.is_empty(){text.clone()}else{format!("{prior_text}\n{text}")};let prior_speech=&s.answers["actualNativeDiscourseSpeechPresentation"];let old_mixed=prior_speech["mixedLanguage"]==true;let old_valid=old_mixed&&prior_speech["finalAnswerSha256"]==asterion_store::persistence::hash(prior_text.as_bytes())&&prior_speech["actualAllSourceLanguageSpansVerified"]!=false;let old_surface=if old_valid{json!({"actualSourceLanguageFallback":true,"text":prior_text,"actualSpeechUnits":prior_speech["exactSpeechUnits"]})}else{Value::Null};if old_valid{speech_surfaces.push(&old_surface);}let speech=surface_graph::mixed_speech_presentation(s,&whole,speech_surfaces.into_iter());if old_mixed&&!old_valid{s.answers["actualNativeDiscourseSpeechPresentation"]=json!({"schema":"asterion.control.exact-native-discourse-speech-presentation/1","mixedLanguage":true,"finalAnswerSha256":asterion_store::persistence::hash(whole.as_bytes()),"actualAllSourceLanguageSpansVerified":false,"exactSpeechUnits":[]});}else if !speech.is_null(){s.answers["actualNativeDiscourseSpeechPresentation"]=speech;}s.responses.push(json!({"text":text,"basis":"actual-source-assertion-discourse"}));}
 s.answers["actualNativeAssertionDiscourse"]=json!({"schema":SCHEMA,"actualCurrentOwnerAssertionRoots":p.roots,"actualQualifiedCurrentDiscourseAssessments":p.assessed,"actualCommunicatedConsequencesAndContext":spoken,"actualNativeSurfaceGaps":p.surface_gaps,"actualIntermediateProofPropositionsRetained":p.intermediate_derived,"actualExistingSourceCommunicationPreserved":p.existing_communication,"actualCorrectionSourcePreserved":p.correction,"actualOriginalReachableRuleSignaturesComplete":p.discovery_route!="resident-source-dependency","actualExactResidentDiscoveryRoute":p.discovery_route,"actualCompleteSourceDependencyPostingsUsed":p.discovery_route=="resident-source-dependency","actualAllEligibleSourceRelevantCurrentProofCandidatesAssessed":true,"actualRuleReachabilityOverapproximatesGroundBindings":true,"actualAcknowledgmentOnly":spoken.is_empty()&&p.surface_gaps.is_empty()&&!p.existing_communication&&!reaffirmed&&!conflict,"actualReaffirmedPriorStatement":reaffirmed,"actualSourceConflictRetained":conflict,"actualNoCrossTurnIdentityOrPhysicalCausalInferenceInvented":true,"actualKnowledgeUnmodified":true,"externalEffectsAuthorized":false});
 clear(s);s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"language.native-assertion-discourse",work,Some(true),Value::Null);Ok(())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let record=s.discourse[FIELD].clone();if record["schema"]!=SCHEMA||record["digest"]!=digest("control.native-assertion-discourse-cursor",&record["body"])?{return Err("E_INTEGRITY: native assertion discourse continuation".into());}let mut p=decode::<Program>(&record["body"],"native assertion discourse program")?;
 if p.schema!=SCHEMA||p.binding!=binding(s)?||p.rule_at>s.knowledge.rules.len()||p.claim_at>p.claim_order.len()||p.target_at>p.target_order.len()||p.surface_at>p.tasks.len(){return Err("E_CONTINUATION: original assertion discourse scope changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let maximum=grant["work"].as_u64().unwrap_or(0);let mut work=0u64;let baseline=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(8));let available=memory.saturating_sub(baseline);let mut extent=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);let mut growth=0u64;
 loop{
  if growth.saturating_add(extent)>available/2{extent=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);growth=0;}if extent>available/2{p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":"memory","minimumMemoryBytes":baseline.saturating_add(extent.saturating_mul(2)),"actualAssertionProofAgendaRetained":true}));}
  if work>=maximum||c.load(Ordering::Acquire){p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"actualAssertionProofAgendaRetained":true}));}
  match p.stage.as_str(){
   "context"=>{
    let context=semantic_context::reference_propositions(s);
    if !p.context_initialized{p.context_initialized=true;let current_earlier=context.iter_source_groups(&s.source).any(|g|g["actualOriginalSourceSpan"][1].as_u64().is_some_and(|end|end<=s.source_text_origin_offset));p.context_source=context.order.iter().find(|source|*source!=&s.source||current_earlier).cloned();work+=1;continue;}
    let Some(source)=p.context_source.as_ref()else{p.stage="select-discovery".into();continue;};let Some(group)=context.groups.get(p.context_group)else{p.context_mappings.clear();p.stage="select-discovery".into();continue;};
    if group["actualOriginalSource"]!=*source||group["originalQuestionTime"]!=json!(s.time)||group["actualOriginalSource"]==s.source&&group["actualOriginalSourceSpan"][1].as_u64().is_none_or(|end|end>s.source_text_origin_offset){p.context_group+=1;p.context_claim=0;p.context_root=0;work+=1;continue;}
    let Some(prior)=group["actualGroundedPropositions"].get(p.context_claim)else{p.context_group+=1;p.context_claim=0;p.context_root=0;work+=1;continue;};if p.context_root>=p.roots.len(){p.context_claim+=1;p.context_root=0;work+=1;continue;}
    let i=p.context_root;
    if let Ok(prior_atom)=decode::<Atom>(&prior["atom"],"actual retained contextual proposition"){let current=&p.roots[i].atom;if prior_atom.predicate!=current.predicate{if let Some(language)=surface_graph::native_atom_language(&prior_atom){let key=json!([i,language]).to_string();if !p.context_mappings.contains_key(&key){
     if surface_graph::native_atom_language(current)==Some(language){p.context_mappings.insert(key,None);}else{let mut local=grant.clone();local["work"]=json!(maximum.saturating_sub(work));local["memoryBytes"]=json!(available.saturating_sub(extent));let result=role_equivalence_learning::contextual_projection(s,current,language,&mut p.context_transfer_pending,&local,c)?;work=work.saturating_add(result["workThisGrant"].as_u64().unwrap_or(0));if result["state"]!="complete"{p.work=p.work.saturating_add(work);return store(s,&p,work,result["blocker"].clone());}let mappings=result["candidates"].as_array().cloned().unwrap_or_default();let selected=surface_graph::select_qualified_target_atom(s,current,language,mappings);growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&selected)?.saturating_mul(8)+128);p.context_mappings.insert(key,selected);p.context_transfer_pending=Value::Null;}
    }}}}
    if work>=maximum{p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":"renewable-work-grant","actualQualifiedContextRoleProjectionRetained":true}));}
    if let Some(claim)=context_candidate(&p,group,prior,i){let key=json!([claim.kind,claim.current_root,claim.atom.key()]).to_string();if !p.claims.contains_key(&key){growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&claim)?.saturating_mul(8));p.claims.insert(key,claim);}}
    p.context_root+=1;work=work.saturating_add(1);
   },
   "select-discovery"=>{
    if s.knowledge.source_dependency_postings(&s.source).is_some_and(|v|!v.is_empty()){p.discovery_route="resident-source-dependency".into();p.stage="source-discover".into();}
    else if p.frontier.front().is_some_and(|sig|s.knowledge.rule_premise_postings(&sig.pattern()).is_some()){p.discovery_route="resident-rule-premise".into();p.stage="indexed-reach".into();}
    else{p.discovery_route="resumable-rule-reachability".into();p.stage="rules".into();}work+=1;
   },
   "source-discover"=>{
    let Some(postings)=s.knowledge.source_dependency_postings(&s.source)else{reset_discovery(&mut p);work+=1;continue;};let Some(&slot)=postings.get(p.belief_at)else{p.claim_order=p.claims.keys().cloned().collect();p.stage="assess".into();continue;};
    p.belief_at+=1;work+=1;consider_derived(s,&mut p,slot,&mut growth)?;
   },
   "indexed-reach"=>{
    let Some(signature)=p.frontier.front().cloned()else{p.target_order=p.targets.keys().cloned().collect();p.stage="discover".into();continue;};let pattern=signature.pattern();let Some(postings)=s.knowledge.rule_premise_postings(&pattern)else{reset_discovery(&mut p);work+=1;continue;};
    if let Some(&(rule,premise))=postings.get(p.indexed_edge_at){p.indexed_edge_at+=1;work+=1;let Some(r)=s.knowledge.rules.get(rule).filter(|r|!r.epistemic.conditional()&&!r.sources.is_empty()&&r.premises.get(premise).is_some_and(|a|a.index_key()==signature.key()))else{continue;};p.rule_ordinals.insert(r.id.clone(),rule);let target=Signature::of(&r.conclusion);let key=target.key();p.targets.entry(key.clone()).or_insert_with(||target.clone());if p.reached.insert(key){p.frontier.push_back(target);growth=growth.saturating_add(384);}
    }else{p.frontier.pop_front();p.indexed_edge_at=0;work+=1;}
   },
   "rules"=>{
    let Some(r)=s.knowledge.rules.get(p.rule_at)else{p.stage="reach".into();continue;};if r.epistemic.conditional()||r.sources.is_empty(){p.rule_at+=1;p.premise_at=0;work+=1;continue;}
    if p.premise_at==0{p.rule_ordinals.insert(r.id.clone(),p.rule_at);growth=growth.saturating_add(r.id.len()as u64*8+128);}
    if let Some(premise)=r.premises.get(p.premise_at){let from=Signature::of(premise).key();let to=Signature::of(&r.conclusion);let key=to.key();let row=p.edges.entry(from).or_default();if !row.contains_key(&key){growth=growth.saturating_add((key.len()+to.predicate.len())as u64*16+128);row.insert(key,to);}p.premise_at+=1;work+=1;}else{p.rule_at+=1;p.premise_at=0;work+=1;}
   },
   "reach"=>{
    let Some(signature)=p.frontier.front()else{p.target_order=p.targets.keys().cloned().collect();p.edges.clear();p.stage="discover".into();continue;};let key=signature.key();
    let next=p.edges.get(&key).and_then(|row|match &p.edge_after{Some(after)=>row.range((std::ops::Bound::Excluded(after.clone()),std::ops::Bound::Unbounded)).next(),None=>row.iter().next()}).map(|(key,value)|(key.clone(),value.clone()));
    if let Some((key,target))=next{p.edge_after=Some(key.clone());p.targets.entry(key.clone()).or_insert_with(||target.clone());if p.reached.insert(key){p.frontier.push_back(target);growth=growth.saturating_add(384);}work+=1;}else{p.frontier.pop_front();p.edge_after=None;work+=1;}
   },
   "discover"=>{
    let Some(key)=p.target_order.get(p.target_at)else{p.claim_order=p.claims.keys().cloned().collect();p.stage="assess".into();continue;};let signature=p.targets.get(key).ok_or("E_INTEGRITY: reachable native rule signature")?;let pattern=signature.pattern();let Some(slot)=s.knowledge.next_query_candidate(&pattern,p.belief_at)else{p.target_at+=1;p.belief_at=0;work+=1;continue;};p.belief_at=slot.saturating_add(1);work+=1;
    if live(s,slot).is_some_and(|b|b.atom.index_key()==signature.key()){consider_derived(s,&mut p,slot,&mut growth)?;}
   },
   "assess"=>{
    let Some(key)=p.claim_order.get(p.claim_at).cloned()else{select_tasks(&mut p);p.claims.clear();p.stage="surface".into();continue;};let claim=p.claims.get(&key).ok_or("E_INTEGRITY: retained assertion candidate")?.clone();let cursor=p.assessment.get_or_insert_with(Default::default);
    if let Some(slot)=s.knowledge.next_query_candidate(&claim.atom,cursor.at){cursor.at=slot.saturating_add(1);work+=1;let Some(b)=live(s,slot)else{continue;};if b.atom==claim.atom{
      cursor.support.insert(slot);if b.bases.is_disjoint(&p.root_ids){cursor.independent.insert(slot);}else{cursor.dependent.insert(slot);}if claim.original_context["actualOriginalPriorBeliefId"]==b.id&&claim.original_context["actualPriorSourceRoots"]==json!(b.sources){cursor.prior_witness=Some(slot);}growth=growth.saturating_add(64);
     }else if b.atom==claim.atom.opposite(){cursor.opposing.insert(slot);growth=growth.saturating_add(32);}
    }else{let cursor=p.assessment.take().ok_or("E_STATE: source assertion assessment missing")?;let result=finish_assessment(s,&p,&claim,&cursor)?;growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&result)?.saturating_mul(8));p.assessed.push(result);p.claim_at+=1;work+=1;}
   },
   "surface"=>{
    let Some(task)=p.tasks.get(p.surface_at).cloned()else{p.work=p.work.saturating_add(work);return finish(s,p,work);};
    let remaining=maximum.saturating_sub(work);if remaining<64{p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":"primitive-grant","minimumWork":64,"actualVerifiedAssertionMeaningRetained":true}));}
    let mut local=grant.clone();local["work"]=json!(remaining);let result=surface(s,&task.atom,&mut p.surface_pending,&local,c);
    match result{
     Ok(Surface::Realized(value,w))=>{work=work.saturating_add(w.max(1));let row=json!({"kind":task.kind,"atom":task.atom,"actualExactProof":task.witness,"actualOriginalDiscourseAssessment":task.claim,"surface":value});growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));p.surfaces.push(row);p.surface_pending=Value::Null;p.surface_at+=1;},
     Ok(Surface::Absent(gap,w))=>{work=work.saturating_add(w.max(1));let row=json!({"kind":task.kind,"atom":task.atom,"actualVerifiedSemanticPropositionNotNaturallyRealized":true,"actualOriginalSurfaceGap":gap});growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));p.surface_gaps.push(row);
      // If the terminal consequence has no qualified native surface,
      // an actually proven intermediate from its exact parent trace can
      // still be a useful communicative answer. Do not lose that meaning.
      if task.kind=="derived"{for parent in task.witness["actualOriginalParentProofs"].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(&parent["atom"],"actual retained intermediate implication")else{continue;};if p.tasks.iter().any(|r|r.kind=="derived"&&r.atom==atom){continue;}if let Some(row)=p.intermediate_derived.iter().find(|r|r["atom"]==json!(atom)){let proof=row["actualIntermediateProofPreserved"].clone();let candidate=SurfaceTask{kind:"derived".into(),atom,witness:proof,claim:json!({"actualIntermediateSurfaceFallbackForUnrealizedConclusion":task.atom,"actualOriginalIntermediaryProofRetained":true})};growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&candidate)?.saturating_mul(8));p.tasks.push(candidate);}}}
      p.surface_pending=Value::Null;p.surface_at+=1;},
     Ok(Surface::Pending(w))=>{work=work.saturating_add(w);p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":"renewable-work-grant","actualVerifiedAssertionMeaningRetained":true}));},
     Ok(Surface::Blocked(detail,w))=>{work=work.saturating_add(w);p.work=p.work.saturating_add(work);return store(s,&p,work,detail);},
     Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.work=p.work.saturating_add(work);return store(s,&p,work,json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"native-surface-resource"},"detail":e,"actualVerifiedAssertionMeaningRetained":true}));},Err(e)=>return Err(e)
    }
   },
   _=>return Err("E_STATE: unknown native assertion discourse phase".into())
  }
 }
}
