//! Complete source-proof discourse realization. Build a typed multi-clause
//! surface candidate from independently replayed clauses and acquired source
//! connective forms. Verify every generated component and the entire logical
//! operator tree in one native grammar graph. No clause is silently dropped,
//! no answer/proof is obtained from the generator's fluency, and an
//! unresolved competing structural reading never becomes semantic authority.
use super::*;
#[path="group/semantic_tree.rs"] mod semantic_tree;
pub(in crate::cognition::workspace::dialogue) use semantic_tree::{compose_tree,TreeNode};

pub(crate) struct GroupResult{pub surface:Option<Value>,pub work:u64}
#[derive(Clone)]struct Mark{clause:usize,range:[usize;2],relation:Relation,source:Value}
#[derive(Clone)]struct Whole{text:String,ranges:Vec<[usize;2]>,markers:Vec<Mark>,relation:Relation}
struct Grammar<'a>{model:&'a control_language_structure::StructureModel,pack:Option<&'a control_language_structure::multilingual_pack::Pack>}
fn grammar<'a>(language:&str,memory:u64)->Result<Option<Grammar<'a>>,String>{if language=="en"{return Ok(Some(Grammar{model:control_language_structure::embedded::model(memory)?,pack:None}));}if !matches!(language,"fr"|"de"){return Ok(None);}Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|Grammar{model:&p.model,pack:Some(p)}))}
fn markers(model:&control_language_structure::StructureModel,relation:Relation,c:&AtomicBool)->Result<Vec<Value>,String>{let forms=control_language_structure::discourse_function_inventory::forms(model,c)?;Ok(forms.iter().filter(|v|{let mut role=(**v).clone();role["relation"]=json!(if relation.coordination(){"cc"}else{"mark"});relation.marker(&model.language,&role)}).cloned().collect())}
fn lower_initial(row:&Clause,language:&str)->String{
 let source=row.receipt["independentSemanticRoleReplay"]["structuralReplay"]["tokens"].as_array().and_then(|v|v.first()).or_else(||row.receipt["sourceSurfaceEvidence"]["actualOriginalDependencyTokens"].as_array().and_then(|v|v.first()));let Some(token)=source else{return row.surface.clone();};let form=token["surface"].as_str().unwrap_or("");if !matches!(language,"en"|"fr")||!matches!(token["partOfSpeech"].as_str(),Some("DET"|"PRON"|"ADV"))||form=="I"||!row.surface.starts_with(form){return row.surface.clone();}let Some(ch)=row.surface.chars().next()else{return row.surface.clone();};format!("{}{}",ch.to_lowercase(),&row.surface[ch.len_utf8()..])
}
struct Writer{language:String,text:String,ranges:Vec<[usize;2]>,markers:Vec<Mark>}
impl Writer{
 fn emit(&mut self,raw:&str)->[usize;2]{let a=self.text.len();self.text.push_str(raw);[a,self.text.len()]}
 fn clause(&mut self,index:usize,row:&Clause,noninitial:bool){let text=if noninitial{lower_initial(row,&self.language)}else{row.surface.clone()};self.ranges[index]=self.emit(&text);}
 fn marker(&mut self,index:usize,source:&Value,relation:Relation)->Option<()>{let form=source["surface"].as_str()?;let current=if self.text.is_empty()&&self.language!="ja"{if let Some(ch)=form.chars().next(){format!("{}{}",ch.to_uppercase(),&form[ch.len_utf8()..])}else{form.into()}}else{form.into()};let range=self.emit(&current);self.markers.push(Mark{clause:index,range,relation,source:source.clone()});Some(())}
 fn separator(&mut self){self.emit(if self.language=="ja"{"、"}else{", "});}
 fn space(&mut self){if self.language!="ja"{self.emit(" ");}}
}
fn candidate(language:&str,clauses:&[Clause],main_marker:&Value,join_marker:&Value,relation:Relation,front:bool,series:bool)->Option<Whole>{
 let mut w=Writer{language:language.into(),text:String::new(),ranges:vec![[0,0];clauses.len()],markers:vec![]};let first=if relation==Relation::Explanation{1}else{0};
 if relation==Relation::Explanation&&!front{w.clause(0,&clauses[0],false);w.space();w.marker(1,main_marker,relation)?;w.space();}
 else if relation==Relation::Explanation{w.marker(1,main_marker,relation)?;w.space();}
 for i in first..clauses.len(){if i>first{if series&&i+1<clauses.len(){w.separator();}else{w.space();w.marker(i,join_marker,Relation::All)?;w.space();}}w.clause(i,&clauses[i],!w.text.is_empty());}
 if relation==Relation::Explanation&&front{w.separator();w.clause(0,&clauses[0],true);}
 w.emit(if language=="ja"{"。"}else{"."});Some(Whole{text:w.text,ranges:w.ranges,markers:w.markers,relation})
}
fn complete_parts(q:&Whole,graph:&Value)->Option<Vec<u64>>{let nodes=graph["tokens"].as_array()?;let roots=q.ranges.iter().map(|r|root_for(nodes,*r)).collect::<Option<Vec<_>>>()?;let distinct=roots.iter().copied().collect::<BTreeSet<_>>();if distinct.len()!=roots.len(){return None;}
 // Every original generated content token belongs to exactly one actual
 // clause or an explicitly generated connective. Punctuation alone may
 // delimit the scopes; it supplies no new semantic operand.
 if nodes.iter().any(|t|t["partOfSpeech"]!="PUNCT"&&q.ranges.iter().filter(|r|inside(t,**r)).count()+q.markers.iter().filter(|m|span(t)==Some(m.range)).count()!=1){return None;}Some(roots)}
fn topology(language:&str,q:&Whole,graph:&Value,roots:&[u64])->Option<Value>{let nodes=graph["tokens"].as_array()?;let mut edges=Vec::new();for(i,root)in roots.iter().enumerate(){let token=nodes.iter().find(|r|id(r)==Some(*root))?;let head=token["head"].as_u64()?;let relation=token["relation"].as_str()?.split(':').next()?;
 let expected=if i==0{head==0&&relation=="root"}else if q.relation==Relation::Explanation&&i==1{head==roots[0]&&relation=="advcl"}else if q.relation==Relation::Explanation{relation=="conj"&&roots[1..i].contains(&head)}else{relation=="conj"&&roots[..i].contains(&head)};if !expected{return None;}edges.push(json!({"clauseIndex":i,"actualGeneratedRoot":root,"actualDependencyHead":head,"actualOriginalRelation":token["relation"],"scope":if i==0{"main"}else if q.relation==Relation::Explanation{"joint-rule-premise"}else{"conjunct"}}));}
 let mut operator_witnesses=Vec::new();for mark in &q.markers{let markers=nodes.iter().filter(|n|span(n)==Some(mark.range)).collect::<Vec<_>>();let [token]=markers.as_slice()else{return None;};if !mark.relation.marker(language,token)||token["head"].as_u64()!=Some(roots[mark.clause])||nodes.iter().any(|n|n["head"].as_u64()==id(token)&&n["partOfSpeech"]!="PUNCT"){return None;}operator_witnesses.push(json!({"actualGeneratedOperator":token,"actualSourceAcquiredOperatorForm":mark.source,"scopeClauseIndex":mark.clause,"actualSemanticOperator":mark.relation.label()}));}
 // A comma-series requires at least one independently replayed conjunction
 // marker binding the final item in the same actual coordination subtree.
 let mandatory_join=if q.relation==Relation::Explanation{2}else{1};if q.ranges.len()>mandatory_join{if q.markers.iter().all(|m|m.relation!=Relation::All||m.clause+1!=q.ranges.len()){return None;}}
 Some(json!({"actualCompleteGeneratedClauseTopology":edges,"actualSourceAcquiredOperatorWitnesses":operator_witnesses,"allPremisesWithinOriginalExplanationScope":q.relation==Relation::Explanation,"semanticOperator":q.relation.label(),"actualNoFurtherOperatorScopeCreated":true}))}
fn component(s:&Interaction,grammar:&Grammar<'_>,q:&Whole,graph:&Value,root:u64,index:usize,expected:&Clause,memory:u64,c:&AtomicBool)->Option<Value>{let range=q.ranges[index];if let Some(pack)=grammar.pack{return replay_clause(s,pack,&q.text,graph,range,root,expected,memory,c);}let text=q.text.get(range[0]..range[1])?;let mut projected=projected(graph,range,root)?;projected["originalSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));let proof=control_language_structure::compositional_surface::replay_composed_component(&expected.receipt,&projected,text)?;Some(json!({"exactGeneratedClauseSpan":range,"actualReplayedTargetAtom":expected.atom,"actualCombinedGraphClauseRoot":root,"actualNativeRoleReplay":proof,"actualIndependentStandaloneReplay":expected.receipt}))}
fn whole_replay(s:&Interaction,grammar:&Grammar<'_>,q:&Whole,graph:&Value,clauses:&[Clause],memory:u64,c:&AtomicBool)->Option<Value>{let roots=complete_parts(q,graph)?;let scope=topology(&grammar.model.language,q,graph,&roots)?;let mut replays=Vec::new();for(index,root)in roots.into_iter().enumerate(){replays.push(component(s,grammar,q,graph,root,index,&clauses[index],memory,c)?);}Some(json!({"actualWholeGeneratedGraph":graph,"actualNativeScopeReplay":scope,"actualCompleteComponentReplays":replays,"allOriginalSemanticClausesExactlyOnce":true,"actualOriginalPolarityAndParticipantBindingsPreserved":true}))}
fn alternative_is_competing(s:&Interaction,grammar:&Grammar<'_>,q:&Whole,graph:&Value,clauses:&[Clause],memory:u64,c:&AtomicBool)->bool{
 let Some(roots)=complete_parts(q,graph)else{return false;};if whole_replay(s,grammar,q,graph,clauses,memory,c).is_some(){return false;}
 // Determine whether another actual complete grammatical reading can carry
 // a different clause/operator scope. Foreign lexical replay explicitly
 // distinguishes a complete alternate meaning from an incomplete parse.
 if let Some(pack)=grammar.pack{for(i,root)in roots.iter().copied().enumerate(){let Some(g)=projected(graph,q.ranges[i],root)else{return false;};let Some(t)=q.text.get(q.ranges[i][0]..q.ranges[i][1])else{return false;};let Ok(rows)=clause_readings(s,pack,t,&g,memory,c)else{return false;};if rows.is_empty(){return false;}}return true;}
 // For an English alternate grammar, all exact role component witnesses
 // are needed to identify a competing operator scope. A different complete
 // role graph without exact source replay remains unresolved and is not
 // sufficient for a high-confidence generated multi-clause expression.
 for(i,root)in roots.iter().copied().enumerate(){let Some(text)=q.text.get(q.ranges[i][0]..q.ranges[i][1])else{return false;};let Some(mut g)=projected(graph,q.ranges[i],root)else{return false;};g["originalSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));if control_language_structure::compositional_surface::replay_composed_component(&clauses[i].receipt,&g,text).is_none()&&control_language_structure::compositional_surface::replay_composed_component_alternative(&clauses[i].receipt,&g,text).is_none(){return false;}}true
}
/// One shared source-derived generator for arbitrary exact proved claim
/// groups and jointly required logical premises, not a catalog of answers.
/// No answer surface is returned unless all original clause bindings and
/// operator scope replay in the actual combined graph and no independently
/// retained complete competing interpretation contradicts it.
pub(crate) fn compose_group(s:&Interaction,rows:&[&Value],relation:Relation,witness:&Value,grant:&Value,c:&AtomicBool)->Result<GroupResult,String>{
 if rows.len()<2||!matches!(relation,Relation::All|Relation::Explanation)||!witness.is_object(){return Ok(GroupResult{surface:None,work:0});}let Some(clauses)=rows.iter().map(|r|Clause::from_replay(r)).collect::<Option<Vec<_>>>()else{return Ok(GroupResult{surface:None,work:0});};let canonical=rows.iter().map(|r|r["meaning"]["atoms"][0].clone()).collect::<Vec<_>>();if canonical.iter().enumerate().any(|(i,a)|canonical[..i].contains(a)){return Ok(GroupResult{surface:None,work:0});}
 let _independent_surface_scope=control_language_structure::joint_structure::qualified_role_scope("",vec![]);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let available=grant["work"].as_u64().unwrap_or(0);let minimum=(rows.len()as u64).saturating_mul(128);if available<minimum{return Ok(GroupResult{surface:None,work:0});}let grammar=match grammar(&s.language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(GroupResult{surface:None,work:0}),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(GroupResult{surface:None,work:0}),Err(e)=>return Err(e)};
 let primary=markers(grammar.model,relation,c)?;let joins=if relation==Relation::All{primary.clone()}else if rows.len()>2{markers(grammar.model,Relation::All,c)?}else{vec![Value::Null]};let mut used=0u64;let mut attempted=0u64;
 for main in &primary{for join in &joins{for front in [false,true]{if front&&relation==Relation::All{continue;}for series in [true,false]{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native whole proof discourse realization".into());}let Some(q)=candidate(&s.language,&clauses,main,join,relation,front,series)else{continue;};let charge=minimum.saturating_add(q.text.len()as u64*4);let alternate_charge=charge.saturating_mul(2);if available.saturating_sub(used)<charge.saturating_add(alternate_charge){return Ok(GroupResult{surface:None,work:used});}used+=charge;attempted+=1;
  let graph=match control_language_structure::analyze(grammar.model,&q.text,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};let mut proof=whole_replay(s,&grammar,&q,&graph,&clauses,memory/2,c);let direct=proof.is_some();used+=alternate_charge;let alternatives=match control_language_structure::joint_structure::analyze_hypotheses(grammar.model,&q.text,6,8,memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};let mut invariant=0usize;let mut incomplete=0usize;let mut competing=false;for g in std::iter::once(&graph).chain(alternatives["hypotheses"].as_array().into_iter().flatten().map(|row|&row["graph"])){if let Some(current)=whole_replay(s,&grammar,&q,g,&clauses,memory/2,c){invariant+=1;if proof.is_none(){proof=Some(current);}}else if alternative_is_competing(s,&grammar,&q,g,&clauses,memory/2,c){competing=true;break;}else{incomplete+=1;}}
  if competing{continue;}let Some(proof)=proof else{continue;};let report=json!({"schema":"asterion.control.native-whole-proof-discourse-realization/1","text":q.text,"actualOriginalProofRelationWitness":witness,"actualOriginalCanonicalClaims":canonical,"actualIndependentCombinedSourceReplay":proof,"actualGreedyWholeGraphVerified":direct,"actualRetainedInvariantAlternativeReadings":invariant,"actualRetainedIncompleteStructuralAlternatives":incomplete,"actualNoContraryCompleteRetainedReading":true,"actualSourceLanguageRevision":grammar.model.revision,"actualSurfaceCandidatesAttempted":attempted,"actualNativeSurfaceWorkUsed":used,"allOriginalSemanticClausesPreserved":true,"actualLearnedConnectiveFormsUsed":true,"logicalRelationNotPhysicalCausalIdentification":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});return Ok(GroupResult{surface:Some(report),work:used});
 }}}}Ok(GroupResult{surface:None,work:used})
}
