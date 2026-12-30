//! Supplemental native grammar search conditioned by exact current source
//! role predictions that independently qualified on original source groups.
//! Never overwrite an incumbent grammar or promote a model's role to truth.
//! Retain conflicting alternatives and evaluate each via the original native
//! grammar/lexical/semantic pipeline, with independent original scores.
use super::*;

/// A learned label may constrain either independently assessed component
/// or both. Preserve each original measured label, rather than inventing a
/// newly qualified joint label from two complementary partial predictions.
#[derive(Clone,Debug)]
struct RoleFactor{pos:Option<String>,relation:Option<String>,label:String,span:[usize;2]}
impl RoleFactor{
 fn parse(label:&str,scope:&str,span:[usize;2])->Option<Self>{
  let mut fields=label.split(':');if fields.next()!=Some("ud"){return None;}
  let p=fields.next()?;let r=fields.next()?;if fields.next().is_some()||p.is_empty()||r.is_empty(){return None;}
  let pos=(p!="*").then(||p.to_owned());let relation=(r!="*").then(||r.to_owned());
  let x=Self{pos,relation,label:label.into(),span};(x.scope()==scope&&scope!="empty").then_some(x)
 }
 fn scope(&self)->&'static str{match(self.pos.is_some(),self.relation.is_some()){(true,true)=>"joint",(true,false)=>"part-of-speech",(false,true)=>"dependency-relation",_=>"empty"}}
 fn agrees(&self,pos:&str,relation:&str)->bool{self.pos.as_deref().is_none_or(|v|v==coarse_tag(pos))&&self.relation.as_deref().is_none_or(|v|v==coarse_relation(relation))}
}
#[derive(Clone,Debug,Default)]
struct Prior{pos:Option<String>,relation:Option<String>,factors:BTreeMap<String,RoleFactor>}
impl Prior{
 fn admit(&mut self,factor:RoleFactor)->bool{
  if self.pos.as_ref().zip(factor.pos.as_ref()).is_some_and(|(a,b)|a!=b)||self.relation.as_ref().zip(factor.relation.as_ref()).is_some_and(|(a,b)|a!=b){return false;}
  if self.pos.is_none(){self.pos=factor.pos.clone();}
  if self.relation.is_none(){self.relation=factor.relation.clone();}
  self.factors.entry(factor.label.clone()).or_insert(factor);true
 }
 fn count(&self)->usize{usize::from(self.pos.is_some())+usize::from(self.relation.is_some())}
 fn scores(&self,pos:&str,relation:&str)->(usize,usize){
  let yes=usize::from(self.pos.as_deref().is_some_and(|v|v==coarse_tag(pos)))+usize::from(self.relation.as_deref().is_some_and(|v|v==coarse_relation(relation)));
  (yes,self.count().saturating_sub(yes))
 }
}
#[derive(Clone)]struct Guided{parse:Parse,matches:usize,conflicts:usize}
fn order(a:&Guided,b:&Guided)->std::cmp::Ordering{a.conflicts.cmp(&b.conflicts).then(b.matches.cmp(&a.matches)).then(b.parse.score.total_cmp(&a.parse.score))}
fn coarse_tag(tag:&str)->&str{tag.split('|').next().unwrap_or(tag)}
fn coarse_relation(rel:&str)->&str{rel.split(':').next().unwrap_or(rel)}
fn arc(a:Action,state:&State)->Option<(usize,usize)>{let n=state.stack.len();match a{Action::Left(rel)if n>=2=>Some((state.stack[n-2],rel)),Action::Right(rel)if n>=2=>Some((state.stack[n-1],rel)),_=>None}}
fn guided_parse(model:&StructureModel,tokens:&[Token],tags:&[usize],priors:&BTreeMap<usize,Prior>,width:usize,index:&mut PackedFeatureIndex,c:&AtomicBool)->Result<Vec<Guided>>{
 let root=model.relations.iter().position(|r|r=="root").ok_or("E_MODEL: dependency root relation")?;let mut beam=vec![Guided{parse:Parse{state:State::new(tokens.len()),margins:vec![0;tokens.len()+1],score:0.,steps:0},matches:0,conflicts:0}];let mut finished=vec![];
 for _ in 0..max_steps(tokens.len())?{cancelled(c)?;let mut next=vec![];for row in beam{if row.parse.state.done(){finished.push(row);continue;}let state=&row.parse.state;let scores=index.scores(&model.parser,&state_features(state,tokens,tags,&model.tags,&model.relations));let allowed=(0..scores.len()).filter(|&i|state.legal(action(i),root)).collect::<Vec<_>>();if allowed.is_empty(){continue;}
  // Compute unmodified original source grammar log scores over every legal
  // action. The acquired role model is a distinct agenda preference, not
  // a replacement likelihood or a restricted-set renormalization.
  let ranked=log_weights(&scores,&allowed);let mut guided=ranked.into_iter().map(|(id,score)|{let verdict=arc(action(id),state).and_then(|(token,rel)|priors.get(&token).map(|p|p.scores(&model.tags[tags[token-1]],&model.relations[rel]))).unwrap_or_default();(id,score,verdict)}).collect::<Vec<_>>();guided.sort_by(|a,b|a.2.1.cmp(&b.2.1).then(b.2.0.cmp(&a.2.0)).then(b.1.total_cmp(&a.1)).then(a.0.cmp(&b.0)));
  for(id,score,(yes,no))in guided.into_iter().take(width){let mut child=row.clone();child.matches+=yes;child.conflicts+=no;child.parse.score+=score;child.parse.steps+=1;if let Some((_,token))=child.parse.state.step(action(id)){let competing=allowed.iter().copied().filter(|other|*other!=id).map(|other|scores[other]).max();child.parse.margins[token]=competing.map_or(0,|v|scores[id].saturating_sub(v));}next.push(child);}
 }
 if next.is_empty(){break;}next.sort_by(order);let mut distinct=Vec::<Guided>::new();for row in next{if distinct.len()>=width{break;}if !distinct.iter().any(|other|other.parse.state.stack==row.parse.state.stack&&other.parse.state.buffer==row.parse.state.buffer&&other.parse.state.heads==row.parse.state.heads&&other.parse.state.relations==row.parse.state.relations){distinct.push(row);}}beam=distinct;finished.sort_by(order);finished.truncate(width);
 }
 finished.sort_by(order);finished.truncate(width);Ok(finished)
}
fn assignments(model:&StructureModel,tokens:&[Token],priors:&BTreeMap<usize,Prior>,width:usize,c:&AtomicBool)->Result<Vec<Tagged>>{
 let mut beam=vec![Tagged{tags:vec![],score:0.}];for (i,_)in tokens.iter().enumerate(){cancelled(c)?;let raw=model.tagger.scores(&tag_features(tokens,i));let all=(0..raw.len()).collect::<Vec<_>>();let mut ranked=log_weights(&raw,&all);ranked.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
  if let Some(prior)=priors.get(&(i+1)){let fitting=ranked.iter().filter(|(tag,_)|prior.pos.as_deref().is_none_or(|v|coarse_tag(&model.tags[*tag])==v)).copied().collect::<Vec<_>>();if !fitting.is_empty(){ranked=fitting;}}
  let mut next=Vec::<Tagged>::new();for row in &beam{for &(tag,score)in ranked.iter().take(width){let mut tags=row.tags.clone();tags.push(tag);next.push(Tagged{tags,score:row.score+score});}}next.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.tags.cmp(&b.tags)));next.truncate(width);beam=next;
 }Ok(beam)
}
fn actual_graph_key(graph:&Value)->String{let key=graph["tokens"].as_array().into_iter().flatten().map(|n|json!([n["byteSpan"],n["tag"],n["head"],n["relation"]])).collect::<Vec<_>>();hash(&serde_json::to_vec(&key).unwrap_or_default())}
fn observations(graph:&Value,priors:&BTreeMap<usize,Prior>)->(usize,usize,Vec<Value>){
 let mut yes=0usize;let mut no=0usize;let mut out=vec![];
 for(id,p)in priors{
  let token=graph["tokens"].as_array().into_iter().flatten().find(|row|row["id"].as_u64()==Some(*id as u64));
  let roles=token.and_then(|t|t["partOfSpeech"].as_str().zip(t["relation"].as_str()));
  if let Some((pos,relation))=roles{let(y,n)=p.scores(pos,relation);yes+=y;no+=n;}
  else{no+=p.count();}
  for f in p.factors.values(){
   let state=match roles{Some((pos,rel))if f.agrees(pos,rel)=>"independently-agreeing-native-role",Some(_)=>"competing-native-role",None=>"unresolved-native-role"};
   out.push(json!({"exactOriginalFullSourceSpan":f.span,"actualIndependentLearnedRole":f.label,
     "actualRoleFactorScope":f.scope(),"actualCompleteJointRoleConstraint":f.scope()=="joint",
     "actualNativeGrammarRole":token.map(|t|json!([t["partOfSpeech"],t["relation"],t["head"]])),"state":state,
     "actualRoleTruthEstablished":false}));
  }
 }
 (yes,no,out)
}

type Span=(u64,u64);
type FactorKey=(Span,String);
type TokenIndex=BTreeMap<Span,usize>;
type RoleRows<'a>=BTreeMap<FactorKey,&'a Value>;
fn exact_factor(row:&Value,offset:usize,end:usize,tokens:&TokenIndex,full:&str)->Option<(FactorKey,RoleFactor)>{
 let a=row["originalByteSpan"][0].as_u64()?;let b=row["originalByteSpan"][1].as_u64()?;
 if a<offset as u64||b>end as u64||row["currentRoleTruthEstablished"]!=false||
    full.get(usize::try_from(a).ok()?..usize::try_from(b).ok()?)!=row["originalSurface"].as_str()||
    !tokens.contains_key(&(a,b)){return None;}
 let f=RoleFactor::parse(row["actualPredictedOriginalStructuralRole"].as_str()?,row["actualRoleFactorScope"].as_str().unwrap_or("joint"),[usize::try_from(a).ok()?,usize::try_from(b).ok()?])?;
 Some((((a,b),f.label.clone()),f))
}
fn branch_roles<'a>(row:&'a Value,offset:usize,end:usize,tokens:&TokenIndex,full:&str)->Option<RoleRows<'a>>{
 let prior=&row["actualCurrentQualifiedNativeRoleProjection"];
 let mut out=RoleRows::new();let mut constraints=BTreeMap::<Span,Prior>::new();
 for role in prior["actualQualifiedNativeRolePriors"].as_array()?{
  let Some((key,factor))=exact_factor(role,offset,end,tokens,full)else{continue;};
  if !prior["actualIndependentlyQualifiedRoleLabels"].as_array().is_some_and(|v|v.contains(&role["actualPredictedOriginalStructuralRole"])){continue;}
  if !constraints.entry(key.0).or_default().admit(factor){return None;}
  out.entry(key).or_insert(role);
 }
 (!out.is_empty()).then_some(out)
}
fn branch_scope(row:&Value)->Value{json!([row["sourceRoot"],row["sourceRevision"],row["sourceSha256"],row["actualCurrentQualifiedNativeRoleProjection"]["exactCheckpointSha256"]])}
fn exact_context(row:&Value)->Value{json!([row["actualCurrentQualifiedNativeRoleProjection"]["sourceLanguage"],row["actualNumericalInferenceContextBranch"],row["actualNumericalInferencePrefixSha256"],row["actualOriginalContextSourcePins"]])}
fn branch_binding(row:&Value,roles:&RoleRows<'_>)->Value{
 json!({"sourceRoot":row["sourceRoot"],"sourceRevision":row["sourceRevision"],"sourceSha256":row["sourceSha256"],
  "exactCheckpointSha256":row["actualCurrentQualifiedNativeRoleProjection"]["exactCheckpointSha256"],
  "actualContributedRoleConstraints":roles.values().map(|r|json!({"exactOriginalFullSourceSpan":r["originalByteSpan"],
    "actualIndependentLearnedRole":r["actualPredictedOriginalStructuralRole"],"actualRoleFactorScope":r["actualRoleFactorScope"].as_str().unwrap_or("joint"),
    "actualCompleteJointRoleConstraint":r["actualRoleFactorScope"].as_str().unwrap_or("joint")=="joint"})).collect::<Vec<_>>()})
}
#[derive(Clone)]
struct Combination<'a>{members:Vec<usize>,constraints:BTreeMap<Span,Prior>,rows:RoleRows<'a>}
impl<'a> Combination<'a>{
 fn facets(&self)->usize{self.constraints.values().map(Prior::count).sum()}
 fn extent(&self)->u64{(self.members.len() as u64).saturating_mul(32).saturating_add((self.constraints.len() as u64).saturating_mul(800)).saturating_add((self.rows.len() as u64).saturating_mul(192))}
 fn add(&self,index:usize,rows:&[(&'a Value,RoleRows<'a>)])->Option<Self>{
  let(candidate,factors)=rows.get(index)?;
  if self.members.contains(&index)||self.members.iter().any(|&i|{
   let old=rows[i].0;
   // Same exact checkpoint/source MAY supply different independently
   // measured factors. Two different receipts sharing one root/checkpoint
   // may not count as separate evidence.
   let same_identity=branch_scope(old)==branch_scope(candidate);
   !same_identity&&(old["sourceRoot"]==candidate["sourceRoot"]||old["actualCurrentQualifiedNativeRoleProjection"]["exactCheckpointSha256"]==candidate["actualCurrentQualifiedNativeRoleProjection"]["exactCheckpointSha256"])
  }){return None;}
  let mut next=self.clone();let before=next.facets();
  for(key,row)in factors{let label=row["actualPredictedOriginalStructuralRole"].as_str()?;let factor=RoleFactor::parse(label,row["actualRoleFactorScope"].as_str().unwrap_or("joint"),[usize::try_from(key.0.0).ok()?,usize::try_from(key.0.1).ok()?])?;
   if !next.constraints.entry(key.0).or_default().admit(factor){return None;}
   next.rows.entry(key.clone()).or_insert(*row);
  }
  // Redundant factors never provide extra search weight. Preserve the
  // narrower sufficient source witness when all facets already exist.
  if next.facets()==before{return None;}
  next.members.push(index);next.members.sort_unstable();Some(next)
 }
}
fn compatible_branch_hypotheses(branches:&[Value],language:&str,full_pin:&str,offset:usize,end:usize,tokens:&TokenIndex,full:&str,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,usize)>{
 let mut groups=BTreeMap::<String,Vec<(&Value,RoleRows<'_>)>>::new();
 for row in branches{cancelled(c)?;let prior=&row["actualCurrentQualifiedNativeRoleProjection"];
  if prior["schema"]!="asterion.control.native-qualified-source-role-priors/1"||prior["sourceLanguage"]!=language||prior["currentOriginalTextSha256"]!=full_pin||prior["worldFactsAsserted"]!=false||prior["candidateActivated"]!=false||prior["weightsUpdated"]!=false||prior["externalEffectsAuthorized"]!=false||!row["sourceRoot"].as_str().is_some_and(|v|v.starts_with("reviewed-work:")){continue;}
  if let Some(roles)=branch_roles(row,offset,end,tokens,full){groups.entry(exact_context(row).to_string()).or_default().push((row,roles));}
 }
 let mut result=Vec::new();let mut emitted=BTreeSet::new();let mut extent=0u64;let mut deferred=0usize;
 // Each exact original context branch remains separate. Inside one
 // context, grow multiple compatible conjunctions over independently
 // measured factors. Resource admission applies to the actual transient
 // frontier; a conflict can never silently turn into a single label.
 let group_count=groups.len().max(1) as u64;
 for(_,mut rows)in groups{
  cancelled(c)?;if rows.len()<2{continue;}
  rows.sort_by(|(a,ar),(b,br)|br.len().cmp(&ar.len()).then_with(||branch_scope(a).to_string().cmp(&branch_scope(b).to_string())));
  let group_budget=(memory/group_count).max(1);let mut best=Vec::<Combination<'_>>::new();let mut merge_work=group_budget/64;
  for seed in 0..rows.len(){cancelled(c)?;let empty=Combination{members:vec![],constraints:BTreeMap::new(),rows:BTreeMap::new()};let Some(start)=empty.add(seed,&rows)else{continue;};
   let seed_budget=group_budget/2;if start.extent()>seed_budget{deferred+=1;continue;}let mut frontier=vec![start];
   let mut maximal=frontier[0].clone();
   for candidate in 0..rows.len(){if candidate==seed{continue;}cancelled(c)?;
    // Always visit the strongest current path for this seed before
    // exploring narrower alternatives. Charge structural operations, not
    // repeated serialization of the original evidence bodies.
    let cost=(rows[candidate].1.len() as u64).saturating_add(maximal.constraints.len() as u64).max(1);
    let additional=(rows[candidate].1.len() as u64).saturating_mul(992);
    if merge_work>=cost&&maximal.extent().saturating_add(additional)<=seed_budget{
     merge_work-=cost;if let Some(next)=maximal.add(candidate,&rows){maximal=next;}
    }else{deferred=deferred.saturating_add(1);}

    // Bound actual cloned working states before allocation. Include an
    // unexpanded branch so competing compatible paths are still explored.
    let mut expanded=Vec::new();let mut used=frontier.iter().map(Combination::extent).fold(0u64,u64::saturating_add);
    for state in &frontier{cancelled(c)?;let estimate=state.extent().saturating_add(additional);let cost=(rows[candidate].1.len() as u64).saturating_add(state.constraints.len() as u64).max(1);if used.saturating_add(estimate)>seed_budget||merge_work<cost{deferred=deferred.saturating_add(1);continue;}merge_work-=cost;
     if let Some(next)=state.add(candidate,&rows){let charge=next.extent();if used.saturating_add(charge)<=seed_budget{used+=charge;expanded.push(next);}}
    }
    frontier.extend(expanded);frontier.sort_by(|a,b|b.facets().cmp(&a.facets()).then(a.members.len().cmp(&b.members.len())).then(a.members.cmp(&b.members)));
    frontier.dedup_by(|a,b|a.members==b.members);
    // Keep maximal and competing paths within the actual renewable memory
    // share. Individual source branches remain independently parsed below.
    let mut retained=0u64;frontier.retain(|v|{let bytes=v.extent();if retained.saturating_add(bytes)>seed_budget&&retained>0{return false;}retained+=bytes;true});
   }
   // An early source may not consume the entire retained conjunction
   // budget: compare new independently seeded states on actual facet
   // coverage, not source ordering. Preserve singleton branches below.
   for state in std::iter::once(maximal).chain(frontier).filter(|v|v.members.len()>1){
    if best.iter().any(|s|s.members==state.members){continue;}
    if state.extent()>group_budget/2{deferred=deferred.saturating_add(1);continue;}
    best.push(state);
    best.sort_by(|a,b|b.facets().cmp(&a.facets()).then(a.members.len().cmp(&b.members.len())).then(a.members.cmp(&b.members)));
    let mut used=0u64;best.retain(|v|{let bytes=v.extent();if used.saturating_add(bytes)>group_budget/2{deferred=deferred.saturating_add(1);return false;}used+=bytes;true});
   }
   if merge_work==0{deferred=deferred.saturating_add(rows.len().saturating_sub(seed+1));break;}

  }
  best.sort_by(|a,b|b.facets().cmp(&a.facets()).then(a.members.len().cmp(&b.members.len())).then(a.members.cmp(&b.members)));
  for state in best{cancelled(c)?;
   let seed=rows[state.members[0]].0;let mut sources=BTreeMap::<String,(&Value,RoleRows<'_>)>::new();let mut scopes=BTreeSet::new();
   for &i in &state.members{let(row,roles)=&rows[i];let key=branch_scope(row).to_string();let entry=sources.entry(key).or_insert_with(||(*row,RoleRows::new()));entry.1.extend(roles.iter().map(|(k,r)|(k.clone(),*r)));
    if let Some(scope)=row["actualNumericalInferenceRoleFactorBranch"].as_str(){scopes.insert(scope.to_owned());}
   }
   let bindings=sources.values().map(|(r,roles)|branch_binding(r,roles)).collect::<Vec<_>>();
   let factor_branch=if scopes.len()==1{scopes.iter().next().unwrap().as_str()}else{"composed-role-factors"};
   let key=hash(&serde_json::to_vec(&json!([exact_context(seed),factor_branch,bindings])).map_err(|e|e.to_string())?);if !emitted.insert(key){continue;}
   let mut proposal=(*seed).clone();proposal["actualNumericalInferenceRoleFactorBranch"]=json!(factor_branch);
   proposal["actualCompatibleRoleConstraintRows"]=json!(state.rows.values().collect::<Vec<_>>());
   proposal["actualCompatibleRoleConstraintLabels"]=json!(state.rows.keys().map(|(_,label)|label).collect::<BTreeSet<_>>());
   proposal["actualContributingRoleSources"]=json!(bindings);
   proposal["actualIndependentComponentScopes"]=json!(scopes);proposal["actualComposedJointRoleIndependentlyQualified"]=json!(false);
   let charge=(serde_json::to_vec(&proposal).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);
   if extent.saturating_add(charge)>memory{deferred=deferred.saturating_add(1);continue;}extent+=charge;result.push(proposal);
  }
 }Ok((result,deferred))
}

/// Compare two *actual current* context readings of the same original
/// target cohort with the same independently reviewed frozen checkpoint.
/// Independent qualification permits this as a search preference only;
/// neither observed current words nor the learned probabilities prove
/// that a discourse antecedent is correct. Keep both readings available.
fn latent_context_order(prior:&Value,branch:&str,prefix:&str)->Option<Value>{
 let qualification=&prior["actualReviewedLatentContextQualification"];
 let pin=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()));
 if qualification["schema"]!="asterion.control.reviewed-latent-context-qualification/1"||
    qualification["exactCheckpointSha256"]!=prior["exactCheckpointSha256"]||!pin(&qualification["exactCheckpointSha256"])||
    qualification["actualOriginalSelectionAndHeldQualified"]!=true||qualification["candidateActivated"]!=false||
    qualification["externalEffectsAuthorized"]!=false||
    !["selectionAssessmentDigest","heldoutAssessmentDigest","selectionEvaluationSourceDigest","heldoutEvaluationSourceDigest"].iter().all(|k|pin(&qualification[*k]))||
    qualification["selectionAssessmentDigest"]==qualification["heldoutAssessmentDigest"]||
    qualification["selectionEvaluationSourceDigest"]==qualification["heldoutEvaluationSourceDigest"]{return None;}
 let reports=prior["actualOriginalNumericalContextBranches"].as_array()?;
 let plain=reports.iter().find(|r|r["branch"]=="current-original-only"&&r["complete"]==true&&r["actualInferencePrefixSha256"]==hash(b""))?;
 let contextual=reports.iter().find(|r|r["branch"]=="exact-context-conditioned"&&r["complete"]==true&&
    r["actualOriginalContextSourcePins"].as_array().is_some_and(|p|!p.is_empty())&&pin(&r["actualInferencePrefixSha256"]))?;
 let source=&prior["currentOriginalTextSha256"];
 let valid=|r:&Value|r["schema"]=="asterion.control.frozen-latent-original-context-association/1"&&
    &r["actualCurrentOriginalTextSha256"]==source&&r["actualIndependentlyReviewedLatentCompetence"]==true&&
    r["actualContextAssociationOnlyNotSemanticMeaning"]==true&&r["actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction"]==true&&
    r["worldFactsAsserted"]==false&&r["externalEffectsAuthorized"]==false&&pin(&r["actualComparableOriginalTokenCohortDigest"]);
 let a=&plain["actualFrozenLatentCurrentTextEvidence"];let b=&contextual["actualFrozenLatentCurrentTextEvidence"];
 if !valid(a)||!valid(b)||a["actualComparableOriginalTokenCohortDigest"]!=b["actualComparableOriginalTokenCohortDigest"]||
    a["actualCurrentOriginalTargetTokensRanked"]!=b["actualCurrentOriginalTargetTokensRanked"]{return None;}
 let n=a["actualCurrentOriginalTargetTokensRanked"].as_u64()?;
 let changed=a["actualLatentDistributionChangedTargets"].as_u64()?.max(b["actualLatentDistributionChangedTargets"].as_u64()?);
 if n==0||changed==0||changed>n{return None;}
 let ai=a["actualIntegratedMeanCrossEntropy"].as_f64()?;let bi=b["actualIntegratedMeanCrossEntropy"].as_f64()?;
 let asuffix=a["actualExactSuffixMeanCrossEntropy"].as_f64()?;let bsuffix=b["actualExactSuffixMeanCrossEntropy"].as_f64()?;
 if [ai,bi,asuffix,bsuffix].iter().any(|x|!x.is_finite()||*x<0.){return None;}
 let conditional=ai-bi;let incremental=(bsuffix-bi)-(asuffix-ai);
 // Require agreement of the integrated and isolated latent direction.
 // No finite observed probability variation is treated as semantic proof.
 let strength=if conditional>0.&&incremental>0.{conditional.min(incremental)}else if conditional<0.&&incremental<0.{(-conditional).min(-incremental)}else{0.};
 let selected=if branch=="current-original-only"&&plain["actualInferencePrefixSha256"]==prefix{conditional<0.}
    else if branch=="exact-context-conditioned"&&contextual["actualInferencePrefixSha256"]==prefix{conditional>0.}
    else{return None;};
 if strength<=0.||!selected{return None;}
 Some(json!({"actualNativeContextAssociationSearchPriority":strength,"actualReviewQualification":qualification,
   "actualOriginalComparableCohortDigest":a["actualComparableOriginalTokenCohortDigest"],"actualOriginalComparableTargetCount":n,
   "actualIntegratedContextConditioningGain":conditional,"actualLatentSpecificContextDifferential":incremental,
   "actualCurrentOnlyLoss":ai,"actualExactContextLoss":bi,"actualCurrentOnlySuffixLoss":asuffix,"actualExactContextSuffixLoss":bsuffix,
   "actualOriginalContextAssociationOnly":true,"actualSeedSourceOnlyNotPooled":true,"actualContextSpecificGeneralizationQualified":false,
   "actualContextTruthEstablished":false,"externalEffectsAuthorized":false}))
}
fn latent_priority(row:&Value)->f64{row["actualFrozenLatentContextAgendaEvidence"]["actualNativeContextAssociationSearchPriority"].as_f64().filter(|v|v.is_finite()).unwrap_or(0.)}
/// The same current original target AND right-context cohort is compared
/// under competing left histories. Both the causal and learned observed
/// context representations must agree. Neither can establish discourse
/// truth or remove another interpretation.
fn observed_context_order(prior:&Value,branch:&str,prefix:&str)->Option<Value>{
 let qualification=&prior["actualReviewedObservedContextQualification"];
 let pin=|v:&Value|v.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()));
 if qualification["schema"]!="asterion.control.reviewed-observed-context-qualification/1"||qualification["exactCheckpointSha256"]!=prior["exactCheckpointSha256"]||!pin(&qualification["exactCheckpointSha256"])||
    qualification["actualOriginalSelectionAndHeldSourceDisjoint"]!=true||qualification["actualOriginalMaskedTargetEvidenceOnly"]!=true||qualification["candidateActivated"]!=false||qualification["externalEffectsAuthorized"]!=false||
    !qualification["actualQualifiedOriginalPrecedingContextLanguages"].as_array().is_some_and(|a|a.contains(&prior["sourceLanguage"]))||
    !["selectionAssessmentDigest","heldoutAssessmentDigest","selectionEvaluationSourceDigest","heldoutEvaluationSourceDigest"].iter().all(|k|pin(&qualification[*k]))||
    qualification["selectionAssessmentDigest"]==qualification["heldoutAssessmentDigest"]||qualification["selectionEvaluationSourceDigest"]==qualification["heldoutEvaluationSourceDigest"]{return None;}
 let reports=prior["actualOriginalNumericalContextBranches"].as_array()?;
 let plain=reports.iter().find(|r|r["branch"]=="current-original-only"&&r["complete"]==true&&r["actualInferencePrefixSha256"]==hash(b""))?;
 let contextual=reports.iter().find(|r|r["branch"]=="exact-context-conditioned"&&r["complete"]==true&&r["actualOriginalContextSourcePins"].as_array().is_some_and(|p|!p.is_empty())&&pin(&r["actualInferencePrefixSha256"]))?;
 let valid=|r:&Value|r["schema"]=="asterion.control.frozen-observed-original-context-association/1"&&r["actualCurrentOriginalTextSha256"]==prior["currentOriginalTextSha256"]&&r["actualIndependentlyReviewedOriginalContextCompetence"]==true&&r["actualObservedRightContextAnchoredToCurrentTextNotEarlierPrefix"]==true&&r["actualTargetWithheldFromBothDirections"]==true&&r["actualContextAssociationOnlyNotSemanticMeaning"]==true&&r["actualOriginalObservedRoleBoundaryCohortNotWholeTextPrediction"]==true&&r["worldFactsAsserted"]==false&&r["externalEffectsAuthorized"]==false&&pin(&r["actualComparableOriginalTokenAndRightContextCohortDigest"]);
 let a=&plain["actualFrozenObservedContextCurrentTextEvidence"];let b=&contextual["actualFrozenObservedContextCurrentTextEvidence"];
 if !valid(a)||!valid(b)||a["actualComparableOriginalTokenAndRightContextCohortDigest"]!=b["actualComparableOriginalTokenAndRightContextCohortDigest"]||a["actualCurrentOriginalTargetTokensRanked"]!=b["actualCurrentOriginalTargetTokensRanked"]{return None;}
 let n=a["actualCurrentOriginalTargetTokensRanked"].as_u64()?;if n==0{return None;}
 let ac=a["actualCausalOnlyMeanCrossEntropy"].as_f64()?;let bc=b["actualCausalOnlyMeanCrossEntropy"].as_f64()?;let am=a["actualObservedBidirectionalMeanCrossEntropy"].as_f64()?;let bm=b["actualObservedBidirectionalMeanCrossEntropy"].as_f64()?;
 if [ac,bc,am,bm].iter().any(|x|!x.is_finite()||*x<0.){return None;}
 let causal=ac-bc;let observed=am-bm;let strength=if observed>0.&&causal>0.{observed.min(causal)}else if observed<0.&&causal<0.{(-observed).min(-causal)}else{0.};
 let selected=if branch=="current-original-only"&&plain["actualInferencePrefixSha256"]==prefix{observed<0.}else if branch=="exact-context-conditioned"&&contextual["actualInferencePrefixSha256"]==prefix{observed>0.}else{return None;};
 if strength<=0.||!selected{return None;}
 Some(json!({"actualNativeContextAssociationSearchPriority":strength,"actualReviewQualification":qualification,"actualOriginalComparableTokenAndRightContextCohortDigest":a["actualComparableOriginalTokenAndRightContextCohortDigest"],"actualOriginalComparableTargetCount":n,"actualCausalContextConditioningGain":causal,"actualObservedBidirectionalContextConditioningGain":observed,"actualSameCurrentOriginalRightEvidenceAcrossContextBranches":true,"actualOriginalContextAssociationOnly":true,"actualSeedSourceOnlyNotPooled":true,"actualContextSpecificGeneralizationQualified":false,"actualContextTruthEstablished":false,"externalEffectsAuthorized":false}))
}
fn observed_priority(row:&Value)->f64{row["actualFrozenObservedContextAgendaEvidence"]["actualNativeContextAssociationSearchPriority"].as_f64().filter(|v|v.is_finite()).unwrap_or(0.)}
fn association_priority(row:&Value)->f64{if row["actualContextAssociationMechanismsDisagree"]==true{0.}else{latent_priority(row).max(observed_priority(row))}}
fn association_conflict(prior:&Value,branch:&str,latent:&Option<Value>,observed:&Option<Value>)->bool{
 if latent.is_none()&&observed.is_none(){return false;}
 let other=if branch=="current-original-only"{"exact-context-conditioned"}else if branch=="exact-context-conditioned"{"current-original-only"}else{return false;};
 let Some(prefix)=prior["actualOriginalNumericalContextBranches"].as_array().into_iter().flatten().find(|r|r["branch"]==other&&r["complete"]==true).and_then(|r|r["actualInferencePrefixSha256"].as_str())else{return false;};
 latent.is_some()&&observed_context_order(prior,other,prefix).is_some()||observed.is_some()&&latent_context_order(prior,other,prefix).is_some()
}

pub(super) fn augment(model:&StructureModel,text:&str,full:&str,offset:usize,receipts:&[Value],width:usize,maximum_graphs:usize,memory:u64,mut base:Value,c:&AtomicBool)->Result<Value>{
 if receipts.is_empty()||width==0||maximum_graphs==0||full.get(offset..offset.saturating_add(text.len()))!=Some(text){return Ok(base);}let tokens=tokenize(text,model,memory,c)?;if tokens.is_empty(){return Ok(base);}
 let source_tokens=tokens.iter().enumerate().map(|(i,token)|((token.start.saturating_add(offset)as u64,token.end.saturating_add(offset)as u64),i+1)).collect::<TokenIndex>();let extent=(serde_json::to_vec(&base).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);let per_state=(tokens.len()as u64).saturating_mul(192).saturating_add(4096);let minimum=per_state.saturating_mul(width as u64).saturating_mul(width as u64).saturating_add((tokens.len()as u64).saturating_mul(width as u64).saturating_mul(maximum_graphs as u64).saturating_mul(1024)).saturating_add(1<<20);let mut retained=extent;let mut reviewed=0usize;let mut deferred=0usize;let mut admitted=0usize;let mut unresolved=Vec::new();let full_pin=hash(full.as_bytes());let originals=base["hypotheses"].as_array().cloned().unwrap_or_default();let mut seen=originals.iter().map(|r|actual_graph_key(&r["graph"])).collect::<BTreeSet<_>>();seen.insert(actual_graph_key(&base["originalGreedyStructure"]));let mut extra=Vec::new();
 // Role priors from different exact context hypotheses are not a
 // single conjunction. Each competing contextual branch receives an
 // independent grammar search against the same original language model.
 let mut branch_receipts=vec![];let branch_budget=memory.saturating_sub(retained).saturating_sub(minimum)/3;let mut branch_extent=0u64;
 for receipt in receipts{cancelled(c)?;let prior=&receipt["actualCurrentQualifiedNativeRoleProjection"];
  if prior["schema"]!="asterion.control.native-qualified-source-role-priors/1"||prior["sourceLanguage"]!=model.language||prior["currentOriginalTextSha256"]!=full_pin||prior["worldFactsAsserted"]!=false||prior["candidateActivated"]!=false||prior["weightsUpdated"]!=false||prior["externalEffectsAuthorized"]!=false||!receipt["sourceRoot"].as_str().is_some_and(|v|v.starts_with("reviewed-work:")){continue;}
  let Some(qualified)=prior["actualIndependentlyQualifiedRoleLabels"].as_array()else{continue;};
  let mut branches=BTreeMap::<(String,String,String),Vec<&Value>>::new();
  for row in prior["actualQualifiedNativeRolePriors"].as_array().into_iter().flatten(){cancelled(c)?;let branch=row["actualInferenceContextBranch"].as_str().unwrap_or("legacy-current-only");if branch=="caller-supplied-context"||!qualified.contains(&row["actualPredictedOriginalStructuralRole"]){continue;}
   let Some((_,factor))=exact_factor(row,offset,offset.saturating_add(text.len()),&source_tokens,full)else{continue;};
   let prefix=row["actualInferencePrefixSha256"].as_str().unwrap_or("");branches.entry((branch.into(),prefix.into(),factor.scope().into())).or_default().push(row);
  }
  for ((branch,prefix,factor_scope),rows) in branches{cancelled(c)?;
   let context=prior["actualOriginalNumericalContextBranches"].as_array().into_iter().flatten().find(|r|r["branch"]==branch&&r["actualInferencePrefixSha256"]==prefix&&r["complete"]==true).map(|r|&r["actualOriginalContextSourcePins"]);
   if branch=="exact-context-conditioned"&&context.and_then(Value::as_array).is_none_or(|v|v.is_empty()){continue;}
   // Compact current-search projection, not a second assessment or a
   // serialized clone of the independently reviewed host Work receipt.
   let latent=latent_context_order(prior,&branch,&prefix);let observed=observed_context_order(prior,&branch,&prefix);let conflict=association_conflict(prior,&branch,&latent,&observed);
   let b=json!({"sourceRoot":receipt["sourceRoot"],"sourceRevision":receipt["sourceRevision"],"sourceSha256":receipt["sourceSha256"],
    "actualCurrentQualifiedNativeRoleProjection":{"schema":prior["schema"],"sourceLanguage":prior["sourceLanguage"],"currentOriginalTextSha256":prior["currentOriginalTextSha256"],
     "exactCheckpointSha256":prior["exactCheckpointSha256"],"worldFactsAsserted":false,"candidateActivated":false,"weightsUpdated":false,"externalEffectsAuthorized":false,
     "actualIndependentlyQualifiedRoleLabels":rows.iter().filter_map(|r|r["actualPredictedOriginalStructuralRole"].as_str()).collect::<BTreeSet<_>>(),"actualQualifiedNativeRolePriors":rows},
    "actualNumericalInferenceContextBranch":branch,"actualNumericalInferencePrefixSha256":prefix,"actualNumericalInferenceRoleFactorBranch":factor_scope,
    "actualOriginalContextSourcePins":context,"actualInternalOriginalRoleSearchProjectionOnly":true,
    "actualFrozenLatentContextAgendaEvidence":latent,"actualFrozenObservedContextAgendaEvidence":observed,"actualContextAssociationMechanismsDisagree":conflict});
   let charge=(serde_json::to_vec(&b).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);
   if branch_extent.saturating_add(charge)>branch_budget{deferred=deferred.saturating_add(1);continue;}
   branch_extent+=charge;branch_receipts.push(b);
  }
 }
 retained=retained.saturating_add(branch_extent);
 let combine_budget=(memory.saturating_sub(retained).saturating_sub(minimum)/3).min(memory/8);
 let (mut combined,composition_deferred)=compatible_branch_hypotheses(&branch_receipts,&model.language,&full_pin,offset,offset.saturating_add(text.len()),&source_tokens,full,combine_budget,c)?;
 let combined_count=combined.len();for proposal in &combined{retained=retained.saturating_add((serde_json::to_vec(proposal).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4));}
 // Conjunctive search can find structures no separate factor produced.
 // Run its strongest source-bound alternatives while reserving individual
 // branches and the original grammar; all original paths remain eligible.
 let individual_count=branch_receipts.len();
 let association_branches=branch_receipts.iter().filter(|r|latent_priority(r)>0.&&r["actualContextAssociationMechanismsDisagree"]!=true).count();
 let observed_branches=branch_receipts.iter().filter(|r|observed_priority(r)>0.&&r["actualContextAssociationMechanismsDisagree"]!=true).count();
 let competing_associations=branch_receipts.iter().filter(|r|r["actualContextAssociationMechanismsDisagree"]==true).count();
 combined.sort_by(|a,b|association_priority(b).total_cmp(&association_priority(a)));
 branch_receipts.sort_by(|a,b|association_priority(b).total_cmp(&association_priority(a)));
 let mut composed=combined.into_iter();let mut individual=branch_receipts.into_iter();let mut balanced=Vec::new();loop{let a=composed.next();let b=individual.next();if a.is_none()&&b.is_none(){break;}balanced.extend(a);balanced.extend(b);}
 let branch_receipts=balanced;
 for receipt in &branch_receipts{cancelled(c)?;let prior=&receipt["actualCurrentQualifiedNativeRoleProjection"];if prior["schema"]!="asterion.control.native-qualified-source-role-priors/1"||prior["sourceLanguage"]!=model.language||prior["currentOriginalTextSha256"]!=full_pin||prior["worldFactsAsserted"]!=false||prior["candidateActivated"]!=false||prior["weightsUpdated"]!=false||prior["externalEffectsAuthorized"]!=false{continue;}let Some(source)=receipt["sourceRoot"].as_str().filter(|v|v.starts_with("reviewed-work:"))else{continue;};let Some(labels)=prior["actualIndependentlyQualifiedRoleLabels"].as_array()else{continue;};let labels=receipt["actualCompatibleRoleConstraintLabels"].as_array().unwrap_or(labels);let mut priors=BTreeMap::new();let mut conflicting=false;
  for row in receipt["actualCompatibleRoleConstraintRows"].as_array().or_else(||prior["actualQualifiedNativeRolePriors"].as_array()).into_iter().flatten(){
   let Some((key,factor))=exact_factor(row,offset,offset.saturating_add(text.len()),&source_tokens,full)else{continue;};
   if !labels.contains(&row["actualPredictedOriginalStructuralRole"]){continue;}
   let factor_scope=factor.scope();if receipt["actualNumericalInferenceRoleFactorBranch"]!=factor_scope&&receipt["actualNumericalInferenceRoleFactorBranch"]!="composed-role-factors"{continue;}
   let Some(&index)=source_tokens.get(&key.0)else{continue;};
   if !priors.entry(index).or_insert_with(Prior::default).admit(factor){conflicting=true;}
  }
  if priors.is_empty(){continue;}reviewed+=1;if conflicting{unresolved.push(json!({"sourceRoot":source,"reason":"competing-role-labels-for-one-exact-original-token"}));continue;}let best_existing=std::iter::once(&base["originalGreedyStructure"]).chain(originals.iter().map(|r|&r["graph"])).map(|graph|{let(y,n,_)=observations(graph,&priors);(y,n)}).max_by(|a,b|a.0.cmp(&b.0).then(b.1.cmp(&a.1))).unwrap_or((0,0));let facet_count=priors.values().map(Prior::count).sum::<usize>();if best_existing.0==facet_count{continue;}
  if retained.saturating_add(minimum)>memory{deferred+=1;continue;}reserve_syntax_workspace(memory,retained.saturating_add(minimum));let available=memory.saturating_sub(retained).saturating_sub(minimum);let mut index=PackedFeatureIndex::new((available/512).min(32768)as usize,(available/4).min(4<<20));let tagged=assignments(model,&tokens,&priors,width,c)?;let mut candidates=Vec::<(usize,usize,f64,Tagged,Guided)>::new();for row in tagged{for tree in guided_parse(model,&tokens,&row.tags,&priors,width,&mut index,c)?{let score=row.score+tree.parse.score;candidates.push((tree.matches,tree.conflicts,score,row.clone(),tree));}}candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(b.2.total_cmp(&a.2)));let mut actual=0;
  for(_,_,score,tags,tree)in candidates{cancelled(c)?;if actual>=maximum_graphs{break;}let mut graph=render_structure(model,text,&tokens,&tags.tags,&tree.parse.state,&tree.parse.margins,c)?;let(yes,no,witnesses)=observations(&graph,&priors);if yes<best_existing.0||yes==best_existing.0&&no>=best_existing.1||yes==0{continue;}let key=actual_graph_key(&graph);if seen.contains(&key){continue;}let proof=json!({"sourceRoot":source,"sourceRevision":receipt["sourceRevision"],"sourceSha256":receipt["sourceSha256"],"exactCheckpointSha256":prior["exactCheckpointSha256"],"actualOriginalFullSourceSha256":full_pin,"actualNumericalInferenceContextBranch":receipt["actualNumericalInferenceContextBranch"],"actualNumericalInferenceRoleFactorBranch":receipt["actualNumericalInferenceRoleFactorBranch"],"actualNumericalInferencePrefixSha256":receipt["actualNumericalInferencePrefixSha256"],"actualOriginalContextSourcePins":receipt["actualOriginalContextSourcePins"],"exactCurrentSourceScope":[offset,offset+text.len()],"actualIndependentRoleAgreementCount":yes,"actualCompetingRoleCount":no,"actualCountsUniqueQualifiedRoleFacets":true,"actualIndependentRoleConstraintWitnessCount":witnesses.len(),"actualIndependentComponentScopes":receipt["actualIndependentComponentScopes"],"actualComposedJointRoleIndependentlyQualified":false,"actualRoleConstraintWitnesses":witnesses,"actualContributingRoleSources":receipt["actualContributingRoleSources"],"actualFrozenLatentContextAgendaEvidence":receipt["actualFrozenLatentContextAgendaEvidence"],"actualFrozenObservedContextAgendaEvidence":receipt["actualFrozenObservedContextAgendaEvidence"],"actualContextAssociationMechanismsDisagree":receipt["actualContextAssociationMechanismsDisagree"],"actualCombinedModelIndependentlyQualified":false,"actualOriginalNativeGrammarScoresUnmodified":true,"actualRoleTruthEstablished":false,"externalEffectsAuthorized":false});graph["actualQualifiedRoleSearchEvidence"]=proof;let row=json!({"graph":graph,"tagLogScore":tags.score,"transitionLogScore":tree.parse.score,"jointRelativeLogScore":score,"transitionSteps":tree.parse.steps,"actualCurrentIndependentlyQualifiedRoleSearch":true,"actualQualifiedRoleSearchSource":{"sourceRoot":source,"sourceRevision":receipt["sourceRevision"],"sourceSha256":receipt["sourceSha256"],"exactCheckpointSha256":prior["exactCheckpointSha256"],"actualOriginalFullSourceSha256":full_pin,"actualNumericalInferenceContextBranch":receipt["actualNumericalInferenceContextBranch"],"actualNumericalInferenceRoleFactorBranch":receipt["actualNumericalInferenceRoleFactorBranch"],"actualNumericalInferencePrefixSha256":receipt["actualNumericalInferencePrefixSha256"],"actualOriginalContextSourcePins":receipt["actualOriginalContextSourcePins"],"exactCurrentSourceScope":[offset,offset+text.len()]},"actualIndependentRoleAgreementCount":yes,"actualCompetingRoleCount":no,"actualCountsUniqueQualifiedRoleFacets":true,"actualIndependentRoleConstraintWitnessCount":witnesses.len(),"actualIndependentComponentScopes":receipt["actualIndependentComponentScopes"],"actualComposedJointRoleIndependentlyQualified":false,"actualRoleConstraintWitnesses":witnesses,"actualContributingRoleSources":receipt["actualContributingRoleSources"],"actualFrozenLatentContextAgendaEvidence":receipt["actualFrozenLatentContextAgendaEvidence"],"actualFrozenObservedContextAgendaEvidence":receipt["actualFrozenObservedContextAgendaEvidence"],"actualContextAssociationMechanismsDisagree":receipt["actualContextAssociationMechanismsDisagree"],"actualCombinedModelIndependentlyQualified":false,"actualOriginalNativeGrammarScoresUnmodified":true,"actualRoleTruthEstablished":false,"meaningEstablished":false,"externalEffectsAuthorized":false});let bytes=(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);if retained.saturating_add(bytes)>memory.saturating_sub(minimum){deferred+=1;break;}retained+=bytes;seen.insert(key);actual+=1;admitted+=1;extra.push(row);}
  if actual==0{unresolved.push(json!({"sourceRoot":source,"actualOriginalRoleConstraintCount":facet_count,"actualBestIncumbentRoleAgreement":best_existing.0,"reason":"no-new-complete-independently-scored-native-grammar-alternative"}));}
 }
 if let Some(rows)=base["hypotheses"].as_array_mut(){rows.extend(extra);}base["actualQualifiedRoleConditionedGrammarSearch"]=json!({"originalGrammarAlternativesPreserved":true,"actualIndependentRoleSourceBranchesReviewed":reviewed,"actualDistinctNumericalContextBranches":individual_count,"actualCompatibleCrossRevisionRoleHypotheses":combined_count,"actualIndependentFactorConjunctionSearch":true,"actualOriginalCurrentLatentAgendaPriorityBranches":association_branches,"actualOriginalCurrentObservedContextAgendaPriorityBranches":observed_branches,"actualConflictingContextAssociationsRetainedWithoutPriority":competing_associations,"actualLatentAgendaDoesNotReplaceOriginalScores":true,"actualDeferredFactorConjunctionFrontierExtent":composition_deferred,"actualContextualBranchesNotConjoined":true,"actualAdditionalNativeGrammarAlternatives":admitted,"actualDeferredSourceBranches":deferred,"actualUnresolvedSourceRoleConstraints":unresolved,"actualRoleTruthEstablished":false,"meaningEstablished":false,"externalEffectsAuthorized":false});Ok(base)
}
