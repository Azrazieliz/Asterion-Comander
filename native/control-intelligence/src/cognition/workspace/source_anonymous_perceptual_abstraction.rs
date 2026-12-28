//! Unnamed perceptual concept formation by agreement of independently
//! measured intrinsic and relational source evidence. Exact root/raster
//! groups are partitioned before concept discovery. Cross-view agreement on
//! unseen source groups is an unsupervised structural qualification proxy,
//! not a manually supplied class label or proof of a physical object class.
use super::*;
type Model=BTreeMap<String,f64>;
const SCHEMA:&str="asterion.control.source-anonymous-dual-view-concept-abstraction/1";
fn intrinsic(f:&str)->bool{f.starts_with("part:")||f.starts_with("appearance:")||f.starts_with("shape:")}
fn contextual(f:&str)->bool{f.starts_with("relation:")}
fn pin(v:&Value)->String{asterion_store::persistence::hash(&serde_json::to_vec(v).unwrap_or_default())}
fn nonduplicate(a:&Region,b:&Region)->bool{a.pin!=b.pin||a.scope!=b.scope||inter(a.b,b.b)/area(a.b).max(area(b.b))<0.80}
fn useful(r:&Region)->bool{r.features.iter().filter(|x|intrinsic(x)).count()>=2&&r.features.iter().filter(|x|contextual(x)).count()>=1&&r.features.iter().any(|x|x.starts_with("part:")||x.starts_with("appearance:"))}
fn enough(r:&Region,family:fn(&str)->bool)->bool{r.features.iter().filter(|x|family(x)).count()>=2}
fn group_keys(rs:&[Region],group:&[usize])->BTreeSet<String>{
 let mut keys=BTreeSet::new();for &i in group{let r=&rs[i];keys.insert(format!("raster:{}",r.pin));for m in &r.node.measurements{if m["kind"]=="source-presentation-time-interval-us"{if let Some(v)=m["sourceTimelineReceiptSha256"].as_str().filter(|x|valid_pin(x)){keys.insert(format!("timeline:{v}"));}}}}keys
}
fn source_groups(rs:&[Region],incomplete:&BTreeSet<(String,String)>)->BTreeMap<String,Vec<usize>>{
 let mut groups=BTreeMap::<String,Vec<usize>>::new();
 for(i,r)in rs.iter().enumerate(){if !useful(r)||incomplete.contains(&(r.scope.clone(),r.pin.clone())){continue;}groups.entry(r.node.source.clone()).or_default().push(i);}
 groups.retain(|_,v|v.iter().enumerate().any(|(i,&a)|v.iter().skip(i+1).any(|&b|nonduplicate(&rs[a],&rs[b]))));
 // A repeated exact raster or source presentation clock under another
 // projection root cannot independently qualify the same abstraction.
 let mut used=BTreeSet::new();groups.retain(|_,group|{let keys=group_keys(rs,group);if !used.is_disjoint(&keys){used.extend(keys);return false;}used.extend(keys);true});groups
}
fn weights(rs:&[Region],fit:&[Vec<usize>])->Model{
 let mut sources=BTreeMap::<String,usize>::new();for group in fit{let seen=group.iter().flat_map(|&i|rs[i].features.iter().cloned()).collect::<BTreeSet<_>>();for f in seen{*sources.entry(f).or_default()+=1;}}
 sources.into_iter().filter(|(_,n)|*n>=2).map(|(f,n)|(f,0.65+((fit.len()+1)as f64/(n+1)as f64).ln())).collect()
}
fn similarity(a:&Region,b:&Region,w:&Model,which:fn(&str)->bool)->f64{
 let both=a.features.intersection(&b.features).filter(|x|which(x)).filter_map(|x|w.get(x)).sum::<f64>();let either=a.features.union(&b.features).filter(|x|which(x)).filter_map(|x|w.get(x)).sum::<f64>();if either>0.{both/either}else{0.}
}
fn score(r:&Region,m:&Model)->f64{let all=m.values().sum::<f64>();if all<=0.{return 0.;}m.iter().filter(|(f,_)|r.features.contains(*f)).map(|(_,w)|w).sum::<f64>()/all}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn leading_pair(rs:&[Region],seed:usize,group:&[usize],w:&Model,work:&mut u64)->Option<usize>{
 let mut ratings=vec![];for &j in group{if !charge(work,1){return None;}if !enough(&rs[j],intrinsic)||!enough(&rs[j],contextual){continue;}let a=similarity(&rs[seed],&rs[j],w,intrinsic);let b=similarity(&rs[seed],&rs[j],w,contextual);ratings.push((a.min(b),a,b,j));}
 ratings.sort_by(|a,b|b.0.total_cmp(&a.0).then((b.1+b.2).total_cmp(&(a.1+a.2))));let &(best,a,b,id)=ratings.first()?;
 let runner=ratings.iter().skip(1).find(|r|nonduplicate(&rs[id],&rs[r.3]))?;if best<0.32||best-runner.0<0.055{return None;}
 let rivals=ratings.iter().skip(1).filter(|r|nonduplicate(&rs[id],&rs[r.3])).collect::<Vec<_>>();if rivals.iter().any(|r|r.1>a+0.07||r.2>b+0.07){return None;}Some(id)
}
fn derive_view(rs:&[Region],members:&[usize],fit:&[Vec<usize>],w:&Model,family:fn(&str)->bool,work:&mut u64)->Model{
 let mut support=BTreeMap::<String,usize>::new();for &i in members{for f in rs[i].features.iter().filter(|x|family(x)){*support.entry(f.clone()).or_default()+=1;}}
 let mut out=Model::new();for (f,n)in support{if n<2||n*3<members.len()*2{continue;}let mut alt=0usize;let mut present=0usize;for &id in members{let target=&rs[id];for &j in fit.iter().flatten(){let r=&rs[j];if r.node.source!=target.node.source||!nonduplicate(r,target){continue;}if !charge(work,1){return Model::new();}alt+=1;present+=usize::from(r.features.contains(&f));}}
 if alt<2||present*5>alt*3{continue;}let contrast=(n as f64/members.len()as f64-present as f64/alt as f64).max(0.);if contrast>=0.15{out.insert(f.clone(),w.get(&f).copied().unwrap_or(1.)*contrast);}
 }out
}
fn rank(rs:&[Region],group:&[usize],m:&Model,family:fn(&str)->bool,work:&mut u64)->Option<(usize,f64,f64,usize)>{
 let mut rows=vec![];for &i in group{if !charge(work,1){return None;}if enough(&rs[i],family){rows.push((score(&rs[i],m),i));}}
 rows.sort_by(|a,b|b.0.total_cmp(&a.0));let &(top,i)=rows.first()?;let distinct=rows.iter().skip(1).filter(|(_,j)|nonduplicate(&rs[i],&rs[*j])).collect::<Vec<_>>();let runner=distinct.first()?.0;Some((i,top,runner,distinct.len()))
}
fn agreement(rs:&[Region],group:&[usize],a:&Model,b:&Model,work:&mut u64)->Option<(usize,Value,bool)>{
 let (i,x,x2,nx)=rank(rs,group,a,intrinsic,work)?;let (j,y,y2,ny)=rank(rs,group,b,contextual,work)?;let same=i==j||!nonduplicate(&rs[i],&rs[j]);let accepted=same&&x>=0.65&&y>=0.65&&x-x2>=0.12&&y-y2>=0.12;
 Some((i,json!({"actualIntrinsicLeadingOriginalRegion":region_witness(&rs[i]),"actualRelationalContextLeadingOriginalRegion":region_witness(&rs[j]),"actualIntrinsicAgreementScores":[x,x2],"actualContextAgreementScores":[y,y2],"actualDistinctIntrinsicAndContextRivalCounts":[nx,ny],"conditionalIndependentlyRankedSourceRegionsAgree":same,"conditionalIndependentViewDistinctSourceSupport":accepted}),accepted))
}
fn model(v:&Value)->Option<Model>{let m:Model=serde_json::from_value(v.clone()).ok()?;(!m.is_empty()&&m.values().all(|x|x.is_finite()&&*x>0.)).then_some(m)}
fn model_valid(v:&Value)->bool{if v["qualifiedAnonymousSourceStructureAbstraction"]!=true{return false;}let mut sealed=v.clone();let Some(o)=sealed.as_object_mut()else{return false;};let Some(id)=o.remove("actualAnonymousConceptSha256")else{return false;};id==pin(&sealed)}
fn concept_overlap(a:&Value,b:&Value)->bool{let set0=|v:&Value,key:&str|v[key].as_object().into_iter().flat_map(|x|x.keys().cloned()).collect::<BTreeSet<_>>();for key in ["frozenOriginalIntrinsicFeatures","frozenOriginalRelationalContextFeatures"]{let x=set0(a,key);let y=set0(b,key);if x.is_empty()||y.is_empty()||x.intersection(&y).count()*10<x.union(&y).count()*8{return false;}}true}
pub(super) fn analyze(s:&Interaction,rs:&[Region],incomplete:&BTreeSet<(String,String)>,prior:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let groups=source_groups(rs,incomplete);let mut work=grant["work"].as_u64().unwrap_or(10000).saturating_mul(4);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bytes=0u64;let mut retained=vec![];let mut transfers=vec![];let mut prior_deferred=false;let mut roots=BTreeSet::<String>::new();
 // Frozen propositions are retained only while their original source evidence
 // remains valid, and applications exclude every prior fit/qualification root
 // and raster pin. No current source participates in its own concept fitting.
 for record in prior["qualifiedAnonymousSourceAbstractions"].as_array().into_iter().flatten(){stop(c)?;if !model_valid(record)||!refs_valid(s,&record["actualPriorSourceFactDigestReferences"]){continue;}let size=crate::cognition::engineering::resident_bytes(record)?.saturating_mul(2);if bytes.saturating_add(size)>memory/14{prior_deferred=true;continue;}bytes+=size;let fit_roots=set(&record["actualOriginalSourceRoots"]);let fit_pins=set(&record["actualOriginalRasterPins"]);let fit_group_keys=set(&record["actualOriginalIndependentSourceGroupingKeys"]);roots.extend(fit_roots.iter().cloned());
 let(Some(a),Some(b))=(model(&record["frozenOriginalIntrinsicFeatures"]),model(&record["frozenOriginalRelationalContextFeatures"]))else{continue;};
 for(root,group)in &groups{if fit_roots.contains(root)||group.iter().any(|&i|fit_pins.contains(&rs[i].pin))||!fit_group_keys.is_disjoint(&group_keys(rs,group)){continue;}if let Some((_,row,pass))=agreement(rs,group,&a,&b,&mut work){if pass{roots.insert(root.clone());transfers.push(json!({"actualPreviouslyQualifiedAnonymousConceptSha256":record["actualAnonymousConceptSha256"],"actualNewIndependentOriginalSourceRoot":root,"actualFrozenConceptTransferWitness":row,"conditionalOriginalSourceConceptRecurrenceSupported":true,"physicalIdentityOrCategoryNameEstablished":false}));}}}
 retained.push(record.clone());
 }
 let mut observations=vec![];let mut candidate_count=0usize;let mut ordered=groups.iter().map(|(k,v)|(pin(&json!(["anonymous-perceptual-source-separation/1",k])),k,v)).collect::<Vec<_>>();ordered.sort_by(|a,b|a.0.cmp(&b.0));
 if ordered.len()>=4&&work>0{
 let split=ordered.len().saturating_mul(2)/3;let (fit0,held)=ordered.split_at(split);let fit=fit0.iter().map(|(_,_,v)|(*v).clone()).collect::<Vec<_>>();let w=weights(rs,&fit);let mut seen=BTreeSet::new();
 for(group_no,group)in fit.iter().enumerate(){for &seed in group{stop(c)?;if work==0{break;}if !enough(&rs[seed],intrinsic)||!enough(&rs[seed],contextual){continue;}let mut members=vec![seed];for (j,other)in fit.iter().enumerate(){if j==group_no{continue;}if let Some(candidate)=leading_pair(rs,seed,other,&w,&mut work){if leading_pair(rs,candidate,group,&w,&mut work).is_some_and(|back|!nonduplicate(&rs[seed],&rs[back])){members.push(candidate);}}}if members.len()<2||members.len()*3<fit.len()*2{continue;}members.sort_unstable();if !seen.insert(members.clone()){continue;}
 let a=derive_view(rs,&members,&fit,&w,intrinsic,&mut work);let b=derive_view(rs,&members,&fit,&w,contextual,&mut work);if a.len()<2||b.len()<2||!a.keys().any(|x|x.starts_with("appearance:")||x.starts_with("part:"))||work==0{continue;}candidate_count+=1;
 // Model is frozen from fit sources before the disjoint qualification
 // source ranking is computed. A single shared nearest association is not
 // enough: both independent views must select the same measured region.
 let mut fit_ok=true;for &i in &members{let Some(group)=fit.iter().find(|g|g.contains(&i))else{fit_ok=false;break;};if !agreement(rs,group,&a,&b,&mut work).is_some_and(|(j,_,ok)|ok&&!nonduplicate(&rs[i],&rs[j])){fit_ok=false;break;}}if !fit_ok{continue;}
 let mut check_rows=vec![];let mut pass_count=0usize;let mut checked_roots=BTreeSet::<String>::new();let mut checked_pins=BTreeSet::<String>::new();for (_,root,group)in held{stop(c)?;if let Some((_,row,pass))=agreement(rs,group,&a,&b,&mut work){pass_count+=usize::from(pass);check_rows.push(row);}checked_roots.insert((*root).clone());checked_pins.extend(group.iter().map(|&i|rs[i].pin.clone()));}
 if pass_count<2||pass_count!=held.len(){continue;}
 let mut evidence_roots=checked_roots;for(_,root,_)in fit0{evidence_roots.insert((*root).clone());}let mut evidence_pins=checked_pins;for group in &fit{evidence_pins.extend(group.iter().map(|&i|rs[i].pin.clone()));}let evidence_keys=ordered.iter().flat_map(|(_,_,ids)|group_keys(rs,ids)).collect::<BTreeSet<_>>();let refs=source_digest_refs(s,&evidence_roots);if refs.is_empty(){continue;}
 let mut record=json!({"schema":SCHEMA,"frozenOriginalIntrinsicFeatures":a,"frozenOriginalRelationalContextFeatures":b,"actualOriginalSourceRoots":evidence_roots,"actualOriginalRasterPins":evidence_pins,"actualOriginalIndependentSourceGroupingKeys":evidence_keys,"actualPriorSourceFactDigestReferences":refs,"actualFitMemberOriginalRegionWitnesses":members.iter().map(|&i|region_witness(&rs[i])).collect::<Vec<_>>(),"actualSourceSeparatedQualificationWitnesses":check_rows,"actualIndependentQualificationSourceCount":held.len(),"actualIndependentQualificationAgreementCount":pass_count,"qualifiedAnonymousSourceStructureAbstraction":true,"actualNovelSemanticClassOrPhysicalIdentityEstablished":false});
 record["actualAnonymousConceptSha256"]=json!(pin(&record));let cost=crate::cognition::engineering::resident_bytes(&record)?.saturating_mul(2);if bytes.saturating_add(cost)>memory/14{continue;}
 if retained.iter().any(|r|concept_overlap(r,&record)){continue;}bytes+=cost;roots.extend(evidence_roots.iter().cloned());observations.push(json!({"actualAnonymousConceptSha256":record["actualAnonymousConceptSha256"],"actualSourceSeparatedQualificationCount":pass_count,"actualIndependentFitMemberCount":members.len(),"actualSourceAbstractionKind":"recurring intrinsic structure and relational role","actualSourceConceptNamePredeclared":false,"actualQualificationIsCrossViewAgreementNotExternalClassGroundTruth":true}));retained.push(record);
 }}
 }
 Ok(json!({"schema":SCHEMA,"actualSourceRoots":roots,"actualIndependentCandidateGroups":groups.len(),"actualNewFitSourceCandidateConceptCount":candidate_count,"actualNewlyQualifiedAnonymousSourceConcepts":observations,"actualFrozenAnonymousSourceTransfer":transfers,"qualifiedAnonymousSourceAbstractions":retained,"actualPreviouslyQualifiedAnonymousConceptResourceDeferred":prior_deferred,"actualAnonymousConceptWorkRemaining":work,"actualAnonymousConceptAcquisitionRequiresNoPredeclaredClassLabel":true,"physicalIdentityOrWorldTruthEstablished":false}))
}
pub(super) fn statements(v:&Value)->Vec<String>{let mut out=vec![];for row in v["actualFrozenAnonymousSourceTransfer"].as_array().into_iter().flatten().take(3){let region=&row["actualFrozenConceptTransferWitness"]["actualIntrinsicLeadingOriginalRegion"];out.push(format!("A previously acquired unnamed visual concept recurs in the independently reviewed region {}. Its intrinsic structure and relational surroundings both select that region over distinct alternatives using frozen criteria; this identifies a recurring visual organization, not a known physical class.",region["actualSourceNode"].as_str().unwrap_or("of the current source")));}for row in v["actualNewlyQualifiedAnonymousSourceConcepts"].as_array().into_iter().flatten().take(2){out.push(format!("I acquired an unnamed recurring visual structure from {} separate original source regions. Its independent intrinsic and relational descriptions both selected the same leading region in {} additional source-separated examples without a class name. This gives a reusable visual relationship abstraction, not proved real-world object identity.",row["actualIndependentFitMemberCount"].as_u64().unwrap_or(0),row["actualSourceSeparatedQualificationCount"].as_u64().unwrap_or(0)));}out}
