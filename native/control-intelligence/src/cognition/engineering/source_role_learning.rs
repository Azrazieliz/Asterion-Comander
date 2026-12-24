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
struct Declaration{id:String,path:String,name:String,owner:Option<String>,source_group:String,source_sha256:String,eligible_typed_value:bool,#[serde(default)]body_code:Option<String>,#[serde(default)]body_code_sha256:Option<String>}
#[derive(Clone,Deserialize)]
#[serde(rename_all="camelCase")]
struct Observation{id:String,text:String,source_group:String,source_sha256:String,comment_sha256:String,partition:String}
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Bank{schema:String,source_revision:String,catalog_digest:String,fit_evidence_digest:String,fit_groups:BTreeSet<String>,documents:u64,query_counts:BTreeMap<String,u64>,target_counts:BTreeMap<String,u64>,associations:BTreeMap<String,BTreeMap<String,u64>>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]body_counts:BTreeMap<String,u64>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")]body_associations:BTreeMap<String,BTreeMap<String,u64>>}
struct Terms{ id:String, weighted:BTreeMap<String,u8>, target:BTreeSet<String>,body:BTreeSet<String> }
struct Catalog{rows:Vec<Terms>,identity:BTreeMap<String,(String,String)>,idf:BTreeMap<String,f64>,body_idf:BTreeMap<String,f64>}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source role learning".into())}else{Ok(())}}
fn hex64(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn catalog(original:&Value,c:&AtomicBool)->Result<Catalog,String>{
 let raw:Vec<Declaration>=serde_json::from_value(original.clone()).map_err(|e|format!("E_TYPE: original declaration catalog: {e}"))?;
 if raw.is_empty(){return Err("E_TYPE: original declaration catalog not empty".into())}
 let mut rows=vec![];let mut identity=BTreeMap::new();let mut df=BTreeMap::<String,u64>::new();let mut body_df=BTreeMap::<String,u64>::new();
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
  let body=match (r.body_code,r.body_code_sha256){
   (Some(code),Some(pin)) if asterion_store::persistence::hash(code.as_bytes())==pin=>words(&code),
   (None,None)=>BTreeSet::new(),
   _=>return Err("E_INTEGRITY: original comment-free source body identity".into())
  };
  for token in &body{*body_df.entry(token.clone()).or_default()+=1;}
  rows.push(Terms{id:r.id,weighted,target,body});
 }
 let n=rows.len()as f64;
 let idf=df.into_iter().map(|(t,f)|(t,(1.+(n-f as f64+0.5)/(f as f64+0.5)).ln())).collect();
 let body_idf=body_df.into_iter().map(|(t,f)|(t,(1.+(n-f as f64+0.5)/(f as f64+0.5)).ln())).collect();
 Ok(Catalog{rows,identity,idf,body_idf})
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
 let targets=cat.rows.iter().map(|r|(r.id.as_str(),r)).collect::<BTreeMap<_,_>>();
 let mut model=Bank{schema:"asterion.control.owned-source-role-bank/1".into(),source_revision:revision.to_owned(),catalog_digest:digest("control.source.role.original.catalog",&q["declarations"])?,fit_evidence_digest:digest("control.source.role.fit.evidence",&q["observations"])?,fit_groups:BTreeSet::new(),documents:rows.len()as u64,query_counts:BTreeMap::new(),target_counts:BTreeMap::new(),associations:BTreeMap::new(),body_counts:BTreeMap::new(),body_associations:BTreeMap::new()};
 for row in rows{check(c)?;let query=words(&row.text);let target=targets[row.id.as_str()];model.fit_groups.insert(row.source_group);
  for token in &target.target{*model.target_counts.entry(token.clone()).or_default()+=1;}
  for token in &target.body{*model.body_counts.entry(token.clone()).or_default()+=1;}
  for t in query{
   *model.query_counts.entry(t.clone()).or_default()+=1;
   let related=model.associations.entry(t.clone()).or_default();for a in &target.target{*related.entry(a.clone()).or_default()+=1;}
   if !target.body.is_empty(){let related=model.body_associations.entry(t).or_default();for a in &target.body{*related.entry(a.clone()).or_default()+=1;}}
  }
 }
 let value=serde_json::to_value(&model).map_err(|e|e.to_string())?;
 let pin=digest("control.source.role.bank",&value)?;
 let relation_count=model.associations.values().map(BTreeMap::len).sum::<usize>();
 Ok(json!({"schema":"asterion.control.owned-source-role-acquisition/1","state":"fit-complete","model":value,"modelDigest":pin,"fitDocuments":model.documents,"fitSourceGroups":model.fit_groups.len(),"queryTokenIdentities":model.query_counts.len(),"targetTokenIdentities":model.target_counts.len(),"sourceTokenAssociations":relation_count,"sourceBodyTokenIdentities":model.body_counts.len(),"sourceBodyTokenAssociations":model.body_associations.values().map(BTreeMap::len).sum::<usize>(),"externalModel":false,"candidateActivated":false,"generalLanguageQualified":false}))
}
fn model(q:&Value,cat_digest:&str)->Result<Bank,String>{
 let value=&q["model"];let bank=serde_json::from_value::<Bank>(value.clone()).map_err(|e|format!("E_TYPE: source role bank: {e}"))?;
 if bank.schema!="asterion.control.owned-source-role-bank/1"||bank.catalog_digest!=cat_digest||bank.documents==0||bank.fit_groups.is_empty()||q["modelDigest"]!=digest("control.source.role.bank",value)?{return Err("E_REVISION: original source role bank identity".into())}
 for (associations,counts) in [(&bank.associations,&bank.target_counts),(&bank.body_associations,&bank.body_counts)]{
  for (query,targets) in associations{let qn=*bank.query_counts.get(query).ok_or("E_SOURCE: learned source query token identity")?;
   if qn==0||qn>bank.documents||targets.iter().any(|(t,&n)|n==0||n>qn||n>counts.get(t).copied().unwrap_or(0)){return Err("E_SOURCE: invalid original token association count".into())}
  }
 }
 Ok(bank)
}
// The scorer receives only source-role query tokens and original candidate
// metadata. The assessment target is never supplied to the scoring path.
fn learned_relations<'a>(query:&BTreeSet<String>,documents:u64,query_counts:&BTreeMap<String,u64>,target_counts:&BTreeMap<String,u64>,associations:&'a BTreeMap<String,BTreeMap<String,u64>>,idf:&BTreeMap<String,f64>)->Vec<BTreeMap<&'a str,f64>>{
 query.iter().filter_map(|q|{
  let nq=*query_counts.get(q)? as f64;let relations=associations.get(q)?;
  let candidates=relations.iter().filter_map(|(t,&count)|{
   if count<2||t==q{return None}
   let nt=*target_counts.get(t)? as f64;let n=count as f64;
   let pmi=(n*documents as f64/(nq*nt)).ln().max(0.0);
   Some((t.as_str(),pmi*n/(n+2.0)*idf.get(t).copied().unwrap_or(0.0)))
  }).collect::<BTreeMap<_,_>>();
  if candidates.is_empty(){None}else{Some(candidates)}
 }).collect()
}
fn scores(query:&str,cat:&Catalog,bank:&Bank,needed:(bool,bool,bool),c:&AtomicBool)->Result<Vec<(usize,f64,f64,f64,f64)>,String>{
 let query=words(query);
 let learned=if needed.0{learned_relations(&query,bank.documents,&bank.query_counts,&bank.target_counts,&bank.associations,&cat.idf)}else{vec![]};
 let context_learned=if needed.2{learned_relations(&query,bank.documents,&bank.query_counts,&bank.body_counts,&bank.body_associations,&cat.body_idf)}else{vec![]};
 let mut out=Vec::with_capacity(cat.rows.len());
 for (i,row)in cat.rows.iter().enumerate(){if i%64==0{check(c)?}
  let exact=query.iter().filter_map(|t|row.weighted.get(t).map(|w|*w as f64*cat.idf.get(t).copied().unwrap_or(0.0))).sum::<f64>();
  let related=learned.iter().map(|rel|row.target.iter().filter_map(|t|rel.get(t.as_str()).map(|v|v* f64::from(row.weighted.get(t).copied().unwrap_or(1))/5.)).fold(0.0,f64::max)).sum::<f64>();
  // Candidate context is original declaration code with comments removed.
  // Length normalization prevents large unrelated bodies winning merely
  // because they contain many distinct words.
  let normalizer=(1.+row.body.len()as f64/24.).sqrt();
  let context_exact=if needed.1{query.iter().filter(|t|row.body.contains(*t)).map(|t|cat.body_idf.get(t).copied().unwrap_or(0.0)).sum::<f64>()/normalizer}else{0.};
  let context_related=context_learned.iter().map(|rel|{
   if row.body.len()<rel.len(){row.body.iter().filter_map(|t|rel.get(t.as_str()).copied()).fold(0.0,f64::max)}
   else{rel.iter().filter_map(|(t,v)|if row.body.contains(*t){Some(*v)}else{None}).fold(0.0,f64::max)}
  }).sum::<f64>()/normalizer;
  out.push((i,exact,related,context_exact,context_related));
 }Ok(out)
}
#[derive(Clone,Copy)]struct Profile{weight:f64,context:f64,context_learned:f64}
fn finite_weight(v:&Value)->Result<f64,String>{v.as_f64().filter(|f|f.is_finite()&&*f>=0.).ok_or("E_TYPE: finite nonnegative source role weight".into())}
fn profiles(q:&Value)->Result<Vec<Profile>,String>{
 if let Some(profiles)=q["profiles"].as_array().filter(|v|!v.is_empty()){
  profiles.iter().map(|p|Ok(Profile{weight:finite_weight(&p["weight"])?,context:finite_weight(&p["contextWeight"])?,context_learned:finite_weight(&p["contextLearnedWeight"])?})).collect()
 }else{
  q["weights"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: candidate source-role weights")?.iter().map(|v|Ok(Profile{weight:finite_weight(v)?,context:0.,context_learned:0.})).collect()
 }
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
 let profiles=profiles(q)?;
 // Exact feature-family elision: a family with zero coefficient in every
 // requested profile cannot affect any score or full candidate ordering.
 let needed=(profiles.iter().any(|p|p.weight>0.),profiles.iter().any(|p|p.context>0.),profiles.iter().any(|p|p.context_learned>0.));
 let mut metrics=profiles.iter().map(|_|Metric::default()).collect::<Vec<_>>();
 for row in &rows{check(c)?;let scored=scores(&row.text,&cat,&bank,needed,c)?;
  for (profile,metric) in profiles.iter().zip(metrics.iter_mut()){
   let mut ranked=scored.iter().map(|&(i,e,l,ctx,related)|(i,e+profile.weight*l+profile.context*ctx+profile.context_learned*related)).collect::<Vec<_>>();
   ranked.sort_by(|(ai,a),(bi,b)|b.total_cmp(a).then_with(||cat.rows[*ai].id.cmp(&cat.rows[*bi].id)));
   let at=ranked.iter().position(|&(i,_)|cat.rows[i].id==row.id).ok_or("E_INTEGRITY: original role assessment target missing")?+1;
   let order=ranked.iter().map(|&(i,_)|cat.rows[i].id.as_str()).collect::<Vec<_>>();
   let order_digest=digest("control.source.role.full.ranking",&json!(order))?;
   metric.n+=1;metric.top1+=u64::from(at==1);metric.top5+=u64::from(at<=5);metric.top10+=u64::from(at<=10);metric.top50+=u64::from(at<=50);metric.mrr+=1./at as f64;
   metric.rows.push(json!({"originalDeclarationId":row.id,"originalCommentSha256":row.comment_sha256,"originalSourceGroup":row.source_group,"rank":at,"fullyScoredDeclarations":ranked.len(),"fullRankingDigest":order_digest}));
  }
 }
 let report=profiles.into_iter().zip(metrics).map(|(p,m)|json!({"weight":p.weight,"contextWeight":p.context,"contextLearnedWeight":p.context_learned,"rows":m.n,"top1":m.top1,"top5":m.top5,"top10":m.top10,"top50":m.top50,"meanReciprocalRank":m.mrr/m.n as f64,"actualRanks":m.rows})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-source-role-held-assessment/1","state":"assessed","partition":partition,"modelDigest":q["modelDigest"],"actualNativeRankAssessment":true,"allSourceDeclarationsScored":cat.rows.len(),"candidateCodeBodiesScored":cat.rows.iter().filter(|r|!r.body.is_empty()).count(),"actualOriginalQueries":rows.len(),"sourceGroupsDisjoint":true,"evaluationLabelsNotUsedInScoring":true,"sourceModelUpdated":false,"scoredFeatureFamilies":{"exactMetadata":true,"learnedMetadata":needed.0,"exactCodeContext":needed.1,"learnedCodeContext":needed.2},"candidateActivated":false,"profiles":report,"generalLanguageQualified":false,"externalModel":false}))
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
 #[test]fn source_body_context_is_pinned_and_acquires_associations_without_held_labels(){
  let c=AtomicBool::new(false);
  let with_body=|mut row:Value,code:&str|{row["bodyCode"]=json!(code);row["bodyCodeSha256"]=json!(asterion_store::persistence::hash(code.as_bytes()));row};
  let declarations=json!([
   with_body(declaration("a","alpha.java","start",1),"queue buffer pending clear"),
   with_body(declaration("b","beta.java","stop",2),"queue buffer pending clear"),
   with_body(declaration("c","gamma.java","view",3),"window display visible"),
   with_body(declaration("zz","delta.java","apply",4),"queue buffer pending clear")
  ]);
  let q=json!({"sourceRevision":"original","declarations":declarations,"observations":[observation("a","empty pending buffer",1,"fit"),observation("b","empty pending buffer again",2,"fit"),observation("c","show visible pane",3,"fit")],"grant":{"memoryBytes":32<<20}});
  let fit=fit(&q,&c).unwrap();
  assert!(fit["sourceBodyTokenAssociations"].as_u64().unwrap()>0);
  let q=json!({"sourceRevision":"original","declarations":declarations,"observations":[observation("zz","empty pending buffer",4,"held")],"grant":{"memoryBytes":32<<20},"model":fit["model"],"modelDigest":fit["modelDigest"],"partition":"held","profiles":[{"weight":0,"contextWeight":0,"contextLearnedWeight":0},{"weight":0,"contextWeight":1,"contextLearnedWeight":1}]});
  let result=assess(&q,&c).unwrap();
  assert_eq!(result["candidateCodeBodiesScored"],4);
  assert!(result["profiles"][1]["actualRanks"][0]["rank"].as_u64().unwrap()<result["profiles"][0]["actualRanks"][0]["rank"].as_u64().unwrap());
  let mut changed=q.clone();changed["declarations"][3]["bodyCode"]=json!("tampered");
  assert!(assess(&changed,&c).unwrap_err().starts_with("E_INTEGRITY"));
 }

}
