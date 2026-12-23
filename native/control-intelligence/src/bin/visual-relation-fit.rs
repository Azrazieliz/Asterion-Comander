//! Native conditional visual relation ranking learned from actual original
//! box-pair annotations. Unannotated pairs never act as negative labels.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs::File,io::{BufRead,BufReader},path::Path};
#[derive(Deserialize)]struct Example{image:String,label1:String,label2:String,box1:[f64;4],box2:[f64;4],relations:Vec<String>}
type Counts=BTreeMap<String,u64>;
#[derive(Default,Serialize,Deserialize)]struct Model{global:Counts,pairs:BTreeMap<String,Counts>,features:BTreeMap<String,Counts>}
#[derive(Clone,Copy,Serialize)]struct Param{prior:f64,alpha:f64,beta:f64}
#[derive(Clone,Default,Serialize)]struct Score{total:u64,top1:u64,top3:u64,seen_pair:u64}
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
fn count(map:&mut Counts,rel:&str){*map.entry(rel.into()).or_default()+=1;}
fn total(c:&Counts)->f64{c.values().sum::<u64>()as f64}
fn predict(m:&Model,e:&Example,p:Param)->Vec<String>{
 let pair=m.pairs.get(&pair_key(e));let pn=pair.map_or(0.0,total);let n=total(&m.global);let k=m.global.len()as f64;
 let fs=features(e);let found=fs.iter().filter_map(|f|m.features.get(f).map(|row|(row,total(row)))).collect::<Vec<_>>();
 let mut scores=vec![];
 for(rel,&global)in &m.global{
  let gp=(global as f64+0.5)/(n+0.5*k);let own=pair.and_then(|m|m.get(rel)).copied().unwrap_or(0)as f64;
  let prior=(own+p.prior*gp)/(pn+p.prior);let mut score=prior.ln();
  if p.alpha!=0.0{for (row,support) in &found{let count=row.get(rel).copied().unwrap_or(0)as f64;let likelihood=(count+p.beta*gp)/(*support+p.beta);score+=p.alpha*(likelihood/gp).ln();}}
  scores.push((rel.clone(),score));
 }scores.sort_by(|a,b|b.1.total_cmp(&a.1).then_with(||a.0.cmp(&b.0)));scores.into_iter().map(|(r,_)|r).collect()
}
fn each(path:&Path,mut f:impl FnMut(Example)->Result<(),String>)->Result<(),String>{
 for line in BufReader::new(File::open(path).map_err(|e|e.to_string())?).lines(){f(serde_json::from_str(&line.map_err(|e|e.to_string())?).map_err(|e|e.to_string())?)?;}Ok(())
}
fn part(id:&str)->&'static str{let h=hash(format!("control-original-photo-image-partition/1:{id}").as_bytes());let n=u32::from_str_radix(&h[..8],16).unwrap()%100;if n<70{"fit"}else if n<85{"selection"}else{"held"}}
fn evaluate(path:&Path,partition:&str,m:&Model,params:&[Param])->Vec<Score>{
 let mut out=vec![Score::default();params.len()];
 each(path,|e|{if part(&e.image)!=partition{return Err("source image group changed".into());}
  for(i,p)in params.iter().enumerate(){let rank=predict(m,&e,*p);let s=&mut out[i];s.total+=1;if m.pairs.contains_key(&pair_key(&e)){s.seen_pair+=1;}
   if rank.first().is_some_and(|r|e.relations.contains(r)){s.top1+=1;}if rank.iter().take(3).any(|r|e.relations.contains(r)){s.top3+=1;}
  }Ok(())
 }).unwrap();out
}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let source=Path::new(&args[1]);let out=Path::new(&args[2]);std::fs::create_dir_all(out).unwrap();
 let original=std::fs::read(source.join("manifest.json")).unwrap();let manifest:Value=serde_json::from_slice(&original).unwrap();
 let mut m=Model::default();let mut fit=0u64;let mut fit_imgs=BTreeSet::new();
 each(&source.join("fit.jsonl"),|e|{if part(&e.image)!="fit"{return Err("held source image entered fit".into());}
  fit_imgs.insert(e.image.clone());let fs=features(&e);let pair=pair_key(&e);
  for rel in e.relations{count(&mut m.global,&rel);count(m.pairs.entry(pair.clone()).or_default(),&rel);for f in &fs{count(m.features.entry(f.clone()).or_default(),&rel);}}
  fit+=1;Ok(())
 }).unwrap();
 let all=|p:&Counts|p.values().sum::<u64>();m.features.retain(|_,r|all(r)>=2);
 let mut parameters=vec![];for prior in [1.0,4.0,12.0]{for alpha in [0.0,0.05,0.1,0.2,0.35,0.6,1.0]{for beta in if alpha==0.0{vec![4.0]}else{vec![1.0,4.0,12.0]}{parameters.push(Param{prior,alpha,beta});}}}
 let selection=evaluate(&source.join("selection.jsonl"),"selection",&m,&parameters);
 let baseline=(0..parameters.len()).filter(|&i|parameters[i].alpha==0.0).max_by_key(|&i|(selection[i].top1,std::cmp::Reverse(i))).unwrap();
 let candidate=(0..parameters.len()).max_by_key(|&i|(selection[i].top1,std::cmp::Reverse(i))).unwrap();
 let held=evaluate(&source.join("held.jsonl"),"held",&m,&[parameters[baseline],parameters[candidate]]);
 let qualified=parameters[candidate].alpha>0.0&&selection[candidate].top1>selection[baseline].top1&&held[1].top1>held[0].top1;
 let report=json!({"schema":"asterion.control.original-visual-relationship-assessment/1","originalSource":manifest["originalSource"],"originalAnnotationSha256":manifest["sourceSha256"],"partitionSha256":hash(&original),"fitPairs":fit,"fitImages":fit_imgs.len(),"relationLabels":m.global.len(),"sourcePairs":m.pairs.len(),"learnedFeatureRows":m.features.len(),
   "baseline":parameters[baseline],"chosen":parameters[candidate],"selection":[selection[baseline],selection[candidate]],"held":[held[0],held[1]],"geometryContextIndependentlyImproved":qualified,
   "positiveAnnotatedPairsOnly":true,"unlabeledPairsUsedAsNegatives":false,"heldParametersUpdated":false,"externalModel":false,"generalVisualQualified":false});
 std::fs::write(out.join("assessment.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
 if qualified{std::fs::write(out.join("original-visual-relation-model.json"),serde_json::to_vec(&m).unwrap()).unwrap();}
 println!("{report}");
}
