//! Productive whole-discourse realization of an admitted semantic operator
//! tree. The generator receives source-qualified clause receipts and a
//! typed scope tree; it cannot select a proposition or introduce a new
//! logical relationship. A surface is accepted only when the original
//! clause roles and the entire native operator attachment replay.
use super::*;

/// Postorder arena: every child precedes its parent, every original
/// leaf occurrence appears exactly once, and no operator can borrow a
/// neighboring proof clause. The representation is independent of the
/// number or original domain of source propositions.
#[derive(Clone,Copy)]
pub(in crate::cognition::workspace::dialogue) enum TreeNode{
 Leaf(usize), Link{root:usize,dependent:usize,relation:Relation}
}
struct Plan{root:usize,node_roots:Vec<usize>,edges:Vec<(usize,usize,usize,Relation)>,scope:Value}
fn plan(tree:&[TreeNode],leaves:usize)->Option<Plan>{
 if leaves<2||tree.is_empty(){return None;}let mut roots=Vec::<usize>::new();let mut owners=vec![0usize;tree.len()];let mut actual_leaves=BTreeSet::<usize>::new();let mut edges=vec![];let mut scope=vec![];
 for(index,node)in tree.iter().copied().enumerate(){match node{
  TreeNode::Leaf(clause)=>{if clause>=leaves||!actual_leaves.insert(clause){return None;}roots.push(clause);scope.push(json!({"node":index,"originalClauseIndex":clause}));}
  TreeNode::Link{root,dependent,relation}=>{
   if root>=index||dependent>=index||root==dependent{return None;}
   owners[root]=owners[root].checked_add(1)?;owners[dependent]=owners[dependent].checked_add(1)?;
   let head=roots[root];let child=roots[dependent];if head==child{return None;}
   roots.push(head);edges.push((index,head,child,relation));scope.push(json!({"node":index,"main":root,"dependent":dependent,"semanticRelation":relation.label(),"actualMainClauseRoot":head,"actualDependentClauseRoot":child}));
  }
 }}
 if actual_leaves.len()!=leaves||owners[..owners.len()-1].iter().any(|n|*n!=1)||owners[owners.len()-1]!=0{return None;}
 let root=*roots.last()?;let dependent=edges.iter().map(|(_,_,child,_)|*child).collect::<BTreeSet<_>>();
 if dependent.len()+1!=leaves||dependent.contains(&root){return None;}
 // A dependency head shared by heterogeneous operators is genuinely
 // scope-ambiguous in a flat grammatical tree. Without separate original
 // scope evidence, do not claim that punctuation or a preferred parse
 // proved a particular Boolean/conditional grouping. Nested dependent
 // subtrees and arbitrary homogeneous conjunct/disjunct series remain
 // productive; other scope structures retain their explicit logic.
 let mut outgoing=BTreeMap::<usize,Vec<Relation>>::new();for(_,parent,_,relation)in &edges{outgoing.entry(*parent).or_default().push(*relation);}
 if outgoing.values().any(|ops|ops.len()>1&&(!ops[0].coordination()||ops.iter().any(|op|*op!=ops[0]))){return None;}
 Some(Plan{root,node_roots:roots,edges,scope:json!({"actualOriginalOperatorNodes":scope,"actualOriginalScopeRoot":tree.len()-1,"actualEveryOriginalLeafOccurrenceOnce":true})})
}
#[derive(Clone)]struct Choice{marker:Value,front:bool}
#[derive(Clone,Copy)]enum Event{Node(usize),Marker(usize),Space,Comma}
fn generate(language:&str,clauses:&[Clause],tree:&[TreeNode],plan:&Plan,choices:&BTreeMap<usize,Choice>)->Option<Whole>{
 let mut writer=Writer{language:language.into(),text:String::new(),ranges:vec![[0,0];clauses.len()],markers:vec![]};
 let mut pending=vec![Event::Node(tree.len()-1)];
 while let Some(event)=pending.pop(){match event{
  Event::Space=>writer.space(),Event::Comma=>writer.separator(),
  Event::Marker(index)=>{let TreeNode::Link{dependent,relation,..}=tree[index]else{return None;};let choice=choices.get(&index)?;writer.marker(plan.node_roots[dependent],&choice.marker,relation)?;}
  Event::Node(index)=>match tree[index]{
   TreeNode::Leaf(clause)=>writer.clause(clause,&clauses[clause],!writer.text.is_empty()),
   TreeNode::Link{root,dependent,relation}=>{
    let choice=choices.get(&index)?;
    if choice.front{
     pending.extend([Event::Node(root),Event::Comma,Event::Node(dependent),Event::Space,Event::Marker(index)]);
    }else{
     pending.extend([Event::Node(dependent),Event::Space,Event::Marker(index),if relation.coordination(){Event::Space}else{Event::Comma},Event::Node(root)]);
    }
   }
  }
 }}
 writer.emit(if language=="ja"{"。"}else{"."});
 let TreeNode::Link{relation,..}=*tree.last()? else{return None;};
 Some(Whole{text:writer.text,ranges:writer.ranges,markers:writer.markers,relation})
}
fn tree_replay(s:&Interaction,g:&Grammar<'_>,q:&Whole,graph:&Value,p:&Plan,clauses:&[Clause],memory:u64,c:&AtomicBool)->Option<Value>{
 let roots=complete_parts(q,graph)?;let nodes=graph["tokens"].as_array()?;
 let root_node=nodes.iter().find(|r|id(r)==Some(roots[p.root]))?;if root_node["head"]!=0||root_node["relation"]!="root"{return None;}
 if q.markers.len()!=p.edges.len(){return None;}
 let mut edges=vec![];
 for &(index,main,dependent,relation)in &p.edges{
  let dep=nodes.iter().find(|r|id(r)==Some(roots[dependent]))?;
  if dep["head"].as_u64()!=Some(roots[main])||dep["relation"].as_str()?.split(':').next()!=Some(if relation.coordination(){"conj"}else{"advcl"}){return None;}
  let mut marks=q.markers.iter().filter(|mark|mark.clause==dependent&&mark.relation==relation);let marker=marks.next()?;if marks.next().is_some(){return None;}
  let mut original=nodes.iter().filter(|r|span(r)==Some(marker.range));let token=original.next()?;if original.next().is_some()||token["head"].as_u64()!=Some(roots[dependent])||!relation.marker(&g.model.language,token)||nodes.iter().any(|n|n["head"].as_u64()==id(token)&&n["partOfSpeech"]!="PUNCT"){return None;}
  edges.push(json!({"actualOriginalOperatorNode":index,"actualOriginalSemanticOperator":relation.label(),"actualGeneratedMainClauseRoot":roots[main],"actualGeneratedDependentClauseRoot":roots[dependent],"actualSourceAcquiredMarker":marker.source,"actualGeneratedOperatorOccurrence":token,"actualExactNativeOperatorAttachment":true}));
 }
 let mut components=vec![];for(index,root)in roots.into_iter().enumerate(){components.push(component(s,g,q,graph,root,index,&clauses[index],memory,c)?);}
 Some(json!({"actualWholeGeneratedGraph":graph,"actualOriginalOperatorTree":p.scope,"actualGeneratedOperatorWitnesses":edges,"actualCompleteComponentReplays":components,"allOriginalSemanticClausesExactlyOnce":true,"actualOriginalPolarityAndParticipantBindingsPreserved":true,"actualNoAdditionalSemanticOperatorIntroduced":true}))
}
fn complete_competitor(s:&Interaction,g:&Grammar<'_>,q:&Whole,graph:&Value,clauses:&[Clause],memory:u64,c:&AtomicBool)->bool{
 let Some(roots)=complete_parts(q,graph)else{return false;};
 for(i,root)in roots.into_iter().enumerate(){
  let Some(text)=q.text.get(q.ranges[i][0]..q.ranges[i][1])else{return false;};let Some(mut graph)=projected(graph,q.ranges[i],root)else{return false;};
  if let Some(pack)=g.pack{let Ok(readings)=clause_readings(s,pack,text,&graph,memory,c)else{return false;};if readings.is_empty(){return false;}}
  else{graph["originalSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));if control_language_structure::compositional_surface::replay_composed_component(&clauses[i].receipt,&graph,text).is_none()&&control_language_structure::compositional_surface::replay_composed_component_alternative(&clauses[i].receipt,&graph,text).is_none(){return false;}}
 }
 true
}
/// Derive a whole source-operator surface from the actual source grammar.
/// Enumerate connector and subordinate-order alternatives lazily under
/// the actual resource grant; every admitted complete competing native
/// graph must preserve the same roles and operator attachments. No
/// infinite grammar-search qualification is claimed.
pub(in crate::cognition::workspace::dialogue) fn compose_tree(s:&Interaction,rows:&[&Value],tree:&[TreeNode],witness:&Value,grant:&Value,c:&AtomicBool)->Result<GroupResult,String>{
 if !witness.is_object(){return Ok(GroupResult{surface:None,work:0});}
 let Some(p)=plan(tree,rows.len())else{return Ok(GroupResult{surface:None,work:0});};
 let Some(clauses)=rows.iter().map(|r|Clause::from_replay(r)).collect::<Option<Vec<_>>>()else{return Ok(GroupResult{surface:None,work:0});};
 let canonical=rows.iter().map(|r|r["meaning"]["atoms"][0].clone()).collect::<Vec<_>>();
 let _independent_surface_scope=control_language_structure::joint_structure::qualified_role_scope("",vec![]);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let available=grant["work"].as_u64().unwrap_or(0);
 let source_extent=clauses.iter().map(|r|r.surface.len()as u64).fold(0u64,u64::saturating_add);
 let minimum=(tree.len()as u64).saturating_mul(64).saturating_add(source_extent.saturating_mul(4));if available<minimum.saturating_mul(2)||source_extent.saturating_mul(16)>memory/8{return Ok(GroupResult{surface:None,work:0});}
 let grammar=match grammar(&s.language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(GroupResult{surface:None,work:0}),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(GroupResult{surface:None,work:0}),Err(e)=>return Err(e)};
 // A connector profile is shared by semantic relation, not rebuilt
 // for every operator node of a long original expression.
 let mut inventories=Vec::<(Relation,Vec<Value>)>::new();let mut domains=Vec::<(usize,Vec<Choice>)>::new();let mut resident=0u64;
 for(index,_,_,relation)in &p.edges{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source operator tree connector acquisition".into());}
  let position=if let Some(i)=inventories.iter().position(|(r,_)|r==relation){i}else{let forms=markers(grammar.model,*relation,c)?;inventories.push((*relation,forms));inventories.len()-1};
  let mut choices=vec![];for marker in &inventories[position].1{
   for front in [true,false]{if *relation==Relation::All||*relation==Relation::Any{if front{continue;}}
    let extent=crate::cognition::workspace::serialized_extent(marker)?.saturating_mul(4)+96;resident=resident.saturating_add(extent);if resident>memory/8{return Ok(GroupResult{surface:None,work:0});}
    choices.push(Choice{marker:marker.clone(),front});
   }
  }
  if choices.is_empty(){return Ok(GroupResult{surface:None,work:0});}domains.push((*index,choices));
 }
 let mut positions=vec![0usize;domains.len()];let mut used=0u64;let mut attempts=0u64;
 loop{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native whole source operator tree realization".into());}
  let choices=domains.iter().enumerate().map(|(i,(node,options))|(*node,options[positions[i]].clone())).collect::<BTreeMap<_,_>>();
  if let Some(q)=generate(&s.language,&clauses,tree,&p,&choices){
   let charge=minimum.saturating_add(q.text.len()as u64*4);if available.saturating_sub(used)<charge{return Ok(GroupResult{surface:None,work:used});}
   used=used.saturating_add(charge);attempts=attempts.saturating_add(1);
   let graph=match control_language_structure::analyze(grammar.model,&q.text,memory/2,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
   if let Some(graph)=graph{
    let mut verified=tree_replay(s,&grammar,&q,&graph,&p,&clauses,memory/2,c);
    // Size the actual competing syntax search from admitted work and
    // resident source extent rather than a fixed maximum tree width.
    let tokens=graph["tokens"].as_array().map_or(1,Vec::len)as u64;
    let per_width=charge.max(1);let remaining=available.saturating_sub(used);
    // Reserve room for still-unattempted acquired connector/order
    // alternatives instead of exhausting the entire search on the first
    // grammatical proposal. A large actual grant widens this frontier.
    let mut unvisited=1u64;for(index,(_,domain))in domains.iter().enumerate(){unvisited=unvisited.saturating_mul(domain.len().saturating_sub(positions[index]).max(1)as u64);}
    let attainable=unvisited.min((remaining/per_width.saturating_mul(4).max(1)).max(1));
    let per_candidate=remaining/attainable.max(1);let work_width=((per_candidate/per_width)as f64).sqrt().floor()as u64;
    let memory_width=((memory/4/tokens.saturating_mul(4096).max(1))as f64).sqrt().floor()as u64;
    let width=work_width.min(memory_width);
    if width>=2{
     let search_work=per_width.saturating_mul(width).saturating_mul(width);used=used.saturating_add(search_work);
     let width=usize::try_from(width).unwrap_or(usize::MAX);let lattice=match control_language_structure::joint_structure::analyze_hypotheses(grammar.model,&q.text,width,width,memory/4,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
     if let Some(lattice)=lattice{
      let mut invariant=0usize;let mut unresolved=0usize;let mut contrary=false;
      for alternate in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
       if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source operator tree alternative replay".into());}
       if let Some(proof)=tree_replay(s,&grammar,&q,alternate,&p,&clauses,memory/2,c){invariant+=1;if verified.is_none(){verified=Some(proof);}}
       else if complete_competitor(s,&grammar,&q,alternate,&clauses,memory/2,c){contrary=true;break;}else{unresolved+=1;}
      }
      if !contrary{if let Some(proof)=verified{let result=json!({"schema":"asterion.control.native-semantic-operator-tree-realization/1","text":q.text,"actualOriginalProofOrScopeWitness":witness,"actualOriginalCanonicalLeafClauses":canonical,"actualOriginalOperatorTree":p.scope,"actualIndependentCombinedSourceReplay":proof,"actualRetainedInvariantAlternativeReadings":invariant,"actualRetainedIncompleteStructuralAlternatives":unresolved,"actualNoContraryCompleteRetainedReading":true,"actualSourceLanguageRevision":grammar.model.revision,"actualSurfaceCandidatesAttempted":attempts,"actualNativeSurfaceWorkUsed":used,"actualNativeAlternativeSearchWidth":width,"actualEntireGrammarSearchNotClaimed":true,"allOriginalSemanticClausesPreserved":true,"actualLearnedConnectiveFormsUsed":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});return Ok(GroupResult{surface:Some(result),work:used});}}
     }
    }
   }
  }
  // Resource-bounded mixed-radix exploration without materializing the
  // Cartesian product of connector choices.
  let mut advanced=false;for index in (0..positions.len()).rev(){positions[index]+=1;if positions[index]<domains[index].1.len(){advanced=true;break;}positions[index]=0;}
  if !advanced{return Ok(GroupResult{surface:None,work:used});}
 }
}
