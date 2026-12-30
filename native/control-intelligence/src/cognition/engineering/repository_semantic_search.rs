//! Differential whole-repository repair over source-owned executable syntax.
//! A separately reviewed, source-disjoint implementation supplies only
//! public observations. Edits are derived from original target syntax and
//! linked call dependencies, not donor source text, target symbols or tests
//! supplied by the caller. A bounded candidate cannot replace live code.
use super::{analysis,digest,nonempty,repository_authored_evidence as authored,source_port_inventory,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,visit::{self,Visit},Item};
#[path="repository_document_semantics.rs"] pub(super) mod documented;
#[path="repository_missing_declaration_contract.rs"] mod missing_contract;
pub(super) use missing_contract::construct_intrinsic_body;
pub(super) use missing_contract::{static_documentary_body_draft,static_missing_body_set,static_documentary_return_boundary_draft};
#[path="repository_reference_role_alignment.rs"] mod reference_alignment;
#[path="repository_reference_mechanism_repair.rs"] mod reference_mechanism;
#[path="repository_internal_source_consensus.rs"] mod internal_source_consensus;
pub(super) fn internal_source_contracts(q:&Value,objective:&str,discovery:&Value,c:&AtomicBool)->Result<Option<Value>,String>{internal_source_consensus::run(q,objective,discovery,c)}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Edit{path:String,symbol:String,start:usize,end:usize,before:String,after:String,mechanism:String}
// Replacement vocabulary is generic source syntax, admitted only at exact
// compiler-owned token sites in the original source. No source role or
// application-specific operation is inferred from token spelling alone.
fn token_alternatives(original:&str)->Vec<String>{let group:&[&str]=match original{
 "&&"|"||"=>&["&&","||"],"=="|"!="|"<"|"<="|">"|">="=>&["==","!=","<","<=",">",">="],"==="|"!=="=>&["===","!=="],"+"|"-"|"*"|"/"|"%"=>&["+","-","*","/","%"],"and"|"or"=>&["and","or"],_=>&[]};group.iter().filter(|x|**x!=original).map(|x|(*x).to_owned()).collect()}
impl Edit{
 fn as_json(&self)->Value{json!({"path":self.path,"originalSymbol":self.symbol,"startByte":self.start,"endByte":self.end,"original":self.before,"replacement":self.after,"mechanism":self.mechanism})}
 fn overlaps(&self,o:&Self)->bool{self.path==o.path&&self.start<o.end&&o.start<self.end}
}
struct Mutator<'a>{source:&'a str,path:&'a str,symbol:String,edits:BTreeSet<Edit>,maximum:usize,exhausted:bool}
impl Mutator<'_>{
 fn add<T:Spanned>(&mut self,site:&T,replacement:String,mechanism:&str){let span=site.span().byte_range();let Some(original)=self.source.get(span.clone())else{return};if original==replacement{return;}if self.edits.len()>=self.maximum{self.exhausted=true;return;}self.edits.insert(Edit{path:self.path.into(),symbol:self.symbol.clone(),start:span.start,end:span.end,before:original.into(),after:replacement,mechanism:mechanism.into()});}
 fn text<T:Spanned>(&self,x:&T)->Option<&str>{self.source.get(x.span().byte_range())}
 fn swaps<T:Spanned>(&mut self,args:&syn::punctuated::Punctuated<T,syn::token::Comma>,site:&impl Spanned,mechanism:&str){if !(2..=4).contains(&args.len()){return;}let all=site.span().byte_range();let Some(whole)=self.source.get(all.clone())else{return};let a=args.iter().collect::<Vec<_>>();for i in 0..a.len(){for j in i+1..a.len(){let x=a[i].span().byte_range();let y=a[j].span().byte_range();if x.start<all.start||y.end>all.end||x.end>y.start{continue;}let Some(first)=self.source.get(x.clone())else{continue};let Some(second)=self.source.get(y.clone())else{continue};let mut s=whole.to_owned();s.replace_range(y.start-all.start..y.end-all.start,first);s.replace_range(x.start-all.start..x.end-all.start,second);self.add(site,s,mechanism);}}}
}
impl<'ast> Visit<'ast> for Mutator<'_>{
 fn visit_expr_binary(&mut self,e:&'ast syn::ExprBinary){let src=self.text(&e.op).unwrap_or("").to_owned();let alternatives:&[&str]=match src.as_str(){"=="|"!="|"<"|"<="|">"|">="=>&["==","!=","<","<=",">",">="],"&&"|"||"=>&["&&","||"],"+"|"-"|"*"|"/"|"%"=>&["+","-","*","/","%"],"&"|"|"|"^"=>&["&","|","^"],"<<"|">>"=>&["<<",">>"],_=>&[]};for a in alternatives{self.add(&e.op,(*a).into(),"source-operator-alternative");}if matches!(src.as_str(),"-"|"/"|"%"|"<"|"<="|">"|">="){if let(Some(a),Some(b))=(self.text(&e.left),self.text(&e.right)){self.add(e,format!("({b}) {src} ({a})"),"source-operand-role-exchange");}}visit::visit_expr_binary(self,e);}
 fn visit_expr_if(&mut self,e:&'ast syn::ExprIf){if let Some(condition)=self.text(&e.cond){self.add(&e.cond,format!("!({condition})"),"source-branch-predicate-inversion");}visit::visit_expr_if(self,e);}
 fn visit_expr_unary(&mut self,e:&'ast syn::ExprUnary){if let Some(x)=self.text(&e.expr){self.add(e,x.to_owned(),"source-unary-removal");}visit::visit_expr_unary(self,e);}
 fn visit_expr_call(&mut self,e:&'ast syn::ExprCall){self.swaps(&e.args,e,"source-call-argument-role-exchange");visit::visit_expr_call(self,e);}
 fn visit_expr_method_call(&mut self,e:&'ast syn::ExprMethodCall){self.swaps(&e.args,e,"source-method-argument-role-exchange");visit::visit_expr_method_call(self,e);}
 fn visit_expr_lit(&mut self,e:&'ast syn::ExprLit){match &e.lit{syn::Lit::Bool(v)=>self.add(e,(!v.value).to_string(),"source-boolean-complement"),syn::Lit::Int(v)=>{if let Ok(n)=v.base10_parse::<i64>(){for x in [n.checked_sub(1),n.checked_add(1)].into_iter().flatten().filter(|n|*n>=0){self.add(e,format!("{x}{}",v.suffix()),"source-boundary-offset");}}},_=>{}}visit::visit_expr_lit(self,e);}
 // Tests, item/nested declarations, and macro token streams are never edited.
 fn visit_item(&mut self,_:&'ast Item){}
}
#[derive(Clone)]
struct Port{entry:Value,program:Value,signature:Value,binding:Value,declaration:source_port_inventory::Declaration,dependencies:BTreeSet<(String,String)>,dependency_paths:BTreeSet<String>}
fn source_hashes(s:&Value)->Result<BTreeMap<String,String>,String>{let mut out=BTreeMap::new();for row in s["files"].as_array().ok_or("E_SCOPE: exact repository source files")?{let path=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact source bytes")?;let sha=asterion_store::persistence::hash(source.as_bytes());if row.get("sha256").is_some()&&row["sha256"]!=sha||out.insert(path,sha).is_some(){return Err("E_INTEGRITY: original repository file hash changed".into());}}Ok(out)}
fn link(s:&Value,d:&source_port_inventory::Declaration,m:u64,c:&AtomicBool,b:&mut Budget)->Result<Port,String>{let linked=source_port_inventory::link(s,d,&json!({"memoryBytes":m}),b,c)?;let mut deps=BTreeSet::new();let mut paths=BTreeSet::new();
 for row in linked.actual_source_binding["actualResolvedSymbols"].as_array().into_iter().flatten(){let path=row["path"].as_str().or_else(||row["sourcePath"].as_str());let symbol=row["symbol"].as_str().or_else(||row["name"].as_str());if let Some(path)=path{paths.insert(path.into());if let Some(symbol)=symbol{deps.insert((path.into(),symbol.into()));}}}
 for row in linked.actual_source_binding["actualSourceClosure"].as_array().into_iter().flatten(){if let Some(path)=row["path"].as_str().or_else(||row["sourcePath"].as_str()){paths.insert(path.into());}}
 let root_path=nonempty(&d.entry,"path")?;let root_symbol=nonempty(&d.entry,"symbol")?;paths.insert(root_path.clone());deps.insert((root_path,root_symbol));
 Ok(Port{entry:d.entry.clone(),program:linked.program,signature:linked.signature,binding:linked.actual_source_binding["originalEntryBinding"].clone(),declaration:d.clone(),dependencies:deps,dependency_paths:paths})}
fn inventory(s:&Value,m:u64,c:&AtomicBool,b:&mut Budget)->Result<BTreeMap<String,Port>,String>{let mut out=BTreeMap::new();for declaration in source_port_inventory::declarations(s,&json!({"memoryBytes":m}),b,c)?{let n=declaration.name.clone();out.insert(n,link(s,&declaration,m,c,b)?);}Ok(out)}
// A single unsupported private/public declaration must not erase the
// independently linkable original behavior of the rest of the repository.
// No completeness claim is permitted for this inventory; strict reference
// comparison still uses inventory() and refuses an incomplete interface.
fn documentary_inventory(s:&Value,m:u64,c:&AtomicBool,b:&mut Budget)->Result<(BTreeMap<String,Port>,Vec<(source_port_inventory::Declaration,String)>),String>{
 let mut out=BTreeMap::new();let mut unresolved=Vec::new();
 for mut declaration in source_port_inventory::declarations(s,&json!({"memoryBytes":m}),b,c)?{
  let n=declaration.name.clone();match link(s,&declaration,m,c,b){
   Ok(port)=>{out.insert(n,port);},
   Err(e) if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")=>return Err(e),
   Err(e)=>{
    // The exported Rust surface has exact callable identity but intentionally
    // avoids a second full index. Only an unlinked declaration needs its
    // independently parsed original type/span evidence for construction.
    if declaration.indexed.is_null()&&declaration.language=="rust"{
     let path=nonempty(&declaration.entry,"path")?;let file=s["files"].as_array().into_iter().flatten().find(|f|f["path"]==path).ok_or("E_INTEGRITY: original Rust declaration source missing")?;
     let source=nonempty(file,"source")?;b.spend(1,source.len()as u64)?;
     match crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":path,"source":source,"language":"rust","revision":s["revision"]}],"memory_bytes":m/4}),c){
      Ok(report)=>{let actual=&report["files"][0];let sha=asterion_store::persistence::hash(source.as_bytes());if actual["source_sha256"]!=sha{return Err("E_INTEGRITY: original Rust declaration analysis identity changed".into());}let unit=json!({"path":path,"language":"rust","file":actual,"sourceSha256":sha});let (rows,_)=super::repository_autodiscovery::unit_candidates(&unit);let mut matching=rows.into_iter().filter(|row|row["entry"]["symbol"]==declaration.entry["symbol"]);if let Some(row)=matching.next(){if matching.next().is_none(){declaration.indexed=row;}}}
      Err(error)if error.starts_with("E_CANCELLED")||error.starts_with("E_RESOURCE")||error.starts_with("E_INTEGRITY")=>return Err(error),Err(_)=>{}
     }
    }
    unresolved.push((declaration,e));
   }
  }
 }Ok((out,unresolved))
}
fn relink_known(s:&Value,ports:&BTreeMap<String,Port>,m:u64,c:&AtomicBool,b:&mut Budget)->Result<BTreeMap<String,Port>,String>{
 let mut out=BTreeMap::new();
 for(n,p)in ports{let updated=link(s,&p.declaration,m,c,b)?;if !same_interface(p,&updated){return Err("E_SCOPE: revised original admitted callable interface changed".into());}out.insert(n.clone(),updated);}
 Ok(out)
}
fn same_interface(a:&Port,b:&Port)->bool{a.signature["inputProjection"]["shape"]==b.signature["inputProjection"]["shape"]&&a.signature["returnProjection"]["shape"]==b.signature["returnProjection"]["shape"]&&a.program["numericPolicy"]==b.program["numericPolicy"]}
fn observed_execution(p:&Port,x:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{if !source_projection::matches(&p.signature["inputProjection"],x)?{return Ok(None);}match b.run(&p.program,x,c){Ok(actual)=>{if !source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],&actual["output"])?{return Ok(None);}Ok(Some(actual))},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>Ok(None),Err(e)=>Err(e)}}
fn observe(p:&Port,x:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{Ok(observed_execution(p,x,b,c)?.map(|v|v["output"].clone()))}
fn variations(x:&Value,seed:usize)->Vec<Value>{match x{
 Value::Bool(v)=>vec![json!(!v)],
 Value::Number(v)=>if let Some(n)=v.as_i64(){[n.checked_sub(1),n.checked_add(1),Some(0),Some(-(seed as i64+1)),Some(seed as i64+1)].into_iter().flatten().map(|n|json!(n)).collect()}else if let Some(n)=v.as_u64(){[n.checked_sub(1),n.checked_add(1),Some(0),Some(seed as u64+1)].into_iter().flatten().map(|n|json!(n)).collect()}else{vec![json!(0.0),json!(seed as f64+0.5)]},
 Value::String(v)=>vec![json!(""),json!(format!("{v}{seed}")),json!(v.chars().rev().collect::<String>()),json!(format!("source-{seed}"))],
 Value::Array(a)=>{let mut out=vec![];if !a.is_empty(){let mut x=a.clone();x.reverse();out.push(json!(x));let i=seed%a.len();let mut x=a.clone();x.remove(i);out.push(json!(x));let mut x=a.clone();x.push(a[i].clone());out.push(json!(x));for y in variations(&a[i],seed).into_iter().take(2){let mut x=a.clone();x[i]=y;out.push(json!(x));}}else{out.push(json!([seed]));}out},
 Value::Object(o)=>{let mut out=vec![];for(k,v)in o.iter().take(16){for y in variations(v,seed).into_iter().take(3){let mut x=o.clone();x.insert(k.clone(),y);out.push(json!(x));}}out},
 Value::Null=>vec![json!(seed),json!(""),json!(false)]}}
fn generated(shape:&Value,seed:usize,depth:usize)->Option<Value>{if depth>12{return None;}Some(match shape["kind"].as_str()?{
 "boolean"=>json!(seed%2==0),"string"=>json!(match seed%4{0=>String::new(),1=>"x".into(),2=>format!("q{seed}"),_=>"Ω".into()}),"null"=>Value::Null,
 "number"=>json!((seed as i64%31)-15),"integer"=>{let lo=shape["minimum"].as_i64().unwrap_or(i64::MIN);let hi=shape["maximum"].as_i64().unwrap_or(i64::MAX);json!(([0,1,-1,2,-2,7,-7,seed as i64, -(seed as i64)][seed%9]).clamp(lo,hi))},
 "unsignedInteger"=>{let lo=shape["minimum"].as_u64().unwrap_or(0);let hi=shape["maximum"].as_u64().unwrap_or(u64::MAX);json!(([0,1,2,7,seed as u64][seed%5]).clamp(lo,hi))},
 "record"=>{let mut m=serde_json::Map::new();for(i,(k,v))in shape["fields"].as_object()?.iter().enumerate(){m.insert(k.clone(),generated(v,seed.wrapping_div(3usize.pow((i.min(9))as u32)).wrapping_add(i*11),depth+1)?);}Value::Object(m)},
 "array"=>{let n=shape["length"].as_u64().unwrap_or((seed%5)as u64);if n>64{return None;}json!((0..n as usize).map(|i|generated(&shape["items"],seed.wrapping_add(i*5),depth+1)).collect::<Option<Vec<_>>>()?)},
 "union"=>{let v=shape["options"].as_array()?;generated(v.get(seed%v.len())?,seed,depth+1)?},
 "any"=>match seed%5{0=>Value::Null,1=>json!(seed),2=>json!(seed%2==0),3=>json!(format!("value-{seed}")),_=>json!([])},_=>return None})}
// Finite original argument products can be independently compared in full;
// a Boolean-only port cannot produce endless distinct held-out input values.
fn finite_domain(shape:&Value,cap:usize)->Option<Vec<Value>>{match shape["kind"].as_str()?{
 "boolean"=>Some(vec![json!(false),json!(true)]),"null"=>Some(vec![Value::Null]),
 "integer"=>{let(a,z)=(shape["minimum"].as_i64()?,shape["maximum"].as_i64()?);if z.checked_sub(a)? as usize>=cap{return None;}Some((a..=z).map(|n|json!(n)).collect())},
 "unsignedInteger"=>{let(a,z)=(shape["minimum"].as_u64()?,shape["maximum"].as_u64()?);if z.checked_sub(a)? >=cap as u64{return None;}Some((a..=z).map(|n|json!(n)).collect())},
 "record"=>{let mut rows=vec![serde_json::Map::new()];for(k,v)in shape["fields"].as_object()?{if source_projection::record_field_optional(shape,k){return None;}let d=finite_domain(v,cap)?;if rows.len().checked_mul(d.len())?>cap{return None;}let mut next=vec![];for row in rows{for x in &d{let mut y=row.clone();y.insert(k.clone(),x.clone());next.push(y);}}rows=next;}Some(rows.into_iter().map(Value::Object).collect())},
 _=>None}}
#[derive(Clone)]struct Case{port:String,input:Value,expected:Value,before:Option<Value>,provenance:String,before_receipt:Value,actual_reference_evidence:Value}
fn add_case(rows:&mut Vec<Case>,used:&mut BTreeSet<(String,String)>,name:&str,input:&Value,expected:&Value,authority:&str,reference:&Value,target:&Port,b:&mut Budget,c:&AtomicBool)->Result<(),String>{if used.insert((name.into(),input.to_string())){let before=observed_execution(target,input,b,c)?;rows.push(Case{port:name.into(),input:input.clone(),expected:expected.clone(),before:before.as_ref().map(|r|r["output"].clone()),before_receipt:before.as_ref().map_or(Value::Null,|r|r["receipt"].clone()),actual_reference_evidence:reference.clone(),provenance:authority.into()});}Ok(())}

fn apply(s:&Value,edits:&[Edit])->Result<Value,String>{let mut result=s.clone();let mut groups:BTreeMap<&str,Vec<&Edit>>=BTreeMap::new();for e in edits{groups.entry(&e.path).or_default().push(e);}
 for (path,mut edits)in groups{let row=result["files"].as_array_mut().ok_or("E_SCOPE: original source transaction")?.iter_mut().find(|r|r["path"]==path).ok_or("E_SCOPE: edit file missing")?;let mut source=row["source"].as_str().ok_or("E_SCOPE: exact original input")?.to_owned();edits.sort_by_key(|e|std::cmp::Reverse(e.start));let mut edge=source.len();for e in edits{if e.end>edge||source.get(e.start..e.end)!=Some(e.before.as_str()){return Err("E_INTEGRITY: overlapping or changed source preimage".into());}source.replace_range(e.start..e.end,&e.after);edge=e.start;}row["sha256"]=json!(asterion_store::persistence::hash(source.as_bytes()));row["source"]=json!(source);}
 Ok(result)}
fn evaluate(s:&Value,edits:&[Edit],ports:&BTreeMap<String,Port>,cases:&[Case],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<(usize,usize)>,String>{let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let candidate=apply(s,edits)?;let mut linked=BTreeMap::new();for(n,p)in ports{if edits.iter().any(|e|p.dependencies.contains(&(e.path.clone(),e.symbol.clone()))||p.dependency_paths.contains(&e.path)){let p2=match link(&candidate,&p.declaration,m,c,b){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};if !same_interface(p,&p2){return Ok(None);}linked.insert(n.clone(),p2);}}
 let mut failed=0;let mut regressions=0;for row in cases{let after=if let Some(p)=linked.get(&row.port){observe(p,&row.input,b,c)?}else{row.before.clone()};if after.as_ref()!=Some(&row.expected){failed+=1;if row.before.as_ref()==Some(&row.expected){regressions+=1;}}}Ok(Some((failed,regressions)))}
fn receipt_state(state:&str,baseline:usize,ports:&BTreeMap<String,Port>,cases:&[Case],b:&Budget)->Value{json!({"schema":"asterion.control.repository-differential-semantic-repair/1","state":state,"originalPublicCallableInterfaces":ports.keys().collect::<Vec<_>>(),"actualBaselineFailingObservations":baseline,"trainingObservations":cases.len(),"actualPublicSourceExecution":true,"externalHostExecution":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"referenceSourceTextReusedInCandidate":false,"globalRepairOptimalityProven":false,"receipt":b.receipt()})}
struct Frozen{edits:Vec<Edit>,revised:Value,new_hashes:BTreeMap<String,String>,next:BTreeMap<String,Port>,pin:String}
fn search(q:&Value,t:&Value,th:&BTreeMap<String,String>,ports:&BTreeMap<String,Port>,cases:&[Case],b:&mut Budget,c:&AtomicBool)->Result<(Value,Option<Frozen>),String>{
 let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let baseline=cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)).count();if baseline==0{return Ok((receipt_state("native-repository-no-observed-public-defect",baseline,ports,cases,b),None));}
 let failing=cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)).flat_map(|r|ports[&r.port].dependencies.iter().cloned()).collect::<BTreeSet<_>>();
 let mut variants=vec![];let maximum=q["grant"]["maxSourceAlternatives"].as_u64().unwrap_or(256).clamp(1,1024)as usize;
 // Foreign-language candidate sites come from the actual original linker
 // token receipts. Absence of exact sites is an unresolved mechanism, never
 // permission to guess a source span or copy a reference implementation.
 let mut token_sites=BTreeSet::new();for row in cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)){let p=&ports[&row.port];if p.declaration.language=="rust"{continue;}for site in p.binding["sourceTokenSites"].as_array().into_iter().flatten(){
 let path=site["sourcePath"].as_str().or_else(||site["path"].as_str()).unwrap_or(p.entry["path"].as_str().unwrap_or(""));if path.is_empty()||!p.dependency_paths.contains(path){continue;}let Some((a,z))=site["startByte"].as_u64().zip(site["endByte"].as_u64())else{continue;};let Some(before)=site["operator"].as_str().or_else(||site["originalToken"].as_str())else{continue;};
 token_sites.insert((path.to_owned(),site["symbol"].as_str().unwrap_or(p.entry["symbol"].as_str().unwrap_or("")).to_owned(),a as usize,z as usize,before.to_owned()));}}
 for(path,symbol,start,end,before)in token_sites{let row=t["files"].as_array().unwrap().iter().find(|r|r["path"]==path).ok_or("E_SCOPE: actual original token file missing")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact source token bytes")?;if source.get(start..end)!=Some(before.as_str()){return Err("E_INTEGRITY: original compiler token byte span changed".into());}for after in token_alternatives(&before){if variants.len()>=maximum{return Ok((receipt_state("native-repository-source-alternative-scope-exceeded",baseline,ports,cases,b),None));}variants.push(Edit{path:path.clone(),symbol:symbol.clone(),start,end,before:before.clone(),after,mechanism:"exact-original-multilingual-source-token-alternative".into()});}}

 for row in t["files"].as_array().unwrap(){let path=nonempty(row,"path")?;if !path.ends_with(".rs")||!failing.iter().any(|(p,_)|p==&path){continue;}let src=row["source"].as_str().unwrap();let ast=syn::parse_file(src).map_err(|_|"E_SOURCE: target source parse failed")?;let mut mutant=Mutator{source:src,path:&path,symbol:String::new(),edits:BTreeSet::new(),maximum:maximum.saturating_sub(variants.len()),exhausted:false};for f in ast.items.iter().filter_map(|x|if let Item::Fn(f)=x{Some(f)}else{None}){if c.load(Ordering::Acquire){return Err("E_CANCELLED: repository repair discovery".into());}let name=f.sig.ident.to_string();if !failing.contains(&(path.clone(),name.clone()))||f.attrs.iter().any(|a|a.path().is_ident("test")||a.path().is_ident("cfg")){continue;}mutant.symbol=name;mutant.visit_block(&f.block);}
 if mutant.exhausted{return Ok((receipt_state("native-repository-source-alternative-scope-exceeded",baseline,ports,cases,b),None));}variants.extend(mutant.edits);}
 let max_evals=q["grant"]["maxCandidateEvaluations"].as_u64().unwrap_or(512).clamp(1,4096)as usize;let beam=q["grant"]["maxRetainedRepairFrontier"].as_u64().unwrap_or(16).clamp(1,64)as usize;let depth=q["grant"]["maxChangedSourceExpressions"].as_u64().unwrap_or(3).clamp(1,5)as usize;
 let mut states=vec![(vec![],baseline)];let mut evaluated=0;let mut winning=vec![];let mut reached_cap=false;let mut frontier_truncated=false;
 for round in 1..=depth{let mut next=vec![];let mut seen=BTreeSet::new();for (prior,_)in &states{for (i,e)in variants.iter().enumerate(){if evaluated>=max_evals{reached_cap=true;break;}if prior.contains(&i)||prior.iter().any(|&j: &usize|variants[j].overlaps(e)){continue;}let mut indices=prior.clone();indices.push(i);indices.sort_unstable();if !seen.insert(indices.clone()){continue;}let edits=indices.iter().map(|&j|variants[j].clone()).collect::<Vec<_>>();evaluated+=1;let Some((failed,regressions))=evaluate(t,&edits,ports,cases,q,b,c)?else{continue;};if regressions!=0{continue;}if failed==0{winning.push(indices);}else{next.push((indices,failed));}}if reached_cap{break;}}
 if !winning.is_empty()||reached_cap{break;}next.sort_by(|a,b|a.1.cmp(&b.1).then(a.0.cmp(&b.0)));if next.len()>beam{frontier_truncated=true;}next.truncate(beam);if next.is_empty(){break;}states=next;if round==depth{break;}}
 let mut result=receipt_state(if winning.len()==1&&!reached_cap{"native-repository-public-evidence-candidate-frozen"}else if winning.len()>1{"native-repository-public-evidence-repair-ambiguous"}else{"native-repository-repair-unresolved-under-declared-search"},baseline,ports,cases,b);
 result["generatedSourceAlternatives"]=json!(variants.len());result["actualCandidateComparisons"]=json!(evaluated);result["searchExtentReached"]=json!(reached_cap);result["repairFrontierTruncated"]=json!(frontier_truncated);result["passingCandidateCount"]=json!(winning.len());if winning.len()!=1||reached_cap{return Ok((result,None));}
 let edits=winning[0].iter().map(|&i|variants[i].clone()).collect::<Vec<_>>();let revised=apply(t,&edits)?;let new_hashes=source_hashes(&revised)?;let pin=digest("control.repository.semantic-repair.frozen",&json!({"target":th,"candidate":new_hashes,"edits":edits.iter().map(Edit::as_json).collect::<Vec<_>>()}))?;let next=relink_known(&revised,ports,m,c,b)?;
 result["frozenSourceCandidateDigest"]=json!(pin);Ok((result,Some(Frozen{edits,revised,new_hashes,next,pin})))}
fn artifact(result:&mut Value,t:&Value,th:&BTreeMap<String,String>,frozen:&Frozen)->Result<(),String>{let revised=&frozen.revised;let new_hashes=&frozen.new_hashes;let edits=&frozen.edits;let pin=&frozen.pin;
 let mut files=vec![];for row in revised["files"].as_array().unwrap(){let path=nonempty(row,"path")?;if th[&path]==new_hashes[&path]{continue;}let original=t["files"].as_array().unwrap().iter().find(|r|r["path"]==path).unwrap();files.push(json!({"path":path,"beforeSource":original["source"],"afterSource":row["source"],"beforeSha256":th[&path],"afterSha256":new_hashes[&path]}));}
 result["actualSourceTransaction"]=json!({"sourceEdits":files,"sourceExpressionEdits":edits.iter().map(Edit::as_json).collect::<Vec<_>>(),"candidateDigest":pin,"activationAuthorized":false});result["newSourceFilesChanged"]=json!(files.len());Ok(())}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"originalObjective")?;
 if q["referenceSnapshot"].is_null(){return internal_source_consensus::run(q,&objective,&Value::Null,c).map(|v|v.unwrap_or_else(||json!({"schema":"asterion.control.original-repository-internal-cross-language-contracts/1","state":"native-internal-cross-language-source-contract-unresolved","actualRepositoryModified":false,"actualOwnerIntentIndependentlyEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false})));}let mut b=Budget::new(q)?;b.memory(q)?;let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let t=&q["snapshot"];let reference=&q["referenceSnapshot"];let th=source_hashes(t)?;let rh=source_hashes(reference)?;if th.values().any(|x|rh.values().any(|y|x==y)){return Err("E_PROVENANCE: source-disjoint reviewed reference snapshot required".into());}
 let ports=inventory(t,m,c,&mut b)?;let mut original_assertions=BTreeMap::new();for(n,p)in &ports{original_assertions.insert(n.clone(),authored::discover(t,&p.entry,&p.binding,m/4,c)?.0);}let(refs,pairings)=reference_alignment::align(&ports,inventory(reference,m,c,&mut b)?,&original_assertions,&mut b,c)?;
 let max=q["grant"]["maxTrainingPerPort"].as_u64().unwrap_or(12).clamp(4,32)as usize;let mut cases=vec![];let mut used=BTreeSet::new();let mut seeds=BTreeMap::<String,Vec<Value>>::new();
 for(n,p)in &ports{let r=&refs[n];let originals=&original_assertions[n];let mut inputs=vec![];for row in originals{let e=&row["evidence"];let input=&e["input"];let want=&e["expected"]["value"];let evidence=r.observe_evidence(input,&mut b,c)?.ok_or("E_EVIDENCE: original authored requirement has no independent reference completion")?;if evidence["output"]!=*want{return Err("E_EVIDENCE: original authored requirement conflicts with independent reference".into());}add_case(&mut cases,&mut used,n,input,want,"unchanged-original-source-assertion",&evidence,p,&mut b,c)?;inputs.push(input.clone());}
 let shape=&p.signature["inputProjection"]["shape"];let mut accepted=0;if let Some(domain)=finite_domain(shape,32){for x in domain{if used.contains(&(n.clone(),x.to_string())){continue;}let Some(evidence)=r.observe_evidence(&x,&mut b,c)?else{continue;};let y=&evidence["output"];if !source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],y)?{return Err("E_EVIDENCE: independent reference output exceeds original target typed interface".into());}add_case(&mut cases,&mut used,n,&x,y,"native-exhaustive-declared-finite-public-reference-observation",&evidence,p,&mut b,c)?;accepted+=1;}}for seed in 0..max*4{if accepted>=max{break;}let choices=if !inputs.is_empty()&&seed%2==0{variations(&inputs[seed%inputs.len()],seed)}else{generated(shape,seed,0).into_iter().collect()};for x in choices.into_iter().take(3){if accepted>=max{break;}if used.contains(&(n.clone(),x.to_string())){continue;}let Some(evidence)=r.observe_evidence(&x,&mut b,c)?else{continue;};let y=&evidence["output"];if !source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],y)?{return Err("E_EVIDENCE: independent reference output exceeds original target typed interface".into());}add_case(&mut cases,&mut used,n,&x,y,"native-derived-public-reference-observation",&evidence,p,&mut b,c)?;accepted+=1;}}
 if accepted<2&&finite_domain(shape,32).is_none_or(|d|d.iter().any(|x|!used.contains(&(n.clone(),x.to_string())))){return Err("E_EVIDENCE: inadequate valid independently observed public source inputs".into());}seeds.insert(n.clone(),inputs);}
 let (causal,causal_evidence)=reference_mechanism::derive(q,t,&th,&ports,&cases,&mut b,c)?;let (mut result,frozen)=if let Some(frozen)=causal{let mut result=receipt_state("native-repository-reference-directed-causal-mechanism-candidate-frozen",cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)).count(),&ports,&cases,&b);result["frozenSourceCandidateDigest"]=json!(frozen.pin);(result,Some(frozen))}else if causal_evidence["actualCompleteNativeSourceMechanismPassingPlanCount"].as_u64().unwrap_or(0)>1||causal_evidence["actualCompleteNativeSourceMechanismPassingPlanCount"].as_u64().unwrap_or(0)>0&&causal_evidence["actualReferenceDirectedSourceSearchPending"]==true{(receipt_state("native-repository-reference-directed-causal-source-repair-ambiguous",cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)).count(),&ports,&cases,&b),None)}else{search(q,t,&th,&ports,&cases,&mut b,c)?};result["actualNativeReferenceDirectedCausalSourceMechanismRepair"]=causal_evidence;
 result["multilingualOriginalReferenceRoleCorrespondence"]=json!(pairings);result["originalObjective"]=json!(objective);result["objectiveBehavioralEvidenceAuthority"]=json!("separately reviewed source reference and original target assertions; natural-language meaning is not independently proven");result["objectiveNaturalLanguageInterpretationProven"]=json!(false);
 let Some(frozen)=frozen else{return Ok(result);};let next=&frozen.next;
 let mut prospective=vec![];let mut finite_replay=vec![];let mut all=true;
 for(n,r)in &refs{let old=&ports[n];let updated=&next[n];if let Some(domain)=finite_domain(&r.native.signature["inputProjection"]["shape"],32){if domain.iter().all(|x|used.contains(&(n.clone(),x.to_string()))){for input in domain{let actual=observe(updated,&input,&mut b,c)?;let want=r.observe(&input,&mut b,c)?;let matched=want.is_some()&&actual==want;all&=matched;finite_replay.push(json!({"port":n,"input":input,"expected":want,"candidate":actual,"matched":matched}));}continue;}}let mut inputs=authored::discover(reference,&r.original.entry,&r.original.binding,m/4,c)?.0.into_iter().filter_map(|row|r.adapt_reference_input(&row["evidence"]["input"])).collect::<Vec<_>>();let original=&seeds[n];for seed in 101..141{if !original.is_empty(){inputs.extend(variations(&original[seed%original.len()],seed).into_iter().take(3));}if let Some(x)=generated(&old.signature["inputProjection"]["shape"],seed,0){inputs.push(x);}}
 let mut count=0;for input in inputs{if count>=6{break;}if !source_projection::matches(&old.signature["inputProjection"],&input)?{continue;}if !used.insert((n.clone(),input.to_string())){continue;}let actual=observe(updated,&input,&mut b,c)?;let Some(want)=r.observe(&input,&mut b,c)?else{continue;};if !source_projection::matches_value_shape(&old.signature["returnProjection"]["shape"],&want)?{all=false;continue;}let before=observe(old,&input,&mut b,c)?;let matched=actual.as_ref()==Some(&want);all&=matched;count+=1;prospective.push(json!({"port":n,"input":input,"expected":want,"before":before,"candidate":actual,"matched":matched}));}if count<2{all=false;}}
 result["independentPublicObservationsAfterFreeze"]=json!(prospective);result["exhaustiveFiniteDeclaredPublicArgumentReplayAfterFreeze"]=json!(finite_replay);result["allProspectiveMatched"]=json!(all);result["receipt"]=b.receipt();
 if !all{result["state"]=json!("native-frozen-repository-candidate-failed-or-insufficient-prospective-evidence");return Ok(result);}
 result["state"]=json!("native-repository-cross-file-semantic-repair-proposed");artifact(&mut result,t,&th,&frozen)?;Ok(result)
}
