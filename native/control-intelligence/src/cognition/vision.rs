//! Original source-trained conditional visual relationship ranking.
//! The supplied object candidates and geometry are not a proof of an
//! existing relation, action, intention or world fact.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
struct Example{label1:String,label2:String,box1:[f64;4],box2:[f64;4],}
type Counts=BTreeMap<String,u64>;
#[derive(Default,Serialize,Deserialize)]struct Model{global:Counts,pairs:BTreeMap<String,Counts>,features:BTreeMap<String,Counts>}
#[derive(Clone,Copy,Serialize)]struct Param{prior:f64,alpha:f64,beta:f64}
fn hash(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
fn pair_key(e:&Example)->String{format!("{}|{}",e.label1,e.label2)}
fn bin(v:f64,thresholds:&[f64])->usize{thresholds.iter().filter(|&&t|v>=t).count()}
fn features(e:&Example)->BTreeSet<String>{
 let a=e.box1;let b=e.box2;let aw=a[2]-a[0];let ah=a[3]-a[1];let bw=b[2]-b[0];let bh=b[3]-b[1];
 let dx=((b[0]+b[2])-(a[0]+a[2]))*0.5/aw.max(bw).max(1e-8);
 let dy=((b[1]+b[3])-(a[1]+a[3]))*0.5/ah.max(bh).max(1e-8);
 let ox=(a[2].min(b[2])-a[0].max(b[0])).max(0.0);let oy=(a[3].min(b[3])-a[1].max(b[1])).max(0.0);
 let inter=ox*oy;let aa=aw*ah;let ba=bw*bh;let iou=inter/(aa+ba-inter).max(1e-8);
 let xb=bin(dx,&[-1.5,-0.75,-0.3,-0.08,0.08,0.3,0.75,1.5]);let yb=bin(dy,&[-1.5,-0.75,-0.3,-0.08,0.08,0.3,0.75,1.5]);
 let overlap=bin(iou,&[0.001,0.05,0.2,0.5,0.8]);let ca=bin(inter/aa.max(1e-8),&[0.001,0.05,0.25,0.6,0.9]);let cb=bin(inter/ba.max(1e-8),&[0.001,0.05,0.25,0.6,0.9]);
 let scale=bin((ba/aa.max(1e-8)).log2(),&[-3.0,-1.5,-0.5,0.5,1.5,3.0]);
 let hx=bin(ox/aw.min(bw).max(1e-8),&[0.001,0.25,0.6,0.9]);let hy=bin(oy/ah.min(bh).max(1e-8),&[0.001,0.25,0.6,0.9]);let pair=pair_key(e);
 [format!("subject:{}",e.label1),format!("object:{}",e.label2),format!("dx:{xb}"),format!("dy:{yb}"),format!("iou:{overlap}"),format!("cover1:{ca}"),format!("cover2:{cb}"),format!("scale:{scale}"),format!("horizontal:{hx}"),format!("vertical:{hy}"),format!("spatial:{xb}:{yb}"),format!("containment:{ca}:{cb}:{scale}"),
 format!("pair-dx:{pair}:{xb}"),format!("pair-dy:{pair}:{yb}"),format!("pair-iou:{pair}:{overlap}"),format!("pair-containment:{pair}:{ca}:{cb}")].into_iter().collect()
}
fn total(c:&Counts)->f64{c.values().sum::<u64>()as f64}
struct RelationScore<'a>{relation:&'a str,score:f64,fit_pair_count:u64,fit_relation_count:u64}
fn predict_raw<'a>(m:&'a Model,e:&Example,p:Param)->Vec<RelationScore<'a>>{
 let pair=m.pairs.get(&pair_key(e));let pn=pair.map_or(0.0,total);let n=total(&m.global);let k=m.global.len()as f64;
 let fs=features(e);let found=fs.iter().filter_map(|f|m.features.get(f).map(|row|(row,total(row)))).collect::<Vec<_>>();
 let mut scores=vec![];
 for(rel,&global)in &m.global{
  let gp=(global as f64+0.5)/(n+0.5*k);let own=pair.and_then(|m|m.get(rel)).copied().unwrap_or(0);
  let prior=(own as f64+p.prior*gp)/(pn+p.prior);let mut score=prior.ln();
  if p.alpha!=0.0{for (row,support) in &found{let count=row.get(rel).copied().unwrap_or(0)as f64;let likelihood=(count+p.beta*gp)/(*support+p.beta);score+=p.alpha*(likelihood/gp).ln();}}
  scores.push(RelationScore{relation:rel,score,fit_pair_count:own,fit_relation_count:global});
 }
 scores.sort_by(|a,b|b.score.total_cmp(&a.score).then_with(||a.relation.cmp(b.relation)));
 scores
}
fn predict(m:&Model,e:&Example,p:Param)->Vec<Value>{
 predict_raw(m,e,p).into_iter().map(|r|json!({"relation":r.relation,"score":r.score,"fitPairCount":r.fit_pair_count,"fitRelationCount":r.fit_relation_count})).collect()
}
const MODEL:&str=include_str!("../../assets/visual/original-visual-relation-model.json");
const ASSESSMENT:&str=include_str!("../../assets/visual/original-visual-relation-assessment.json");
const SOURCE:&str=include_str!("../../assets/visual/original-visual-relation-source.json");
const MANIFEST:&str=include_str!("../../assets/visual/original-visual-relation-runtime.json");
pub const SOURCE_ROOT:&str="original-visual-relationships:347d92ab753b4975f274732914e3fcd645942437dee496c2174f93dde570b82f";
struct Embedded{model:Model,assessment:Value,source:Value,params:Param,manifest:Value}
static EMBEDDED:OnceLock<Result<Embedded,String>>=OnceLock::new();
fn embedded(memory:u64)->Result<&'static Embedded,String>{
 let required=((MODEL.len()+ASSESSMENT.len()+SOURCE.len()+MANIFEST.len())as u64).saturating_mul(8).saturating_add(1<<20);
 if memory<required{return Err(format!("E_RESOURCE: native original visual relation model requires {required} bytes"));}
 EMBEDDED.get_or_init(||{
   let manifest:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;
   if manifest["schema"]!="asterion.control.original-visual-relationship-bank/1"||manifest["modelSha256"]!=hash(MODEL.as_bytes())||manifest["assessmentSha256"]!=hash(ASSESSMENT.as_bytes())||manifest["sourceManifestSha256"]!=hash(SOURCE.as_bytes())||manifest["externalModel"]!=false{return Err("E_INTEGRITY: original visual relation source pins".into());}
   let assessment:Value=serde_json::from_str(ASSESSMENT).map_err(|e|e.to_string())?;let source:Value=serde_json::from_str(SOURCE).map_err(|e|e.to_string())?;
   if assessment["geometryContextIndependentlyImproved"]!=true||assessment["heldParametersUpdated"]!=false||assessment["positiveAnnotatedPairsOnly"]!=true||assessment["unlabeledPairsUsedAsNegatives"]!=false||
      assessment["originalAnnotationSha256"]!=source["sourceSha256"]||source["sourceSha256"]["validation-annotations-vrd.csv"]!="347d92ab753b4975f274732914e3fcd645942437dee496c2174f93dde570b82f"{return Err("E_INTEGRITY: original visual relation assessment".into());}
   let read=|field:&str|assessment["chosen"][field].as_f64().filter(|v|v.is_finite()&&*v>=0.0).ok_or("E_INTEGRITY: visual relation calibrated parameter".to_owned());
   let params=Param{prior:read("prior")?,alpha:read("alpha")?,beta:read("beta")?};if params.prior<=0.0||params.beta<=0.0{return Err("E_INTEGRITY: visual relation smoothing".into());}
   let model:Model=serde_json::from_str(MODEL).map_err(|e|e.to_string())?;Ok(Embedded{model,assessment,source,params,manifest})
 }).as_ref().map_err(Clone::clone)
}
fn label(source:&Value,name:&str)->Option<String>{
 let labels=source["originalLabels"].as_object()?;if labels.contains_key(name){return Some(name.into());}
 let mut matches=labels.iter().filter(|(_,value)|value.as_str().is_some_and(|v|v.eq_ignore_ascii_case(name)));
 let one=matches.next()?.0;if matches.next().is_some(){None}else{Some(one.clone())}
}
fn valid_box(b:&[f64;4])->bool{b.iter().all(|v|v.is_finite()&&*v>=0.0&&*v<=1.0)&&b[0]<b[2]&&b[1]<b[3]}
pub fn rank(subject:&str,object:&str,box1:[f64;4],box2:[f64;4],memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original visual relationship".into());}
 if !valid_box(&box1)||!valid_box(&box2){return Err("E_VISUAL_INPUT: normalized original sample bounding boxes".into());}
 let bank=embedded(memory)?;let (Some(label1),Some(label2))=(label(&bank.source,subject),label(&bank.source,object))else{
   return Ok(json!({"state":"unresolved","reason":"original source object candidate not represented","relationshipExistsEstablished":false,"externalModel":false}));};
 let e=Example{label1:label1.clone(),label2:label2.clone(),box1,box2};let candidates=predict(&bank.model,&e,bank.params);
 Ok(json!({"schema":"asterion.control.original-visual-relationship-hypotheses/1","state":"ranked","subjectLabel":bank.source["originalLabels"][&label1],"objectLabel":bank.source["originalLabels"][&label2],"subjectSourceClass":label1,"objectSourceClass":label2,
    "suppliedNormalizedBoxes":[box1,box2],"relationCandidates":candidates,"originalSourceRoot":SOURCE_ROOT,"modelSha256":bank.manifest["modelSha256"],"assessmentSha256":bank.manifest["assessmentSha256"],
    "heldCorrectBaseline":bank.assessment["held"][0]["top1"],"heldCorrectCandidate":bank.assessment["held"][1]["top1"],"heldTotal":bank.assessment["held"][1]["total"],
    "geometryContextIndependentlyImproved":true,"conditionalOnObjectCandidatesAndRelationshipExistence":true,"positiveAnnotatedPairsOnly":true,"relationshipExistsEstablished":false,
    "causalMeaningEstablished":false,"observedWorldFactsAsserted":false,"externalModel":false,"generalVisualQualified":false}))
}
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
struct JointTriple{
 subject_source_class:String,subject_label:String,object_source_class:String,object_label:String,
 relation:String,enrolled_triple_relative_score:f64,relative_log_score:f64,fit_pair_count:u64,
}
impl Ord for JointTriple{
 fn cmp(&self,other:&Self)->std::cmp::Ordering{
  other.relative_log_score.total_cmp(&self.relative_log_score)
   .then_with(||self.subject_source_class.cmp(&other.subject_source_class))
   .then_with(||self.object_source_class.cmp(&other.object_source_class))
   .then_with(||self.relation.cmp(&other.relation))
 }
}
impl PartialOrd for JointTriple{fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl PartialEq for JointTriple{fn eq(&self,other:&Self)->bool{self.cmp(other)==std::cmp::Ordering::Equal}}
impl Eq for JointTriple{}
fn joint_region_relationships(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual region relationship".into());}
 let b1:[f64;4]=serde_json::from_value(request["subjectBox"].clone()).map_err(|_|"E_VISUAL_INPUT: subject box")?;
 let b2:[f64;4]=serde_json::from_value(request["objectBox"].clone()).map_err(|_|"E_VISUAL_INPUT: object box")?;
 if !valid_box(&b1)||!valid_box(&b2){return Err("E_VISUAL_INPUT: normalized original sample bounding boxes".into());}
 let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let profile=request["regionProfile"].as_str().unwrap_or("original");
 let region_memory=super::vision_narrative::joint_region_memory(profile)?;
 let relation_memory=((MODEL.len()+ASSESSMENT.len()+SOURCE.len()+MANIFEST.len())as u64).saturating_mul(8).saturating_add(1<<20);
 let working_memory=memory.checked_sub(region_memory).and_then(|m|m.checked_sub(relation_memory)).ok_or("E_RESOURCE: joint visual model memory")?;
 let limit=match request.get("rankLimit"){None=>20,Some(v)=>v.as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n>0).ok_or("E_VISUAL_INPUT: positive rankLimit required")?};
 let rgb1:Vec<u8>=serde_json::from_value(request["subjectRgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: subject supplied 96x96 RGB")?;
 let rgb2:Vec<u8>=serde_json::from_value(request["objectRgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: object supplied 96x96 RGB")?;
 let (subject,evidence1)=super::vision_narrative::region_evidence(&rgb1,region_memory,cancel,profile)?;
 let (object,evidence2)=super::vision_narrative::region_evidence(&rgb2,region_memory,cancel,profile)?;
 let bank=embedded(relation_memory)?;
 let count=subject.len().checked_mul(object.len()).and_then(|n|n.checked_mul(bank.model.global.len())).ok_or("E_RESOURCE: joint visual candidate extent")?;
 let retained=count.min(limit);
 // Score every enrolled triple, retaining only the explicitly requested
 // presentation extent. Full rank output is still available with admitted
 // memory; a compact presentation never prunes source hypotheses.
 if working_memory<(retained as u64).saturating_mul(1024).saturating_add(2<<20){return Err("E_RESOURCE: joint visual hypothesis working memory".into());}
 let top=|rows:&[(String,String,f64)]|rows.iter().enumerate().max_by(|a,b|a.1.2.total_cmp(&b.1.2).then_with(||b.0.cmp(&a.0))).map(|(i,_)|i).ok_or("E_INTEGRITY: empty region bank");
 let (best1,best2)=(top(&subject)?,top(&object)?);
 let mut triples=std::collections::BinaryHeap::<JointTriple>::with_capacity(retained);let mut baseline=None;let mut total_relative_mass=0.0;
 for (i,(id1,name1,log1)) in subject.iter().enumerate(){for (j,(id2,name2,log2)) in object.iter().enumerate(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual region relationship".into());}
  // The enrolled object hypotheses must be represented by the relation
  // source vocabulary. A vocabulary mismatch is a model integration error,
  // not a reason to silently discard a possible visual interpretation.
  if label(&bank.source,id1).is_none()||label(&bank.source,id2).is_none(){return Err("E_INTEGRITY: joint visual source class vocabulary".into());}
  let rows=predict_raw(&bank.model,&Example{label1:id1.clone(),label2:id2.clone(),box1:b1,box2:b2},bank.params);
  let max=rows.first().map(|r|r.score).ok_or("E_INTEGRITY: empty relation scores")?;
  let normalizer=rows.iter().map(|r|(r.score-max).exp()).sum::<f64>().ln()+max;
  for (k,row) in rows.iter().enumerate(){
   let score=log1+log2+row.score-normalizer;
   let mass=score.exp();total_relative_mass+=mass;
   let relation=row.relation;
   let outranks_worst=triples.peek().is_none_or(|a|score.total_cmp(&a.relative_log_score)
    .then_with(||a.subject_source_class.cmp(id1)).then_with(||a.object_source_class.cmp(id2))
    .then_with(||a.relation.as_str().cmp(relation))==std::cmp::Ordering::Greater);
   let candidate=||JointTriple{subject_source_class:id1.clone(),subject_label:name1.clone(),object_source_class:id2.clone(),object_label:name2.clone(),relation:relation.into(),enrolled_triple_relative_score:mass,relative_log_score:score,fit_pair_count:row.fit_pair_count};
   if i==best1&&j==best2&&k==0{baseline=Some(candidate());}
   if triples.len()<retained||outranks_worst{
    if triples.len()==retained{triples.pop();}
    triples.push(candidate());
   }
  }
 }}
 let triples=triples.into_sorted_vec();
 Ok(json!({"schema":"asterion.control.owned-joint-region-relationship-hypotheses/1","state":"ranked",
  "regionProfile":profile,"classPairsScored":subject.len()*object.len(),"tripleCandidatesScored":count,"rankedTripleHypotheses":triples,"fullCandidateSpaceScored":true,"retainedPresentationExtent":retained,
  "independentTopClassThenRelationBaseline":baseline,"totalEnrolledRelativeMass":total_relative_mass,
  "subjectRegionEvidence":evidence1,"objectRegionEvidence":evidence2,"suppliedNormalizedBoxes":[b1,b2],
  "relationModelSha256":bank.manifest["modelSha256"],"originalSourceRoot":SOURCE_ROOT,
  "rankingMethod":"log normalized enrolled crop scores plus per-pair normalized relation scores",
  "relativeScoresAreNotCalibratedSceneProbabilities":true,"conditionalOnSuppliedRegionsAndRelationshipExistence":true,
  "positiveAnnotatedPairsOnly":true,"regionRasterSuppliedNotDetected":true,"objectDetectionEstablished":false,
  "relationshipExistsEstablished":false,"verifiedSceneTruthEstablished":false,"causalMeaningEstablished":false,
  "externalModel":false,"generalVisualQualified":false}))
}
#[derive(Clone)]
struct GraphRegion{id:String,box_: [f64;4],labels:Vec<(String,String,f64)>,evidence:Value}
struct GraphEdge{from:usize,to:usize,relations:Vec<(String,f64,u64)>,independent_pair:(usize,usize)}
fn graph_triple(regions:&[GraphRegion],edge:&GraphEdge,a:usize,b:usize)->Value{
 let from=&regions[edge.from];let to=&regions[edge.to];let (rel,score,count)=&edge.relations[a*to.labels.len()+b];
 json!({"subjectRegion":from.id,"objectRegion":to.id,"subjectSourceClass":from.labels[a].0,"subjectLabel":from.labels[a].1,
  "objectSourceClass":to.labels[b].0,"objectLabel":to.labels[b].1,"relation":rel,"conditionalRelativeLogScore":score,"fitPairCount":count})
}
fn joint_region_graph(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual region graph".into());}
 let source=request["regions"].as_array().filter(|v|!v.is_empty()).ok_or("E_VISUAL_INPUT: supplied original image regions")?;
 let pairs=request["candidatePairs"].as_array().ok_or("E_VISUAL_INPUT: supplied candidate relation pairs")?;
 let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let profile=request["regionProfile"].as_str().unwrap_or("original");
 let region_memory=super::vision_narrative::joint_region_memory(profile)?;
 let relation_memory=((MODEL.len()+ASSESSMENT.len()+SOURCE.len()+MANIFEST.len())as u64).saturating_mul(8).saturating_add(1<<20);
 let input_bytes=super::engineering::resident_bytes(&request["regions"])?.saturating_add(super::engineering::resident_bytes(&request["candidatePairs"])?);
 let reserved=region_memory.saturating_add(relation_memory).saturating_add(input_bytes.saturating_mul(2)).saturating_add(1<<20);
 if reserved>memory{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":reserved},"relationshipExistsEstablished":false,"generalVisualQualified":false}));}
 let bank=embedded(relation_memory)?;
 let mut regions=vec![];let mut identities=BTreeMap::new();let mut factors=vec![];let mut domains=vec![];
 for row in source{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual region graph".into());}
  let id=row["regionId"].as_str().filter(|s|!s.is_empty()).ok_or("E_VISUAL_INPUT: original region identity")?;
  if identities.insert(id.to_owned(),regions.len()).is_some(){return Err("E_VISUAL_INPUT: duplicate original region identity".into());}
  let b:[f64;4]=serde_json::from_value(row["box"].clone()).map_err(|_|"E_VISUAL_INPUT: original normalized region box")?;
  if !valid_box(&b){return Err("E_VISUAL_INPUT: original normalized region box".into());}
  let rgb:Vec<u8>=serde_json::from_value(row["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original supplied region RGB")?;
  let (labels,evidence)=super::vision_narrative::region_evidence(&rgb,region_memory,cancel,profile)?;
  if labels.is_empty()||labels.iter().any(|(id,_,_)|label(&bank.source,id).is_none()){return Err("E_INTEGRITY: graph source class vocabulary".into());}
  domains.push(labels.len());factors.push(super::factor_graph::Factor{variables:vec![regions.len()],log_scores:labels.iter().map(|x|x.2).collect()});
  regions.push(GraphRegion{id:id.to_owned(),box_:b,labels,evidence});
 }
 let mut edges=Vec::new();let mut seen=BTreeSet::new();let mut scored=0u64;
 let mut retained=reserved.saturating_add(regions.iter().map(|r|(r.labels.len()as u64).saturating_mul(512)).sum::<u64>());
 for row in pairs{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual graph pair".into());}
  let from=*identities.get(row["subject"].as_str().ok_or("E_VISUAL_INPUT: candidate subject identity")?).ok_or("E_VISUAL_INPUT: unknown graph subject")?;
  let to=*identities.get(row["object"].as_str().ok_or("E_VISUAL_INPUT: candidate object identity")?).ok_or("E_VISUAL_INPUT: unknown graph object")?;
  if from==to||!seen.insert((from,to)){return Err("E_VISUAL_INPUT: repeated/self candidate relation pair".into());}
  let a=&regions[from];let b=&regions[to];let count=a.labels.len().checked_mul(b.labels.len()).ok_or("E_RESOURCE: visual graph pair table extent")?;
  retained=retained.saturating_add((count as u64).saturating_mul(192));
  if retained>memory{return Ok(json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":retained},"relationshipExistsEstablished":false,"generalVisualQualified":false}));}
  let mut relation_table=Vec::with_capacity(count);let mut matrix=vec![0.0;count];
  let mut local_best=(f64::NEG_INFINITY,0,0);
  for (i,(id1,_,unary1)) in a.labels.iter().enumerate(){for (j,(id2,_,unary2)) in b.labels.iter().enumerate(){
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: joint visual graph pair scoring".into());}
   let candidates=predict_raw(&bank.model,&Example{label1:id1.clone(),label2:id2.clone(),box1:a.box_,box2:b.box_},bank.params);
   let top=candidates.first().ok_or("E_INTEGRITY: empty graph relation source scores")?;
   let log_normalizer=candidates.iter().map(|r|(r.score-top.score).exp()).sum::<f64>().ln()+top.score;
   let relative=top.score-log_normalizer;
   let combined=unary1+unary2+relative;if combined>local_best.0{local_best=(combined,i,j);}
   relation_table.push((top.relation.to_owned(),relative,top.fit_pair_count));
   let at=if from<to{i*b.labels.len()+j}else{j*a.labels.len()+i};matrix[at]=relative;
   scored=scored.saturating_add(candidates.len()as u64);
  }}
  factors.push(super::factor_graph::Factor{variables:vec![from.min(to),from.max(to)],log_scores:matrix});
  edges.push(GraphEdge{from,to,relations:relation_table,independent_pair:(local_best.1,local_best.2)});
 }
 let independent=regions.iter().map(|r|r.labels.iter().enumerate().max_by(|a,b|a.1.2.total_cmp(&b.1.2).then_with(||b.0.cmp(&a.0))).unwrap().0).collect::<Vec<_>>();
 let mut local_labels:BTreeMap<usize,BTreeSet<usize>>=BTreeMap::new();
 for e in &edges{local_labels.entry(e.from).or_default().insert(e.independent_pair.0);local_labels.entry(e.to).or_default().insert(e.independent_pair.1);}
 let conflicts=local_labels.iter().filter(|(_,r)|r.len()>1).map(|(&i,_)|regions[i].id.clone()).collect::<Vec<_>>();
 // The solver additionally admits every factor/backpointer and its actual
 // induced context tables; no fixed graph-node or pair-count ceiling.
 let solver_memory=memory.saturating_sub(retained);
 let maximum=match super::factor_graph::maximize(&domains,factors,solver_memory,cancel){
  Ok(Some(x))=>x,Ok(None)=>return Ok(json!({"state":"inconsistent","relationshipExistsEstablished":false,"generalVisualQualified":false})),
  Err(e) if e.starts_with("E_RESOURCE:")=>return Ok(json!({"state":"suspended","blocker":{"kind":"memory","detail":e,"reservedVisualBytes":retained,"requestedMemoryBytes":memory.saturating_add(memory/2)},"relationshipExistsEstablished":false,"generalVisualQualified":false})),
  Err(e)=>return Err(e)
 };
 let baseline_score=regions.iter().enumerate().map(|(i,r)|r.labels[independent[i]].2).sum::<f64>()+
    edges.iter().map(|e|e.relations[independent[e.from]*regions[e.to].labels.len()+independent[e.to]].1).sum::<f64>();
 if maximum.log_score+1e-8<baseline_score{return Err("E_INVARIANT: global visual assignment below feasible separate baseline".into());}
 let chosen=maximum.assignment;
 let nodes=regions.iter().enumerate().map(|(i,r)|json!({"regionId":r.id,"sourceClassId":r.labels[chosen[i]].0,"label":r.labels[chosen[i]].1,"independentTopSourceClass":r.labels[independent[i]].0,"suppliedNormalizedBox":r.box_,"regionEvidence":r.evidence})).collect::<Vec<_>>();
 let links=edges.iter().map(|e|json!({"globallyConsistentHypothesis":graph_triple(&regions,e,chosen[e.from],chosen[e.to]),
  "separateTopClassThenRelationBaseline":graph_triple(&regions,e,independent[e.from],independent[e.to]),
  "independentPairJointBaseline":graph_triple(&regions,e,e.independent_pair.0,e.independent_pair.1)})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.owned-joint-region-graph-hypotheses/1","state":"ranked","regionProfile":profile,"regions":nodes,"candidateRelationEdges":links,
  "regionsScored":regions.len(),"candidatePairsScored":edges.len(),"conditionalRelationTriplesScored":scored,
  "exactGlobalDiscreteAssignment":true,"exactGlobalAssignmentOnlyWithinEnrolledClassCandidates":true,"unrepresentedSourceClassAlternativeRetained":true,"globalRelativeLogScore":maximum.log_score,"independentConsistentBaselineLogScore":baseline_score,"eliminationOrder":maximum.elimination_order.iter().map(|&i|&regions[i].id).collect::<Vec<_>>(),
  "largestInducedFactorEntries":maximum.largest_factor_entries,"independentPairLabelConflictRegions":conflicts,
  "rankingScope":"maximum relative enrolled region and conditional relation score over supplied graph; no calibrated scene probability",
  "regionRasterSuppliedNotDetected":true,"candidateRelationPairsSuppliedNotDetected":true,"conditionalOnCandidateRelationshipExistence":true,
  "relationshipExistsEstablished":false,"objectDetectionEstablished":false,"verifiedSceneTruthEstablished":false,"causalMeaningEstablished":false,"externalModel":false,"generalVisualQualified":false}))
}
// Full-image hypothesized scene graph. The original source raster is the
// only perceptual input. Proposal geometry, crop transport, source-trained
// region ranking and conditional relationship ranking are composed natively.
// None of the source labels or relationship annotations enter prediction.
fn axis_sample(start:f64,end:f64,extent:usize,out:usize)->Vec<Vec<(usize,f64)>>{
 let scale=(end-start)/out as f64;
 (0..out).map(|i|{
  if scale>=1.{
   let a=start+i as f64*scale;let b=a+scale;let lo=a.floor().max(0.)as usize;let hi=(b.ceil()as usize).min(extent);
   (lo..hi).filter_map(|j|{let overlap=(b.min(j as f64+1.)-a.max(j as f64)).max(0.);(overlap>0.).then_some((j,overlap/scale))}).collect::<Vec<_>>()
  }else{
   let center=(start+(i as f64+0.5)*scale-0.5).clamp(0.,extent.saturating_sub(1)as f64);let lo=center.floor()as usize;let hi=(lo+1).min(extent-1);let f=center-lo as f64;
   if lo==hi{vec![(lo,1.)]}else{vec![(lo,1.-f),(hi,f)]}
  }
 }).collect()
}
fn resize_scene_region_to(rgb:&[u8],width:usize,height:usize,b:[f64;4],out_width:usize,out_height:usize,c:&AtomicBool)->Result<Vec<u8>,String>{
 if !valid_box(&b)||width==0||height==0||out_width==0||out_height==0||width.checked_mul(height).and_then(|v|v.checked_mul(3))!=Some(rgb.len()){return Err("E_VISUAL_INPUT: original complete RGB raster extent".into());}
 let x=axis_sample(b[0]*width as f64,b[2]*width as f64,width,out_width);let y=axis_sample(b[1]*height as f64,b[3]*height as f64,height,out_height);let mut out=vec![0u8;out_width*out_height*3];
 for(i,rows)in y.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native scene raster resizing".into());}
  for(j,cols)in x.iter().enumerate(){let mut color=[0f64;3];for&(ry,wy)in rows{for&(cx,wx)in cols{let p=(ry*width+cx)*3;for k in 0..3{color[k]+=rgb[p+k]as f64*wy*wx;}}}
   for k in 0..3{out[(i*out_width+j)*3+k]=color[k].round().clamp(0.,255.)as u8;}
  }
 }Ok(out)
}
pub fn resize_scene_region(rgb:&[u8],width:usize,height:usize,b:[f64;4],c:&AtomicBool)->Result<Vec<u8>,String>{resize_scene_region_to(rgb,width,height,b,96,96,c)}
// Source training crops were aspect-preserving, with a neutral 128 margin.
// Proposing on a square raster is separate from recognizing a source crop.
// Do not distort tall/narrow source evidence on entry to the learned model.
pub fn letterbox_scene_crop(rgb:&[u8],width:usize,height:usize,b:[f64;4],c:&AtomicBool)->Result<Vec<u8>,String>{
 if !valid_box(&b)||width==0||height==0{return Err("E_VISUAL_INPUT: original crop geometry".into());}
 let x0=((b[0]*width as f64).floor()as usize).min(width-1);let x1=((b[2]*width as f64).ceil()as usize).clamp(x0+1,width);
 let y0=((b[1]*height as f64).floor()as usize).min(height-1);let y1=((b[3]*height as f64).ceil()as usize).clamp(y0+1,height);
 let w=x1-x0;let h=y1-y0;let scale=96./w.max(h)as f64;let nw=((w as f64*scale).round()as usize).clamp(1,96);let nh=((h as f64*scale).round()as usize).clamp(1,96);
 let rect=[x0 as f64/width as f64,y0 as f64/height as f64,x1 as f64/width as f64,y1 as f64/height as f64];
 let crop=resize_scene_region_to(rgb,width,height,rect,nw,nh,c)?;let mut out=vec![128u8;96*96*3];let dx=(96-nw)/2;let dy=(96-nh)/2;
 for y in 0..nh{let a=((y+dy)*96+dx)*3;out[a..a+nw*3].copy_from_slice(&crop[y*nw*3..(y+1)*nw*3]);}Ok(out)
}

struct CachedSceneRelations{labels:Vec<String>,counts:Vec<u64>,default_prior:Vec<(f64,u64)>,pairs:BTreeMap<String,Vec<(f64,u64)>>,features:BTreeMap<String,Vec<f64>>,bytes:u64}
static SCENE_RELATIONS:OnceLock<CachedSceneRelations>=OnceLock::new();
fn scene_cache_bytes(bank:&Embedded)->u64{let k=bank.model.global.len()as u64;(bank.model.pairs.len()as u64).saturating_mul(k.saturating_mul(16).saturating_add(160)).saturating_add((bank.model.features.len()as u64).saturating_mul(k.saturating_mul(8).saturating_add(160))).saturating_add(1<<20)}
fn scene_relation_cache(bank:&Embedded)->&'static CachedSceneRelations{
 SCENE_RELATIONS.get_or_init(||{
  let labels=bank.model.global.keys().cloned().collect::<Vec<_>>();let counts=labels.iter().map(|l|bank.model.global[l]).collect::<Vec<_>>();
  let n=total(&bank.model.global);let k=labels.len()as f64;let global=counts.iter().map(|&v|(v as f64+0.5)/(n+0.5*k)).collect::<Vec<_>>();
  let prior=|row:Option<&Counts>|{let pn=row.map_or(0.,total);labels.iter().zip(&global).map(|(l,&gp)|{let own=row.and_then(|m|m.get(l)).copied().unwrap_or(0);(((own as f64+bank.params.prior*gp)/(pn+bank.params.prior)).ln(),own)}).collect::<Vec<_>>()};
  let default_prior=prior(None);let pairs=bank.model.pairs.iter().map(|(name,row)|(name.clone(),prior(Some(row)))).collect::<BTreeMap<_,_>>();
  let features=if bank.params.alpha==0.{BTreeMap::new()}else{bank.model.features.iter().map(|(name,row)|{let support=total(row);let scores=labels.iter().zip(&global).map(|(l,&gp)|{let count=row.get(l).copied().unwrap_or(0)as f64;let likelihood=(count+bank.params.beta*gp)/(support+bank.params.beta);bank.params.alpha*(likelihood/gp).ln()}).collect::<Vec<_>>();(name.clone(),scores)}).collect::<BTreeMap<_,_>>()};
  let bytes=scene_cache_bytes(bank);
  CachedSceneRelations{labels,counts,default_prior,pairs,features,bytes}
 })
}
fn scene_predict<'a>(cache:&'a CachedSceneRelations,e:&Example)->Vec<RelationScore<'a>>{
 let prior=cache.pairs.get(&pair_key(e)).unwrap_or(&cache.default_prior);
 // Preserve exact sorted BTreeSet feature order and original sum order,
 // including all f64 operations of the source model, but reuse the
 // precomputed log contribution instead of recomputing it per pair.
 let keys=features(e);let found=keys.iter().filter_map(|f|cache.features.get(f)).collect::<Vec<_>>();
 let mut scores=vec![];for(k,label)in cache.labels.iter().enumerate(){let(mut score,own)=prior[k];for f in &found{score+=f[k];}scores.push(RelationScore{relation:label,score,fit_pair_count:own,fit_relation_count:cache.counts[k]});}
 scores.sort_by(|a,b|b.score.total_cmp(&a.score).then_with(||a.relation.cmp(b.relation)));scores
}
fn overlap_ratio(a:[f64;4],b:[f64;4])->f64{
 let inter=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);
 inter/((a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-inter).max(1e-12)
}
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
struct SceneTriple{subject_region:usize,object_region:usize,subject_source_class:String,object_source_class:String,relation:String,relative_log_score:f64,fit_pair_count:u64}
impl Ord for SceneTriple{fn cmp(&self,o:&Self)->std::cmp::Ordering{o.relative_log_score.total_cmp(&self.relative_log_score).then(self.subject_region.cmp(&o.subject_region)).then(self.object_region.cmp(&o.object_region)).then(self.subject_source_class.cmp(&o.subject_source_class)).then(self.object_source_class.cmp(&o.object_source_class)).then(self.relation.cmp(&o.relation))}}
impl PartialOrd for SceneTriple{fn partial_cmp(&self,o:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(o))}}
impl PartialEq for SceneTriple{fn eq(&self,o:&Self)->bool{self.cmp(o)==std::cmp::Ordering::Equal}}impl Eq for SceneTriple{}
fn retain_scene(heap:&mut std::collections::BinaryHeap<SceneTriple>,v:SceneTriple,limit:usize){
 if heap.len()<limit{heap.push(v);}else if heap.peek().is_some_and(|worst|v.cmp(worst)==std::cmp::Ordering::Less){heap.pop();heap.push(v);}
}
pub fn automatic_scene_rgb(ranker:&dyn super::vision_metric::RegionRanker,rgb:&[u8],width:usize,height:usize,proposal_weight:f64,region_limit:usize,class_choices:usize,edge_limit:usize,memory:u64,c:&AtomicBool)->Result<Value,String>{
 automatic_scene_rgb_internal(ranker,rgb,width,height,proposal_weight,region_limit,class_choices,edge_limit,None,memory,c)
}
pub fn automatic_scene_rgb_hierarchical(ranker:&dyn super::vision_metric::RegionRanker,rgb:&[u8],width:usize,height:usize,proposal_weight:f64,region_limit:usize,class_choices:usize,edge_limit:usize,profile:&Value,memory:u64,c:&AtomicBool)->Result<Value,String>{
 automatic_scene_rgb_internal(ranker,rgb,width,height,proposal_weight,region_limit,class_choices,edge_limit,Some(profile),memory,c)
}
fn automatic_scene_rgb_internal(ranker:&dyn super::vision_metric::RegionRanker,rgb:&[u8],width:usize,height:usize,proposal_weight:f64,region_limit:usize,class_choices:usize,edge_limit:usize,hierarchical:Option<&Value>,memory:u64,c:&AtomicBool)->Result<Value,String>{
 if region_limit==0||class_choices==0||edge_limit==0||!proposal_weight.is_finite()||!(0.0..=1.0).contains(&proposal_weight){return Err("E_VISUAL_INPUT: original scene ranking presentation extent".into());}
 let relation_memory=((MODEL.len()+ASSESSMENT.len()+SOURCE.len()+MANIFEST.len())as u64).saturating_mul(8).saturating_add(1<<20);
 let resident=(rgb.len()as u64).saturating_mul(2).saturating_add((region_limit as u64).saturating_mul(40*512)).saturating_add((edge_limit as u64).saturating_mul(3*1024)).saturating_add(relation_memory).saturating_add(16<<20);
 let available=memory.checked_sub(resident).filter(|v|*v>0).ok_or_else(||format!("E_RESOURCE: native complete raster scene requires {resident} bytes before region descriptor access"))?;
 let proposal_rows=if let Some(profile)=hierarchical{super::vision_hierarchy::selected(rgb,width,height,region_limit,proposal_weight,profile,available,c)?}else{
  let proposal_raster=resize_scene_region(rgb,width,height,[0.,0.,1.,1.],c)?;
  let proposals=super::vision_proposals::query(&json!({"rgb96":proposal_raster,"weights":[proposal_weight],"limit":region_limit,"grant":{"memoryBytes":available}}),c)?;
  proposals["profiles"][0]["regions"].as_array().ok_or("E_INTEGRITY: native proposed region set")?.clone()
 };
 let bank=embedded(relation_memory)?;let cache_bytes=scene_cache_bytes(bank);let region_memory=available.checked_sub(cache_bytes).filter(|v|*v>0).ok_or_else(||format!("E_RESOURCE: scene relation contribution table requires {cache_bytes} bytes"))?;let cached=scene_relation_cache(bank);if cached.bytes!=cache_bytes{return Err("E_INTEGRITY: cached scene relation physical extent changed".into());}
 let mut regions=vec![];let mut boxes=vec![];let mut source_classes=vec![];let mut baseline_classes=vec![];let mut class_scores=0u64;let mut metric_digest=Value::Null;
 for proposal in &proposal_rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: complete photograph scene hypotheses".into());}
  let b:[f64;4]=serde_json::from_value(proposal["box"].clone()).map_err(|_|"E_VISUAL_INPUT: native proposed box")?;
  let crop=letterbox_scene_crop(rgb,width,height,b,c)?;let rank=ranker.rank_rgb(&crop,region_memory,c)?;
  class_scores+=rank["allEnrolledClassesScored"].as_u64().unwrap_or(0);metric_digest=rank["modelDigest"].clone();
  let labels=rank["rankedRegionHypotheses"].as_array().ok_or("E_INTEGRITY: native metric hypotheses")?.iter().take(class_choices).map(|v|v["sourceClassId"].as_str().ok_or("E_INTEGRITY: original class identity").map(str::to_owned)).collect::<Result<Vec<_>,_>>()?;
  let baseline=rank["baselineRankedSourceClasses"].get(0).and_then(Value::as_str).ok_or("E_INTEGRITY: original baseline class")?.to_owned();
  if labels.is_empty()||labels.iter().chain(std::iter::once(&baseline)).any(|l|label(&bank.source,l).is_none()){return Err("E_INTEGRITY: source relation class vocabulary differs".into());}
  regions.push(json!({"regionOrdinal":regions.len(),"box":b,"proposalEvidence":proposal,"rawCropSha256":hash(&crop),"classCandidates":labels,"separateBaselineClass":baseline}));
  boxes.push(b);source_classes.push(labels);baseline_classes.push(baseline);
 }
 let mut joint=std::collections::BinaryHeap::new();let mut independent=std::collections::BinaryHeap::new();let mut baseline=std::collections::BinaryHeap::new();
 let mut pairs=0u64;let mut skipped=0u64;let mut triple_scores=0u64;let mut baseline_scores=0u64;
 for i in 0..boxes.len(){for j in 0..boxes.len(){
  if i==j{continue;}if overlap_ratio(boxes[i],boxes[j])>=0.85{skipped+=1;continue;}
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native complete-photo relation lattice".into());}
  pairs+=1;let prior=-0.5*((i as f64+1.).ln()+(j as f64+1.).ln());
  let raw=scene_predict(cached,&Example{label1:baseline_classes[i].clone(),label2:baseline_classes[j].clone(),box1:boxes[i],box2:boxes[j]});
  let first=raw.first().ok_or("E_INTEGRITY: original baseline relation score")?;let norm=first.score+raw.iter().map(|r|(r.score-first.score).exp()).sum::<f64>().ln();baseline_scores+=raw.len()as u64;
  retain_scene(&mut baseline,SceneTriple{subject_region:i,object_region:j,subject_source_class:baseline_classes[i].clone(),object_source_class:baseline_classes[j].clone(),relation:first.relation.into(),relative_log_score:prior+first.score-norm,fit_pair_count:first.fit_pair_count},edge_limit);
  for(a,l)in source_classes[i].iter().enumerate(){for(b,r)in source_classes[j].iter().enumerate(){
   let rows=scene_predict(cached,&Example{label1:l.clone(),label2:r.clone(),box1:boxes[i],box2:boxes[j]});let first=rows.first().ok_or("E_INTEGRITY: original scene conditional relation scores")?;
   let norm=first.score+rows.iter().map(|x|(x.score-first.score).exp()).sum::<f64>().ln();let rank_prior=prior-(a as f64+1.).ln()-(b as f64+1.).ln();triple_scores+=rows.len()as u64;
   for(k,v)in rows.iter().enumerate(){
    let t=SceneTriple{subject_region:i,object_region:j,subject_source_class:l.clone(),object_source_class:r.clone(),relation:v.relation.into(),relative_log_score:rank_prior+v.score-norm,fit_pair_count:v.fit_pair_count};
    if a==0&&b==0&&k==0{retain_scene(&mut independent,t.clone(),edge_limit);}retain_scene(&mut joint,t,edge_limit);
   }
  }}
 }}
 let mut result=json!({"schema":"asterion.control.automatic-original-scene-hypotheses/1","state":"ranked","originalRasterSha256":hash(rgb),"originalRasterExtent":[width,height],"nativeRasterResampling":"area-weighted reduction and bilinear expansion; learned crop input preserves aspect with neutral 128 letterbox matching original source training","proposalRastersSuppliedByHost":false,"candidatePairIdentitiesSupplied":false,"modelDigest":metric_digest,"relationModelSha256":bank.manifest["modelSha256"],"proposalWeight":proposal_weight,"regionPresentationBudget":region_limit,"objectClassPresentationChoices":class_choices,"relationPresentationBudget":edge_limit,"nativeClassScores":class_scores,"nativeDirectedRegionPairs":pairs,"nearIdenticalRegionPairsExcluded":skipped,"nativeConditionalTripleScores":triple_scores,"nativeBaselineRelationScores":baseline_scores,"exactSourceRelationLogContributionsReused":true,"regions":regions,"rankedJointTripleHypotheses":joint.into_sorted_vec(),"rankedSeparateMetricTripleHypotheses":independent.into_sorted_vec(),"rankedSeparateBaselineTripleHypotheses":baseline.into_sorted_vec(),"rankingScope":"ordinal region and class ranks plus normalized conditional relation score; no calibrated scene probability or confirmed relation existence","objectDetectionEstablished":false,"relationshipExistsEstablished":false,"verifiedSceneTruthEstablished":false,"causalMeaningEstablished":false,"candidateActivated":false,"generalVisualQualified":false,"externalModel":false});
 if let Some(profile)=hierarchical{result["nativeHierarchicalProposalProfile"]=profile.clone();}
 Ok(result)
}
pub fn supervised_scene_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let held=super::engineering::resident_bytes(q)?.saturating_mul(2);let available=memory.checked_sub(held).filter(|v|*v>0).ok_or("E_RESOURCE: original supervised scene and model input physical admission")?;
 let pin=super::vision_metric::SupervisedRanker::identity(&q["model"])?;
 if q.get("modelDigest").is_some_and(|v|v!=&json!(pin)){return Err("E_REVISION: original supervised source model pin changed".into());}
 let ranker=super::vision_metric::SupervisedRanker::new(&q["model"],&pin)?;
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original complete photograph pixels")?;
 let number=|key:&str|q[key].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or(format!("E_VISUAL_INPUT: {key}"));
 automatic_scene_rgb_internal(&ranker,&rgb,number("width")?,number("height")?,q["proposalWeight"].as_f64().ok_or("E_VISUAL_INPUT: original proposal profile")?,number("regionLimit")?,number("classChoices")?,number("edgeLimit")?,q.get("hierarchicalProfile").filter(|v|v.is_object()),available,c)
}
pub fn automatic_scene_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let held=super::engineering::resident_bytes(q)?.saturating_mul(2);let available=memory.checked_sub(held).filter(|v|*v>0).ok_or("E_RESOURCE: original scene and model input physical admission")?;
 let ranker=super::vision_metric::MetricRanker::new(&q["model"],q["modelDigest"].as_str().ok_or("E_INPUT: original metric source digest")?,&q["profile"])?;
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original complete photograph pixels")?;
 let number=|key:&str|q[key].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or(format!("E_VISUAL_INPUT: {key}"));
 automatic_scene_rgb(&ranker,&rgb,number("width")?,number("height")?,q["proposalWeight"].as_f64().ok_or("E_VISUAL_INPUT: original proposal profile")?,number("regionLimit")?,number("classChoices")?,number("edgeLimit")?,available,c)
}

/// Native scene composition from automatically proposed regions. The
/// source-trained classifier's actual relative scores and relation evidence
/// enter one joint discrete assignment rather than treating ordinal ranks
/// as probabilities or allowing inconsistent identities per region.
const EMBEDDED_SCENE_MODEL:&str=include_str!("../../assets/visual/owned-supervised-scene-candidate.json");
const EMBEDDED_SCENE_ASSESSMENT:&str=include_str!("../../assets/visual/owned-supervised-scene-candidate-assessment.json");
static EMBEDDED_SCENE_RANKER:OnceLock<Result<super::vision_metric::SupervisedRanker,String>>=OnceLock::new();
pub fn embedded_source_ranker()->Result<(&'static super::vision_metric::SupervisedRanker,Value),String>{let assessment:Value=serde_json::from_str(EMBEDDED_SCENE_ASSESSMENT).map_err(|e|e.to_string())?;let pin=assessment["nativeModelDigest"].as_str().ok_or("E_INTEGRITY: owned supervised scene candidate digest")?;let ranker=EMBEDDED_SCENE_RANKER.get_or_init(||{let model:Value=serde_json::from_str(EMBEDDED_SCENE_MODEL).map_err(|e|e.to_string())?;super::vision_metric::SupervisedRanker::new(&model,pin)}).as_ref().map_err(Clone::clone)?;Ok((ranker,assessment))}

struct AutoGraphRegion{box_:[f64;4],source_candidates:Vec<String>,scores:Vec<f64>,crop_sha:String,proposal:Value}
struct AutoGraphEdge{a:usize,b:usize,factor:Vec<f64>,relations:Vec<(String,f64,u64)>,best:f64}
pub fn embedded_scene_graph(q:&Value,c:&AtomicBool)->Result<Value,String>{let mut cache=super::original_scene_motion::SourceBoundaryCache::new(0);embedded_scene_graph_with_boundary_cache(q,c,&mut cache)}
pub fn embedded_scene_graph_with_boundary_cache(q:&Value,c:&AtomicBool,boundary_cache:&mut super::original_scene_motion::SourceBoundaryCache)->Result<Value,String>{
 use super::vision_metric::RegionRanker;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let held=super::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add((EMBEDDED_SCENE_MODEL.len()as u64).saturating_mul(5));let available=memory.checked_sub(held).filter(|v|*v>0).ok_or("E_RESOURCE: embedded visual scene input and model")?;
 let extent=|key:&str|q[key].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or(format!("E_VISUAL_INPUT: {key}"));
 let w=extent("width")?;let h=extent("height")?;let count=w.checked_mul(h).and_then(|v|v.checked_mul(3)).ok_or("E_VISUAL_INPUT: actual photograph raster extent")?;let rgb:Vec<u8>=if let Some(source)=q["rgbHex"].as_str(){if q.get("rgb").is_some()||source.len()!=count.checked_mul(2).ok_or("E_RESOURCE: original source RGB extent")?{return Err("E_VISUAL_INPUT: exact original photograph hex raster extent".into());}let nib=|v:u8|match v{b'0'..=b'9'=>Some(v-b'0'),b'a'..=b'f'=>Some(v-b'a'+10),b'A'..=b'F'=>Some(v-b'A'+10),_=>None};source.as_bytes().chunks_exact(2).map(|p|nib(p[0]).zip(nib(p[1])).map(|(a,b)|a*16+b).ok_or("E_VISUAL_INPUT: original photograph RGB octet".to_owned())).collect::<Result<Vec<_>,_>>()?}else{serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: source photograph raster")?};if rgb.len()!=count{return Err("E_VISUAL_INPUT: actual photograph raster extent".into());}if q.get("rgbHex").is_some()&&q["rgbSha256"]!=hash(&rgb){return Err("E_REVISION: original photograph hex source digest".into());}
 let requested_region_limit=extent("regionLimit")?;let node_limit=extent("graphNodeLimit")?;let edge_limit=extent("graphEdgeLimit")?;let class_limit=extent("classChoices")?;
 let relation_work=q["grant"]["sourceSceneRelationWork"].as_u64().unwrap_or_else(||q["grant"]["work"].as_u64().unwrap_or(4096));let factor_work=q["grant"]["sourceSceneFactorWork"].as_u64().unwrap_or_else(||relation_work.saturating_mul(8));
 // The frontier scales with actual class-pair computation and estimated
 // resident proof extent instead of a fixed maximum scene cardinality.
 let per_pair=(class_limit as u64).saturating_mul(class_limit as u64).max(1);
 let pair_slots=(relation_work/per_pair).min(available/(per_pair.saturating_mul(256).max(1)));
 let region_limit=requested_region_limit.min(pair_slots.isqrt().max(2)as usize);
 if region_limit<2||node_limit<2||edge_limit==0||class_limit<2{return Err("E_VISUAL_INPUT: scene composition extents".into());}
 let assessment:Value=serde_json::from_str(EMBEDDED_SCENE_ASSESSMENT).map_err(|e|e.to_string())?;let pin=assessment["nativeModelDigest"].as_str().ok_or("E_INTEGRITY: owned supervised scene candidate digest")?;
 let ranker=EMBEDDED_SCENE_RANKER.get_or_init(||{let model:Value=serde_json::from_str(EMBEDDED_SCENE_MODEL).map_err(|e|e.to_string())?;super::vision_metric::SupervisedRanker::new(&model,pin)}).as_ref().map_err(Clone::clone)?;
 let relation_memory=((MODEL.len()+ASSESSMENT.len()+SOURCE.len()+MANIFEST.len())as u64).saturating_mul(8).saturating_add(1<<20);let bank=embedded(relation_memory)?;let cache_bytes=scene_cache_bytes(bank);
 let reserve=relation_memory.saturating_add(cache_bytes).saturating_add((rgb.len()as u64).saturating_mul(2)).saturating_add(12<<20);let region_memory=available.checked_sub(reserve).filter(|v|*v>0).ok_or("E_RESOURCE: visual joint scene working memory")?;let cache=scene_relation_cache(bank);
 // This profile was selected on original fit/selection localization groups
 // before held photos were opened. No new annotation is supplied here.
 let mut profile=json!({"boundaryWeight":0.35,"noveltyPower":1.0,"tileWeight":0.5,"sourceRelativeLocalization":q["sourceRelativeLocalization"]==true});
 let proposals=if q["nativeConnectedSourceRegions"]==true {
  // Source pixel hierarchy independent of any learned region inventory. The
  // ranker/graph below stays unchanged, preserving its conditional evidence.
  if !(64..=4096).contains(&w)||!(64..=4096).contains(&h)||region_memory<((w*h)as u64)*14+12*(1<<20){return Err("E_RESOURCE: native connected source graph grant".into());}
  let original=hash(&rgb);if q.get("rgbSha256").is_some_and(|pin|pin!=&json!(original)){return Err("E_REVISION: original photograph source digest".into());}
  let tiles=q["grant"]["sourceOriginalResolutionTileLimit"].as_u64().unwrap_or_else(||((w as u64).saturating_mul(h as u64)).div_ceil(96*96).min((relation_work/1024).max(1)).min(region_limit as u64)).min(relation_work.max(1)).max(1)as usize;let result=super::multi_resolution_regions::propose_rgb_grouped(&rgb,w,h,&original,q["objective"].as_str(),tiles,region_limit,region_memory,c,boundary_cache)?;
  if result["originalRasterSha256"]!=original{return Err("E_REVISION: connected photo source digest".into());}
  profile=json!({"engine":"original-connected-source-boundary-figure-ground","independentOriginalSegmentationScales":result["independentSourceSegmentationScales"],"actualDerivedOverviewReceipt":result["actualDerivedOverviewReceipt"],"actualOriginalBoundaryWorkspaceAllocation":result["actualOriginalBoundaryWorkspaceAllocation"],"actualOriginalResolutionTileReceipts":result["actualOriginalResolutionTileReceipts"],"actualSourceCrossScaleRegionGrouping":result["actualSourceCrossScaleRegionGrouping"],"uninspectedOriginalResolutionTileCandidates":result["uninspectedOriginalResolutionTileCandidates"],"sourceMaskOrObjectIdentitySupplied":false});
  result["sourceCandidateRegions"].as_array().ok_or("E_EVIDENCE: exact connected source candidates")?.iter().take(region_limit).cloned().collect()
 }else{match super::vision_hierarchy::selected(&rgb,w,h,region_limit,0.75,&profile,region_memory,c){
  Err(e) if profile["sourceRelativeLocalization"]==true&&e.starts_with("E_RESOURCE:")=>{profile["sourceRelativeLocalization"]=false.into();profile["sourceRelativeLocalizationFallback"]=json!(e);super::vision_hierarchy::selected(&rgb,w,h,region_limit,0.75,&profile,region_memory,c)?},
  other=>other?
 }};
 let mut regions=vec![];for proposal in proposals{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original scene region recognition".into());}
  let b:[f64;4]=serde_json::from_value(proposal["box"].clone()).map_err(|_|"E_VISUAL_INPUT: source candidate box")?;
  if !valid_box(&b){continue;}let crop=letterbox_scene_crop(&rgb,w,h,b,c)?;let ranking=ranker.rank_rgb(&crop,region_memory,c)?;
  let mut labels=vec![];let mut scores=vec![];for row in ranking["rankedRegionHypotheses"].as_array().into_iter().flatten().take(class_limit){let id=row["sourceClassId"].as_str().ok_or("E_INTEGRITY: source class identity")?;let score=row["relativeSimilarity"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_INTEGRITY: source relative visual score")?;if label(&bank.source,id).is_none(){return Err("E_INTEGRITY: scene model source class mismatch".into());}labels.push(id.into());scores.push(score.max(1e-12).ln());}
  if labels.len()<2{continue;}regions.push(AutoGraphRegion{box_:b,source_candidates:labels,scores,crop_sha:hash(&crop),proposal});
 }
 let original_pin=hash(&rgb);let original_coordinate_identity=format!("native-original-rgb:{original_pin}:{w}x{h}");let independent_regions=regions.iter().enumerate().map(|(i,r)|json!({"regionId":i,"box":r.box_,"rawCropSha256":r.crop_sha,"proposalEvidence":r.proposal,"actualOriginalSourceRasterSha256":original_pin,"actualOriginalSourceRasterExtent":[w,h],"actualOriginalSourceCoordinateIdentity":original_coordinate_identity,"actualEnrolledClassRankingAlternatives":r.source_candidates.iter().zip(&r.scores).map(|(id,score)|json!({"classId":id,"label":bank.source["originalLabels"][id],"relativeLogScore":score})).collect::<Vec<_>>(),"unrepresentedSourceClassAlternativeRetained":true,"closedSetRankingNotOpenWorldClassAcceptance":true,"physicalIdentityEstablished":false})).collect::<Vec<_>>();
 let mut candidates=vec![];let mut triple_count=0u64;let mut pair_work=0u64;let mut deferred_pair_count=0u64;for i in 0..regions.len(){for j in 0..regions.len(){if i==j{continue;}let a=&regions[i];let b=&regions[j];let area=|r:[f64;4]|(r[2]-r[0])*(r[3]-r[1]);
  // Whole-image context is retained separately; don't equate it with a
  // localized object. Near-identical crop geometry is not two objects.
  if area(a.box_)>0.90||area(b.box_)>0.90||overlap_ratio(a.box_,b.box_)>=0.80{continue;}
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original scene relation lattice".into());}
  let (da,db)=(a.source_candidates.len(),b.source_candidates.len());let cost=(da as u64).saturating_mul(db as u64);if pair_work.saturating_add(cost)>relation_work{deferred_pair_count+=1;continue;}pair_work+=cost;let mut matrix=vec![0.;da*db];let mut rels=vec![];let mut best=f64::NEG_INFINITY;
  for(x,l)in a.source_candidates.iter().enumerate(){for(y,r)in b.source_candidates.iter().enumerate(){let raw=scene_predict(cache,&Example{label1:l.clone(),label2:r.clone(),box1:a.box_,box2:b.box_});let top=raw.first().ok_or("E_INTEGRITY: source relation scores")?;let norm=top.score+raw.iter().map(|v|(v.score-top.score).exp()).sum::<f64>().ln();triple_count+=raw.len()as u64;
   // An unseen source class pair is still a hypothesis, but it cannot
   // manufacture strong support from a frequent global relation.
   let value=(top.score-norm)-if top.fit_pair_count==0{3.0}else{0.0};let score=a.scores[x]+b.scores[y]+value;
   if top.fit_pair_count>0{best=best.max(score);}let at=if i<j{x*db+y}else{y*da+x};matrix[at]=value;rels.push((top.relation.into(),value,top.fit_pair_count));
  }}if best.is_finite(){candidates.push(AutoGraphEdge{a:i,b:j,factor:matrix,relations:rels,best});}
 }}
 candidates.sort_by(|a,b|b.best.total_cmp(&a.best).then(a.a.cmp(&b.a)).then(a.b.cmp(&b.b)));
 let mut selected:Vec<AutoGraphEdge>=vec![];let mut nodes=BTreeSet::<usize>::new();let mut pairs=BTreeSet::new();let mut factor_frontier_deferred=0u64;let mut selected_factor_extent=None;
 for edge in candidates{if selected.len()>=edge_limit{break;}let pair=(edge.a.min(edge.b),edge.a.max(edge.b));if pairs.contains(&pair){continue;}let extra=usize::from(!nodes.contains(&edge.a))+usize::from(!nodes.contains(&edge.b));if nodes.len()+extra>node_limit{continue;}
  if [edge.a,edge.b].iter().any(|i|!nodes.contains(i)&&nodes.iter().any(|old|overlap_ratio(regions[*i].box_,regions[*old].box_)>0.65)){continue;}
  let proposed=nodes.iter().copied().chain([edge.a,edge.b]).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let pos=proposed.iter().enumerate().map(|(i,&r)|(r,i)).collect::<BTreeMap<_,_>>();let ds=proposed.iter().map(|&r|regions[r].source_candidates.len()).collect::<Vec<_>>();
  let mut scopes=(0..proposed.len()).map(|i|vec![i]).collect::<Vec<_>>();
  for old in selected.iter().chain(std::iter::once(&edge)){let a=pos[&old.a];let b=pos[&old.b];scopes.push(vec![a.min(b),a.max(b)]);}
  let Some((bytes,work))=super::factor_graph::admission_extent(&ds,&scopes)else{factor_frontier_deferred+=1;continue;};if bytes>region_memory/2||work>factor_work{factor_frontier_deferred+=1;continue;}selected_factor_extent=Some((bytes,work));
  pairs.insert(pair);nodes.insert(edge.a);nodes.insert(edge.b);selected.push(edge);
 }
 let ordered=nodes.iter().copied().collect::<Vec<_>>();let positions=ordered.iter().enumerate().map(|(i,&r)|(r,i)).collect::<BTreeMap<_,_>>();let domains=ordered.iter().map(|i|regions[*i].source_candidates.len()).collect::<Vec<_>>();
 let structural_regions=regions.iter().enumerate().map(|(i,r)|(i,r.box_)).collect::<Vec<_>>();
 let structure=super::source_object_structure::compose_granted(&rgb,w,h,&hash(&rgb),&structural_regions,q["grant"]["sourceStructurePartsPerRegion"].as_u64().unwrap_or_else(||relation_work.isqrt().max(5))as usize,q["grant"]["sourceStructureSampleWork"].as_u64().unwrap_or_else(||relation_work.saturating_mul(16)),region_memory/4,c)?;
 if ordered.is_empty(){return Ok(json!({"schema":"asterion.control.owned-automatic-consistent-scene-graph/1","state":"unresolved","originalRasterSha256":original_pin,"originalRasterExtent":[w,h],"actualOriginalSourceCoordinateIdentity":original_coordinate_identity,"proposalProfile":profile,"actualAllIndependentOriginalRegionCandidates":independent_regions,"actualSourceObjectStructure":structure,"sourceModelAssessment":assessment,"objectDetectionEstablished":false,"verifiedSceneTruthEstablished":false,"externalModel":false}));}
 let mut factors=ordered.iter().enumerate().map(|(i,r)|super::factor_graph::Factor{variables:vec![i],log_scores:regions[*r].scores.clone()}).collect::<Vec<_>>();
 for e in &selected{let a=positions[&e.a];let b=positions[&e.b];factors.push(super::factor_graph::Factor{variables:vec![a.min(b),a.max(b)],log_scores:e.factor.clone()});}
 let maximum=super::factor_graph::maximize(&domains,factors,region_memory,c)?.ok_or("E_EVIDENCE: inconsistent candidate visual graph")?;
 let baseline=ordered.iter().map(|i|regions[*i].scores[0]).sum::<f64>()+selected.iter().map(|e|e.relations[0].1).sum::<f64>();
 if maximum.log_score+1e-8<baseline{return Err("E_INVARIANT: global visual assignment below separate-class feasible baseline".into());}
 let graph_nodes=ordered.iter().enumerate().map(|(i,r)|{let region=&regions[*r];let chosen=maximum.assignment[i];json!({"regionId":r,"box":region.box_,"classId":region.source_candidates[chosen],"label":bank.source["originalLabels"][&region.source_candidates[chosen]],"independentTopClass":region.source_candidates[0],"rawCropSha256":region.crop_sha,"proposalEvidence":region.proposal,"classAlternatives":region.source_candidates.iter().zip(&region.scores).map(|(id,score)|json!({"classId":id,"label":bank.source["originalLabels"][id],"relativeLogScore":score})).collect::<Vec<_>>()})}).collect::<Vec<_>>();
 let links=selected.iter().map(|e|{let a=maximum.assignment[positions[&e.a]];let b=maximum.assignment[positions[&e.b]];let r=&e.relations[a*regions[e.b].source_candidates.len()+b];json!({"subjectRegion":e.a,"objectRegion":e.b,"subjectClassId":regions[e.a].source_candidates[a],"subjectLabel":bank.source["originalLabels"][&regions[e.a].source_candidates[a]],"objectClassId":regions[e.b].source_candidates[b],"objectLabel":bank.source["originalLabels"][&regions[e.b].source_candidates[b]],"relation":r.0,"conditionalRelativeLogScore":r.1,"originalFitPairCount":r.2,"relationshipExistsEstablished":false})}).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.owned-automatic-consistent-scene-graph/1","state":"ranked","originalRasterSha256":original_pin,"originalRasterExtent":[w,h],"actualOriginalSourceCoordinateIdentity":original_coordinate_identity,"actualAllIndependentOriginalRegionCandidates":independent_regions,"sourceModelDigest":pin,"sourceModelAssessment":assessment,"proposalProfile":profile,"actualSourceObjectStructure":structure,"automaticProposedRegions":regions.len(),"candidatePairsEvaluated":triple_count,"actualSourceRegionRequestLimit":requested_region_limit,"actualResourceAdmittedRegionLimit":region_limit,"actualSourceRelationPairWork":pair_work,"actualUnexaminedOriginalPairCount":deferred_pair_count,"actualOptionalFactorCombinationsDeferred":factor_frontier_deferred,"actualAdmittedFactorPhysicalExtent":selected_factor_extent,"sourceGraphCoverageComplete":false,"nodes":graph_nodes,"edges":links,"exactGlobalDiscreteAssignment":true,"globalRelativeLogScore":maximum.log_score,"independentConsistentBaselineLogScore":baseline,"independentObjectExistenceCalibrated":false,"objectDetectionEstablished":false,"relationshipExistsEstablished":false,"verifiedSceneTruthEstablished":false,"generalVisualQualified":false,"externalModel":false,"candidateActivated":false}))
}

/// Objective-conditioned attention on a full original photograph. Rather
/// than forcing object labels into an explanation, compare actual learned
/// image/text alignment on each region and measure what changes when the
/// original pixels in that region are replaced by the surrounding mean.
/// The counterfactual is a sensitivity probe, not causal evidence.
pub fn objective_relevance(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original complete photograph pixels")?;
 objective_relevance_impl(q,&rgb,true,c)
}
/// Already decoded, source-digest-verified native raster. The caller still
/// pays the real resident RGB bytes; no multi-million individual JSON
/// numbers are constructed solely to move pixels between native observers.
pub fn objective_relevance_borrowed(q:&Value,rgb:&[u8],c:&AtomicBool)->Result<Value,String>{
 if q.get("rgb").is_some(){return Err("E_INTEGRITY: duplicate borrowed visual source payload".into());}
 objective_relevance_impl(q,rgb,false,c)
}
/// A bounded search over ranked candidates must not spend its complete
/// quantum on pairs involving only the highest-ranked candidate. Enumerate
/// the unordered pair space by ascending sum of rank positions, with no
/// materialized quadratic pair list. Each admitted pair is visited exactly
/// once; the cursor retains exact remaining coverage.
#[derive(Clone,Debug)]
pub struct RankedPairFrontier{n:usize,rank:usize,first:usize,visited:usize}
impl RankedPairFrontier{
 pub fn new(n:usize)->Self{Self{n,rank:1,first:0,visited:0}}
 pub fn remaining(&self)->usize{(self.n.saturating_mul(self.n.saturating_sub(1))/2).saturating_sub(self.visited)}
 pub fn position(&self)->Option<(usize,usize)>{let mut r=self.rank;let mut i=self.first;while r<self.n.saturating_mul(2).saturating_sub(2){i=i.max(r.saturating_sub(self.n.saturating_sub(1)));if i<r-i&&r-i<self.n{return Some((i,r-i));}r+=1;i=0;}None}
 pub fn next_pair(&mut self)->Option<(usize,usize)>{let(i,j)=self.position()?;self.rank=i+j;self.first=i+1;self.visited+=1;Some((i,j))}
}
/// Coordinate scope is usable across independent observers only when the
/// producer records the exact original RGB byte digest and dimensions and
/// the declared coordinate identity agrees. Legacy observer receipts
/// remain valid but stay in their isolated coordinate namespaces.
pub fn exact_original_relevance_scope(body:&Value)->Option<String>{
 let raw=body["originalRasterSha256"].as_str().filter(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()))?;
 let [w,h]=serde_json::from_value::<[u64;2]>(body["actualOriginalSourceRasterExtent"].clone()).ok()?;
 if w==0||h==0||w.checked_mul(h)?.checked_mul(3).is_none(){return None;}
 let scope=format!("native-original-rgb:{raw}:{w}x{h}");(body["actualOriginalSourceCoordinateIdentity"]==scope).then_some(scope)
}
/// Validate new-format observer region/union lineage and exact accounting.
/// No observed score is treated as calibrated class, relation, or causality.
pub fn exact_original_relevance_projection(body:&Value)->bool{
 if exact_original_relevance_scope(body).is_none(){return false;}
 let(Some(regions),Some(pairs))=(body["rankedRegionEvidence"].as_array(),body["rankedPairContextEvidence"].as_array())else{return false;};
 let mut bounds=BTreeMap::new();for row in regions{
  let Ok(b)=serde_json::from_value::<[f64;4]>(row["originalBox"].clone())else{return false;};
  if !valid_box(&b)||row["regionId"].is_null()||bounds.insert(row["regionId"].to_string(),b).is_some()||["localObjectiveAlignment","wholeSceneAlignmentWithRegionRemoved","wholeSceneAlignmentSensitivity","combinedUncalibratedRelevance"].iter().any(|k|row[*k].as_f64().is_none_or(|v|!v.is_finite())){return false;}
 }
 let mut seen=BTreeSet::new();for pair in pairs{
  let Some(ids)=pair["regionIds"].as_array().filter(|r|r.len()==2)else{return false;};let(mut a,mut b)=(ids[0].to_string(),ids[1].to_string());if a==b{return false;}if a>b{std::mem::swap(&mut a,&mut b);}let(Some(x),Some(y))=(bounds.get(&a),bounds.get(&b))else{return false;};
  let union=[x[0].min(y[0]),x[1].min(y[1]),x[2].max(y[2]),x[3].max(y[3])];
  if !seen.insert((a,b))||pair["relationEstablished"]!=false||serde_json::from_value::<[f64;4]>(pair["jointSourceExtent"].clone()).ok()!=Some(union)||["jointObjectiveAlignment","jointAlignmentAboveBestIndividual"].iter().any(|k|pair[*k].as_f64().is_none_or(|v|!v.is_finite())){return false;}
 }
 let n=regions.len()as u64;let total=n.saturating_mul(n.saturating_sub(1))/2;let(Some(proposed),Some(removal),Some(excluded),Some(pending))=(body["actualProposedRegionCount"].as_u64(),body["actualRegionRemovalContextUnavailableCount"].as_u64(),body["actualExaminedHighlyOverlappingPairCount"].as_u64(),body["actualUnexaminedPotentialPairCount"].as_u64())else{return false;};
 body["wholeSceneAlignment"].as_f64().is_some_and(f64::is_finite)&&body["actualRegionsEvaluated"].as_u64()==Some(n)&&body["actualPairsEvaluated"].as_u64()==Some(pairs.len()as u64)&&n.checked_add(removal)==Some(proposed)&&(pairs.len()as u64).checked_add(excluded).and_then(|v|v.checked_add(pending))==Some(total)&&body["actualPairSearchCoverageComplete"]==(pending==0)&&body["unexaminedPairsNotNegativeEvidence"]==true
}
#[cfg(test)]
mod original_relevance_fusion_tests{
 use super::*;
 fn body()->Value{let raw="a".repeat(64);let region=|id:u64,b:[f64;4]|json!({"regionId":id,"originalBox":b,"localObjectiveAlignment":0.3,"wholeSceneAlignmentWithRegionRemoved":0.2,"wholeSceneAlignmentSensitivity":0.1,"combinedUncalibratedRelevance":0.4});json!({"originalRasterSha256":raw,"actualOriginalSourceRasterExtent":[640,480],"actualOriginalSourceCoordinateIdentity":format!("native-original-rgb:{raw}:640x480"),"wholeSceneAlignment":0.3,"rankedRegionEvidence":[region(1,[0.1,0.2,0.3,0.4]),region(2,[0.5,0.1,0.8,0.4]),region(3,[0.4,0.6,0.6,0.8])],"rankedPairContextEvidence":[{"regionIds":[1,2],"jointSourceExtent":[0.1,0.1,0.8,0.4],"jointObjectiveAlignment":0.4,"jointAlignmentAboveBestIndividual":0.1,"relationEstablished":false}],"actualRegionsEvaluated":3,"actualPairsEvaluated":1,"actualProposedRegionCount":3,"actualRegionRemovalContextUnavailableCount":0,"actualExaminedHighlyOverlappingPairCount":0,"actualUnexaminedPotentialPairCount":2,"actualPairSearchCoverageComplete":false,"unexaminedPairsNotNegativeEvidence":true})}
 #[test]fn exact_extent_and_pair_coverage(){let s=body();assert!(exact_original_relevance_projection(&s));assert_eq!(exact_original_relevance_scope(&s),Some(format!("native-original-rgb:{}:640x480","a".repeat(64))));let mut changed=s.clone();changed["actualOriginalSourceRasterExtent"]=json!([480,640]);assert!(!exact_original_relevance_projection(&changed));let mut changed=s.clone();changed["rankedPairContextEvidence"][0]["jointSourceExtent"][2]=json!(0.7);assert!(!exact_original_relevance_projection(&changed));let mut changed=s.clone();changed["rankedRegionEvidence"][2]["regionId"]=json!(2);assert!(!exact_original_relevance_projection(&changed));let mut changed=s.clone();changed["actualPairSearchCoverageComplete"]=json!(true);assert!(!exact_original_relevance_projection(&changed));let mut changed=s.clone();changed.as_object_mut().unwrap().remove("actualOriginalSourceRasterExtent");changed.as_object_mut().unwrap().remove("actualOriginalSourceCoordinateIdentity");assert_eq!(exact_original_relevance_scope(&changed),None);}
 #[test]fn ranked_frontier_reaches_multiple_leading_objects_without_starvation(){let mut f=RankedPairFrontier::new(30);let prefix=(0..4).map(|_|f.next_pair().unwrap()).collect::<Vec<_>>();assert!(prefix.contains(&(1,2)));assert_eq!(f.remaining(),431);assert_eq!(f.position(),f.clone().next_pair());for n in 0..31{let mut f=RankedPairFrontier::new(n);let mut actual=BTreeSet::new();while let Some((a,b))=f.next_pair(){assert!(a<b&&b<n&&actual.insert((a,b)));}let expect=(0..n).flat_map(|i|(i+1..n).map(move|j|(i,j))).collect::<BTreeSet<_>>();assert_eq!(actual,expect);assert_eq!(f.remaining(),0);}}
}
fn objective_relevance_impl(q:&Value,rgb:&[u8],json_payload:bool,c:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_VISUAL_INPUT: original visual objective")?;
 let extent=|key:&str|q[key].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or_else(||format!("E_VISUAL_INPUT: {key}"));
 let width=extent("width")?;let height=extent("height")?;
 if width.checked_mul(height).and_then(|n|n.checked_mul(3))!=Some(rgb.len()){return Err("E_VISUAL_INPUT: exact original RGB extent".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let used=super::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add(if json_payload{0}else{(rgb.len()as u64).saturating_mul(2)}).saturating_add(12<<20);let available=memory.checked_sub(used).ok_or("E_RESOURCE: visual objective workspace")?;
 let full=resize_scene_region(&rgb,width,height,[0.,0.,1.,1.],c)?;
 let (image,text)=super::vision_narrative::encode(&full,&[objective.into()],available,c)?;
 let text=&text[0];let dot=|image:&[f32]|image.iter().zip(text).map(|(&a,&b)|a*b).sum::<f32>();
 let global=dot(&image);let mut boxes=vec![];
 let supplied=q["regions"].is_array();
 if let Some(regions)=q["regions"].as_array(){
  for (i,row) in regions.iter().enumerate(){let b:[f64;4]=serde_json::from_value(row["box"].clone()).map_err(|_|"E_VISUAL_INPUT: supplied relevance region box")?;if !valid_box(&b){return Err("E_VISUAL_INPUT: invalid source region geometry".into());}boxes.push((b,row.get("id").filter(|v|!v.is_null()).cloned().unwrap_or_else(||json!({"actualImplicitSourceRegionOrdinal":i}))));}
 }else{
  let limit=extent("regionLimit")?;let weight=q["proposalWeight"].as_f64().unwrap_or(0.5);
  let p=super::vision_proposals::query(&json!({"rgb96":full,"weights":[weight],"limit":limit,"grant":{"memoryBytes":available}}),c)?;
  for (i,row) in p["profiles"][0]["regions"].as_array().into_iter().flatten().enumerate(){let b:[f64;4]=serde_json::from_value(row["box"].clone()).map_err(|_|"E_VISUAL_INPUT: automatic relevance region box")?;boxes.push((b,json!(i)));}
 }
 let work=q["grant"]["regions"].as_u64().unwrap_or(64) as usize;if boxes.is_empty()||boxes.len()>work{return Err("E_RESOURCE: requested visual regions exceed explicit evaluation grant".into());}let mut region_ids=BTreeSet::new();if boxes.iter().any(|(_,id)|id.is_null()||!region_ids.insert(id.to_string())){return Err("E_VISUAL_INPUT: distinct original relevance region identities required".into());}
 let mut rows=vec![];
 for(b,id) in &boxes{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source visual objective relevance".into());}
  let crop=letterbox_scene_crop(&rgb,width,height,*b,c)?;
  let (crop_e,_)=super::vision_narrative::encode(&crop,&[],available,c)?;let local=dot(&crop_e);
  let x0=(b[0]*96.).floor().max(0.)as usize;let y0=(b[1]*96.).floor().max(0.)as usize;let x1=(b[2]*96.).ceil().min(96.)as usize;let y1=(b[3]*96.).ceil().min(96.)as usize;
  let mut sum=[0u64;3];let mut count=0u64;
  for y in 0..96{for x in 0..96{if x>=x0&&x<x1&&y>=y0&&y<y1{continue;}let at=(y*96+x)*3;for k in 0..3{sum[k]+=full[at+k]as u64;}count+=1;}}
  let mut masked=full.clone();if count==0{continue;}
  for y in y0..y1{for x in x0..x1{let at=(y*96+x)*3;for k in 0..3{masked[at+k]=(sum[k]/count)as u8;}}}
  let (contrast_e,_)=super::vision_narrative::encode(&masked,&[],available,c)?;let sensitivity=global-dot(&contrast_e);
  rows.push(json!({"regionId":id,"originalBox":b,"actualCropSha256":hash(&crop),"counterfactualRasterSha256":hash(&masked),"localObjectiveAlignment":local,"wholeSceneAlignmentWithRegionRemoved":global-sensitivity,"wholeSceneAlignmentSensitivity":sensitivity,"combinedUncalibratedRelevance":local+sensitivity}));
 }
 rows.sort_by(|a,b|b["combinedUncalibratedRelevance"].as_f64().unwrap_or(f64::NEG_INFINITY).total_cmp(&a["combinedUncalibratedRelevance"].as_f64().unwrap_or(f64::NEG_INFINITY)));
 let pair_budget=q["grant"]["pairs"].as_u64().unwrap_or(0)as usize;let mut pairs=vec![];let mut frontier=RankedPairFrontier::new(rows.len());let mut excluded_overlap=0usize;
 // Pair-level union crops allow a relation-oriented question to attend to
 // two objects and their original intervening context. Pair ordering uses
 // the already evaluated individual evidence, not a task-specific label.
 while pairs.len()<pair_budget{let Some((i,j))=frontier.next_pair()else{break;};if c.load(Ordering::Acquire){return Err("E_CANCELLED: visual pair objective relevance".into());}
  let a:[f64;4]=serde_json::from_value(rows[i]["originalBox"].clone()).unwrap();let b:[f64;4]=serde_json::from_value(rows[j]["originalBox"].clone()).unwrap();if overlap_ratio(a,b)>0.85{excluded_overlap+=1;continue;}
  let union=[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])];let crop=letterbox_scene_crop(&rgb,width,height,union,c)?;
  let (v,_)=super::vision_narrative::encode(&crop,&[],available,c)?;let alignment=dot(&v);
  let individual=rows[i]["localObjectiveAlignment"].as_f64().unwrap().max(rows[j]["localObjectiveAlignment"].as_f64().unwrap());
  pairs.push(json!({"regionIds":[rows[i]["regionId"],rows[j]["regionId"]],"jointSourceExtent":union,"jointCropSha256":hash(&crop),"jointObjectiveAlignment":alignment,"jointAlignmentAboveBestIndividual":alignment as f64-individual,"relationEstablished":false}));
 }
 pairs.sort_by(|a,b|b["jointObjectiveAlignment"].as_f64().unwrap().total_cmp(&a["jointObjectiveAlignment"].as_f64().unwrap()));
 let raw_pin=hash(rgb);Ok(json!({"schema":"asterion.control.native-objective-visual-relevance/1","originalRasterSha256":raw_pin,"actualOriginalSourceRasterExtent":[width,height],"actualOriginalSourceCoordinateIdentity":format!("native-original-rgb:{raw_pin}:{width}x{height}"),"originalObjective":objective,"wholeSceneAlignment":global,"candidateRegionGeometrySupplied":supplied,"actualRegionsEvaluated":rows.len(),"actualProposedRegionCount":boxes.len(),"actualRegionRemovalContextUnavailableCount":boxes.len()-rows.len(),"actualPairsEvaluated":pairs.len(),"actualExaminedHighlyOverlappingPairCount":excluded_overlap,"actualUnexaminedPotentialPairCount":frontier.remaining(),"actualPairSearchCoverageComplete":frontier.remaining()==0,"unexaminedPairsNotNegativeEvidence":true,"rankedRegionEvidence":rows,"rankedPairContextEvidence":pairs,"relevanceMethod":"owned original photo-narrative alignment plus pixel-removal sensitivity; pair union retains original context","relativeScoresCalibrated":false,"currentSceneTruthEstablished":false,"causalMeaningEstablished":false,"generalVisualQualified":false,"candidateActivated":false,"externalModel":false}))
}

pub fn execute_cancelable(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if request["operation"]=="cognition.vision.joint_region_graph"{return joint_region_graph(request,cancel);}
 if request["operation"]=="cognition.vision.joint_region_relationships"{return joint_region_relationships(request,cancel);}
 if request["operation"]!="cognition.vision.relationships"{return Err("E_UNSUPPORTED: native visual cognition operation".into());}
 let text=|k:&str|request[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_VISUAL_INPUT: {k}"));
 let b1:[f64;4]=serde_json::from_value(request["subjectBox"].clone()).map_err(|e|format!("E_VISUAL_INPUT: subject box: {e}"))?;
 let b2:[f64;4]=serde_json::from_value(request["objectBox"].clone()).map_err(|e|format!("E_VISUAL_INPUT: object box: {e}"))?;
 rank(text("subject")?,text("object")?,b1,b2,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)
}
#[cfg(test)]mod native_scene_raster_tests{
 use super::*;
 #[test]fn source_training_letterbox_and_cached_conditional_relation_scores_match(){
  let c=AtomicBool::new(false);let mut rgb=vec![0;192*96*3];for p in rgb.chunks_exact_mut(3){p.copy_from_slice(&[21,94,183]);}
  let crop=letterbox_scene_crop(&rgb,192,96,[0.,0.,1.,1.],&c).unwrap();assert_eq!(&crop[..3],&[128,128,128]);assert_eq!(&crop[(48*96+48)*3..(48*96+48)*3+3],&[21,94,183]);
  let bank=embedded(64<<20).unwrap();let cache=scene_relation_cache(bank);let labels=bank.source["originalLabels"].as_object().unwrap().keys().take(6).cloned().collect::<Vec<_>>();
  for a in &labels{for b in &labels{let example=Example{label1:a.clone(),label2:b.clone(),box1:[0.1,0.2,0.5,0.9],box2:[0.3,0.1,0.8,0.5]};let original=predict_raw(&bank.model,&example,bank.params);let new=scene_predict(cache,&example);assert_eq!(original.len(),new.len());for(x,y)in original.iter().zip(new){assert_eq!(x.relation,y.relation);assert_eq!(x.score.to_bits(),y.score.to_bits());assert_eq!(x.fit_pair_count,y.fit_pair_count);}}}
 }
 #[test]fn complete_raster_crop_and_heap_prior_preserve_exact_uniform_original_pixels(){
  let c=AtomicBool::new(false);let mut rgb=vec![0u8;192*192*3];for p in rgb.chunks_exact_mut(3){p.copy_from_slice(&[21,94,183]);}
  for box_ in [[0.,0.,1.,1.],[0.2,0.2,0.3,0.3]]{let out=resize_scene_region(&rgb,192,192,box_,&c).unwrap();assert!(out.chunks_exact(3).all(|p|p==[21,94,183]));}
  assert!(resize_scene_region(&rgb,192,191,[0.,0.,1.,1.],&c).is_err());
  let mut heap=std::collections::BinaryHeap::new();for score in [0.,1.,-1.,2.]{retain_scene(&mut heap,SceneTriple{subject_region:0,object_region:1,subject_source_class:"a".into(),object_source_class:"b".into(),relation:"x".into(),relative_log_score:score,fit_pair_count:1},2);}
  assert_eq!(heap.into_sorted_vec().iter().map(|r|r.relative_log_score).collect::<Vec<_>>(),vec![2.,1.]);
 }
}
#[cfg(test)]
mod joint_tests{
 use super::*;
 #[test]fn exact_visual_region_graph_keeps_consistent_labels_across_cycle(){
  let c=AtomicBool::new(false);let rgb=vec![127u8;96*96*3];
  let regions=vec![json!({"regionId":"a","box":[0.05,0.1,0.4,0.75],"rgb96":rgb}),
   json!({"regionId":"b","box":[0.45,0.2,0.9,0.85],"rgb96":rgb}),json!({"regionId":"c","box":[0.2,0.6,0.8,0.95],"rgb96":rgb})];
  let q=json!({"operation":"cognition.vision.joint_region_graph","regions":regions,"candidatePairs":[{"subject":"a","object":"b"},{"subject":"b","object":"c"},{"subject":"c","object":"a"}],"grant":{"memoryBytes":128<<20}});
  let r=execute_cancelable(&q,&c).unwrap();
  assert_eq!(r["state"],"ranked");assert_eq!(r["regionsScored"],3);assert_eq!(r["conditionalRelationTriplesScored"],3*5850);
  assert_eq!(r["exactGlobalDiscreteAssignment"],true);assert_eq!(r["relationshipExistsEstablished"],false);
  let labels=r["regions"].as_array().unwrap().iter().map(|n|(n["regionId"].as_str().unwrap(),n["sourceClassId"].as_str().unwrap())).collect::<BTreeMap<_,_>>();
  for edge in r["candidateRelationEdges"].as_array().unwrap(){
   let h=&edge["globallyConsistentHypothesis"];
   assert_eq!(h["subjectSourceClass"],labels[h["subjectRegion"].as_str().unwrap()]);assert_eq!(h["objectSourceClass"],labels[h["objectRegion"].as_str().unwrap()]);
  }
 }
 #[test]fn expanded_original_profiles_score_all_forty_enrolled_categories(){
  let c=AtomicBool::new(false);let rgb=vec![127u8;96*96*3];
  for profile in ["expanded-relation-pooled","expanded-relation-native"]{
   let q=json!({"operation":"cognition.vision.joint_region_relationships","regionProfile":profile,
    "subjectRgb96":rgb,"objectRgb96":rgb,"subjectBox":[0.05,0.1,0.4,0.8],"objectBox":[0.5,0.2,0.95,0.9],
    "rankLimit":10,"grant":{"memoryBytes":64<<20}});
   let r=execute_cancelable(&q,&c).unwrap();
   assert_eq!(r["regionProfile"],profile);assert_eq!(r["classPairsScored"],1600);assert_eq!(r["tripleCandidatesScored"],41600);
   assert_eq!(r["rankedTripleHypotheses"].as_array().unwrap().len(),10);
   assert_eq!(r["fullCandidateSpaceScored"],true);assert_eq!(r["relationshipExistsEstablished"],false);
   assert_eq!(r["subjectRegionEvidence"]["automaticallyActivated"],false);
   assert!((r["totalEnrolledRelativeMass"].as_f64().unwrap()-1.0).abs()<1e-8);
  }
 }
 #[test]fn joint_ranking_preserves_all_source_class_hypotheses_and_uncertainty(){
  let c=AtomicBool::new(false);
  let rgb=vec![127u8;96*96*3];
  let q=json!({"operation":"cognition.vision.joint_region_relationships",
   "subjectRgb96":rgb,"objectRgb96":rgb,"subjectBox":[0.05,0.1,0.4,0.8],"objectBox":[0.5,0.2,0.95,0.9],
   "rankLimit":3,"grant":{"memoryBytes":64<<20}});
  let r=execute_cancelable(&q,&c).unwrap();
  assert_eq!(r["state"],"ranked");
  assert_eq!(r["classPairsScored"],225);
  assert_eq!(r["tripleCandidatesScored"],225*26);
  assert_eq!(r["rankedTripleHypotheses"].as_array().unwrap().len(),3);
  assert_eq!(r["regionRasterSuppliedNotDetected"],true);
  assert_eq!(r["relationshipExistsEstablished"],false);
  assert_eq!(r["verifiedSceneTruthEstablished"],false);
  assert_eq!(r["externalModel"],false);
  assert!(r["rankedTripleHypotheses"][0]["enrolledTripleRelativeScore"].as_f64().unwrap()>=r["rankedTripleHypotheses"][1]["enrolledTripleRelativeScore"].as_f64().unwrap());
  let mut full=q.clone();full["rankLimit"]=json!(5850);
  let all=execute_cancelable(&full,&c).unwrap();
  assert_eq!(all["rankedTripleHypotheses"].as_array().unwrap().len(),5850);
  assert_eq!(r["rankedTripleHypotheses"].as_array().unwrap(),&all["rankedTripleHypotheses"].as_array().unwrap()[..3]);
  assert_eq!(r["totalEnrolledRelativeMass"],all["totalEnrolledRelativeMass"]);
  assert_eq!(r["fullCandidateSpaceScored"],true);
  let mut invalid=q.clone();invalid["objectBox"]=json!([0.6,0.2,0.3,0.4]);
  assert!(execute_cancelable(&invalid,&c).is_err());
  invalid=q.clone();invalid["grant"]["memoryBytes"]=json!(1024);
  assert!(execute_cancelable(&invalid,&c).unwrap_err().starts_with("E_RESOURCE"));
  c.store(true,Ordering::Release);
  assert!(execute_cancelable(&q,&c).unwrap_err().starts_with("E_CANCELLED"));
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_geometry_ranks_conditional_relations_but_does_not_assert_existence(){
   let c=AtomicBool::new(false);let r=rank("Man","Bicycle",[0.2,0.1,0.55,0.85],[0.12,0.45,0.8,0.93],32<<20,&c).unwrap();
   assert_eq!(r["state"],"ranked");assert_eq!(r["heldCorrectCandidate"],602);assert_eq!(r["heldCorrectBaseline"],579);
   assert_eq!(r["relationshipExistsEstablished"],false);assert_eq!(r["observedWorldFactsAsserted"],false);
 }
}
pub fn native_original_visual_class_labels()->Result<Value,String>{
 let v:Value=serde_json::from_str(SOURCE).map_err(|e|e.to_string())?;
 if !v["originalLabels"].is_object(){return Err("E_INTEGRITY: original visual source class vocabulary".into());}
 Ok(json!({"labels":v["originalLabels"],"sourceDigest":hash(SOURCE.as_bytes())}))
}
