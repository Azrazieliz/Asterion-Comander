//! Source-grounded reusable mechanism invention. Anti-unify actual ordinary
//! Rust bodies across originally named source roles; derive typed live-in
//! interface, alpha-normalized lexical dependencies and varying literal roles.
//! Emit a new shared module and preserve original public wrappers atomically.
use super::{Symbol,Edit,actual_import,file,hash,materialize,rust_function,rust_params,rust_order,symbol_row,sensitive};
use super::super::{digest,nonempty,source_port_inventory,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};use quote::ToTokens;
use syn::{spanned::Spanned,visit_mut::{self,VisitMut}};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
pub(super) fn applicable(objective:&str)->bool{
 let w=super::super::repository_autodiscovery::words(objective);w.iter().any(|x|matches!(x.as_str(),"extract"|"refactor"|"deduplicate"|"consolidate"|"generalize"|"abstract"))&&w.iter().any(|x|matches!(x.as_str(),"duplicate"|"duplicated"|"shared"|"reusable"|"reuse"|"common"|"abstraction"))
}
fn is_type(s:&str)->bool{matches!(s,"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64"|"bool"|"f32"|"f64"|"String")||s.strip_prefix("Vec < ").and_then(|x|x.strip_suffix(" >")).is_some_and(is_type)||s.strip_prefix("Option < ").and_then(|x|x.strip_suffix(" >")).is_some_and(is_type)}
fn named(s:&str,n:&str)->bool{let s=s.to_ascii_lowercase();let n=n.to_ascii_lowercase();s.match_indices(n.as_str()).any(|(i,m)|s[..i].chars().next_back().is_none_or(|x|!x.is_alphanumeric()&&x!='_')&&s[i+m.len()..].chars().next().is_none_or(|x|!x.is_alphanumeric()&&x!='_'))}
#[derive(Clone)]struct Literal{parameter:String,ty:String,original:String}
struct Normalize{frames:Vec<BTreeMap<String,String>>,locals:usize,operations:usize,literals:Vec<Literal>,error:Option<String>}
impl Normalize{
 fn fail(&mut self,reason:&str){if self.error.is_none(){self.error=Some(reason.into());}}
 fn look(&self,name:&str)->Option<&String>{self.frames.iter().rev().find_map(|f|f.get(name))}
 fn bind(&mut self,pat:&mut syn::Pat){
  match pat{syn::Pat::Ident(p)if p.by_ref.is_none()&&p.subpat.is_none()=>{let old=p.ident.to_string();let n=format!("local_{}",self.locals);self.locals+=1;
  self.frames.last_mut().unwrap().insert(old,n.clone());p.ident=syn::Ident::new(&n,p.ident.span());},
  syn::Pat::Type(p)=>self.bind(&mut p.pat),
  syn::Pat::Tuple(p)=>for x in &mut p.elems{self.bind(x);},
  syn::Pat::Wild(_)=>{},_=>self.fail("original lexical pattern requires separate ownership/lifetime reasoning")}
 }
}
impl VisitMut for Normalize{
 fn visit_block_mut(&mut self,node:&mut syn::Block){self.frames.push(BTreeMap::new());visit_mut::visit_block_mut(self,node);self.frames.pop();}
 fn visit_local_mut(&mut self,node:&mut syn::Local){if !node.attrs.is_empty(){self.fail("attributed local binding");return;}if let Some(init)=&mut node.init{self.visit_expr_mut(&mut init.expr);if init.diverge.is_some(){self.fail("let-else original early-exit binding");return;}}self.bind(&mut node.pat);}
 fn visit_expr_mut(&mut self,node:&mut syn::Expr){
 self.operations+=1;
 // Abstract only values whose exact source type is explicit; unsuffixed
 // numeric literals stay part of the shared structural implementation.
 if let syn::Expr::Lit(l)=node{let ty=match &l.lit{syn::Lit::Bool(_)=>Some("bool"),syn::Lit::Int(n)if matches!(n.suffix(),"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64")=>Some(n.suffix()),syn::Lit::Float(n)if matches!(n.suffix(),"f32"|"f64")=>Some(n.suffix()),_=>None};
 if let Some(ty)=ty{let key=format!("literal_{}",self.literals.len());self.literals.push(Literal{parameter:key.clone(),ty:ty.into(),original:l.lit.to_token_stream().to_string()});*node=syn::parse_str(&key).expect("derived literal parameter");return;}}
 if matches!(node,syn::Expr::Macro(_)|syn::Expr::Unsafe(_)|syn::Expr::Async(_)|syn::Expr::Await(_)|syn::Expr::Verbatim(_)|syn::Expr::Match(_)|syn::Expr::Let(_)|syn::Expr::Closure(_)|syn::Expr::Struct(_)|syn::Expr::Const(_)){self.fail("original source effect, macro, complex pattern, closure or type identity is unresolved");return;}
 visit_mut::visit_expr_mut(self,node);}
 fn visit_expr_path_mut(&mut self,node:&mut syn::ExprPath){
 if node.qself.is_some()||node.path.leading_colon.is_some(){self.fail("original qualified path requires original source resolution");return;}
 if let Some(i)=node.path.get_ident(){let name=i.to_string();if let Some(new)=self.look(&name){node.path=syn::parse_str(new).expect("derived local identifier");}
 else if !matches!(name.as_str(),"Some"|"None"){self.fail("original expression refers to nonlocal source identity");}return;}
 let path=node.path.to_token_stream().to_string();if !matches!(path.as_str(),"Vec :: new"|"String :: new"|"String :: from"|"Vec :: with_capacity"){self.fail("original associated or cross-module source identity unresolved");}
 }
 fn visit_expr_for_loop_mut(&mut self,node:&mut syn::ExprForLoop){if node.label.is_some(){self.fail("original labeled loop transfer");return;}self.visit_expr_mut(&mut node.expr);self.frames.push(BTreeMap::new());self.bind(&mut node.pat);self.visit_block_mut(&mut node.body);self.frames.pop();}
 fn visit_expr_break_mut(&mut self,node:&mut syn::ExprBreak){if node.label.is_some(){self.fail("original labeled loop break");return;}visit_mut::visit_expr_break_mut(self,node);}
 fn visit_expr_continue_mut(&mut self,node:&mut syn::ExprContinue){if node.label.is_some(){self.fail("original labeled loop continue");}}
 fn visit_item_mut(&mut self,_:&mut syn::Item){self.fail("nested original item identity unresolved");}
}
struct Member<'a>{symbol:&'a Symbol,port:source_port_inventory::Port,params:Vec<(String,String,bool)>,result:String,body:String,literals:Vec<Literal>,operations:usize}
fn member<'a>(q:&Value,s:&'a Symbol,b:&mut Budget,c:&AtomicBool)->Result<Option<Member<'a>>,String>{
 if s.language!="rust"||sensitive(s){return Ok(None);}
 let Ok(f)=rust_function(&q["snapshot"],s)else{return Ok(None)};if f.sig.asyncness.is_some()||f.sig.generics.where_clause.is_some()||f.attrs.iter().any(|a|!a.path().is_ident("doc")&&!a.path().is_ident("inline")){return Ok(None);}
 let(Some(parameters),Some(order))=(rust_params(&f),rust_order(&f))else{return Ok(None)};let syn::ReturnType::Type(_,ret)=&f.sig.output else{return Ok(None)};let result=ret.to_token_stream().to_string();if !is_type(&result)||parameters.values().any(|t|!is_type(t)){return Ok(None);}
 let mut params=vec![];for (n,a)in order.iter().zip(&f.sig.inputs){let syn::FnArg::Typed(a)=a else{return Ok(None)};let syn::Pat::Ident(p)=a.pat.as_ref()else{return Ok(None)};params.push((n.clone(),parameters[n].clone(),p.mutability.is_some()));}
 let mut normalized=Normalize{frames:vec![order.iter().enumerate().map(|(i,n)|(n.clone(),format!("input_{i}"))).collect()],locals:0,operations:0,literals:vec![],error:None};let mut body=(*f.block).clone();normalized.visit_block_mut(&mut body);
 // Skip tiny wrappers and scalar transforms: architectural extraction is
 // admitted only for actual substantial original implementation bodies.
 if normalized.error.is_some()||normalized.operations<18||normalized.locals<2||normalized.literals.len()>24{return Ok(None);}
 let Some(port)=actual_import(&q["snapshot"],s,&q["grant"],b,c)?else{return Ok(None);};
 Ok(Some(Member{symbol:s,port,params,result,body:body.to_token_stream().to_string(),literals:normalized.literals,operations:normalized.operations}))
}
fn group_key(m:&Member)->Result<String,String>{digest("control.source-abstraction-anti-unification",&json!({"actualParameterTypesAndMutability":m.params.iter().map(|(_,t,b)|(t,b)).collect::<Vec<_>>(),"returnType":m.result,"alphaNormalizedBody":m.body,"abstractedLiteralTypes":m.literals.iter().map(|l|&l.ty).collect::<Vec<_>>() }))}
fn root(snapshot:&Value,path:&str)->Option<String>{let roots=snapshot["files"].as_array()?.iter().filter_map(|f|f["path"].as_str()).filter(|p|matches!(p.rsplit('/').next(),Some("lib.rs"|"main.rs"))&&p.rsplit_once('/').map_or(true,|(d,_)|path.starts_with(&format!("{d}/")))).collect::<Vec<_>>();let max=roots.iter().map(|s|s.rsplit_once('/').map_or(0,|(d,_)|d.len())).max()?;let found=roots.into_iter().filter(|s|s.rsplit_once('/').map_or(0,|(d,_)|d.len())==max).collect::<Vec<_>>();if found.len()==1{Some(found[0].into())}else{None}}
fn value(shape:&Value,seed:usize,depth:usize)->Option<Value>{if depth>10{return None;}Some(match shape["kind"].as_str()?{
 "boolean"=>json!(seed%2==0),"string"=>json!(["","a","source","Ω","different"][seed%5]),"integer"=>{let seed=[0,1,-1,7,-7,31,-31,2,100][seed%9];json!(seed.clamp(shape["minimum"].as_i64().unwrap_or(i64::MIN),shape["maximum"].as_i64().unwrap_or(i64::MAX)))},
 "unsignedInteger"=>json!(([0_u64,1,7,31,100,2][seed%6]).clamp(shape["minimum"].as_u64().unwrap_or(0),shape["maximum"].as_u64().unwrap_or(u64::MAX))),
 "number"=>json!((seed%17)as i64-8),"null"=>Value::Null,
 "record"=>json!(shape["fields"].as_object()?.iter().enumerate().map(|(i,(k,t))|Some((k.clone(),value(t,seed.wrapping_add(i*7),depth+1)?))).collect::<Option<BTreeMap<_,_>>>()?),
 "array"=>{let n=shape["length"].as_u64().unwrap_or((seed%5)as u64);if n>16{return None;}json!((0..n as usize).map(|i|value(&shape["items"],seed.wrapping_add(i*3),depth+1)).collect::<Option<Vec<_>>>()?)},
 "union"=>{let a=shape["options"].as_array()?;value(a.get(seed.checked_rem(a.len())?)?,seed,depth+1)?},_=>return None})}
fn observe(p:&source_port_inventory::Port,input:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{match b.run(&p.program,input,c){Ok(v)=>Ok(json!({"output":v["output"]})),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>Ok(json!({"failureClass":e.split(':').next().unwrap_or("nativeFailure")})),Err(e)=>Err(e)}}
fn module_name(objective:&str)->String{let lo=objective.to_ascii_lowercase();for phrase in ["new module ","shared module ","module named "]{if let Some(i)=lo.find(phrase){let s=&objective[i+phrase.len()..];let name=s.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').next().unwrap_or("");if !name.is_empty()&&syn::parse_str::<syn::Ident>(name).is_ok(){return name.into();}}}format!("shared_source_{}",&hash(objective)[..12])}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,symbols:&BTreeMap<String,Symbol>,edges:&BTreeMap<String,Vec<(String,Value)>>,b:&mut Budget,c:&AtomicBool,memory:u64)->Result<Option<Value>,String>{
 if !applicable(objective){return Ok(None);}
 let snapshot=&q["snapshot"];let original=source_port_inventory::manifest(snapshot)?;
 let mut report=json!({"schema":"asterion.control.original-repository-abstraction-invention/1","originalObjective":objective,"originalObligationContract":obligations,"sourceRoot":nonempty(q,"sourceRoot")?,"state":"native-original-source-abstraction-unresolved","actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 let has_names=symbols.values().any(|s|named(objective,&s.name));let mut groups=BTreeMap::<(String,String),Vec<Member>>::new();let mut unresolved=vec![];let mut admitted=0;
 for s in symbols.values().filter(|s|s.language=="rust"&&(!has_names||named(objective,&s.name))).take(96){
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source abstraction discovery".into());}b.spend(1,1)?;
 let Some(root)=root(snapshot,&s.path)else{continue;};match member(q,s,b,c){Ok(Some(m))=>{admitted+=1;let key=group_key(&m)?;groups.entry((root,key)).or_default().push(m);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>unresolved.push(json!({"actualOriginalSourceRole":symbol_row(s),"reason":e}))}}
 let mut eligible=groups.into_iter().filter(|(_,ms)|ms.len()>=2&&ms.iter().map(|m|&m.symbol.path).collect::<BTreeSet<_>>().len()>=2).collect::<Vec<_>>();
 eligible.sort_by_key(|(_,ms)|std::cmp::Reverse(ms.iter().map(|m|m.operations).sum::<usize>()));report["originalAdmission"]=json!({"actualCandidateTypedBodies":admitted,"actualOriginalScopeNamed":has_names,"actualCrossFileAbstractionFamiliesDiscovered":eligible.len(),"originalUnresolvedSourceRoles":unresolved});
 if eligible.is_empty(){report["unresolvedOriginalArchitecture"]=json!("no substantial independently linked cross-file source family with equivalent lexical parameterized structure");return Ok(Some(report));}
 let selected_root=eligible[0].0.0.clone();eligible.retain(|((r,_),_)|r==&selected_root);eligible.truncate(8);
 let module=module_name(objective);let parent=file(snapshot,&selected_root)?;let parsed=syn::parse_file(parent).map_err(|e|format!("E_SOURCE: actual original abstraction attachment {e}"))?;if parsed.items.iter().any(|i|matches!(i,syn::Item::Mod(m)if m.ident==module.as_str())){report["unresolvedOriginalArchitecture"]=json!("original module name already attached");return Ok(Some(report));}
 let dir=selected_root.rsplit_once('/').map(|r|format!("{}/",r.0)).unwrap_or_default();let module_path=format!("{dir}{module}.rs");if original.contains_key(&module_path)||original.contains_key(&format!("{dir}{module}/mod.rs")){return Err("E_INTEGRITY: inferred new original abstraction module path conflicts with actual source inventory".into());}
 let mut shared=String::from("// Independently derived shared ordinary source mechanisms.\n");
 let mut edits=vec![];let mut plans=vec![];let mut changed=BTreeSet::<String>::new();let mut all_members=vec![];
 for ((_,key),ms)in &eligible{let first=&ms[0];let name=format!("shared_{}",&key[..16]);let varying=(0..first.literals.len()).filter(|i|ms.iter().any(|m|m.literals[*i].original!=first.literals[*i].original)).collect::<BTreeSet<_>>();
 // Identical literal values are kept inside the new shared body; only the
 // positions that truly vary across original implementations enter the ABI.
 let mut body=syn::parse_str::<syn::Block>(&first.body).map_err(|e|format!("E_SOURCE: normalized actual abstraction body {e}"))?;
 struct Inline<'a>{values:BTreeMap<String,&'a str>}
 impl VisitMut for Inline<'_>{fn visit_expr_mut(&mut self,node:&mut syn::Expr){if let syn::Expr::Path(p)=node{if let Some(i)=p.path.get_ident(){if let Some(value)=self.values.get(&i.to_string()){*node=syn::parse_str(value).expect("exact original literal");return;}}}visit_mut::visit_expr_mut(self,node);}}
 let mut inline=Inline{values:first.literals.iter().enumerate().filter(|(i,_)|!varying.contains(i)).map(|(_,l)|(l.parameter.clone(),l.original.as_str())).collect()};inline.visit_block_mut(&mut body);
 let parameters=first.params.iter().enumerate().map(|(i,(_,t,m))|format!("{}input_{i}: {t}",if *m{"mut "}else{""})).chain(first.literals.iter().enumerate().filter(|(i,_)|varying.contains(i)).map(|(_,l)|format!("{}: {}",l.parameter,l.ty))).collect::<Vec<_>>().join(", ");
 shared.push_str(&format!("\npub(crate) fn {name}({parameters}) -> {} {}\n",first.result,body.to_token_stream()));
 let mut member_rows=vec![];
 for m in ms{let f=rust_function(snapshot,m.symbol)?;let range=f.block.span().byte_range();let src=file(snapshot,&m.symbol.path)?;let before=src.get(range.clone()).ok_or("E_INTEGRITY: exact original abstraction wrapper extent")?;
 let args=m.params.iter().map(|(n,_,_)|n.clone()).chain(m.literals.iter().enumerate().filter(|(i,_)|varying.contains(i)).map(|(_,l)|l.original.clone())).collect::<Vec<_>>().join(", ");
 let after=format!("{{\n    crate::{module}::{name}({args})\n}}");edits.push(Edit{path:m.symbol.path.clone(),start:range.start,end:range.end,before:before.into(),after,source:m.symbol.id.clone(),target:format!("crate::{module}::{name}"),reason:json!({"actualAlphaNormalizedSourceFamilyDigest":key,"originalPublicInterfacePreserved":true,"originalSourceOperationCount":m.operations,"actualOriginalDifferingLiteralRoles":m.literals.iter().enumerate().filter(|(i,_)|varying.contains(i)).map(|(_,l)|json!({"parameter":l.parameter,"type":l.ty,"originalSourceValue":l.original})).collect::<Vec<_>>()})});
 changed.insert(m.symbol.id.clone());all_members.push(m);member_rows.push(json!({"actualOriginalSource":symbol_row(m.symbol),"originalProgramDigest":m.port.program_digest,"actualOriginalInputRoles":m.params,"actualOriginalOutputType":m.result,"actualDifferentLiteralSourceValues":m.literals.iter().enumerate().filter(|(i,_)|varying.contains(i)).map(|(_,l)|json!({"name":l.parameter,"type":l.ty,"value":l.original})).collect::<Vec<_>>() }));}
 plans.push(json!({"derivedOrdinarySharedMechanism":name,"actualNewInputABI":parameters,"actualOriginalReturnType":first.result,"actualOriginalFunctionRoles":member_rows,"actualBodyStructuralDigest":key,"actualVaryingLiteralParameterCount":varying.len(),"actualSharedOrdinaryBody":body.to_token_stream().to_string()}));}
 syn::parse_file(&shared).map_err(|e|format!("E_SOURCE: independently derived abstraction module syntax {e}"))?;
 edits.push(Edit{path:selected_root.clone(),start:parent.len(),end:parent.len(),before:String::new(),after:format!("\nmod {module};\n"),source:"original-crate-root".into(),target:module.clone(),reason:json!({"actualOriginalCrateRoot":selected_root,"newSharedModuleOwnedByOriginalCrate":true})});
 let(mut next,mut tx)=materialize(snapshot,&edits,memory,c)?;
 next["files"].as_array_mut().ok_or("E_SCOPE: original abstraction source inventory")?.push(json!({"path":module_path,"source":shared,"sha256":hash(&shared)}));tx["sourceEdits"].as_array_mut().ok_or("E_SCOPE: actual original abstraction source transaction")?.push(json!({"path":module_path,"beforeSource":null,"beforeSha256":null,"afterSource":shared,"afterSha256":hash(&shared),"actualOriginalInventoryPathAbsent":true,"workerMustEstablishFullGitPathAbsent":true}));tx["candidateSourceManifest"]=json!(source_port_inventory::manifest(&next)?);
 next["revision"]=json!(format!("isolated-source-abstraction:{}",digest("control.source-abstraction-transaction",&tx)?));
 let frozen=digest("control.original-repository-abstraction-candidate",&json!({"originalObjectiveSha256":hash(objective),"actualSourceTransaction":tx,"newActualMechanisms":plans}))?;
 let mut affected=changed.clone();let mut work=changed.iter().cloned().collect::<Vec<_>>();while let Some(t)=work.pop(){for(from,targets)in edges{if targets.iter().any(|x|x.0==t)&&affected.insert(from.clone()){work.push(from.clone());}}}
 let mut observations=vec![];let mut independently=vec![];let mut unqualified=vec![];let mut matched=0;let mut candidate_ports=BTreeMap::new();let mut prior_ports=BTreeMap::new();
 for m in all_members{let after=actual_import(&next,m.symbol,&q["grant"],b,c)?;let Some(after)=after else{unqualified.push(m.symbol.id.clone());continue;};if after.signature["inputProjection"]["shape"]!=m.port.signature["inputProjection"]["shape"]||after.signature["returnProjection"]["shape"]!=m.port.signature["returnProjection"]["shape"]{unqualified.push(m.symbol.id.clone());continue;}
 let mut seen=BTreeSet::new();let mut local_pass=true;
 for seed in 0..12{if seen.len()>=6{break;}if let Some(input)=value(&m.port.signature["inputProjection"]["shape"],seed,0){if !seen.insert(input.to_string())||!source_projection::matches(&m.port.signature["inputProjection"],&input)?{continue;}let before=observe(&m.port,&input,b,c)?;let got=observe(&after,&input,b,c)?;let equal=before==got;local_pass&=equal;observations.push(json!({"actualOriginalSourceRole":m.symbol.id,"nativeGeneratedBehaviorPreservationInput":input,"actualOriginalIndependentSource":before,"actualReimportedCandidateSource":got,"matched":equal,"independentlyAuthoredOriginalExpectation":false}));}}
 if local_pass&&!seen.is_empty(){matched+=1;}else{unqualified.push(m.symbol.id.clone());}prior_ports.insert(m.symbol.id.clone(),m.port.clone());candidate_ports.insert(m.symbol.id.clone(),after);}
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective){return Err("E_PROVENANCE: separately authored original source abstraction acceptance required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-source-project-acceptance/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|c|(2..=128).contains(&c.len())).ok_or("E_EVIDENCE: original independently authored source preservation cases")?;let mut seen=BTreeSet::new();
 for case in cases{let name=nonempty(case,"symbol")?;let module=nonempty(case,"module")?;if !seen.insert(json!([module,name,case["input"]]).to_string())||case.get("expected").is_none(){return Err("E_EVIDENCE: independent original case missing expected output or duplicate input".into());}
 let choices=symbols.values().filter(|s|s.name==name&&(s.path==module||s.path.rsplit_once('.').is_some_and(|(x,_)|x.replace('/',".")==module))).collect::<Vec<_>>();let [s]=choices.as_slice()else{independently.push(json!({"case":case,"state":"actual original behavioral role unresolved"}));continue;};
 if !prior_ports.contains_key(&s.id){if let Some(p)=actual_import(snapshot,s,&q["grant"],b,c)?{prior_ports.insert(s.id.clone(),p);}}
 if !candidate_ports.contains_key(&s.id){if let Some(p)=actual_import(&next,s,&q["grant"],b,c)?{candidate_ports.insert(s.id.clone(),p);}}
 let before=if let Some(p)=prior_ports.get(&s.id){Some(observe(p,&case["input"],b,c)?)}else{None};let after=if let Some(p)=candidate_ports.get(&s.id){Some(observe(p,&case["input"],b,c)?)}else{None};
 let want=json!({"output":case["expected"]});let equal=before.as_ref()==Some(&want)&&after.as_ref()==Some(&want);independently.push(json!({"actualOriginalSourceRole":s.id,"case":case,"actualOriginalNativeSource":before,"actualCandidateReimportedSource":after,"matched":equal}));}
 }}}
 report["state"]=json!(if unqualified.is_empty()&&matched==changed.len(){"native-original-source-abstraction-candidate-frozen-native-preservation-observed-host-unverified"}else{"native-original-source-abstraction-source-candidate-unqualified"});
 report["actualSourceTransaction"]=tx;report["candidateSnapshot"]=next;report["frozenCandidateDigest"]=json!(frozen);report["actualInferredReusableSourceMechanisms"]=json!(plans);report["actualChangedOriginalSourceWrappers"]=json!(changed);report["actualAffectedOriginalSourceSymbols"]=json!(affected);
 report["nativeGeneratedBehaviorPreservationObservations"]=json!(observations);report["nativeIndependentOriginalExpectationObservations"]=json!(independently);report["unqualifiedActualOriginalSourceWrappers"]=json!(unqualified);report["actualHostCompilationEstablished"]=json!(false);report["receipt"]=b.receipt();
 Ok(Some(report))
}
