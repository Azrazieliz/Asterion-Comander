//! Exact source-driven Rust repository candidate construction. Native syn
//! operator/literal spans are used only inside actually reached owned Rust
//! declarations. Every source opportunity, including coordinated edits in
//! different modules, is natively re-linked as a complete isolated original
//! repository before objective evaluation, never compiled or executed on the
//! host by this inference mechanism.
use super::{analysis,digest,repository,python_source::raw_digest,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,visit::{self,Visit}};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Site{path:String,symbol:String,sha:String,start:usize,end:usize,before:String,alternatives:Vec<String>}
struct Collector<'a>{source:&'a str,path:&'a str,symbol:&'a str,sha:&'a str,sites:Vec<Site>}
impl Collector<'_>{
 fn add(&mut self,span:proc_macro2::Span,before:&str,alternatives:&[&str]){
  let r=span.byte_range();if self.source.get(r.clone())!=Some(before){return;}
  self.sites.push(Site{path:self.path.into(),symbol:self.symbol.into(),sha:self.sha.into(),start:r.start,end:r.end,before:before.into(),alternatives:alternatives.iter().map(|x|(*x).into()).collect()});
 }
}
impl<'a> Visit<'a> for Collector<'_>{
 fn visit_expr_binary(&mut self,node:&'a syn::ExprBinary){
  let pair=match node.op{
   syn::BinOp::Gt(_)=>Some((">",&[">=","<","<=","==","!="][..])),
   syn::BinOp::Ge(_)=>Some((">=",&[">","<=","<","==","!="][..])),
   syn::BinOp::Lt(_)=>Some(("<",&["<=",">",">=","==","!="][..])),
   syn::BinOp::Le(_)=>Some(("<=",&["<",">=",">","==","!="][..])),
   syn::BinOp::Eq(_)=>Some(("==",&["!=","<=",">="][..])),
   syn::BinOp::Ne(_)=>Some(("!=",&["==",">","<"][..])),
   syn::BinOp::And(_)=>Some(("&&",&["||"][..])),
   syn::BinOp::Or(_)=>Some(("||",&["&&"][..])),
   _=>None,
  };if let Some((before,after))=pair{self.add(node.op.span(),before,after);}
  visit::visit_expr_binary(self,node);
 }
 fn visit_expr_unary(&mut self,node:&'a syn::ExprUnary){
  if matches!(node.op,syn::UnOp::Not(_)){self.add(node.op.span(),"!",&[""]);}
  visit::visit_expr_unary(self,node);
 }
 fn visit_expr_lit(&mut self,node:&'a syn::ExprLit){
  match &node.lit{
   syn::Lit::Bool(b)=>if b.value{self.add(b.span(),"true",&["false"]);}else{self.add(b.span(),"false",&["true"]);},
   syn::Lit::Int(n)=>{
    // Only exact original plain decimal spelling and original suffix. No
    // guessed radix/format transformation or unrepresentable literal.
    let range=n.span().byte_range();let before=format!("{}{}",n.base10_digits(),n.suffix());
    if self.source.get(range.clone())==Some(before.as_str()){
     if let Ok(value)=n.base10_parse::<u64>(){
      let mut alternatives=vec![];for candidate in [value.checked_sub(1),value.checked_add(1)].into_iter().flatten(){
       let fits=match n.suffix(){"i32"=>i32::try_from(candidate).is_ok(),"u32"=>u32::try_from(candidate).is_ok(),"i64"=>i64::try_from(candidate).is_ok(),"u64"=>true,"usize"=>usize::try_from(candidate).is_ok(),""=>true,_=>false};
       if fits{alternatives.push(format!("{candidate}{}",n.suffix()));}
      }
      if !alternatives.is_empty(){self.sites.push(Site{path:self.path.into(),symbol:self.symbol.into(),sha:self.sha.into(),start:range.start,end:range.end,before,alternatives});}
     }
    }
   },
   _=>{}
  }visit::visit_expr_lit(self,node);
 }
 // Nested items/closures are not part of this admitted top-level callable
 // spelling. Their owned source identity requires separate qualification.
 fn visit_item_fn(&mut self,_:&'a syn::ItemFn){}
 fn visit_expr_closure(&mut self,_:&'a syn::ExprClosure){}
}
fn reached_sites(snapshot:&Value,linked:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Site>,String>{
 let mut files=BTreeMap::<String,syn::File>::new();let mut result=vec![];
 let Some(symbols)=linked["resolvedSymbols"].as_array()else{return Ok(result);};
 let rows=snapshot["files"].as_array().ok_or("E_SOURCE: Rust source snapshot units")?;
 let root=&linked["entry"];let mut ordered=symbols.iter().collect::<Vec<_>>();
 ordered.sort_by_key(|s|s["path"]==root["path"]&&s["symbol"]==root["symbol"]);
 for row in ordered{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust source token opportunities".into());}
  let path=row["path"].as_str().ok_or("E_SOURCE: reached Rust path")?;let symbol=row["symbol"].as_str().ok_or("E_SOURCE: reached Rust function")?;let sha=row["sourceSha256"].as_str().ok_or("E_SOURCE: reached Rust digest")?;
  let source=rows.iter().find(|f|f["path"]==path).and_then(|f|f["source"].as_str()).ok_or("E_SOURCE: reached Rust source absent")?;
  if raw_digest(source)!=sha{return Err("E_REVISION: original Rust source token bytes changed".into());}
  if !files.contains_key(path){
   crate::reasoning::source::admit_rust_source(source,memory,c)?;
   let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: original reached Rust syntax: {e}"))?;files.insert(path.into(),parsed);
  }
  let mut fs=files[path].items.iter().filter_map(|item|if let syn::Item::Fn(f)=item{(f.sig.ident==symbol).then_some(f)}else{None});
  let Some(f)=fs.next()else{continue;};if fs.next().is_some(){continue;}
  let mut collector=Collector{source,path,symbol,sha,sites:vec![]};collector.visit_block(&f.block);
  collector.sites.sort();collector.sites.dedup();result.extend(collector.sites);
 }Ok(result)
}
fn token(site:&Site,after:&str)->Value{json!({"sourcePath":site.path,"sourceSymbol":site.symbol,"originalSourceSha256":site.sha,"startByte":site.start,"endByte":site.end,"before":site.before,"after":after})}
fn disjoint(a:&Site,b:&Site)->bool{a.path!=b.path||a.end<=b.start||b.end<=a.start}
fn apply_tokens(snapshot:&Value,tokens:&[Value])->Result<(Value,Vec<Value>),String>{
 let mut revised=snapshot.clone();let mut by_path=BTreeMap::<String,Vec<&Value>>::new();
 for t in tokens{by_path.entry(t["sourcePath"].as_str().ok_or("E_SOURCE: Rust proposed token path")?.into()).or_default().push(t);}
 let mut edits=vec![];
 for(path,mut group)in by_path{
  let unit=revised["files"].as_array_mut().and_then(|rows|rows.iter_mut().find(|f|f["path"]==path)).ok_or("E_SOURCE: Rust token source unit absent")?;
  let source=unit["source"].as_str().ok_or("E_SOURCE: original Rust source bytes")?;let before_sha=raw_digest(source);
  group.sort_by_key(|t|t["startByte"].as_u64().unwrap_or(u64::MAX));let mut end=0usize;
  for t in &group{
   let start=t["startByte"].as_u64().unwrap_or(u64::MAX)as usize;let stop=t["endByte"].as_u64().unwrap_or(0)as usize;
   let before=t["before"].as_str().ok_or("E_SOURCE: Rust original token spelling")?;
   if start<end||source.get(start..stop)!=Some(before)||t["originalSourceSha256"]!=before_sha||t["after"].as_str().is_none(){return Err("E_REVISION: Rust proposed token original bytes or overlap changed".into());}end=stop;
  }
  let mut replacement=source.to_owned();for t in group.iter().rev(){
   replacement.replace_range(t["startByte"].as_u64().unwrap()as usize..t["endByte"].as_u64().unwrap()as usize,t["after"].as_str().ok_or("E_SOURCE: Rust proposed token spelling")?);
  }
  let after_sha=raw_digest(&replacement);unit["source"]=json!(replacement);if unit.get("sha256").is_some(){unit["sha256"]=json!(after_sha);}
  edits.push(json!({"path":path,"beforeSha256":before_sha,"afterSha256":after_sha,"replacementSource":replacement,"sourceTokenEdits":group}));
 }
 revised["revision"]=json!(format!("isolated-rust-source-token-set:{}",digest("control.source.rust.token-set",&json!(tokens))?));Ok((revised,edits))
}
fn changes(a:&Value,b:&Value,path:&str,witness:&Value,out:&mut Vec<Value>,depth:usize)->Result<(),String>{
 if a==b{return Ok(());}if depth>256{return Err("E_RESOURCE: native Rust source candidate tree nesting".into());}
 match(a,b){
  (Value::Object(a),Value::Object(b)) if a.len()==b.len()&&a.keys().eq(b.keys())=>{for(k,v)in a{let other=&b[k];if v!=other{changes(v,other,&format!("{}/{}",path,k.replace('~',"~0").replace('/',"~1")),witness,out,depth+1)?;}}},
  (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>{for(i,(x,y))in a.iter().zip(b).enumerate(){changes(x,y,&format!("{path}/{i}"),witness,out,depth+1)?;}},
  _=>out.push(json!({"path":path,"field":"$expression","before":a,"after":b,"sourceNodeOperation":"exact-rust-repository-closure-reparse","rustSourceTokenWitnessSet":witness,"sourceProgramDerived":true})),
 }Ok(())
}
pub(super) fn frontier(snapshot:&Value,linked:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Vec<Value>>,String>{
 if linked["entry"]["language"]!="rust"{return Ok(vec![]);}
 let sites=reached_sites(snapshot,linked,memory,c)?;let mut candidates=vec![];
 // First examine actual nearest local alternatives. Then coordinate
 // primary opportunities across distinct original declarations/files,
 // before widening individual source operator alternatives.
 for site in sites.iter().take(32){if let Some(after)=site.alternatives.first(){candidates.push(vec![token(site,after)]);}}
 let mut paired=0usize;for across in [true,false]{'pairs: for (i,a)in sites.iter().take(24).enumerate(){for b in sites.iter().take(24).skip(i+1){
  if paired>=32{break 'pairs;}if (a.path!=b.path)!=across||!disjoint(a,b){continue;}
  if let Some((x,y))=a.alternatives.first().zip(b.alternatives.first()){candidates.push(vec![token(a,x),token(b,y)]);paired+=1;}
 }}}
 for rank in 1..5{for site in sites.iter().take(32){if candidates.len()>=80{break;}if let Some(after)=site.alternatives.get(rank){candidates.push(vec![token(site,after)]);}}}
 let mut output=vec![];let mut seen=BTreeSet::new();
 for tokens in candidates{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust repository source candidates".into());}
  let (revised,_)=apply_tokens(snapshot,&tokens)?;
  let candidate=match repository::import(&json!({"snapshot":revised,"entry":linked["entry"],"grant":{"memoryBytes":memory}}),c){
   Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue,
  };
  let Some(id)=candidate["programDigest"].as_str()else{continue;};if linked["programDigest"].as_str()==Some(id)||!seen.insert(id.to_owned())||analysis::pure_closed(&candidate["program"]).is_err(){continue;}
  let witness=json!({"sourceTokenEdits":tokens,"candidateNativeProgramDigest":id,"entireOriginalRustRepositoryClosureRelinked":true,"originalEntry":linked["entry"],"originalProgramDigest":linked["programDigest"],"ambientRustExecutedByInference":false});
  let mut chain=vec![];changes(&linked["program"],&candidate["program"],"",&witness,&mut chain,0)?;
  if !chain.is_empty(){output.push(chain);if resident_bytes(&json!(output))?.saturating_mul(4)>memory/2{output.pop();break;}}
 }
 Ok(output)
}
pub(super) fn materialize(snapshot:&Value,original:&Value,program:&Value,edits:&Value,memory:u64,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let Some(rows)=edits.as_array().filter(|v|!v.is_empty())else{return Ok(None);};let witness=&rows[0]["rustSourceTokenWitnessSet"];
 if witness.is_null()||!rows.iter().all(|v|v["rustSourceTokenWitnessSet"]==*witness)||witness["candidateNativeProgramDigest"]!=digest("control.engineering.source",program)?{return Ok(None);}
 if witness["originalEntry"]!=original["entry"]||witness["originalProgramDigest"]!=original["programDigest"]{return Err("E_REVISION: original Rust source candidate witness identity changed".into());}
 let Some(tokens)=witness["sourceTokenEdits"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let sites=reached_sites(snapshot,original,memory,c)?;
 for token_row in tokens{
  let qualified=sites.iter().any(|site|token_row["sourcePath"].as_str()==Some(site.path.as_str())&&token_row["sourceSymbol"].as_str()==Some(site.symbol.as_str())&&token_row["originalSourceSha256"].as_str()==Some(site.sha.as_str())&&json!(site.start)==token_row["startByte"]&&json!(site.end)==token_row["endByte"]&&token_row["before"].as_str()==Some(site.before.as_str())&&token_row["after"].as_str().is_some_and(|s|site.alternatives.iter().any(|x|x==s)));
  if !qualified{return Err("E_EVIDENCE: Rust candidate token not inside qualified original reached declaration".into());}
 }
 let (revised,source_edits)=apply_tokens(snapshot,tokens)?;
 let caller=original["entry"].clone();let caller_edited=tokens.iter().any(|t|t["sourcePath"]==caller["path"]&&t["sourceSymbol"]==caller["symbol"]);
 let mut proposal=if source_edits.len()==1{let edit=&source_edits[0];json!({"state":"source-proposed","schema":"asterion.control.rust-source-token-proposal/1","language":"rust","sourcePath":edit["path"],"beforeSha256":edit["beforeSha256"],"afterSha256":edit["afterSha256"],"replacementSource":edit["replacementSource"],"sourceEdits":source_edits})}else{json!({"state":"source-proposed","schema":"asterion.control.interprocedural-source-set/1","language":"rust","sourceEdits":source_edits})};
 proposal["sourceTokenWitnessSet"]=witness.clone();proposal["sourceClosureDerivedCandidate"]=json!(true);proposal["minimalSourceTokenEdits"]=json!(true);
 proposal["nativeAuthoredSource"]=json!(true);proposal["interproceduralExactHelperEdit"]=json!(true);proposal["originalPublicEntry"]=caller;proposal["callerSourceReconstructionUsed"]=json!(caller_edited);
 proposal["originalSnapshotModified"]=json!(false);proposal["publicationAuthorized"]=json!(false);proposal["externalEffectsAuthorized"]=json!(false);proposal["hostCompilerQualificationPending"]=json!(true);
 Ok(Some((revised,proposal)))
}
/// Invert a separately frozen native candidate through the exact original
/// Rust token frontier. No guessed source edit is accepted: the candidate
/// must have been produced by a fresh native source closure re-link with
/// the same immutable program digest, then the full token witness is checked.
pub(super) fn materialize_frozen_candidate(snapshot:&Value,original:&Value,program:&Value,memory:u64,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if original["entry"]["language"]!="rust"{return Ok(None);}
 let wanted=digest("control.engineering.source",program)?;
 for chain in frontier(snapshot,original,memory,c)?{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: transferred exact Rust source candidate".into());}
  if chain.first().is_some_and(|row|row["rustSourceTokenWitnessSet"]["candidateNativeProgramDigest"].as_str()==Some(wanted.as_str())){
   return materialize(snapshot,original,program,&json!(chain),memory,c);
  }
 }
 Ok(None)
}
