//! Productive typed path abstraction over differently detailed source
//! structures. Variable-length runs are supported by independently attributed
//! donors, not by a predefined semantic or diagram template. Every concrete
//! role/edge and current semantic anchor remains in the source hypothesis.
use super::*;
use std::collections::VecDeque;
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct StepType{family:Family,direction:i8}
#[derive(Clone)]struct Step{from:usize,to:usize,edge:usize,kind:StepType}
#[derive(Clone)]struct Path{nodes:Vec<usize>,edges:Vec<Step>,signature:Vec<StepType>,lengths:Vec<usize>}
#[derive(Clone,Serialize)]
struct Candidate{target:String,donor:String,scope:Scope,roots:BTreeSet<String>,pin:String,roles:Vec<String>,links:Vec<String>,donor_roles:Vec<String>,donor_links:Vec<String>,signature:Vec<StepType>,target_lengths:Vec<usize>,donor_lengths:Vec<usize>,source_semantic:String,predicate:String,negative:bool,anchors:BTreeSet<String>,anchor_witnesses:Vec<Value>,endpoint_mapping_witnesses:Vec<Value>,current_step_witnesses:Vec<Value>,donor_step_witnesses:Vec<Value>,refs:Vec<SourceRef>,path_search_complete:bool}
fn graph(s:&Snapshot)->BTreeMap<usize,Vec<Step>>{
 let mut out=BTreeMap::<usize,Vec<Step>>::new();
 for(i,e)in s.edges.iter().enumerate(){if e.refs.is_empty()||e.from==e.to||matches!(e.family,Family::SampledSubdivision|Family::GuardedHorizontalOrder|Family::GuardedVerticalOrder){continue;}if matches!(e.family,Family::DirectedConnection|Family::UndirectedConnection)&&!e.verified_original_connector_direction.as_ref().is_some_and(|v|v["actualOriginalGraphConnectorDirectionVerified"]==json!(e.family==Family::DirectedConnection)&&v["actualOriginalSourceConnectorRelationId"]==e.id&&v["actualSourceDirectionNotPhysicalFlow"]==true){continue;}let dir=if e.family.symmetric(){0}else{1};out.entry(e.from).or_default().push(Step{from:e.from,to:e.to,edge:i,kind:StepType{family:e.family,direction:dir}});out.entry(e.to).or_default().push(Step{from:e.to,to:e.from,edge:i,kind:StepType{family:e.family,direction:-dir}});}
 out
}
fn size(p:&Path)->u64{(p.nodes.len()as u64).saturating_mul(16).saturating_add((p.edges.len()as u64).saturating_mul(56)).saturating_add((p.signature.len()as u64).saturating_mul(24)).saturating_add(128)}
fn paths(index:&BTreeMap<usize,Vec<Step>>,from:usize,to:usize,signature:Option<&[StepType]>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Path>,bool),String>{
 if from==to{return Ok((vec![],true));}let initial=Path{nodes:vec![from],edges:vec![],signature:vec![],lengths:vec![]};let mut agenda=VecDeque::from([initial]);let mut resident=size(&agenda[0]);let mut output=vec![];let mut output_bytes=0u64;let mut complete=true;
 'search:while let Some(p)=agenda.pop_front(){stop(c)?;resident=resident.saturating_sub(size(&p));let at=*p.nodes.last().unwrap();
  for s in index.get(&at).into_iter().flatten(){if *work==0{complete=false;break 'search;}*work-=1;if p.nodes.contains(&s.to){continue;}
   let new_run=p.signature.last()!=Some(&s.kind);let n=p.signature.len()+usize::from(new_run);if let Some(expected)=signature{if n==0||n>expected.len()||expected[n-1]!=s.kind{continue;}}
   let mut next=p.clone();next.nodes.push(s.to);next.edges.push(s.clone());if new_run{next.signature.push(s.kind);next.lengths.push(1);}else{*next.lengths.last_mut().unwrap()+=1;}
   let bytes=size(&next);if s.to==to{if next.edges.len()<2||signature.is_some_and(|v|v!=next.signature.as_slice()){continue;}if output_bytes.saturating_add(bytes)>memory/2{complete=false;continue;}output_bytes+=bytes;output.push(next);continue;}
   if resident.saturating_add(bytes).saturating_add(output_bytes)>memory{complete=false;continue;}resident+=bytes;agenda.push_back(next);
  }
 }
 Ok((output,complete))
}
fn run_indices(path:&Path)->Vec<usize>{let mut out=vec![];for(i,&n)in path.lengths.iter().enumerate(){out.extend(std::iter::repeat(i).take(n));}out}
fn anchor_pairs(target:&Snapshot,donor:&Snapshot,a:&Path,b:&Path,mapping:&BTreeMap<usize,usize>,mapping_witnesses:&BTreeMap<(usize,usize),&Value>,work:&mut u64,c:&AtomicBool)->Result<(BTreeSet<String>,Vec<Value>,Vec<SourceRef>),String>{
 let ta=run_indices(a);let db=run_indices(b);let mut anchors=BTreeSet::new();let mut witnesses=vec![];let mut refs=vec![];
 for(i,x)in a.edges.iter().enumerate(){let(Some(&first),Some(&last))=(mapping.get(&x.from),mapping.get(&x.to))else{continue;};
  for(j,y)in b.edges.iter().enumerate(){stop(c)?;if *work==0{return Ok((anchors,witnesses,proof(refs)));}*work-=1;if ta[i]!=db[j]||x.kind!=y.kind||y.from!=first||y.to!=last{continue;}
   let(Some(a_map),Some(b_map))=(mapping_witnesses.get(&(x.from,y.from)),mapping_witnesses.get(&(x.to,y.to)))else{continue;};let shared=current_anchor(target,donor,x.from,x.to,y.from,y.to);for id in shared{let Some(cur)=target.semantic_edges.iter().find(|r|r.id==id)else{continue;};let (u,v)=if cur.from==x.from{(y.from,y.to)}else{(y.to,y.from)};
    for original in donor.semantic_edges.iter().filter(|r|r.from==u&&r.to==v&&exact_relation(cur,r)&&!donor.semantic_edges.iter().any(|o|o.from==u&&o.to==v&&token(&o.predicate)==token(&r.predicate)&&o.negative!=r.negative)){
      anchors.insert(id.clone());refs.extend(cur.refs.clone());refs.extend(original.refs.clone());if let Ok(r)=serde_json::from_value::<Vec<SourceRef>>(a_map["actualOriginalSourceFactReferences"].clone()){refs.extend(r);}if let Ok(r)=serde_json::from_value::<Vec<SourceRef>>(b_map["actualOriginalSourceFactReferences"].clone()){refs.extend(r);}witnesses.push(json!({"actualCurrentOriginalSemanticAnchorId":id,"actualIndependentlyCertifiedPathAnchorRoleMappings":[a_map,b_map],"actualIndependentDonorOriginalSemanticAnchorId":original.id,"actualCorrespondingCurrentAndDonorPathEdgeIds":[target.edges[x.edge].id,donor.edges[y.edge].id],"actualSharedTypedPathRunOrdinal":ta[i],"actualOriginalSourceFactReferences":proof(cur.refs.iter().chain(&original.refs).cloned().collect())}));
    }
   }
  }
 }
 Ok((anchors,witnesses,proof(refs)))
}
fn path_refs(s:&Snapshot,p:&Path)->Vec<SourceRef>{proof(p.nodes.iter().flat_map(|i|s.nodes[*i].refs.iter().cloned()).chain(p.edges.iter().flat_map(|e|s.edges[e.edge].refs.iter().cloned())).collect())}
fn ids(s:&Snapshot,p:&Path)->(Vec<String>,Vec<String>){(p.nodes.iter().map(|&i|s.nodes[i].id.clone()).collect(),p.edges.iter().map(|e|s.edges[e.edge].id.clone()).collect())}
fn step_witnesses(s:&Snapshot,p:&Path)->Vec<Value>{p.edges.iter().map(|x|{let e=&s.edges[x.edge];json!({"actualOrderedOriginalSourceRolePair":[s.nodes[x.from].id,s.nodes[x.to].id],"actualOriginalSourceStructuralEdgeId":e.id,"actualSourceRelationStepType":x.kind,"actualOriginalSourceConnectorDirectionReceipt":e.verified_original_connector_direction,"actualOriginalSourceFactReferences":e.refs})}).collect()}
fn collect(target:&Snapshot,donor:&Snapshot,mapping:&BTreeMap<usize,usize>,mapping_witnesses:&BTreeMap<(usize,usize),&Value>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Candidate>,bool),String>{
 let inverse=mapping.iter().map(|(a,b)|(*b,*a)).collect::<BTreeMap<_,_>>();let tg=graph(target);let dg=graph(donor);let mut out=vec![];let mut bytes=0u64;let mut complete=true;
 // A source-attributed endpoint relation is the learning signal. Its
 // polarity is not inferred from connectivity or generated labels.
 let possible=donor.semantic_edges.iter().filter(|r|inverse.contains_key(&r.from)&&inverse.contains_key(&r.to)).collect::<Vec<_>>();
 for (ordinal,sem)in possible.iter().enumerate(){stop(c)?;if *work==0{complete=false;break;}*work-=1;
  let (first,last)=(inverse[&sem.from],inverse[&sem.to]);let(Some(first_witness),Some(last_witness))=(mapping_witnesses.get(&(first,sem.from)),mapping_witnesses.get(&(last,sem.to)))else{continue;};if first==last||sem.refs.is_empty()||donor.semantic_edges.iter().any(|r|r.from==sem.from&&r.to==sem.to&&token(&r.predicate)==token(&sem.predicate)&&r.negative!=sem.negative)||target.semantic_edges.iter().any(|r|r.from==first&&r.to==last&&r.negative==sem.negative&&token(&r.predicate)==token(&sem.predicate)){continue;}
  // Reserve work for different attributed relations; the path search can
  // widen under a larger native grant rather than use a fixed path length.
  let mut local=*work/(possible.len()-ordinal).max(1)as u64;let initial=local;let mut donor_work=local/3;let donor_initial=donor_work;let (donor_paths,donor_complete)=paths(&dg,sem.from,sem.to,None,&mut donor_work,memory/5,c)?;local=local.saturating_sub(donor_initial.saturating_sub(donor_work));complete&=donor_complete;
  if donor_paths.is_empty(){*work=work.saturating_sub(initial.saturating_sub(local));continue;}
  let mut groups=BTreeMap::<Vec<StepType>,Vec<&Path>>::new();for p in &donor_paths{groups.entry(p.signature.clone()).or_default().push(p);}
  let groups_len=groups.len();for(i,(signature,donors))in groups.into_iter().enumerate(){stop(c)?;if local==0{complete=false;break;}let mut target_work=(local/2)/(groups_len-i).max(1)as u64;let before=target_work;let (targets,target_complete)=paths(&tg,first,last,Some(&signature),&mut target_work,memory/5,c)?;complete&=target_complete;local=local.saturating_sub(before.saturating_sub(target_work));
   for a in &targets{for b in &donors{stop(c)?;if local==0{complete=false;break;}local-=1;
    let (anchors,witnesses,anchor_refs)=anchor_pairs(target,donor,a,b,mapping,mapping_witnesses,&mut local,c)?;if anchors.is_empty(){continue;}
    let (roles,links)=ids(target,a);let (donor_roles,donor_links)=ids(donor,b);let mut refs=sem.refs.clone();refs.extend(path_refs(target,a));refs.extend(path_refs(donor,b));refs.extend(anchor_refs);for w in [first_witness,last_witness]{if let Ok(r)=serde_json::from_value::<Vec<SourceRef>>(w["actualOriginalSourceFactReferences"].clone()){refs.extend(r);}}
    let r=Candidate{target:target.id.clone(),donor:donor.id.clone(),scope:target.scope.clone(),roots:donor.roots.clone(),pin:donor.pin.clone(),roles,links,donor_roles,donor_links,signature:signature.clone(),target_lengths:a.lengths.clone(),donor_lengths:b.lengths.clone(),source_semantic:sem.id.clone(),predicate:sem.predicate.clone(),negative:sem.negative,anchors,anchor_witnesses:witnesses,endpoint_mapping_witnesses:vec![(**first_witness).clone(),(**last_witness).clone()],current_step_witnesses:step_witnesses(target,a),donor_step_witnesses:step_witnesses(donor,b),refs:proof(refs),path_search_complete:donor_complete&&target_complete};let cost=crate::cognition::engineering::resident_bytes(&json!(r))?.saturating_mul(2);if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;out.push(r);
   }}
  }
  *work=work.saturating_sub(initial.saturating_sub(local));
 }
 Ok((out,complete))
}
pub(super) fn analyze(scene:&Scene,snapshots:&[Snapshot],comparisons:&[Value],current:&BTreeSet<Scope>,work:&mut u64,memory:u64,lexical:&mut super::super::semantic_analogy::Lexical,c:&AtomicBool)->Result<(Value,Vec<(String,Value)>),String>{
 let indexed=snapshots.iter().map(|s|(s.id.as_str(),s)).collect::<BTreeMap<_,_>>();let mut groups=BTreeMap::<(String,Vec<String>,Vec<String>,Vec<StepType>),Vec<Candidate>>::new();let mut bytes=0u64;let mut deferred=0usize;
 for (ordinal,row)in comparisons.iter().enumerate(){stop(c)?;if *work==0{deferred+=1;break;}*work-=1;let ids=&row["actualIndependentOriginalSourceStructuralSnapshotIds"];let(Some(a),Some(b))=(ids[0].as_str().and_then(|id|indexed.get(id).copied()),ids[1].as_str().and_then(|id|indexed.get(id).copied()))else{continue;};if !independent(a,b){continue;}
  let ai=a.nodes.iter().enumerate().map(|(i,n)|(n.id.as_str(),i)).collect::<BTreeMap<_,_>>();let bi=b.nodes.iter().enumerate().map(|(i,n)|(n.id.as_str(),i)).collect::<BTreeMap<_,_>>();
  let map=row["actualConditionalSourceRoleStructuralAnalogies"].as_array().into_iter().flatten().filter(|r|r["conditionalAnchorFreeStructuralAnalogySupported"]==true).filter_map(|r|Some((*ai.get(r["actualIndependentSourceRoleOccurrences"][0].as_str()?)?,*bi.get(r["actualIndependentSourceRoleOccurrences"][1].as_str()?)?))).collect::<BTreeMap<_,_>>();if map.len()<2{continue;}
  let reversed=map.iter().map(|(x,y)|(*y,*x)).collect::<BTreeMap<_,_>>();let witnesses=row["actualConditionalSourceRoleStructuralAnalogies"].as_array().into_iter().flatten().filter(|r|r["conditionalAnchorFreeStructuralAnalogySupported"]==true).filter_map(|r|Some(((*ai.get(r["actualIndependentSourceRoleOccurrences"][0].as_str()?)?,*bi.get(r["actualIndependentSourceRoleOccurrences"][1].as_str()?)?),r))).collect::<BTreeMap<_,_>>();let reversed_witnesses=witnesses.iter().map(|((a,b),r)|((*b,*a),*r)).collect::<BTreeMap<_,_>>();let mut local=(*work/2)/(comparisons.len()-ordinal).max(1)as u64;let initial=local;
  for(t,d,m,w)in [(a,b,&map,&witnesses),(b,a,&reversed,&reversed_witnesses)]{if !current.contains(&t.scope){continue;}let(rows,complete)=collect(t,d,m,w,&mut local,memory/3,c)?;if !complete{deferred+=1;}for r in rows{let cost=crate::cognition::engineering::resident_bytes(&json!(r))?.saturating_mul(2);if bytes.saturating_add(cost)>memory/2{deferred+=1;continue;}bytes+=cost;groups.entry((r.target.clone(),r.roles.clone(),r.links.clone(),r.signature.clone())).or_default().push(r);}}
  *work=work.saturating_sub(initial.saturating_sub(local));
 }
 let mut output=Vec::new();let mut projections=Vec::new();let mut resident=0u64;let mut seen=BTreeSet::new();for(_,rows)in groups{
  for i in 0..rows.len(){for j in i+1..rows.len(){stop(c)?;if *work==0{deferred+=1;break;}*work-=1;let(a,b)=(&rows[i],&rows[j]);if a.donor==b.donor||a.pin==b.pin||!a.roots.is_disjoint(&b.roots)||a.negative!=b.negative||a.donor_lengths==b.donor_lengths||a.target_lengths!=b.target_lengths{continue;}
   let(agree,concept)=super::super::semantic_analogy::shared_relation_concept(lexical,&a.predicate,&b.predicate,c)?;if !agree{continue;}
   let anchors=a.anchors.intersection(&b.anchors).cloned().collect::<BTreeSet<_>>();if anchors.is_empty(){continue;}let first=&a.roles[0];let last=a.roles.last().unwrap();if !scene.occurrences.contains_key(first)||!scene.occurrences.contains_key(last){continue;}let counter=scene.hypotheses.iter().filter(|h|h.subjects==vec![first.clone(),last.clone()]&&h.negative!=a.negative&&(token(&h.predicate)==token(&a.predicate)||token(&h.predicate)==token(&b.predicate))&&!h.source_facts.is_empty()).collect::<Vec<_>>();let directly_opposed=counter.iter().any(|h|matches!(h.status,Status::Attributed|Status::Measured)&&h.prior_transfer_id.is_none()&&h.conditional_reference_relations.is_empty()&&h.model_source_evidence_relations.is_empty());
   // Do not generalize a run whose multiplicity never varied in the actual
   // independent source examples. Extrapolated variable runs remain visibly
   // extrapolated hypotheses, not established function.
   if a.target_lengths.iter().zip(a.donor_lengths.iter().zip(&b.donor_lengths)).any(|(x,(u,v))|u==v&&x!=u){continue;}
   let ranges=a.target_lengths.iter().zip(a.donor_lengths.iter().zip(&b.donor_lengths)).enumerate().map(|(i,(t,(u,v)))|json!({"actualTypedPathRunOrdinal":i,"actualSourceRelationStepType":a.signature[i],"actualIndependentlyObservedDonorRunLengths":[u,v],"actualVariableRunMultiplicityObserved":u!=v,"actualCurrentSourceRunLength":t,"actualCurrentRunLengthBeyondDonorObservations":t<u.min(v)||t>u.max(v)})).collect::<Vec<_>>();
   let refs=proof(a.refs.iter().chain(&b.refs).cloned().chain(counter.iter().flat_map(|h|h.source_facts.iter().cloned())).collect());let schema=fingerprint(&(&a.target,&a.roles,&a.links,&a.signature,&a.donor,&b.donor,&a.source_semantic,&b.source_semantic,&a.donor_links,&b.donor_links));
   for predicate in BTreeSet::from([a.predicate.clone(),b.predicate.clone()]){let atom=crate::cognition::semantic::Atom{predicate:predicate.clone(),arguments:vec![json!(first),json!(last)],negative:a.negative};if atom.validate(true).is_err(){continue;}let id=fingerprint(&(&schema,&predicate,a.negative,&anchors));if !seen.insert(id.clone()){continue;}
    let row=json!({"actualNativeContextualRelationSchemaId":schema,"actualConditionalNovelSchemaRelationHypothesisId":id,"actualOriginalCurrentSourceRolePositions":[first,last],"actualOriginalCurrentComposedRolePath":a.roles,"actualCurrentSourceStructuralConstraintRelationIds":a.links,"actualRequiredOriginalSourceOccurrenceIds":a.roles,"actualRequiredOriginalSourceRelationIds":a.links,"actualCurrentSourceAnchoringSemanticHypothesisAlternatives":anchors,"actualIndependentOriginalDonorSourceSnapshots":[a.donor,b.donor],"actualIndependentDonorComposedRelationWitnesses":[a,b],"actualIndependentOriginalSharedVerbConceptFrames":concept,"actualOriginalSourceLearnedTypedVariablePathRunSchema":ranges,"actualOriginalPathDirectionAndRelationFamilyPreserved":true,"actualDifferentObservedIntermediateSourceRolesNotErased":true,"actualAllObservedTypedPathCandidatesEnumeratedWithinGrant":a.path_search_complete&&b.path_search_complete,"actualPathAnalogyNotIdenticalMechanismOrUnobservedRoleProof":true,"actualConditionalNovelSourceRelationPredicate":predicate,"actualConditionalNovelSourceRelationNegative":a.negative,"actualOriginalSourceFactReferences":refs,"actualOriginalUnknownAndCompetingRelationsRemain":true,"actualCurrentOpposingOriginalSemanticHypothesisIds":counter.iter().map(|h|h.id.clone()).collect::<Vec<_>>(),"actualCurrentIndependentAttributedSourcePolarityCounterevidence":directly_opposed,"actualSourceCounterevidenceNotOverriddenByDonorPathAnalogy":true,"actualCrossSourceSchemaPredictionNotObservedRelationOrPhysicalFact":true});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if resident.saturating_add(cost)>memory/2{deferred+=1;continue;}resident+=cost;output.push(row.clone());if !directly_opposed{projections.push((first.clone(),row));}
   }
  }}
 }
 Ok((json!({"schema":"asterion.control.native-original-learned-variable-typed-source-path-analogy/1","actualIndependentOriginalVariableLengthTypedPathPredictions":output,"actualDeferredVariableLengthPathSearchOrComparisonCount":deferred,"actualVariablePathStructureDoesNotEstablishPhysicalFunction":true}),projections))
}


fn recorded_types(w:&Value,nodes:&[Value],edges:&[Value],refs:&[SourceRef])->Option<Vec<StepType>>{
 let rows=w.as_array().filter(|v|v.len()==edges.len()&&nodes.len()==v.len()+1)?;let mut out=vec![];
 for(i,r)in rows.iter().enumerate(){if r["actualOrderedOriginalSourceRolePair"]!=json!([nodes[i],nodes[i+1]])||r["actualOriginalSourceStructuralEdgeId"]!=edges[i]{return None;}let kind:StepType=serde_json::from_value(r["actualSourceRelationStepType"].clone()).ok()?;if kind.family.symmetric()&&kind.direction!=0||!kind.family.symmetric()&&!matches!(kind.direction,-1|1){return None;}if matches!(kind.family,Family::SampledSubdivision|Family::GuardedHorizontalOrder|Family::GuardedVerticalOrder){return None;}
  let rs=serde_json::from_value::<Vec<SourceRef>>(r["actualOriginalSourceFactReferences"].clone()).ok()?;if rs.is_empty()||rs.iter().any(|r|!refs.contains(r)){return None;}if matches!(kind.family,Family::DirectedConnection|Family::UndirectedConnection){let d=&r["actualOriginalSourceConnectorDirectionReceipt"];if d["actualOriginalGraphConnectorDirectionVerified"]!=json!(kind.family==Family::DirectedConnection)||d["actualOriginalSourceConnectorRelationId"]!=edges[i]||d["actualOriginalSourceConnectorDirectionWitness"].as_object().is_none()||d["actualSourceDirectionNotPhysicalFlow"]!=true{return None;}}
  out.push(kind);
 }Some(out)
}
fn runs(types:&[StepType])->(Vec<StepType>,Vec<usize>){let mut kinds=vec![];let mut counts:Vec<usize>=vec![];for k in types{if kinds.last()==Some(k){*counts.last_mut().unwrap()+=1;}else{kinds.push(*k);counts.push(1);}}(kinds,counts)}
fn mapping_pair(v:&Value,a:&Value,b:&Value,refs:&[SourceRef])->bool{let actual=&v["actualIndependentSourceRoleOccurrences"];v["conditionalAnchorFreeStructuralAnalogySupported"]==true&&(actual==&json!([a,b])||actual==&json!([b,a]))&&serde_json::from_value::<Vec<SourceRef>>(v["actualOriginalSourceFactReferences"].clone()).is_ok_and(|r|!r.is_empty()&&r.iter().all(|r|refs.contains(r)))}
/// Reopen the current exact typed path and its selected source relation
/// direction, and retain the independent donor role+step provenance. A
/// proposed variable-run schema cannot replace original source authority.
pub(super) fn validate(scene:&Scene,row:&Value,refs:&[SourceRef])->bool{
 let Some(schema)=row["actualOriginalSourceLearnedTypedVariablePathRunSchema"].as_array()else{return false;};let(Some(nodes),Some(edges),Some(donors))=(row["actualOriginalCurrentComposedRolePath"].as_array(),row["actualCurrentSourceStructuralConstraintRelationIds"].as_array(),row["actualIndependentDonorComposedRelationWitnesses"].as_array())else{return false;};
 if nodes.len()!=edges.len()+1||edges.len()<2||donors.len()!=2||schema.is_empty()||row["actualOriginalPathDirectionAndRelationFamilyPreserved"]!=true||row["actualDifferentObservedIntermediateSourceRolesNotErased"]!=true||row["actualPathAnalogyNotIdenticalMechanismOrUnobservedRoleProof"]!=true||row["actualCurrentIndependentAttributedSourcePolarityCounterevidence"]!=false{return false;}
 let mut actual=vec![];let mut actual_direction=vec![];let mut current_roots=BTreeSet::<String>::new();
 for(i,e)in edges.iter().enumerate(){let(Some(id),Some(a),Some(b))=(e.as_str(),nodes[i].as_str(),nodes[i+1].as_str())else{return false;};let(Some(r),Some(x),Some(y))=(scene.relations.get(id),scene.occurrences.get(a),scene.occurrences.get(b))else{return false;};if !(r.from==a&&r.to==b||r.from==b&&r.to==a)||x.scope!=y.scope||r.source_facts.is_empty()||r.source_facts.iter().any(|r|!refs.contains(r)){return false;}current_roots.extend([x.source_root.clone(),y.source_root.clone()]);
  let connector=if r.relation==RelationKind::SourceConnection{source_native_topological_roles::original_connector_support(scene,r)}else{None};if r.relation==RelationKind::SourceConnection&&connector.is_none(){return false;}
  let f=if let Some((direct,rs,_))=&connector{if rs.iter().any(|r|!refs.contains(r)){return false;}if *direct{Family::DirectedConnection}else{Family::UndirectedConnection}}else{let Some(f)=family(scene,r)else{return false;};f};if matches!(f,Family::SampledSubdivision|Family::GuardedHorizontalOrder|Family::GuardedVerticalOrder){return false;}
  actual.push(StepType{family:f,direction:if f.symmetric(){0}else if r.from==a{1}else{-1}});
  actual_direction.push(connector.map(|(direct,_,witness)|json!({"actualOriginalGraphConnectorDirectionVerified":direct,"actualOriginalSourceConnectorRelationId":r.id,"actualOriginalSourceConnectorDirectionWitness":witness,"actualSourceDirectionNotPhysicalFlow":true})));
 }
 let (signature,current_lengths)=runs(&actual);if schema.len()!=signature.len(){return false;}
 let mut donor_lengths=vec![];let mut donor_roots=vec![];let mut pins=vec![];let mut anchor_groups=vec![];
 for d in donors{if d["roles"]!=row["actualOriginalCurrentComposedRolePath"]||d["links"]!=row["actualCurrentSourceStructuralConstraintRelationIds"]||d["negative"]!=row["actualConditionalNovelSourceRelationNegative"]{return false;}
  let Some(pin)=d["pin"].as_str().filter(|v|valid_pin(v))else{return false;};pins.push(pin);let Ok(roots)=serde_json::from_value::<BTreeSet<String>>(d["roots"].clone())else{return false;};if roots.is_empty()||!roots.is_disjoint(&current_roots){return false;}donor_roots.push(roots);
  let Some(t)=recorded_types(&d["current_step_witnesses"],nodes,edges,refs)else{return false;};if t!=actual||d["target_lengths"]!=json!(current_lengths)||d["signature"]!=json!(signature){return false;}
  let current=d["current_step_witnesses"].as_array().unwrap();for(i,receipt)in actual_direction.iter().enumerate(){if receipt.is_some()&&current[i]["actualOriginalSourceConnectorDirectionReceipt"]!=json!(receipt){return false;}}
  let(Some(dn),Some(de))=(d["donor_roles"].as_array(),d["donor_links"].as_array())else{return false;};if de.len()<2||dn.len()!=de.len()+1{return false;}let Some(t)=recorded_types(&d["donor_step_witnesses"],dn,de,refs)else{return false;};let(s,l)=runs(&t);if s!=signature||d["donor_lengths"]!=json!(l){return false;}donor_lengths.push(l);
  let Some(m)=d["endpoint_mapping_witnesses"].as_array().filter(|v|v.len()==2)else{return false;};if !mapping_pair(&m[0],&nodes[0],&dn[0],refs)||!mapping_pair(&m[1],nodes.last().unwrap(),dn.last().unwrap(),refs){return false;}
  let mut supported=BTreeSet::<String>::new();for a in d["anchor_witnesses"].as_array().into_iter().flatten(){let Some(id)=a["actualCurrentOriginalSemanticAnchorId"].as_str()else{continue;};let(Some(x),Some(y))=(a["actualCorrespondingCurrentAndDonorPathEdgeIds"][0].as_str(),a["actualCorrespondingCurrentAndDonorPathEdgeIds"][1].as_str())else{continue;};let(Some(i),Some(j))=(edges.iter().position(|v|v==x),de.iter().position(|v|v==y))else{continue;};let Some(h)=scene.hypotheses.iter().find(|h|h.id==id&&matches!(h.status,Status::Attributed|Status::Measured)&&h.counter_relations.is_empty()&&h.conditional_reference_relations.is_empty()&&h.model_source_evidence_relations.is_empty())else{continue;};
    if h.subjects.len()!=2||!h.subjects.iter().all(|x|nodes[i]==*x||nodes[i+1]==*x)||h.source_facts.is_empty()||h.source_facts.iter().any(|v|!refs.contains(v)){continue;}let Some(m)=a["actualIndependentlyCertifiedPathAnchorRoleMappings"].as_array().filter(|v|v.len()==2)else{continue;};if !mapping_pair(&m[0],&nodes[i],&dn[j],refs)||!mapping_pair(&m[1],&nodes[i+1],&dn[j+1],refs){continue;}supported.insert(id.into());
  }if supported.is_empty(){return false;}anchor_groups.push(supported);
 }
 if pins[0]==pins[1]||donors[0]["donor"]==donors[1]["donor"]||!donor_roots[0].is_disjoint(&donor_roots[1])||donor_lengths[0]==donor_lengths[1]{return false;}
 let Some(anchors)=row["actualCurrentSourceAnchoringSemanticHypothesisAlternatives"].as_array()else{return false;};if anchors.is_empty()||anchors.iter().any(|v|v.as_str().is_none_or(|x|!anchor_groups[0].contains(x)||!anchor_groups[1].contains(x))){return false;}
 for(i,r)in schema.iter().enumerate(){let u=donor_lengths[0][i];let v=donor_lengths[1][i];let n=current_lengths[i];if u==v&&n!=u||r["actualTypedPathRunOrdinal"]!=i||r["actualSourceRelationStepType"]!=json!(signature[i])||r["actualIndependentlyObservedDonorRunLengths"]!=json!([u,v])||r["actualVariableRunMultiplicityObserved"]!=json!(u!=v)||r["actualCurrentSourceRunLength"]!=n||r["actualCurrentRunLengthBeyondDonorObservations"]!=json!(n<u.min(v)||n>u.max(v)){return false;}}
 true
}

