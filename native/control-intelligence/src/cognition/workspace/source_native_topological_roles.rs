//! General structural role inference over the actual admitted source relation
//! network. Connection graphs and source-attributed propositions are kept
//! distinct. A proposition may have any number of participant roles; its
//! incidence vertex is an internal graph operand, never an observed object.
//! Counterfactual role removal is only a graph calculation, not physical
//! causation, identity, permission, or a proposed change to the source.
use super::*;
use crate::cognition::semantic::Atom;

const VERSION: &str = "asterion.control.native-original-source-topological-roles/1";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
struct Edge {
    source_relation_ids: BTreeSet<String>,
    original_hypothesis_id: Option<String>,
    ordered_source_roles: Vec<String>,
    directed: bool,
    original_direction_witness: Value,
    source_facts: Vec<SourceRef>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
struct Articulation {
    source_role: String,
    separated_original_role_group_count: usize,
    separated_original_role_group_sizes: Vec<usize>,
    representative_original_roles: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
struct Cycle {
    original_source_roles: Vec<String>,
    directed_original_relation_ids: BTreeSet<String>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
struct Component {
    id:String, source_root:String, source_scope:Scope, network_family:String,
    conditional_scene_world:Option<String>,
    original_source_roles:Vec<String>,
    original_source_edges:Vec<Edge>,
    articulation_roles:Vec<Articulation>,
    mutually_direction_reachable_role_groups:Vec<Cycle>,
    directed_source_structure:Value,
    source_facts:Vec<SourceRef>,
    complete_for_admitted_network:bool,
    original_source_relation_admission_incomplete:bool,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Topology {
    schema:&'static str, components:Vec<Component>, deferred_networks:usize,
    original_hyperedges_not_observed_objects:bool,
    structural_consequence_not_physical_causation:bool,
}
type Key=(String,Scope,String,Option<String>);
fn source_facts(mut r:Vec<SourceRef>)->Vec<SourceRef>{r.sort();r.dedup();r}
fn explicit_direction(r:&Relation)->bool {
    !r.source_relation.contains("undirected") &&
    (r.source_relation.contains("directed-source")||r.source_relation.contains("directed-connection")
        ||r.source_attributes.iter().any(|a|matches!(a["conditionalEffectiveSourceDirection"].as_str(),Some("first"|"second"))))
}
fn exact_vector_span(root:&str,pin:&str,digest:&str,w:&Value)->Option<SourceRef>{
 let span:[u64;2]=serde_json::from_value(w["actualOriginalByteSpan"].clone()).ok()?;
 let fragment=w["actualOriginalSourceFragmentSha256"].as_str().filter(|x|valid_pin(x))?;
 (span[0]<span[1]&&valid_pin(pin)&&valid_pin(digest)).then(||SourceRef::SelectedArtifactSpan{source_root:root.into(),source_artifact_sha256:pin.into(),source_byte_span_digest:fragment.into(),source_byte_span:span,source_selected_scope_digest:digest.into()})
}
/// Original serialized vector relations have different evidence from a
/// raster stroke observer. Verify exact source span, uniquely admitted
/// endpoints and retained authored-marker or independently measured shape
/// direction without pretending the SVG was rendered.
fn serialized_connector_direction(r:&Relation,first:&Occurrence,second:&Occurrence)->Option<(bool,Vec<SourceRef>,Value)>{
 let Scope::Artifact{root,pin,..}=&first.scope else{return None;};
 if first.scope!=second.scope||first.source_root!=*root||second.source_root!=*root||first.observation_kind!="exact-serialized-vector-region"||second.observation_kind!="exact-serialized-vector-region"{return None;}
 let prefix=format!("{root}:native-vector-region:");let a=first.source_node.strip_prefix(&prefix)?;let b=second.source_node.strip_prefix(&prefix)?;
 if a==b{return None;}
 for w in &r.source_attributes{
    if w["actualExactSelectedOriginalArtifactSha256"]!=*pin||w["actualOriginalConnectorUniqueEndpointPair"]!=true||w["conditionalLeadingAssignment"]!=true||w["actualSerializedSourceGeometryNotRenderedPixels"]!=true||w["actualOriginalConnectorPhysicalCausalRelationEstablished"]!=false{continue;}
    let Some(digest)=w["actualSelectedSourceScopeDigest"].as_str()else{continue;};
    let Some(shaft)=exact_vector_span(root,pin,digest,&w["actualSourceByteSpanWitness"])else{continue;};if !r.source_facts.contains(&shaft){continue;}
    let e=&w["actualOriginalEndpointAssignmentEvidence"];let (Some(x),Some(y))=(e["firstRegion"].as_str(),e["secondRegion"].as_str())else{continue;};
    if x==y||!((a==x&&b==y)||(a==y&&b==x))||!e["firstEndpointBoundaryDistance"].as_f64().is_some_and(|n|n.is_finite()&&n>=0.)||!e["secondEndpointBoundaryDistance"].as_f64().is_some_and(|n|n.is_finite()&&n>=0.)||!w["actualOriginalSerializedConnectorEndpoints"].as_array().is_some_and(|v|v.len()==2&&v.iter().all(|p|p.as_array().is_some_and(|p|p.len()==2&&p.iter().all(|n|n.as_f64().is_some_and(f64::is_finite))))){continue;}
    let Some(direction)=w["conditionalEffectiveSourceDirection"].as_str()else{continue;};let basis=w["actualOriginalConnectorDirectionBasis"].as_str().unwrap_or("");
    let authored=|v:&Value|v.as_str().is_some_and(|t|!t.trim().is_empty()&&t!="none");
    let marker=match(authored(&w["actualOriginalConnectorMarkerStartAttribute"]),authored(&w["actualOriginalConnectorMarkerEndAttribute"])){(true,true)=>"both",(true,false)=>"first",(false,true)=>"second",_=>"none"};
    let mut refs=vec![shaft.clone()];
    let directed=match direction{
        "first"|"second"|"both"=>{
            if r.source_relation!="source-conditional-directed-connection"||direction=="first"&&!(a==y&&b==x)||direction=="second"&&!(a==x&&b==y){continue;}
            if basis=="authored-marker-attribute-only-no-independent-terminal-shape"{let original_marker=match marker{"first"=>"start-source-marker-attribute","second"=>"end-source-marker-attribute","both"=>"both-source-marker-attributes",_=>"no-explicit-source-marker-attribute"};if marker!=direction||w["actualOriginalConnectorAuthoredMarkerDirection"]!=original_marker{continue;}}
            else if basis=="independent-measured-source-terminal-geometry"{
                let d=&w["actualDirectionEvidence"];let expected=match direction{"first"=>"toward-first-terminal-shape-evidence","second"=>"toward-second-terminal-shape-evidence",_=>"bidirectional-shape-evidence"};
                if d["schema"]!="asterion.control.independent-source-terminal-direction-geometry/1"||d["actualConditionalTerminalDirection"]!=expected||d["actualOriginalShaftWitness"]!=w["actualSourceByteSpanWitness"]||d["actualMeasuredSourceShaftEndpoints"]!=w["actualOriginalSerializedConnectorEndpoints"]||d["domainDirectionOrPhysicalFlowEstablished"]!=false||marker!="none"&&marker!=direction{continue;}
                let targets=if direction=="both"{vec![0u64,1]}else if direction=="first"{vec![0]}else{vec![1]};let mut qualified=true;
                for terminal in targets{
                    let Some(t)=d["actualCompetingTerminalGeometry"].as_array().into_iter().flatten().find(|t|t["terminal"].as_u64()==Some(terminal)&&t["conditionalUniqueMeasuredArrowheadAttachment"]==true&&t["actualCompetingOtherShaftAttachments"].as_array().is_some_and(Vec::is_empty))else{qualified=false;break;};
                    let Some(shape)=t["actualArrowheadAlternatives"].as_array().and_then(|a|a.first()).and_then(|a|a["actualArrowheadContourWitnesses"].as_array()).filter(|a|!a.is_empty())else{qualified=false;break;};
                    for shape in shape{let Some(p)=exact_vector_span(root,pin,digest,shape)else{qualified=false;break;};refs.push(p);}
                }if !qualified{continue;}
            }else{continue;}true
        },
        "unresolved" if r.source_relation=="source-conditional-undirected-connection"=>false,_=>continue
    };
    return Some((directed,source_facts(refs),json!({"actualOriginalSerializedConnectorSpanWitness":w["actualSourceByteSpanWitness"],"actualOriginalSourceDirectionAttributeDigest":fingerprint(&r.source_attributes),"actualOriginalSourceRelationId":r.id,"actualOriginalSerializedDirectionBasis":basis,"actualExactNativeSourceEndpointPairRevalidated":true,"actualOriginalDirectionConditionalNotPhysicalFlow":true})))
 }None
}
fn edge_from_relation(scene:&Scene,r:&Relation)->Option<(Key,Edge)>{
    if r.relation!=RelationKind::SourceConnection||r.from==r.to||r.source_facts.is_empty(){return None;}
    let a=scene.occurrences.get(&r.from)?;let b=scene.occurrences.get(&r.to)?;
    if a.scope!=b.scope||a.source_root!=b.source_root||a.source_facts.is_empty()||b.source_facts.is_empty(){return None;}
    let (direct,extra,witness)=if r.status==Status::Conditional{
        if let Some((direct,extra,witness))=serialized_connector_direction(r,a,b){(direct,extra,witness)}
        else{let direct=super::super::source_direct_pixel_projection::original_connector_direction(&json!(r),&json!(a),&json!(b))?;(direct,vec![],json!({"actualOriginalSourceRelationId":r.id,"actualOriginalSourceDirectionAttributeDigest":fingerprint(&r.source_attributes),"actualOriginalConnectorDirectionConditionalNotPhysicalFlow":true}))}
    }else if matches!(r.status,Status::Measured|Status::Attributed){(explicit_direction(r),vec![],json!({"actualOriginalSourceRelationId":r.id,"actualOriginalSourceDirectionAttributeDigest":fingerprint(&r.source_attributes),"actualOriginalConnectorDirectionConditionalNotPhysicalFlow":true}))}else{return None;};
    let facts=source_facts(r.source_facts.iter().chain(&a.source_facts).chain(&b.source_facts).chain(&extra).cloned().collect());
    Some(((a.source_root.clone(),a.scope.clone(),"original-depicted-connections".into(),None),Edge{
        source_relation_ids:BTreeSet::from([r.id.clone()]),original_hypothesis_id:None,
        ordered_source_roles:vec![r.from.clone(),r.to.clone()],directed:direct,original_direction_witness:witness,source_facts:facts,
    }))
}
/// Reuse the same exact raster/vector connector authority in the native
/// relational concept learner, without importing topology conclusions.
pub(super) fn original_connector_support(scene:&Scene,r:&Relation)->Option<(bool,Vec<SourceRef>,Value)>{let (_,edge)=edge_from_relation(scene,r)?;Some((edge.directed,edge.source_facts,edge.original_direction_witness))}
fn semantic_edge(scene:&Scene,h:&SemanticHypothesis)->Option<(String,Scope,Edge)>{
    if h.negative||h.status==Status::Derived||h.status==Status::Measured||h.prior_transfer_id.is_some()||h.subjects.len()<2||!h.counter_relations.is_empty()||h.source_facts.is_empty(){return None;}
    let first=scene.occurrences.get(&h.subjects[0])?;
    if h.subjects.iter().collect::<BTreeSet<_>>().len()!=h.subjects.len(){return None;}
    let mut facts=h.source_facts.clone();for id in &h.subjects{let o=scene.occurrences.get(id)?;
        if o.scope!=first.scope||o.source_root!=first.source_root||o.source_facts.is_empty(){return None;}facts.extend(o.source_facts.clone());}
    let mut relation_ids=BTreeSet::new();
    for rid in h.support_relations.iter().chain(&h.conditional_reference_relations).chain(&h.model_source_evidence_relations){
        let Some(r)=scene.relations.get(rid)else{return None;};if r.source_facts.is_empty(){return None;}relation_ids.insert(rid.clone());facts.extend(r.source_facts.clone());
    }
    // A native model-supported proposition must have its exact, selected
    // original-source witness. No anonymous inference is treated as an edge.
    if h.status==Status::Conditional&&relation_ids.is_empty(){return None;}
    Some((first.source_root.clone(),first.scope.clone(),Edge{
        source_relation_ids:relation_ids,original_hypothesis_id:Some(h.id.clone()),
        ordered_source_roles:h.subjects.clone(),directed:false,original_direction_witness:Value::Null,source_facts:source_facts(facts),
    }))
}
fn selected_worlds(joint:&Value)->BTreeMap<String,BTreeSet<String>> {
    let mut out=BTreeMap::<String,BTreeSet<String>>::new();
    for w in joint["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){
        let Some(id)=w["conditionalSceneInterpretationId"].as_str()else{continue;};
        let selected=w["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().filter(|v|v["conditionalSourceAssociationSelected"]==true).chain(w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|v|v["conditionalSharedSourceRecurrenceSelected"]==true)).filter_map(|v|v["actualSourceRelationId"].as_str()).collect::<BTreeSet<_>>();
        for row in w["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){
            if let Some(hid)=row["conditionalChosenSemanticHypothesisId"].as_str(){
                out.entry(hid.to_owned()).or_default().insert(id.to_owned());
            }
        }
        // Keep the entire world-specific dependency set separate from actual
        // semantic alternatives. Eligibility below rechecks all required ids.
        out.insert(format!("world-dependencies:{id}"),selected.into_iter().map(str::to_owned).collect());
    }out
}
#[derive(Clone,Copy)]struct Link{other:usize,edge:usize}
struct Graph {
    role_ids:Vec<String>, adjacency:Vec<Vec<Link>>, all_links:Vec<(usize,usize,usize)>,
    directed:Vec<Vec<(usize,usize)>>, reverse:Vec<Vec<(usize,usize)>>,
}
impl Graph {
    fn new(edges:&[Edge])->Self{
        let role_ids=edges.iter().flat_map(|e|e.ordered_source_roles.iter().cloned()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let by_id=role_ids.iter().enumerate().map(|(i,id)|(id.as_str(),i)).collect::<BTreeMap<_,_>>();
        let mut adjacency=vec![Vec::<Link>::new();role_ids.len()];let mut all_links=Vec::new();let mut directed=vec![Vec::new();role_ids.len()];let mut reverse=directed.clone();
        let mut link=|a:usize,b:usize,e:usize,adj:&mut Vec<Vec<Link>>|{let i=all_links.len();all_links.push((a,b,e));adj[a].push(Link{other:b,edge:i});adj[b].push(Link{other:a,edge:i});};
        for (i,e) in edges.iter().enumerate(){let ids=e.ordered_source_roles.iter().map(|id|by_id[id.as_str()]).collect::<Vec<_>>();
            if ids.len()==2{link(ids[0],ids[1],i,&mut adjacency);if e.directed{directed[ids[0]].push((ids[1],i));reverse[ids[1]].push((ids[0],i));}}
            else{let incidence=adjacency.len();adjacency.push(Vec::new());for &id in &ids{link(id,incidence,i,&mut adjacency);}}
        }Self{role_ids,adjacency,all_links,directed,reverse}
    }
}
#[derive(Clone,Debug)]
struct DfsComponent{roles:Vec<usize>,edge_ids:BTreeSet<usize>,cuts:Vec<(usize,Vec<(usize,usize)>)>}
/// Iterative Tarjan low-link search, O(vertices+incidence links). Every
/// separating branch is evidenced by its own DFS subtree's original roles.
fn undirected(g:&Graph,c:&AtomicBool)->Result<Vec<DfsComponent>,String>{
    let n=g.adjacency.len();let roles=g.role_ids.len();
    let mut discovery=vec![usize::MAX;n];let mut low=discovery.clone();let mut parent=discovery.clone();let mut parent_link=discovery.clone();
    let mut size=vec![0usize;n];let mut representative=vec![usize::MAX;n];
    let mut branches=vec![Vec::<(usize,usize)>::new();n];let mut clock=0;let mut out=Vec::new();
    for root in 0..roles{
        stop(c)?;if discovery[root]!=usize::MAX{continue;}
        discovery[root]=clock;low[root]=clock;clock+=1;size[root]=1;representative[root]=root;
        let mut nodes=vec![root];let mut edge_ids=BTreeSet::new();let mut stack=vec![(root,0usize)];
        while let Some((v,index))=stack.last_mut(){
            stop(c)?;let v0=*v;if *index<g.adjacency[v0].len(){let l=g.adjacency[v0][*index];*index+=1;edge_ids.insert(g.all_links[l.edge].2);
                if l.edge==parent_link[v0]{continue;}
                let w=l.other;if discovery[w]==usize::MAX{parent[w]=v0;parent_link[w]=l.edge;discovery[w]=clock;low[w]=clock;clock+=1;size[w]=usize::from(w<roles);if w<roles{representative[w]=w;nodes.push(w);}stack.push((w,0));}
                else{low[v0]=low[v0].min(discovery[w]);}
            }else{
                stack.pop();let p=parent[v0];if p!=usize::MAX{
                    size[p]+=size[v0];if representative[p]==usize::MAX{representative[p]=representative[v0];}
                    low[p]=low[p].min(low[v0]);
                    if low[v0]>=discovery[p]&&size[v0]>0{branches[p].push((size[v0],representative[v0]));}
                }
            }
        }
        let total=nodes.len();let mut cuts=Vec::new();
        for &v in &nodes{let mut b=std::mem::take(&mut branches[v]);let separated=b.iter().map(|x|x.0).sum::<usize>();
            let remainder=total.saturating_sub(separated+1);if remainder>0&&v!=root{b.push((remainder,root));}
            if b.len()>1{b.sort_by_key(|x|(std::cmp::Reverse(x.0),x.1));cuts.push((v,b));}
        }
        nodes.sort_unstable();out.push(DfsComponent{roles:nodes,edge_ids,cuts});
    }Ok(out)
}
/// Original direction-only strongly connected components. Unknown edges are
/// never converted into asserted direction. A nontrivial SCC implies an
/// actual represented directed cycle, not a physical feedback mechanism.
fn cycles(g:&Graph,c:&AtomicBool)->Result<Vec<(Vec<usize>,BTreeSet<usize>)>,String>{
    let n=g.role_ids.len();let mut seen=vec![false;n];let mut finish=Vec::new();
    for i in 0..n{stop(c)?;if seen[i]||g.directed[i].is_empty(){continue;}seen[i]=true;let mut stack=vec![(i,0usize)];
        while let Some((v,j))=stack.last_mut(){stop(c)?;if *j<g.directed[*v].len(){let w=g.directed[*v][*j].0;*j+=1;if !seen[w]{seen[w]=true;stack.push((w,0));}}else{finish.push(*v);stack.pop();}}
    }
    let mut seen=vec![false;n];let mut result=Vec::new();
    for &i in finish.iter().rev(){stop(c)?;if seen[i]{continue;}seen[i]=true;let mut nodes=Vec::new();let mut q=vec![i];while let Some(v)=q.pop(){stop(c)?;nodes.push(v);for &(w,_) in &g.reverse[v]{if !seen[w]{seen[w]=true;q.push(w);}}}
        if nodes.len()<2{continue;}nodes.sort_unstable();let inside=nodes.iter().copied().collect::<BTreeSet<_>>();let edges=nodes.iter().flat_map(|v|g.directed[*v].iter()).filter(|(w,_)|inside.contains(w)).map(|(_,i)|*i).collect::<BTreeSet<_>>();if !edges.is_empty(){result.push((nodes,edges));}
    }Ok(result)
}
/// Describe the strongly connected role groups and the independent
/// structural entry/exit candidates of the known directed projection.
/// Unknown-direction connectors remain separate potential paths.
fn directed_structure(roles:&[String],edges:&[Edge],cycles:&[Cycle])->Value{
 let mut groups=cycles.iter().map(|c|c.original_source_roles.iter().cloned().collect::<BTreeSet<_>>()).collect::<Vec<_>>();let mut assigned=groups.iter().flatten().cloned().collect::<BTreeSet<_>>();
 for id in roles{if assigned.insert(id.clone()){groups.push(BTreeSet::from([id.clone()]));}}
 let mut membership=BTreeMap::<String,usize>::new();for(i,g)in groups.iter().enumerate(){for id in g{membership.insert(id.clone(),i);}}
 let mut incoming=vec![BTreeSet::<usize>::new();groups.len()];let mut outgoing=incoming.clone();let mut supported=BTreeSet::<usize>::new();let mut ambiguous=vec![];let mut directed=0usize;
 for e in edges{if e.ordered_source_roles.len()!=2{continue;}let a=&e.ordered_source_roles[0];let b=&e.ordered_source_roles[1];let(Some(x),Some(y))=(membership.get(a).copied(),membership.get(b).copied())else{continue;};
    if !e.directed{ambiguous.push(json!({"actualOriginalSourceConnectionRelationIds":e.source_relation_ids,"actualDirectionUnresolvedSourceRolePair":[a,b]}));continue;}
    supported.extend([x,y]);directed+=1;if x!=y{outgoing[x].insert(y);incoming[y].insert(x);}
 }
 let entry=supported.iter().filter(|i|incoming[**i].is_empty()&&!outgoing[**i].is_empty()).map(|i|groups[*i].clone()).collect::<Vec<_>>();
 let exit=supported.iter().filter(|i|outgoing[**i].is_empty()&&!incoming[**i].is_empty()).map(|i|groups[*i].clone()).collect::<Vec<_>>();
 let closed=supported.iter().filter(|i|incoming[**i].is_empty()&&outgoing[**i].is_empty()).map(|i|groups[*i].clone()).collect::<Vec<_>>();
 json!({"schema":"asterion.control.native-original-directed-source-network/1","actualOriginalStronglyConnectedSourceRoleGroups":groups,"actualKnownDirectedSourceConnectorCount":directed,
    "actualStructuralEntrySourceRoleGroupCandidates":entry,"actualStructuralExitSourceRoleGroupCandidates":exit,"actualDirectionallyClosedSourceGroupCandidates":closed,"actualDirectionUnresolvedOriginalConnectorEdges":ambiguous,
    "actualStructuralEntryExitCandidatesNotEstablishedFunctionalInputsOrOutputs":true,"actualOriginalDirectionNotPhysicalCausalFlow":true})
}
pub(super) fn analyze(scene:&Scene,joint:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Topology,String>{
    let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
    let mut graphs=BTreeMap::<Key,Vec<Edge>>::new();let mut unresolved_connections=BTreeMap::<(String,Scope),usize>::new();let mut original=BTreeMap::<(String,Scope),Vec<Edge>>::new();let mut deferred=0usize;let mut consumed=0u64;let mut admission_complete=true;
    for r in scene.relations.values(){stop(c)?;if r.relation!=RelationKind::SourceConnection{continue;}
        // Connector-to-terminal incidence is evidence for a role-to-role
        // edge, not an additional unresolved traversal in that network.
        if matches!(r.source_relation.as_str(),"source-conditional-first-connector-terminal"|"source-conditional-second-connector-terminal"){continue;}if work==0{admission_complete=false;break;}work-=1;
        if let Some((key,e))=edge_from_relation(scene,r){let charge=crate::cognition::engineering::resident_bytes(&json!(e))?.saturating_mul(2);if consumed.saturating_add(charge)>memory/2 {admission_complete=false;break;}consumed+=charge;graphs.entry(key).or_default().push(e);}else if let Some(o)=scene.occurrences.get(&r.from){*unresolved_connections.entry((o.source_root.clone(),o.scope.clone())).or_default()+=1;}
    }
    if !admission_complete{deferred=deferred.saturating_add(graphs.len().max(1));graphs.clear();consumed=0;}
    // An exhausted proposition graph must not erase a separately complete
    // original connection graph. Keep graph-family completeness separate.
    admission_complete=true;
    let worlds=selected_worlds(joint);
    for h in &scene.hypotheses{stop(c)?;if work==0{admission_complete=false;break;}work-=1;let Some((root,scope,e))=semantic_edge(scene,h)else{continue;};
        if h.status==Status::Attributed&&h.conditional_reference_relations.is_empty()&&h.model_source_evidence_relations.is_empty(){let charge=crate::cognition::engineering::resident_bytes(&json!(e))?.saturating_mul(2);if consumed.saturating_add(charge)>memory/2{admission_complete=false;break;}consumed+=charge;original.entry((root,scope)).or_default().push(e);}
        else if matches!(h.status,Status::Conditional|Status::Attributed){for world in worlds.get(&h.id).into_iter().flatten(){let required=worlds.get(&format!("world-dependencies:{world}"));
            if h.conditional_reference_relations.iter().chain(&h.model_source_evidence_relations).any(|id|required.is_none_or(|r|!r.contains(id))){continue;}
            let charge=crate::cognition::engineering::resident_bytes(&json!(e))?.saturating_mul(2);if consumed.saturating_add(charge)>memory/2{admission_complete=false;break;}consumed+=charge;graphs.entry((root.clone(),scope.clone(),"conditional-source-proposition-incidence".into(),Some(world.clone()))).or_default().push(e.clone());
        }}
    }
    if admission_complete{
        // Add original source-attributed edges to each independent selected
        // interpretation, never union competing worlds into one network.
        for (key,edges) in &mut graphs{if key.3.is_none(){continue;}if let Some(base)=original.get(&(key.0.clone(),key.1.clone())){let charge=base.iter().map(|e|crate::cognition::engineering::resident_bytes(&json!(e)).unwrap_or(u64::MAX).saturating_mul(2)).fold(0u64,u64::saturating_add);
            if consumed.saturating_add(charge)>memory/2{admission_complete=false;break;}consumed+=charge;edges.extend(base.iter().cloned());}}
    }
    if admission_complete{for ((root,scope),edges) in original{graphs.insert((root,scope,"original-source-attributed-proposition-incidence".into(),None),edges);}}
    else{let unavailable=graphs.keys().filter(|key|key.3.is_some()).count().saturating_add(original.len());deferred=deferred.saturating_add(unavailable.max(1));graphs.retain(|key,_|key.3.is_none());}
    let q=terms0(objective);let mut graphs=graphs.into_iter().collect::<Vec<_>>();
    graphs.sort_by_key(|(_,edges)|std::cmp::Reverse((edges.iter().flat_map(|e|&e.ordered_source_roles).filter_map(|id|scene.occurrences.get(id)).flat_map(|o|o.source_cues.iter()).map(|r|terms0(&r.text).intersection(&q).count()).sum::<usize>(),edges.len())));
    let mut components=Vec::new();let mut bytes=0u64;
    for ((root,scope,family,conditional_world),edges) in graphs{
        stop(c)?;let endpoints=edges.iter().map(|e|e.ordered_source_roles.len() as u64).sum::<u64>();let cost=endpoints.saturating_mul(8).saturating_add(edges.len() as u64);
        if cost>work||endpoints.saturating_mul(420)>memory/3{deferred+=1;continue;}work-=cost;
        let g=Graph::new(&edges);let regions=undirected(&g,c)?;let directed_cycles=cycles(&g,c)?;
        for region in regions{stop(c)?;if region.roles.len()<2{continue;}let originals=region.edge_ids.iter().map(|i|edges[*i].clone()).collect::<Vec<_>>();
            let role_ids=region.roles.iter().map(|i|g.role_ids[*i].clone()).collect::<Vec<_>>();
            let art=region.cuts.into_iter().map(|(v,branches)|Articulation{source_role:g.role_ids[v].clone(),separated_original_role_group_count:branches.len(),
                separated_original_role_group_sizes:branches.iter().map(|x|x.0).collect(),representative_original_roles:branches.iter().map(|x|g.role_ids[x.1].clone()).collect()}).collect::<Vec<_>>();
            let loops=directed_cycles.iter().filter(|(nodes,_)|nodes.iter().all(|i|region.roles.binary_search(i).is_ok())).map(|(nodes,ids)|Cycle{original_source_roles:nodes.iter().map(|i|g.role_ids[*i].clone()).collect(),directed_original_relation_ids:ids.iter().flat_map(|i|edges[*i].source_relation_ids.iter().cloned()).collect()}).collect::<Vec<_>>();
            let facts=source_facts(originals.iter().flat_map(|e|e.source_facts.iter().cloned()).collect());if facts.is_empty(){continue;}
            let id=fingerprint(&(&root,&scope,&family,&conditional_world,&role_ids,&originals));
            let directed=if family=="original-depicted-connections"{directed_structure(&role_ids,&originals,&loops)}else{Value::Null};
            let unresolved_original=unresolved_connections.get(&(root.clone(),scope.clone())).copied().unwrap_or(0)>0||scene.occurrences.values().any(|o|o.source_root==root&&o.scope==scope&&o.observation_kind=="exact-serialized-vector-connector-geometry"&&o.source_attributes.iter().any(|w|w["actualOriginalConnectorUniqueEndpointPair"]==false));
            let row=Component{id,source_root:root.clone(),source_scope:scope.clone(),network_family:family.clone(),conditional_scene_world:conditional_world.clone(),original_source_roles:role_ids,original_source_edges:originals,articulation_roles:art,mutually_direction_reachable_role_groups:loops,directed_source_structure:directed,source_facts:facts,complete_for_admitted_network:true,original_source_relation_admission_incomplete:scene.deferred_relation_count>0||unresolved_original};
            let charge=crate::cognition::engineering::resident_bytes(&json!(row))?.saturating_mul(2);if bytes.saturating_add(charge)>memory/2{deferred+=1;continue;}bytes+=charge;components.push(row);
        }
    }
    Ok(Topology{schema:VERSION,components,deferred_networks:deferred,original_hyperedges_not_observed_objects:true,structural_consequence_not_physical_causation:true})
}
pub(super) fn premises(scene:&Scene,scope:&Scope,world:&Value,vocabulary:&BTreeSet<String>)->Vec<(Atom,Vec<SourceRef>,Value)>{
    let Some(top)=scene.topology.as_ref()else{return vec![];};let current=world["conditionalSceneInterpretationId"].as_str();let mut rows=Vec::new();
    for comp in top.components.iter().filter(|v|&v.source_scope==scope&&v.complete_for_admitted_network&&v.conditional_scene_world.as_deref().is_none_or(|w|Some(w)==current)){
        if vocabulary.contains("source_network_articulation_role"){for r in &comp.articulation_roles{rows.push((Atom{predicate:"source_network_articulation_role".into(),arguments:vec![json!(r.source_role),json!(comp.network_family),json!(r.separated_original_role_group_count),json!(r.representative_original_roles)],negative:false},comp.source_facts.clone(),json!({"actualOriginalSourceTopologicalComponentId":comp.id,"actualSourceNetworkCalculation":r,"actualOriginalSourceNetworkEdges":comp.original_source_edges,"sourceNetworkRemovalNotPhysicalActionOrCausation":true,"incompleteOriginalRelationAdmission":comp.original_source_relation_admission_incomplete})));}}
        if vocabulary.contains("source_network_mutually_reachable_directed_roles"){for cycle in &comp.mutually_direction_reachable_role_groups{rows.push((Atom{predicate:"source_network_mutually_reachable_directed_roles".into(),arguments:vec![json!(cycle.original_source_roles)],negative:false},comp.source_facts.clone(),json!({"actualOriginalSourceTopologicalComponentId":comp.id,"actualSourceNetworkDirectedCycle":cycle,"actualOriginalSourceNetworkEdges":comp.original_source_edges,"sourceCycleNotPhysicalFeedback":true})));}}
        if vocabulary.contains("source_network_connected_roles"){rows.push((Atom{predicate:"source_network_connected_roles".into(),arguments:vec![json!(comp.network_family),json!(comp.original_source_roles)],negative:false},comp.source_facts.clone(),json!({"actualOriginalSourceTopologicalComponentId":comp.id,"actualOriginalSourceNetworkEdges":comp.original_source_edges,"sourceConnectivityNotPhysicalCausation":true})));} 
    }rows
}
