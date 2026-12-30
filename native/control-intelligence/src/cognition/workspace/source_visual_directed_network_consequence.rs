//! Exact source-directed network analysis in the ordinary current native
//! explanation path. A missing depicted route is not an observed physical
//! failure. Unknown-direction connectors are possible paths only.
use super::*;
use std::collections::VecDeque;

const VERSION:&str="asterion.control.original-source-directed-network-consequence/1";
fn digest(v:&Value)->String{asterion_store::persistence::hash(&serde_json::to_vec(v).unwrap_or_default())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
struct Authority<'a>{facts:BTreeMap<(&'a str,&'a str),&'a Fact>,docs:Vec<(&'a str,&'a str,String,&'a str)>,checked:BTreeMap<String,bool>}
impl<'a> Authority<'a>{
 fn new(s:&'a Interaction)->Result<Self,String>{
    let mut facts=BTreeMap::new();for(root,rows)in s.evidence.original_visual_facts(){for f in rows{if !f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root{facts.insert((root,f.id.as_str()),f);}}}
    Ok(Self{facts,docs:s.evidence.selected_document_witnesses()?,checked:BTreeMap::new()})
 }
 fn valid(&mut self,refs:&Value)->bool{
    let Some(rows)=refs.as_array().filter(|v|!v.is_empty())else{return false;};
    rows.iter().all(|r|{
        let key=digest(r);if let Some(v)=self.checked.get(&key){return *v;}
        let accepted=if let Some(root)=r["sourceRoot"].as_str(){
            if let(Some(id),Some(d))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){
                self.facts.get(&(root,id)).is_some_and(|f|asterion_store::persistence::hash(&serde_json::to_vec(f).unwrap_or_default())==d)
            }else if let(Some(pin),Some(scope),Some(a),Some(b),Some(d))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpanDigest"].as_str()){
                a<b&&self.docs.iter().any(|(x,p,k,t)|*x==root&&*p==pin&&k==scope&&t.get(a..b).is_some_and(|text|asterion_store::persistence::hash(text.as_bytes())==d))
            }else{false}
        }else{false};self.checked.insert(key,accepted);accepted
    })
 }
}

#[derive(Clone)]
struct Arc{from:String,to:String,relation:String,directed:bool}
struct Network{component:String,root:String,scope:Value,roles:BTreeSet<String>,known:BTreeMap<String,Vec<Arc>>,possible:BTreeMap<String,Vec<Arc>>,edges:Vec<Value>,entries:Vec<BTreeSet<String>>,exits:BTreeSet<String>,closed:Vec<BTreeSet<String>>,complete:bool}

fn groups(v:&Value,roles:&BTreeSet<String>)->Option<Vec<BTreeSet<String>>>{
 let mut out=vec![];for row in v.as_array()?.iter(){let ids=strings(row);if ids.is_empty()||!ids.is_subset(roles){return None;}out.push(ids);}Some(out)
}
fn network(scene:&Value,row:&Value,authority:&mut Authority<'_>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Network>,String>{
 let d=&row["directedSourceStructure"];if row["networkFamily"]!="original-depicted-connections"||d["schema"]!="asterion.control.native-original-directed-source-network/1"||!d["actualKnownDirectedSourceConnectorCount"].as_u64().is_some_and(|n|n>0){return Ok(None);}
 let (Some(component),Some(root))=(row["id"].as_str(),row["sourceRoot"].as_str())else{return Ok(None);};let scope=&row["sourceScope"];
 let roles=strings(&row["originalSourceRoles"]);if roles.len()<2||!row["completeForAdmittedNetwork"].as_bool().unwrap_or(false){return Ok(None);}
 for id in &roles{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original directed source network".into());}if !charge(work,1){return Ok(None);}
    let o=&scene["occurrences"][id];if !checked(o)||o["sourceRoot"]!=root||o["scope"]!=*scope||!authority.valid(&o["sourceFacts"]){return Ok(None);}
 }
 let(Some(entries),Some(exits),Some(closed))=(groups(&d["actualStructuralEntrySourceRoleGroupCandidates"],&roles),groups(&d["actualStructuralExitSourceRoleGroupCandidates"],&roles),groups(&d["actualDirectionallyClosedSourceGroupCandidates"],&roles))else{return Ok(None);};
 let mut known=BTreeMap::<String,Vec<Arc>>::new();let mut possible=BTreeMap::<String,Vec<Arc>>::new();let mut edges=vec![];let mut resident=0u64;let mut directed=0usize;let mut complete=!row["originalSourceRelationAdmissionIncomplete"].as_bool().unwrap_or(true);
 for e in row["originalSourceEdges"].as_array().into_iter().flatten(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source directed connector verification".into());}if !charge(work,1){return Ok(None);}
    let Some((a,b))=e["orderedSourceRoles"][0].as_str().zip(e["orderedSourceRoles"][1].as_str())else{complete=false;continue;};if a==b||!roles.contains(a)||!roles.contains(b)||!e["orderedSourceRoles"].as_array().is_some_and(|a|a.len()==2)||!authority.valid(&e["sourceFacts"]){complete=false;continue;}
    let ids=strings(&e["sourceRelationIds"]);if ids.len()!=1{complete=false;continue;}let id=ids.first().unwrap();let rel=&scene["relations"][id];let w=&e["originalDirectionWitness"];
    if rel["id"]!=*id||rel["from"]!=a||rel["to"]!=b||rel["relation"]!="sourceConnection"||!matches!(rel["status"].as_str(),Some("conditional"|"measured"|"attributed"))||w["actualOriginalSourceRelationId"]!=*id||w["actualOriginalSourceDirectionAttributeDigest"]!=digest(&rel["sourceAttributes"])||!authority.valid(&rel["sourceFacts"]){complete=false;continue;}
    let dir=e["directed"].as_bool().unwrap_or(false);
    let proof=json!({"actualOriginalSourceRelationId":id,"actualSourceOccurrenceIds":[a,b],"actualOriginalDirectedConnectorEvidence":e,"actualOriginalSourceRelation":{"id":id,"from":a,"to":b,"sourceRelation":rel["sourceRelation"],"status":rel["status"],"sourceFacts":rel["sourceFacts"]},"actualExactOriginalSourceRelationDigest":digest(rel),"actualKnownDirectionInOriginalRepresentation":dir,"physicalDependencyOrFlowEstablished":false});
    let size=crate::cognition::engineering::resident_bytes(&proof)?.saturating_mul(2);if resident.saturating_add(size)>memory{complete=false;continue;}resident+=size;edges.push(proof);
    let arc=Arc{from:a.into(),to:b.into(),relation:id.clone(),directed:dir};possible.entry(a.into()).or_default().push(arc.clone());
    if dir{directed+=1;known.entry(a.into()).or_default().push(arc);}else{possible.entry(b.into()).or_default().push(Arc{from:b.into(),to:a.into(),relation:id.clone(),directed:false});}
 }
 if directed==0{return Ok(None);}
 complete&=d["actualKnownDirectedSourceConnectorCount"].as_u64()==Some(directed as u64)&&row["originalSourceEdges"].as_array().is_some_and(|a|a.len()==edges.len());
 Ok(Some(Network{component:component.into(),root:root.into(),scope:scope.clone(),roles,known,possible,edges,entries,exits:exits.into_iter().flatten().collect(),closed,complete}))
}
#[derive(Clone,Default)]
struct Omission{roles:BTreeSet<String>,relations:BTreeSet<String>,source_bindings:BTreeMap<String,String>,witnesses:Vec<Value>,native_scenario:bool}
struct Reach{seen:BTreeSet<String>,parents:BTreeMap<String,Arc>,complete:bool}
fn reach(graph:&BTreeMap<String,Vec<Arc>>,start:&BTreeSet<String>,removed:&Omission,work:&mut u64,c:&AtomicBool)->Result<Reach,String>{
 let mut seen=start.difference(&removed.roles).cloned().collect::<BTreeSet<_>>();let mut queue=seen.iter().cloned().collect::<VecDeque<_>>();let mut parents=BTreeMap::new();let mut complete=true;
 'search:while let Some(at)=queue.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: directed original source reachability".into());}if !charge(work,1){complete=false;break;}
    for arc in graph.get(&at).into_iter().flatten(){if !charge(work,1){complete=false;break 'search;}if removed.roles.contains(&arc.to)||removed.relations.contains(&arc.relation){continue;}if seen.insert(arc.to.clone()){parents.insert(arc.to.clone(),arc.clone());queue.push_back(arc.to.clone());}}
 }
 Ok(Reach{seen,parents,complete})
}
fn path(reach:&Reach,target:&str)->Vec<Value>{
 if !reach.seen.contains(target){return vec![];}let mut at=target;let mut out=vec![];
 while let Some(arc)=reach.parents.get(at){out.push(json!({"actualOriginalSourceRelationId":arc.relation,"actualSourceOccurrenceIds":[arc.from,arc.to],"actualTraversedOriginalKnownDirectedArrow":arc.directed,"actualPossibleUnknownDirectionConnectorTraversal":!arc.directed}));at=&arc.from;}
 out.reverse();out
}
/// Compute immediate dominators over arbitrary directed cycles and
/// parallel routes with a synthetic start vertex that is never represented
/// as an original source observation. The reverse-postorder fixed point
/// establishes which admitted route targets require each role without
/// rerunning a graph search for every candidate omission.
struct Dominators{roles:Vec<String>,parent:Vec<Option<usize>>,root:usize,complete:bool}
fn dominators(n:&Network,graph:&BTreeMap<String,Vec<Arc>>,start:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<Dominators,String>{
 let roles=n.roles.iter().cloned().collect::<Vec<_>>();let index=roles.iter().enumerate().map(|(i,id)|(id.as_str(),i)).collect::<BTreeMap<_,_>>();let root=roles.len();let mut successors=vec![Vec::<usize>::new();root+1];let mut predecessors=successors.clone();
 for (from,edges) in graph{let Some(&a)=index.get(from.as_str())else{continue;};for arc in edges{if !charge(work,1){return Ok(Dominators{roles,parent:vec![],root,complete:false});}let Some(&b)=index.get(arc.to.as_str())else{continue;};successors[a].push(b);predecessors[b].push(a);}}
 for id in start{if let Some(&v)=index.get(id.as_str()){successors[root].push(v);predecessors[v].push(root);}}
 let mut seen=vec![false;root+1];seen[root]=true;let mut post=vec![];let mut stack=vec![(root,0usize)];
 while let Some((v,i))=stack.last_mut(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source directed dominators".into());}if !charge(work,1){return Ok(Dominators{roles,parent:vec![],root,complete:false});}
    if *i<successors[*v].len(){let w=successors[*v][*i];*i+=1;if !seen[w]{seen[w]=true;stack.push((w,0));}}else{post.push(*v);stack.pop();}
 }
 post.reverse();let mut order=vec![usize::MAX;root+1];for(i,v)in post.iter().enumerate(){order[*v]=i;}
 let mut parent=vec![None;root+1];parent[root]=Some(root);let mut complete=true;
 'iterations:loop{
    let mut changed=false;for &v in post.iter().skip(1){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source dominator fixed point".into());}if !charge(work,1){complete=false;break 'iterations;}
        let mut incoming=predecessors[v].iter().copied().filter(|x|parent[*x].is_some());
        let Some(mut p)=incoming.next()else{continue;};
        for mut q in incoming{
            while p!=q{
                if !charge(work,1){complete=false;break 'iterations;}
                if order[p]>order[q]{p=parent[p].unwrap();}else{q=parent[q].unwrap();}
            }
        }
        if parent[v]!=Some(p){parent[v]=Some(p);changed=true;}
    }if !changed{break;}
 }
 Ok(Dominators{roles,parent,root,complete})
}
fn dominates(d:&Dominators,targets:&BTreeSet<String>,eligible:&BTreeSet<String>,work:&mut u64)->(BTreeMap<String,BTreeSet<String>>,bool){
 let mut out=BTreeMap::<String,BTreeSet<String>>::new();if !d.complete{return(out,false);}let positions=d.roles.iter().enumerate().map(|(i,id)|(id.as_str(),i)).collect::<BTreeMap<_,_>>();
 for t in targets.intersection(eligible){let Some(&i)=positions.get(t.as_str())else{continue;};let Some(mut p)=d.parent.get(i).copied().flatten()else{continue;};while p!=d.root{if !charge(work,1){return(out,false);}out.entry(d.roles[p].clone()).or_default().insert(t.clone());let Some(next)=d.parent.get(p).copied().flatten()else{return(out,false);};if next==p{return(out,false);}p=next;}}
 (out,true)
}
fn dom_tree(d:&Dominators)->Vec<Value>{
 if !d.complete{return vec![];}d.roles.iter().enumerate().filter_map(|(i,id)|{let p=d.parent.get(i).copied().flatten()?;Some(json!({"actualOriginalSourceOccurrenceId":id,"actualImmediateOriginalSourceDominator":if p==d.root{Value::Null}else{json!(d.roles[p])},"actualSyntheticRouteOriginOnly":p==d.root}))}).collect()
}
fn dominance(n:&Network,scene:&Value,start:&Start,baseline:&Reach,targets:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<(Value,String),String>{
 let known=dominators(n,&n.known,&start.roles,work,c)?;let possible=dominators(n,&n.possible,&start.roles,work,c)?;let (definite,k)=dominates(&possible,targets,&baseline.seen,work);let (direct,o)=dominates(&known,targets,&baseline.seen,work);
 let complete=n.complete&&baseline.complete&&k&&o&&known.complete&&possible.complete;
 let mut rows=vec![];let mut names=vec![];
 for id in &n.roles{
    let robust=definite.get(id).cloned().unwrap_or_default();let only=direct.get(id).cloned().unwrap_or_default();let uncertain=only.difference(&robust).cloned().collect::<BTreeSet<_>>();
    if complete&&!robust.is_empty(){names.push(format!("{} is required for every admitted possible route to {}",display(scene,id),target_summary(scene,&robust)));}
    rows.push(json!({"actualOriginalSourceOccurrenceId":id,"actualAllPossibleRouteDominatedKnownBaselineTargets":robust,"actualAllKnownDirectedRouteDominatedTargets":only,"actualAdditionalTargetsWhosePossibleAlternateDirectionRoutesRemainUncertain":uncertain,"actualCompleteDirectedSourceDominatorSupportWithinGrant":complete}));
 }
 let text=if !complete{"The full source network role dominance calculation remains unresolved; no exhaustive functional importance ranking follows.".into()}else if names.is_empty(){"No intermediary is proven necessary for all admitted possible routes to a known represented target from these structural entry candidates.".into()}else{format!("Directed structural route bottlenecks (not degree rankings): {}.",names.join("; "))};
 Ok((json!({"actualStructuralRouteOriginCandidateOccurrences":start.roles,"actualKnownDirectedImmediateOriginalSourceDominators":dom_tree(&known),"actualPossibleDirectionImmediateOriginalSourceDominators":dom_tree(&possible),"actualOriginalSourceRouteDominanceByRole":rows,"actualCompleteNativeDirectedDominatorFixedPoint":complete,"actualStructuralDominanceNotActualFunctionalCausality":true}),text))
}
fn display(scene:&Value,id:&str)->String{format!("{} ({})",name(scene,id),id.chars().take(10).collect::<String>())}
#[derive(Clone)]
struct Start{roles:BTreeSet<String>,authority:String}
fn structural_starts(n:&Network,focus:&BTreeSet<String>)->Vec<Start>{
 let mut out=vec![];let entry=n.entries.iter().flatten().cloned().collect::<BTreeSet<_>>();
 if !entry.is_empty(){out.push(Start{roles:entry,authority:"all-original-structural-entry-role-candidates-not-proven-functional-inputs".into()});}
 // The owner-named roles can be route origins, but when the clause leaves
 // their grammatical source/target assignment ambiguous all alternatives
 // remain visible. Distinct scopes are never merged into one graph.
 if focus.len()>1||out.is_empty(){for id in focus{out.push(Start{roles:BTreeSet::from([id.clone()]),authority:"independently-referenced-current-source-role-route-origin-candidate".into()});}}
 out
}
fn target_summary(scene:&Value,ids:&BTreeSet<String>)->String{ids.iter().map(|id|display(scene,id)).collect::<Vec<_>>().join(", ")}
/// Compute actual alternative-route consequences using one baseline and
/// an isolated removal comparison. Absence of a known arrow path is not
/// loss of function, and an unknown-direction possibility is not a
/// demonstrated surviving route.
fn compare(n:&Network,scene:&Value,start:&Start,baseline:&Reach,baseline_possible:&Reach,omit:&Omission,targets:&BTreeSet<String>,work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 let after=reach(&n.known,&start.roles,omit,work,c)?;let after_possible=reach(&n.possible,&start.roles,omit,work,c)?;
 let complete=baseline.complete&&baseline_possible.complete&&after.complete&&after_possible.complete&&n.complete;
 let mut lost=BTreeSet::new();let mut surviving=BTreeSet::new();let mut uncertain=BTreeSet::new();let mut absent=BTreeSet::new();let mut witnesses=vec![];let mut examined=0usize;let mut all_examined=true;
 for target in targets.iter().filter(|t|!omit.roles.contains(*t)&&!start.roles.contains(*t)){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source network intervention route evidence".into());}
    if !charge(work,1){all_examined=false;break;}examined+=1;
    let known_before=baseline.seen.contains(target);let possible_before=baseline_possible.seen.contains(target);let known_after=after.seen.contains(target);let possible_after=after_possible.seen.contains(target);
    let state=if known_before&&known_after{"independently-depicted-directed-alternative-route-survives"}
       else if known_before&&!possible_after&&complete{"all-admitted-directed-or-possible-source-routes-interrupted"}
       else if known_before||possible_before{"direction-or-source-admission-or-alternative-route-unresolved"}
       else{"no-currently-established-directed-source-route-at-baseline"};
    let row=json!({"actualOriginalSourceRoleTarget":target,"actualSourceOccurrenceIds":omit.roles.iter().cloned().chain(std::iter::once(target.clone())).collect::<BTreeSet<_>>(),"actualBaselineKnownDirectedReachable":known_before,"actualBaselinePossibleDirectionReachable":possible_before,"actualKnownDirectedReachableAfterIsolatedRoleOmission":known_after,"actualPossibleDirectionReachableAfterIsolatedRoleOmission":possible_after,
       "actualKnownOriginalBaselinePath":path(baseline,target),"actualKnownOriginalSurvivingPath":path(&after,target),"actualPossibleOriginalSurvivingPath":if known_after{vec![]}else{path(&after_possible,target)},"actualCurrentSourceStructuralRouteConsequence":state});
    let size=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if size>*memory{all_examined=false;break;}*memory-=size;match state{"independently-depicted-directed-alternative-route-survives"=>{surviving.insert(target.clone());},"all-admitted-directed-or-possible-source-routes-interrupted"=>{lost.insert(target.clone());},"direction-or-source-admission-or-alternative-route-unresolved"=>{uncertain.insert(target.clone());},_=>{absent.insert(target.clone());}}witnesses.push(row);
 }
 if witnesses.is_empty(){return Ok(None);}
 let complete=complete&&all_examined;
 // A complete reachable partition establishes the cut calculation, not
 // one shortest path by itself. The actual component edges are retained
 // separately and permit checking the absence of another admitted route.
 let proof=json!({"actualOriginalSourceNetworkComponentId":n.component,"actualOriginalSourceRoot":n.root,"actualOriginalSourceCoordinateScope":n.scope,"actualStructuralRouteOriginCandidateOccurrences":start.roles,"actualStructuralRouteOriginAuthority":start.authority,"actualIsolatedSourceRoleOmissions":omit.roles,"actualIsolatedSourceConnectorRelationOmissions":omit.relations,"actualOriginalOwnerHypotheticalNativeSourceBindings":omit.source_bindings,"actualOriginalOwnerHypotheticalNativeConstraintWitnesses":omit.witnesses,"actualScenarioExplicitNativeStructuralOmission":omit.native_scenario,
   "actualSourceOccurrenceIds":start.roles.iter().cloned().chain(omit.roles.iter().cloned()).chain(targets.iter().cloned()).collect::<BTreeSet<_>>(),
   "actualBaselineKnownDirectedReachableSet":baseline.seen,"actualBaselinePossibleDirectionReachableSet":baseline_possible.seen,
   "actualAfterOmissionKnownDirectedReachableSet":after.seen,"actualAfterOmissionPossibleDirectionReachableSet":after_possible.seen,
   "actualConfirmedInterruptedAdmittedStructuralRouteTargets":lost,"actualKnownSurvivingDirectedRouteTargets":surviving,"actualUnresolvedStructuralConsequenceTargets":uncertain,"actualNoEstablishedBaselineRouteTargets":absent,
   "actualOriginalSourceTargetConsequenceWitnesses":witnesses,"actualExaminedOriginalRouteTargets":examined,"actualCompleteCurrentSourceDirectedNetworkIntervention":complete,"actualRoleOmissionNotPhysicalFailureOrExecution":true});
 let mut omitted=omit.roles.iter().map(|id|display(scene,id)).collect::<Vec<_>>();for id in &omit.relations{let r=&scene["relations"][id];if let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str()){omitted.push(format!("represented connector {} to {} ({})",display(scene,a),display(scene,b),id.chars().take(10).collect::<String>()));}}
 let mut text=format!("In the isolated represented-network comparison omitting {}, using {} as the structural route origin(s):",omitted.join(" and "),target_summary(scene,&start.roles));
 if !lost.is_empty(){text.push_str(&format!(" every admitted path to {} is interrupted, even allowing the unresolved-direction connectors as possible routes.",target_summary(scene,&lost)));}
 if !surviving.is_empty(){text.push_str(&format!(" a known directed route still reaches {} independently of that role.",target_summary(scene,&surviving)));}
 if !uncertain.is_empty(){text.push_str(&format!(" an effect on {} remains unresolved because direction, another route or complete original source admission is uncertain.",target_summary(scene,&uncertain)));}
 if !absent.is_empty(){text.push_str(&format!(" no baseline directed route was established to {}.",target_summary(scene,&absent)));}
 if !complete{text.push_str(" A complete cut of the represented source graph has not been established.");}
 Ok(Some((proof,text)))
}

fn exact_term_match(a:&str,b:&str)->bool{
 // An opaque source identifier is exact as authored. Ordinary multiword
 // role names may use their complete native lexical normalization.
 if a==b{return true;}if a.chars().any(|c|c.is_ascii_digit()||matches!(c,'_'|'/'|':'|'.'))||b.chars().any(|c|c.is_ascii_digit()||matches!(c,'_'|'/'|':'|'.')){return false;}
 term_words(a)==term_words(b)&&!term_words(a).is_empty()
}
fn term_bindings(scene:&Value,n:&Network,references:&BTreeMap<String,Vec<Value>>,term:&str)->BTreeSet<String>{
 if n.roles.contains(term){return BTreeSet::from([term.into()]);}
 let mut out=BTreeSet::new();for id in n.roles.iter().filter(|id|references.contains_key(*id)){
    if source_labels(scene,id).iter().any(|(label,_)|exact_term_match(label,term)){out.insert(id.clone());continue;}
    let mut stack=references[id].iter().collect::<Vec<_>>();while let Some(v)=stack.pop(){
      if v["actualCurrentOriginalNativeDeicticRoleWitness"]["originalText"].as_str().is_some_and(|x|exact_term_match(x,term))&&v["actualOriginalSourceOccurrenceId"]==*id{out.insert(id.clone());break;}
      if v["actualOriginalNativeRole"]["actualNativeArgumentSourceText"].as_str().is_some_and(|x|exact_term_match(x,term))&&v["conditionalOriginalSourceRoleLabel"].as_str().is_some_and(|label|exact_term_match(label,term)){out.insert(id.clone());break;}
      match v{Value::Array(a)=>stack.extend(a),Value::Object(o)=>stack.extend(o.values()),_=>{}}
    }
 }out
}
fn native_omission_kind(atom:&Value,retract:bool)->Option<bool>{
 let pred=atom["predicate"].as_str()?;let args=atom["arguments"].as_array()?;let negative=atom["negative"]==true;
 let removing=(retract&&!negative)||(!retract&&negative);
 // Boolean result distinguishes role omission from connector omission.
 if args.len()==1&&(removing&&matches!(pred,"exists"|"present"|"available"|"operational"|"active"|"source_role_present")||!retract&&!negative&&matches!(pred,"unavailable"|"absent"|"failed"|"failure")){Some(true)}
 else if args.len()==2&&removing&&matches!(pred,"source_scene_connection_edge"|"source_scene_directed_connection"|"directed_connection"|"directed_source_connection"|"connected_to"|"connects_to"){Some(false)}
 else{None}
}
fn native_structural_scenario(cl:&Clause)->bool{
 if cl.native["act"]!="counterfactual-query"{return false;}
 let mut any=false;
 for(field,retract)in [("retract",true),("assumptions",false)]{for atom in cl.native[field].as_array().into_iter().flatten(){if native_omission_kind(atom,retract).is_none(){return false;}any=true;}}
 any
}
fn owner_scenario_omissions(scene:&Value,n:&Network,cl:&Clause,references:&BTreeMap<String,Vec<Value>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Omission>,bool),String>{
 if cl.native["act"]!="counterfactual-query"{return Ok((vec![],true));}
 let mut conditions=vec![];for (field,is_retraction) in [("retract",true),("assumptions",false)]{for atom in cl.native[field].as_array().into_iter().flatten(){conditions.push((field,is_retraction,atom));}}
 if conditions.is_empty(){return Ok((vec![],false));}
 let mut states=vec![Omission{native_scenario:true,..Omission::default()}];let mut complete=true;
 for (field,retract,atom) in conditions{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original native source network scenario bindings".into());}
    let Some(pred)=atom["predicate"].as_str()else{return Ok((vec![],false));};let Some(args)=atom["arguments"].as_array()else{return Ok((vec![],false));};
    let Some(role_absence)=native_omission_kind(atom,retract)else{return Ok((vec![],false));};
    let Some(raw)=args[0].as_str()else{return Ok((vec![],false));};let first=term_bindings(scene,n,references,raw);let mut next=vec![];let mut resident=0u64;
    if role_absence{
        for state in &states{for id in &first{
            if !charge(work,1){complete=false;break;}if state.source_bindings.get(raw).is_some_and(|v|v!=id){continue;}
            let mut out=state.clone();out.roles.insert(id.clone());out.source_bindings.insert(raw.into(),id.clone());out.witnesses.push(json!({"actualOriginalNativeHypotheticalField":field,"actualOriginalNativeHypotheticalAtom":atom,"actualSourceOccurrenceIds":[id],"actualCurrentRoleAbsenceAsStructuralOmissionNotPhysicalFailure":true}));let size=crate::cognition::engineering::resident_bytes(&json!([&out.roles,&out.relations,&out.source_bindings,&out.witnesses]))?.saturating_mul(2);if resident.saturating_add(size)>memory{complete=false;continue;}resident+=size;next.push(out);
        }}
    }else{
        let Some(other)=args[1].as_str()else{return Ok((vec![],false));};let second=term_bindings(scene,n,references,other);
        for state in &states{for a in &first{for b in &second{
            if !charge(work,1){complete=false;break;}if a==b||state.source_bindings.get(raw).is_some_and(|v|v!=a)||state.source_bindings.get(other).is_some_and(|v|v!=b){continue;}
            let symmetric=matches!(pred,"connected_to"|"source_scene_connection_edge");
            let mut matches=BTreeSet::new();
            for e in &n.edges{let r=&e["actualOriginalSourceRelation"];if r["from"]==*a&&r["to"]==*b||symmetric&&r["from"]==*b&&r["to"]==*a{
                if let Some(id)=e["actualOriginalSourceRelationId"].as_str(){matches.insert(id.to_owned());}
            }}
            if matches.is_empty(){continue;}
            let mut out=state.clone();out.relations.extend(matches.clone());out.source_bindings.insert(raw.into(),a.clone());out.source_bindings.insert(other.into(),b.clone());out.witnesses.push(json!({"actualOriginalNativeHypotheticalField":field,"actualOriginalNativeHypotheticalAtom":atom,"actualSourceOccurrenceIds":[a,b],"actualOriginalSourceRelationIds":matches,"actualOmittedRelationNotPhysicalConnectorAction":true}));let size=crate::cognition::engineering::resident_bytes(&json!([&out.roles,&out.relations,&out.source_bindings,&out.witnesses]))?.saturating_mul(2);if resident.saturating_add(size)>memory{complete=false;continue;}resident+=size;next.push(out);
        }}}
    }
    if next.is_empty(){return Ok((vec![],false));}states=next;
 }
 Ok((states,complete))
}
pub(super) fn available(scene:&Value,cl:&Clause)->bool{
 !cl.negative&&(if cl.native["act"]=="counterfactual-query"{native_structural_scenario(cl)}else{cl.qualified.contains_key(&Need::Consequence)})&&scene["actualNativeOriginalSourceTopologicalRoles"]["components"].as_array().is_some_and(|rows|rows.iter().any(|r|r["directedSourceStructure"]["actualKnownDirectedSourceConnectorCount"].as_u64().is_some_and(|v|v>0)))
}
pub(super) fn answer(s:&Interaction,scene:&Value,cl:&Clause,contract:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !available(scene,cl)||s.text.get(cl.start..cl.end)!=Some(cl.text.as_str()){return Ok(None);}
 let mut references=explicit_refs(scene,cl);for (_,rows)in exact_deictic_reference_candidates(s,scene,cl,contract){for(id,w)in rows{references.entry(id).or_default().push(w);}}
 for field in ["atoms","retract","assumptions"]{for a in cl.native[field].as_array().into_iter().flatten(){for v in a["arguments"].as_array().into_iter().flatten(){if let Some(id)=v.as_str().filter(|id|checked(&scene["occurrences"][*id])){references.entry(id.into()).or_default().push(json!({"actualOriginalNativeSourceAtom":a,"actualExactOriginalSourceOccurrenceId":id,"actualOriginalNativeClauseSpan":[cl.start,cl.end]}));}}}}

 let mut work=grant["work"].as_u64().unwrap_or(10000);let mut memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 let mut authority=Authority::new(s)?;let top=&scene["actualNativeOriginalSourceTopologicalRoles"];
 let mut models=vec![];let mut text=vec![];let mut refs=BTreeSet::<String>::new();let mut relations=BTreeSet::<String>::new();let mut deferred=false;
 for comp in top["components"].as_array().into_iter().flatten(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source directed network consequence".into());}
    if comp["networkFamily"]!="original-depicted-connections"{continue;}let role_ids=strings(&comp["originalSourceRoles"]);
    let focus=references.keys().filter(|id|role_ids.contains(*id)).cloned().collect::<BTreeSet<_>>();
    if !references.is_empty()&&focus.is_empty(){continue;}
    if work==0{deferred=true;break;}
    let Some(n)=network(scene,comp,&mut authority,&mut work,memory/2,c)?else{deferred=true;continue;};
    let starts=structural_starts(&n,&focus);let mut targets=n.exits.clone();targets.extend(focus.clone());
    if targets.is_empty(){targets=n.roles.clone();}
    let (omissions,scenarios_complete)=if cl.native["act"]=="counterfactual-query"{owner_scenario_omissions(scene,&n,cl,&references,&mut work,memory/4,c)?}else{(focus.iter().map(|id|Omission{roles:BTreeSet::from([id.clone()]),..Omission::default()}).collect(),true)};
    if cl.native["act"]=="counterfactual-query"&&omissions.is_empty(){deferred|=!scenarios_complete;continue;}
    let mut rows=vec![];let mut lines=vec![];let mut dominance_rows=vec![];let mut network_deferred=!scenarios_complete;
    for start in starts{
        if work==0{network_deferred=true;break;}
        let empty=Omission::default();let baseline=reach(&n.known,&start.roles,&empty,&mut work,c)?;let baseline_possible=reach(&n.possible,&start.roles,&empty,&mut work,c)?;
        if focus.is_empty()&&cl.native["act"]!="counterfactual-query"{
            let (r,t)=dominance(&n,scene,&start,&baseline,&targets,&mut work,c)?;
            let cost=crate::cognition::engineering::resident_bytes(&r)?.saturating_mul(2).saturating_add(t.len()as u64*2);
            if cost>memory{network_deferred=true;continue;}memory-=cost;network_deferred|=r["actualCompleteNativeDirectedDominatorFixedPoint"]!=true;dominance_rows.push(r);lines.push(t);
            // The complete dominator relation already answers every
            // candidate role in a generic network objective without
            // repeatedly searching identical original source edges.
            continue;
        }
        // Focus the actual original objective. Generic role importance
        // considers each independently admitted role and retains only
        // complete graph computations, not degree ranking.
        for omit in &omissions{
            if work==0{network_deferred=true;break;}
            if let Some((r,t))=compare(&n,scene,&start,&baseline,&baseline_possible,omit,&targets,&mut work,&mut memory,c)?{
                network_deferred|=r["actualCompleteCurrentSourceDirectedNetworkIntervention"]!=true;
                let size=crate::cognition::engineering::resident_bytes(&r)?.saturating_mul(2).saturating_add(t.len()as u64*2);if size>memory{network_deferred=true;break;}memory-=size;rows.push(r);lines.push(t);
            }
        }
    }
    if rows.is_empty()&&dominance_rows.is_empty(){if n.entries.is_empty()&&!n.closed.is_empty(){text.push("The directed source contains a closed mutually reachable role group without a separately represented structural entry or exit; a functional input or output cannot be inferred merely from that loop.".into());}deferred|=network_deferred;continue;}
    let model=json!({"actualOriginalSourceNetworkComponentId":n.component,"actualOriginalNetworkRoot":n.root,"actualOriginalNetworkCoordinateScope":n.scope,"actualSourceOccurrenceIds":n.roles,
        "actualOriginalSourceNetworkEdgeProofs":n.edges,"actualOriginalStructuralEntryGroupCandidates":n.entries,"actualOriginalDirectionallyClosedSourceRoleGroups":n.closed,
        "actualOriginalCurrentNativeSourceReferenceWitnesses":references,"actualOriginalStructuralRoleOmissionComparisons":rows,"actualOriginalDirectedNetworkDominanceCalculations":dominance_rows,"actualOriginalNetworkAdmittedConnectionEvidenceComplete":n.complete,"actualOriginalNetworkStructuralComparisonsResourceDeferred":network_deferred,"actualOriginalConnectionDoesNotEstablishFunctionalDependencyOrPhysicalCause":true});
    let cost=crate::cognition::engineering::resident_bytes(&model)?.saturating_mul(2);if cost>memory{deferred=true;continue;}memory-=cost;
    refs.extend(n.roles.clone());for e in &n.edges{if let Some(id)=e["actualOriginalSourceRelationId"].as_str(){relations.insert(id.into());}}
    deferred|=network_deferred;models.push(model);text.extend(lines);
 }
 if models.is_empty()&&text.is_empty(){return Ok(None);}
 let mut answer=text.join(" ");if deferred{answer.push_str(" Some original directed source comparisons remain unresolved or resource-deferred.");}
 answer.push_str(" These are exact conditional consequences of the represented network and stated route-origin candidates, not an assertion that the real system fails, nor permission to change it.");
 let row=json!({"schema":VERSION,"actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualSelectedSourceOccurrenceIds":refs,"actualSelectedSourceRelationIds":relations,"actualOriginalDirectSourceRelationshipEvidence":[],"actualConditionalNativeExplanatoryProofs":[],"actualConditionalIndependentSourceExplanationAlternatives":models,"actualDirectedSourceConsequenceResourceDeferred":deferred,"actualSourceObligationState":if models.is_empty(){"unresolved-source-directed-consequence"}else{"conditional-source-contextual-explanation"},"actualSourceObligationQualification":"original-depicted-route-structure-and-isolated-structural-intervention","actualPhysicalCausalTruthEstablished":false,"newCaptureOrExecutionAuthorized":false});
 Ok(Some((row,answer)))
}

/// Reopen the same verified current source network used by the directed
/// consequence engine. No new visual observation, inferred physical flow,
/// or synthetic node identity is introduced for quantitative reasoning.
pub(super) fn quantity_networks(s:&Interaction,scene:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<(String,Vec<super::super::source_quantity_constraint_graph::Node>,Vec<super::super::source_quantity_constraint_graph::Edge>)>,String>{
 use super::super::source_quantity_constraint_graph as quantity;
 let mut work=grant["work"].as_u64().unwrap_or(10000)/4;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;let mut authority=Authority::new(s)?;let mut out=vec![];
 for row in scene["actualNativeOriginalSourceTopologicalRoles"]["components"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original quantity network".into());}let Some(n)=network(scene,row,&mut authority,&mut work,memory,c)?else{continue;};if !n.complete||n.edges.iter().any(|e|e["actualKnownDirectionInOriginalRepresentation"]!=true){continue;}
  let mut nodes=vec![];for id in &n.roles{let o=&scene["occurrences"][id];let names=o["sourceCues"].as_array().into_iter().flatten().filter(|cue|crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,cue)&&cue["sourceFacts"].as_array().is_some_and(|f|!f.is_empty())).filter_map(|cue|cue["text"].as_str().filter(|v|!v.trim().is_empty())).collect::<BTreeSet<_>>();let label=if names.len()==1{names.first().unwrap().to_string()}else{String::new()};nodes.push(quantity::Node{id:id.clone(),label,evidence:json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalCanonicalSourceOccurrence":o,"actualOriginalSourceFactReferences":o["sourceFacts"],"actualSourceRoleLabelNotPhysicalIdentity":true})});}
  let edges=n.edges.iter().filter_map(|e|Some(quantity::Edge{from:e["actualSourceOccurrenceIds"][0].as_str()?.to_owned(),to:e["actualSourceOccurrenceIds"][1].as_str()?.to_owned(),evidence:e.clone()})).collect::<Vec<_>>();if nodes.len()!=n.roles.len()||edges.len()!=n.edges.len(){continue}out.push((n.root,nodes,edges));
 }
 Ok(out)
}
