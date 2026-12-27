//! Recover reusable concept directions from exact owned fit-source image
//! prototypes and original independently attributed narratives. Unlike nearest
//! analogue ranking, this compares multiple positive source groups against
//! context-matched unmentioned controls and checks each pair with its entire
//! source group excluded. No unmentioned concept is classified as absent;
//! these are weak source attribution comparisons, not held qualification.
use super::{View,vision_narrative,sha,check,phrases,grammar};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,Mutex,atomic::AtomicBool}};
type R<T>=Result<T,String>;
#[derive(Clone)]struct Source{index:usize,id:String,labels:BTreeSet<String>,terms:BTreeSet<String>,vector:Vec<f32>}
struct Inventory{pin:String,model:String,sources:Vec<Source>,terms:BTreeMap<String,Vec<usize>>,bytes:u64}
static BANK:OnceLock<Inventory>=OnceLock::new();
static BASIS_CACHE:OnceLock<Mutex<BTreeMap<(String,String,String),Basis>>>=OnceLock::new();
fn inventory(rows:&[Value],source:&Value,memory:u64,c:&AtomicBool)->R<&'static Inventory>{
 let pin=source["sourcePrototypeMetadataSha256"].as_str().ok_or("E_INTEGRITY: corpus concept metadata pin")?;
 let model=source["modelSha256"].as_str().ok_or("E_INTEGRITY: corpus concept model pin")?;
 if let Some(b)=BANK.get(){if b.pin!=pin||b.model!=model{return Err("E_REVISION: corpus concept basis".into());}if b.bytes>memory/5{return Err("E_RESOURCE: native corpus concept inventory".into());}return Ok(b);}
 let mut sources=vec![];let mut terms=BTreeMap::<String,Vec<usize>>::new();let mut unique=BTreeSet::new();let mut bytes=0u64;
 for(i,r)in rows.iter().enumerate(){check(c)?;let(Some(id),Some(narrative))=(r["sourceImageId"].as_str(),r["sourceNarrative"].as_str())else{continue};if !unique.insert(id.to_owned())||r["sourceNarrativeSha256"]!=sha(narrative.as_bytes()){continue;}
 let attrs=phrases(narrative).into_iter().filter(|p|p.split_whitespace().count()<=3&&!p.split_whitespace().all(grammar)).collect::<BTreeSet<_>>();
 let labels=r["sourcePositiveClassIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let vector=vision_narrative::original_analogue_vector(i,memory)?;let j=sources.len();
 let cost=attrs.iter().map(|v|144+2*v.len()as u64).sum::<u64>()+labels.iter().map(|v|100+v.len()as u64).sum::<u64>()+vector.len()as u64*4+256;
 bytes=bytes.saturating_add(cost);if bytes>memory/5{return Err("E_RESOURCE: native corpus concept inventory".into());}
 for p in &attrs{terms.entry(p.clone()).or_default().push(j);}sources.push(Source{index:i,id:id.into(),labels,terms:attrs,vector});
 }
 terms.retain(|_,r|r.len()>=3&&r.len()*3<sources.len());let _=BANK.set(Inventory{pin:pin.into(),model:model.into(),sources,terms,bytes});let b=BANK.get().ok_or("E_INTEGRITY: native corpus concept inventory")?;if b.pin!=pin||b.model!=model{return Err("E_REVISION: corpus concept basis".into());}Ok(b)
}
fn dot(a:&[f32],b:&[f32])->f32{a.iter().zip(b).map(|(&x,&y)|x*y).sum()}
fn magnitude(a:&[f32])->f32{dot(a,a).sqrt()}
fn score(a:&[f32],b:&[f32])->f32{dot(a,b)/magnitude(b).max(1e-8)}
fn context(a:&Source,b:&Source,term:&str)->f32{
 let common=a.labels.intersection(&b.labels).count()as f32;let label=common/(a.labels.len().max(b.labels.len()).max(1)as f32);
 if common==0.{return 0.;}let words=a.terms.intersection(&b.terms).filter(|v|!v.contains(term)&&!term.contains(v.as_str())&&v.split_whitespace().count()==1).count()as f32;
 label+0.12*words/(1.+words)
}
#[derive(Clone)]struct Basis{pairs:Vec<(usize,usize)>,direction:Vec<f32>,positive:f32,control:f32,accuracy:f32,raw_margin:f32,context:f32}
fn basis(b:&Inventory,term:&str,work:&mut u64,c:&AtomicBool)->R<Option<Basis>>{
 let Some(ids)=b.terms.get(term)else{return Ok(None)};let mut pairs=vec![];let mut used=BTreeSet::new();let positives=ids.iter().copied().collect::<BTreeSet<_>>();
 // Each source is used at most once in a concept comparison, so its
 // leave-one-pair-out measurement does not leak another exemplar of this ID.
 for &a in ids{check(c)?;if *work<b.sources.len()as u64{return Ok(None)}*work-=b.sources.len()as u64;let x=&b.sources[a];let mut best:Option<(usize,f32,f32)>=None;
 for(j,y)in b.sources.iter().enumerate(){if positives.contains(&j)||used.contains(&j)||y.id==x.id{continue;}let k=context(x,y,term);if k<=0.{continue;}let visual=dot(&x.vector,&y.vector);if best.is_none_or(|(_,t,v)|k>t||(k==t&&visual>v)){best=Some((j,k,visual));}}
 if let Some((j,_,_))=best{used.insert(j);pairs.push((a,j));}}
 if pairs.len()<3{return Ok(None)}let mut direction=vec![0.;b.sources[0].vector.len()];let mut diffs=vec![];
 for &(a,z)in &pairs{let d=b.sources[a].vector.iter().zip(&b.sources[z].vector).map(|(&x,&y)|x-y).collect::<Vec<_>>();for(j,&v)in d.iter().enumerate(){direction[j]+=v;}diffs.push(d);}
 if magnitude(&direction)<1e-6{return Ok(None)}let mut success=0;let mut margins=vec![];let mut context_score=0.;
 for(i,&(a,z))in pairs.iter().enumerate(){let leave=direction.iter().zip(&diffs[i]).map(|(&x,&y)|x-y).collect::<Vec<_>>();let margin=score(&diffs[i],&leave);success+=usize::from(margin>0.);margins.push(margin);context_score+=context(&b.sources[a],&b.sources[z],term);}
 margins.sort_by(f32::total_cmp);let accuracy=success as f32/pairs.len()as f32;let raw_margin=margins[margins.len()/2];
 // Require recurrence in independent fit-source attribution pairs. Not a
 // probability or external-held assessment and never a physical identity.
 if accuracy<0.7||raw_margin<=0.{return Ok(None)}
 let n=pairs.len()as f32;let positive=pairs.iter().map(|&(i,_)|score(&b.sources[i].vector,&direction)).sum::<f32>()/n;let control=pairs.iter().map(|&(_,i)|score(&b.sources[i].vector,&direction)).sum::<f32>()/n;
 if positive<=control{return Ok(None)}Ok(Some(Basis{pairs,direction,positive,control,accuracy,raw_margin,context:context_score/n}))
}
fn intersection(a:[f64;4],b:[f64;4])->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn area(a:[f64;4])->f64{(a[2]-a[0]).max(0.)*(a[3]-a[1]).max(0.)}
fn exact_span(s:&str,term:&str)->Option<(usize,usize)>{let mut words=vec![];let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){words.push((a,i,s[a..i].to_lowercase()));}}if let Some(a)=start{words.push((a,s.len(),s[a..].to_lowercase()));}let t=term.split_whitespace().collect::<Vec<_>>();let x=words.windows(t.len()).find(|w|w.iter().map(|r|r.2.as_str()).eq(t.iter().copied()))?;Some((x[0].0,x.last()?.1))}
pub(super) fn infer(views:&[View],embeddings:&[Vec<f32>],rows:&[Value],source:&Value,memory:u64,c:&AtomicBool)->R<Value>{
 let b=inventory(rows,source,memory,c)?;if b.sources.is_empty(){return Ok(Value::Null)}let mut ranking=Vec::new();
 // Search the complete admitted corpus vocabulary using pooled source
 // discriminative contrast, not only phrases in the top retrieved captions.
 let mut work=(memory/1024).saturating_mul(views.len().max(1)as u64);let global=b.sources.iter().fold(vec![0.;b.sources[0].vector.len()],|mut a,r|{for(j,&x)in r.vector.iter().enumerate(){a[j]+=x;}a});let mut pending=0;
 for(term,ids)in &b.terms{check(c)?;if work<ids.len()as u64{pending+=1;continue;}work-=ids.len()as u64;let mut v=vec![0.;global.len()];for &i in ids{for(k,&x)in b.sources[i].vector.iter().enumerate(){v[k]+=x;}}for(k,x)in v.iter_mut().enumerate(){*x=*x/ids.len()as f32-global[k]/b.sources.len()as f32;}let q=embeddings.iter().map(|e|score(e,&v)).fold(f32::NEG_INFINITY,f32::max);ranking.push((q*(ids.len()as f32).ln_1p().sqrt(),term.clone()));}
 ranking.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));let mut models=Vec::new();let mut roles=Vec::new();let mut bytes=0u64;
 for(_,term)in ranking{check(c)?;if work<b.sources.len()as u64||bytes>memory/24{pending+=1;continue;}let key=(b.pin.clone(),b.model.clone(),term.clone());let cache=BASIS_CACHE.get_or_init(||Mutex::new(BTreeMap::new()));let cached={let m=cache.lock().map_err(|_|"E_INTEGRITY: corpus concept basis cache")?;m.get(&key).cloned()};let reused=cached.is_some();let f=if let Some(v)=cached{v}else{let Some(v)=basis(b,&term,&mut work,c)?else{continue;};let mut m=cache.lock().map_err(|_|"E_INTEGRITY: corpus concept basis cache")?;let used=m.values().map(|x|512+x.direction.len() as u64*4+x.pairs.len() as u64*16).sum::<u64>();let cost=512+v.direction.len()as u64*4+v.pairs.len()as u64*16;if used.saturating_add(cost)<=memory/32{m.insert(key,v.clone());}v};let midpoint=(f.positive+f.control)*0.5;let scale=(f.positive-f.control).max(1e-6);let actual=embeddings.iter().map(|e|(score(e,&f.direction)-midpoint)/scale).collect::<Vec<_>>();
 if actual.iter().all(|&x|x<=0.){continue;}let mut witnesses=vec![];for &(a,z)in &f.pairs{let r=&rows[b.sources[a].index];let Some(text)=r["sourceNarrative"].as_str()else{continue};let Some((start,end))=exact_span(text,&term)else{continue};let q=&rows[b.sources[z].index];witnesses.push(json!({"actualExactFitSourceImageId":r["sourceImageId"],"actualExactFitSourceNarrativeSha256":r["sourceNarrativeSha256"],"actualOriginalNarrativeConceptSpan":[start,end],"actualOriginalNarrativeConceptFragment":&text[start..end],"actualOriginalNarrativeConceptFragmentSha256":sha(text[start..end].as_bytes()),"actualMatchedUnmentionedControlSourceImageId":q["sourceImageId"],"actualMatchedUnmentionedControlNarrativeSha256":q["sourceNarrativeSha256"],"unmentionedControlNotProvenNegative":true}));}
 if witnesses.len()<3{continue;}let model=json!({"conditionalCorpusConcept":term,"actualFitSourceModelPin":b.model,"actualSourceBankPin":b.pin,"actualLearnedNativeContrastDirection":f.direction,"actualLeaveOneSourcePairOutAttributionOrderingRate":f.accuracy,"actualMedianLeaveOnePairOutMargin":f.raw_margin,"actualMatchedSourceContextOverlap":f.context,"actualPositiveSourceMean":f.positive,"actualUnmentionedControlMean":f.control,"actualIndependentFitAttributionWitnesses":witnesses,"independentHeldConceptQualificationEstablished":false});let model_pin=sha(&serde_json::to_vec(&model).map_err(|e|e.to_string())?);let cost=crate::resource::resident_bytes(&model).unwrap_or(u64::MAX).saturating_mul(2);if bytes.saturating_add(cost)>memory/24{pending+=1;continue;}bytes+=cost;
 for(i,v)in views.iter().enumerate(){if actual[i]<=0.{continue;}let local=views.iter().enumerate().filter(|(j,o)|*j!=i&&o.ordinal==v.ordinal&&o.source_pin==v.source_pin&&intersection(o.region,v.region)<0.2*area(o.region).min(area(v.region))).map(|(j,_)|actual[j]).fold(f32::NEG_INFINITY,f32::max);let distinguished=local.is_finite()&&actual[i]>local+0.20;let role=json!({"actualSourceViewIndex":i,"actualOriginalSourceOrdinal":v.ordinal,"actualOriginalSourceRasterSha256":v.source_pin,"actualDerivedSourceCropSha256":sha(&v.rgb96),"actualNormalizedSourceCropBox":v.region,"conditionalSourceRolePhrase":term,"actualIndependentFitAnalogueSupportCount":witnesses.len(),"actualCorpusConceptBasisSha256":model_pin,"actualCurrentSourceConceptContrast":actual[i],"actualDisjointSourceCropContrast":local.is_finite().then_some(local),"conditionalLocallyDistinguishedSourceRole":distinguished,"actualLeaveOneSourcePairOutAttributionOrderingRate":f.accuracy,"originalSourceAttributionNotCurrentIdentity":true});let cost=crate::resource::resident_bytes(&role).unwrap_or(u64::MAX).saturating_mul(2);if bytes.saturating_add(cost)>memory/24{pending+=1;continue;}bytes+=cost;roles.push(role);}
 models.push(json!({"actualConceptBasisSha256":model_pin,"actualConceptBasis":model,"actualReusedExactSourceQualifiedBasis":reused}));}
 Ok(json!({"schema":"asterion.control.native-source-corpus-concept-transfer/1","actualOriginalFitCorpusSourceCount":b.sources.len(),"actualCorpusVocabularyCount":b.terms.len(),"actualNativeContrastConceptBases":models,"actualSourceRoleCandidateReceipts":roles,"actualPendingConceptComparisonCount":pending,"independentHeldQualificationEstablished":false,"actualCurrentSourceRoleIdentityEstablished":false}))
}
