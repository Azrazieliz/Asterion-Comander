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
fn predict(m:&Model,e:&Example,p:Param)->Vec<Value>{
 let pair=m.pairs.get(&pair_key(e));let pn=pair.map_or(0.0,total);let n=total(&m.global);let k=m.global.len()as f64;
 let fs=features(e);let found=fs.iter().filter_map(|f|m.features.get(f).map(|row|(row,total(row)))).collect::<Vec<_>>();
 let mut scores=vec![];
 for(rel,&global)in &m.global{
  let gp=(global as f64+0.5)/(n+0.5*k);let own=pair.and_then(|m|m.get(rel)).copied().unwrap_or(0)as f64;
  let prior=(own+p.prior*gp)/(pn+p.prior);let mut score=prior.ln();
  if p.alpha!=0.0{for (row,support) in &found{let count=row.get(rel).copied().unwrap_or(0)as f64;let likelihood=(count+p.beta*gp)/(*support+p.beta);score+=p.alpha*(likelihood/gp).ln();}}
  scores.push((rel.clone(),score));
 }scores.sort_by(|a,b|b.1.total_cmp(&a.1).then_with(||a.0.cmp(&b.0)));scores.into_iter().map(|(r,score)|json!({"relation":r,"score":score,"fitPairCount":pair.and_then(|m|m.get(&r)).copied().unwrap_or(0),"fitRelationCount":m.global.get(&r).copied().unwrap_or(0)})).collect()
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
pub fn execute_cancelable(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if request["operation"]!="cognition.vision.relationships"{return Err("E_UNSUPPORTED: native visual cognition operation".into());}
 let text=|k:&str|request[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_VISUAL_INPUT: {k}"));
 let b1:[f64;4]=serde_json::from_value(request["subjectBox"].clone()).map_err(|e|format!("E_VISUAL_INPUT: subject box: {e}"))?;
 let b2:[f64;4]=serde_json::from_value(request["objectBox"].clone()).map_err(|e|format!("E_VISUAL_INPUT: object box: {e}"))?;
 rank(text("subject")?,text("object")?,b1,b2,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_geometry_ranks_conditional_relations_but_does_not_assert_existence(){
   let c=AtomicBool::new(false);let r=rank("Man","Bicycle",[0.2,0.1,0.55,0.85],[0.12,0.45,0.8,0.93],32<<20,&c).unwrap();
   assert_eq!(r["state"],"ranked");assert_eq!(r["heldCorrectCandidate"],602);assert_eq!(r["heldCorrectBaseline"],579);
   assert_eq!(r["relationshipExistsEstablished"],false);assert_eq!(r["observedWorldFactsAsserted"],false);
 }
}
