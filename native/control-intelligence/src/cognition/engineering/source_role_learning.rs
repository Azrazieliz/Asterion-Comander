//! Original source-attested language/identifier retrieval, fitted by native
//! co-occurrence statistics. File-disjoint selection/assessment does not
//! alter the fitted bank. This is ranked evidence, not confirmed source
//! semantics or permission to apply a candidate.
use super::{digest,resident_bytes,repository_autodiscovery::words};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone,Deserialize)]
#[serde(rename_all="camelCase")]
struct Declaration{id:String,path:String,name:String,owner:Option<String>,source_group:String,source_sha256:String,eligible_typed_value:bool}
#[derive(Clone,Deserialize)]
#[serde(rename_all="camelCase")]
struct Observation{id:String,text:String,source_group:String,source_sha256:String,comment_sha256:String,partition:String}
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Bank{schema:String,source_revision:String,catalog_digest:String,fit_evidence_digest:String,fit_groups:BTreeSet<String>,documents:u64,query_counts:BTreeMap<String,u64>,target_counts:BTreeMap<String,u64>,associations:BTreeMap<String,BTreeMap<String,u64>>}
struct Terms{ id:String, weighted:BTreeMap<String,u8>, target:BTreeSet<String> }
struct Catalog{rows:Vec<Terms>,identity:BTreeMap<String,(String,String)>,idf:BTreeMap<String,f64>}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source role learning".into())}else{Ok(())}}
fn hex64(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn catalog(original:&Value,c:&AtomicBool)->Result<Catalog,String>{
 let raw:Vec<Declaration>=serde_json::from_value(original.clone()).map_err(|e|format!("E_TYPE: original declaration catalog: {e}"))?;
 if raw.is_empty(){return Err("E_TYPE: original declaration catalog not empty".into())}
 let mut rows=vec![];let mut identity=BTreeMap::new();let mut df=BTreeMap::<String,u64>::new();
 for r in raw{check(c)?;if r.id.is_empty()||r.path.is_empty()||r.name.is_empty()||!hex64(&r.source_group)||!hex64(&r.source_sha256)||identity.insert(r.id.clone(),(r.source_group,r.source_sha256)).is_some(){return Err("E_SOURCE: distinct original source declaration identity".into())}
  let names=words(&r.name);let mut target=names.clone();let owner=r.owner.as_deref().and_then(|o|o.rsplit('.').next()).unwrap_or("");
  let owners=words(owner);target.extend(owners.iter().cloned());
  let mut weighted=BTreeMap::<String,u8>::new();
  for t in words(&r.path){weighted.insert(t,1);}
  for t in owners{weighted.insert(t,2);}
  for t in names{weighted.insert(t,5);}
  for t in weighted.keys(){*df.entry(t.clone()).or_default()+=1;}
  // Eligibility does not alter source retrieval; unsupported declarations
  // are still discoverable as original source candidates.
  let _=r.eligible_typed_value;
  rows.push(Terms{id:r.id,weighted,target});
 }
 let n=rows.len()as f64;
 let idf=df.into_iter().map(|(t,f)|(t,(1.+(n-f as f64+0.5)/(f as f64+0.5)).ln())).collect();
 Ok(Catalog{rows,identity,idf})
}
fn observations(v:&Value,catalog:&Catalog,partition:&str)->Result<Vec<Observation>,String>{
 let rows:Vec<Observation>=serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: original source description evidence: {e}"))?;
 let mut ids=BTreeSet::new();let mut comments=BTreeSet::new();
 if rows.is_empty(){return Err("E_SOURCE: original source descriptions required".into())}
 for row in &rows{if row.partition!=partition||row.text.trim().is_empty()||!hex64(&row.comment_sha256)||!ids.insert(row.id.as_str())||!comments.insert(row.comment_sha256.as_str())||
  catalog.identity.get(&row.id)!=Some(&(row.source_group.clone(),row.source_sha256.clone())){return Err("E_SOURCE: original source description identity or partition mismatch".into())}}
 Ok(rows)
}
fn memory(q:&Value)->Result<(),String>{
 let grant=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let need=resident_bytes(q)?.saturating_mul(4).saturating_add(4<<20);
 if need>grant{return Err(format!("E_RESOURCE: native source role learning requires {need} bytes"))}Ok(())
}
fn fit(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;
 let revision=q["sourceRevision"].as_str().filter(|v|!v.is_empty()).ok_or("E_SOURCE: original repository revision")?;
 let cat=catalog(&q["declarations"],c)?;
 let rows=observations(&q["observations"],&cat,"fit")?;
 let targets=cat.rows.iter().map(|r|(r.id.as_str(),&r.target)).collect::<BTreeMap<_,_>>();
 let mut model=Bank{schema:"asterion.control.owned-source-role-bank/1".into(),source_revision:revision.to_owned(),catalog_digest:digest("control.source.role.original.catalog",&q["declarations"])?,fit_evidence_digest:digest("control.source.role.fit.evidence",&q["observations"])?,fit_groups:BTreeSet::new(),documents:rows.len()as u64,query_counts:BTreeMap::new(),target_counts:BTreeMap::new(),associations:BTreeMap::new()};
 for row in rows{check(c)?;let query=words(&row.text);let target=targets[row.id.as_str()];model.fit_groups.insert(row.source_group);
  for token in target{*model.target_counts.entry(token.clone()).or_default()+=1;}
  for t in query{*model.query_counts.entry(t.clone()).or_default()+=1;let related=model.associations.entry(t).or_default();for a in target{*related.entry(a.clone()).or_default()+=1;}}
 }
 let value=serde_json::to_value(&model).map_err(|e|e.to_string())?;
 let pin=digest("control.source.role.bank",&value)?;
 let relation_count=model.associations.values().map(BTreeMap::len).sum::<usize>();
 Ok(json!({"schema":"asterion.control.owned-source-role-acquisition/1","state":"fit-complete","model":value,"modelDigest":pin,"fitDocuments":model.documents,"fitSourceGroups":model.fit_groups.len(),"queryTokenIdentities":model.query_counts.len(),"targetTokenIdentities":model.target_counts.len(),"sourceTokenAssociations":relation_count,"externalModel":false,"candidateActivated":false,"generalLanguageQualified":false}))
}
fn model(q:&Value,cat_digest:&str)->Result<Bank,String>{
 let value=&q["model"];let bank=serde_json::from_value::<Bank>(value.clone()).map_err(|e|format!("E_TYPE: source role bank: {e}"))?;
 if bank.schema!="asterion.control.owned-source-role-bank/1"||bank.catalog_digest!=cat_digest||bank.documents==0||bank.fit_groups.is_empty()||q["modelDigest"]!=digest("control.source.role.bank",value)?{return Err("E_REVISION: original source role bank identity".into())}
 for (query,targets) in &bank.associations{let qn=*bank.query_counts.get(query).ok_or("E_SOURCE: learned source query token identity")?;
  if qn==0||qn>bank.documents||targets.iter().any(|(t,&n)|n==0||n>qn||n>bank.target_counts.get(t).copied().unwrap_or(0)){return Err("E_SOURCE: invalid original token association count".into())}
 }
 Ok(bank)
}
// The scorer receives only source-role query tokens and original candidate
// metadata. The assessment target is never supplied to the scoring path.
fn scores(query:&str,cat:&Catalog,bank:&Bank,c:&AtomicBool)->Result<Vec<(usize,f64,f64)>,String>{
 let query=words(query);
 let learned=query.iter().filter_map(|q|{let nq=*bank.query_counts.get(q)? as f64;let relations=bank.associations.get(q)?;
  let candidates=relations.iter().filter_map(|(t,&count)|{
   if count<2||t==q{return None}
   let nt=*bank.target_counts.get(t)? as f64;let n=count as f64;
   let pmi=(n*bank.documents as f64/(nq*nt)).ln().max(0.0);
   Some((t.as_str(),pmi*n/(n+2.0)*cat.idf.get(t).copied().unwrap_or(0.0)))
  }).collect::<BTreeMap<_,_>>();
  if candidates.is_empty(){None}else{Some(candidates)}
 }).collect::<Vec<_>>();
 let mut out=Vec::with_capacity(cat.rows.len());
 for (i,row)in cat.rows.iter().enumerate(){if i%64==0{check(c)?}
  let exact=query.iter().filter_map(|t|row.weighted.get(t).map(|w|*w as f64*cat.idf.get(t).copied().unwrap_or(0.0))).sum::<f64>();
  let related=learned.iter().map(|rel|row.target.iter().filter_map(|t|rel.get(t.as_str()).map(|v|v* f64::from(row.weighted.get(t).copied().unwrap_or(1))/5.)).fold(0.0,f64::max)).sum::<f64>();
  out.push((i,exact,related));
 }Ok(out)
}
#[derive(Default)]struct Metric{n:u64,top1:u64,top5:u64,top10:u64,top50:u64,mrr:f64,rows:Vec<Value>}
fn assess(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;
 let cat=catalog(&q["declarations"],c)?;let pin=digest("control.source.role.original.catalog",&q["declarations"])?;
 let bank=model(q,&pin)?;
 if q["sourceRevision"]!=bank.source_revision{return Err("E_REVISION: learned source role repository revision changed".into())}
 let partition=q["partition"].as_str().filter(|p|matches!(*p,"selection"|"held")).ok_or("E_TYPE: disjoint source role evaluation partition")?;
 let rows=observations(&q["observations"],&cat,partition)?;
 if rows.iter().any(|r|bank.fit_groups.contains(&r.source_group)){return Err("E_SCOPE: original fit and assessment source files overlap".into())}
 let weights=q["weights"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: candidate source-role weights")?.iter().map(|v|v.as_f64().filter(|f|f.is_finite()&&*f>=0.).ok_or("E_TYPE: finite nonnegative source role weight")).collect::<Result<Vec<_>,_>>()?;
 let mut metrics=weights.iter().map(|_|Metric::default()).collect::<Vec<_>>();
 for row in &rows{check(c)?;let scored=scores(&row.text,&cat,&bank,c)?;
  for (weight,metric) in weights.iter().zip(metrics.iter_mut()){
   let mut ranked=scored.iter().map(|&(i,e,l)|(i,e+weight*l)).collect::<Vec<_>>();
   ranked.sort_by(|(ai,a),(bi,b)|b.total_cmp(a).then_with(||cat.rows[*ai].id.cmp(&cat.rows[*bi].id)));
   let at=ranked.iter().position(|&(i,_)|cat.rows[i].id==row.id).ok_or("E_INTEGRITY: original role assessment target missing")?+1;
   let order=ranked.iter().map(|&(i,_)|cat.rows[i].id.as_str()).collect::<Vec<_>>();
   let order_digest=digest("control.source.role.full.ranking",&json!(order))?;
   metric.n+=1;metric.top1+=u64::from(at==1);metric.top5+=u64::from(at<=5);metric.top10+=u64::from(at<=10);metric.top50+=u64::from(at<=50);metric.mrr+=1./at as f64;
   metric.rows.push(json!({"originalDeclarationId":row.id,"originalCommentSha256":row.comment_sha256,"originalSourceGroup":row.source_group,"rank":at,"fullyScoredDeclarations":ranked.len(),"fullRankingDigest":order_digest}));
  }
 }
 let report=weights.into_iter().zip(metrics).map(|(w,m)|json!({"weight":w,"rows":m.n,"top1":m.top1,"top5":m.top5,"top10":m.top10,"top50":m.top50,"meanReciprocalRank":m.mrr/m.n as f64,"actualRanks":m.rows})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-source-role-held-assessment/1","state":"assessed","partition":partition,"modelDigest":q["modelDigest"],"actualNativeRankAssessment":true,"allSourceDeclarationsScored":cat.rows.len(),"actualOriginalQueries":rows.len(),"sourceGroupsDisjoint":true,"evaluationLabelsNotUsedInScoring":true,"sourceModelUpdated":false,"candidateActivated":false,"profiles":report,"generalLanguageQualified":false,"externalModel":false}))
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{match q["operation"].as_str(){Some("cognition.engineering.repository.role_fit")=>fit(q,c),Some("cognition.engineering.repository.role_assess")=>assess(q,c),_=>Err("E_UNSUPPORTED: original source role research operation".into())}}

#[cfg(test)]mod tests{
 use super::*;
 fn declaration(id:&str,path:&str,name:&str,g:u8)->Value{
  json!({"id":id,"path":path,"name":name,"owner":null,"sourceGroup":format!("{g:064x}"),"sourceSha256":format!("{g:064x}"),"eligibleTypedValue":true})
 }
 fn observation(id:&str,text:&str,g:u8,p:&str)->Value{
  json!({"id":id,"text":text,"sourceGroup":format!("{g:064x}"),"sourceSha256":format!("{g:064x}"),"commentSha256":format!("{g:064x}"),"partition":p})
 }
 #[test]fn learns_cross_file_rank_from_original_associations_and_rejects_fit_group_leak(){
  let c=AtomicBool::new(false);
  let declarations=json!([declaration("first","alpha.java","flushQueue",1),declaration("second","beta.java","resetQueue",2),declaration("third","gamma.java","windowOpen",3),declaration("zz","delta.java","drainQueue",4)]);
  let q=json!({"sourceRevision":"original","declarations":declarations,"observations":[observation("first","empty pending buffer",1,"fit"),observation("second","empty pending buffer again",2,"fit"),observation("third","show visible pane",3,"fit")],"grant":{"memoryBytes":32<<20}});
  let fitted=fit(&q,&c).unwrap();
  let q=json!({"sourceRevision":"original","declarations":declarations,"observations":[observation("zz","empty pending buffer",4,"held")],"grant":{"memoryBytes":32<<20},"model":fitted["model"],"modelDigest":fitted["modelDigest"],"partition":"held","weights":[0,1]});
  let r=assess(&q,&c).unwrap();
  assert_eq!(r["profiles"][0]["actualRanks"][0]["fullyScoredDeclarations"],4);
  assert!(r["profiles"][1]["actualRanks"][0]["rank"].as_u64().unwrap()<r["profiles"][0]["actualRanks"][0]["rank"].as_u64().unwrap());
  let mut leak=q.clone();leak["observations"]=json!([observation("first","empty pending buffer",1,"held")]);
  assert!(assess(&leak,&c).unwrap_err().starts_with("E_SCOPE"));
 }
}
