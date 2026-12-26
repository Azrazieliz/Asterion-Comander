//! Source-graph based substantial feature construction. New public entry
//! points compose independently existing source operations, not copied
//! implementations. Original role order and typed bindings determine the
//! decomposition, exact repository ownership determines placement.
use super::{Symbol,Edit,actual_import,file,hash,materialize,rust_function,rust_params,rust_order,rust_root,rust_owner,rust_stub,py_function,py_signature,py_kind,py_span,py_builtin_annotation,py_module,span,symbol_row,sensitive,path};
use super::super::{digest,nonempty,source_port_inventory,source_projection,transfer_learning::Budget};
use serde_json::{json,Value};
use quote::ToTokens;
use syn::spanned::Spanned;
use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Request{name:String,module:Option<String>,role_start:usize,feature_span:(usize,usize)}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<100&&s.bytes().next().is_some_and(|x|x.is_ascii_alphabetic()||x==b'_')&&s.bytes().all(|x|x.is_ascii_alphanumeric()||x==b'_')&&syn::parse_str::<syn::Ident>(s).is_ok()&&!matches!(s,"def"|"class"|"async"|"await"|"from"|"import"|"pass"|"if"|"else"|"lambda"|"return"|"try"|"except"|"raise"|"with"|"for"|"while"|"and"|"or"|"not"|"global"|"nonlocal"|"in"|"is"|"del"|"yield"|"assert")}
fn name_spans(s:&str,n:&str)->Vec<(usize,usize)>{let lower=s.to_ascii_lowercase();let n=n.to_ascii_lowercase();lower.match_indices(n.as_str()).filter(|(i,m)|lower[..*i].chars().next_back().is_none_or(|x|!x.is_alphanumeric()&&x!='_')&&lower[*i+m.len()..].chars().next().is_none_or(|x|!x.is_alphanumeric()&&x!='_')).map(|(i,m)|(i,i+m.len())).collect()}
fn parse(objective:&str)->Option<Request>{
 let lo=objective.to_ascii_lowercase();if !["add ","implement ","create ","introduce ","develop ","repair ","complete "].iter().any(|m|lo.trim_start().starts_with(*m)){return None;}
 let (at,marker)=[" function "," method "," entry point "," feature "].iter().filter_map(|m|lo.find(*m).map(|p|(p,*m))).min_by_key(|r|r.0)?;
 let a=at+marker.len();let z=objective[a..].char_indices().find(|(_,c)|!c.is_ascii_alphanumeric()&&*c!='_').map(|(p,_)|a+p).unwrap_or(objective.len());let name=&objective[a..z];if !ident(name){return None;}
 let (next,_)=[" by "," using "," that calls "," which calls "," that first "," to call "].iter().filter_map(|m|lo[z..].find(*m).map(|p|(z+p,*m))).min_by_key(|r|r.0)?;
 let place=&objective[z..next];let pl=place.to_ascii_lowercase();let module=[" module "," in "].iter().filter_map(|m|pl.rfind(*m).map(|i|i+m.len())).max().and_then(|i|{let v=place[i..].trim().trim_end_matches('.');let v=v.strip_prefix("new ").unwrap_or(v).strip_prefix("module ").unwrap_or(v);let v=v.trim().replace("::",".");(!v.is_empty()&&v.split('.').all(ident)).then_some(v)});
 Some(Request{name:name.into(),module,role_start:next,feature_span:(a,z)})
}
pub(super) fn applicable(objective:&str)->bool{parse(objective).is_some()}
fn scalar_type(s:&str)->bool{matches!(s,"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64"|"bool"|"f32"|"f64"|"String")||s.strip_prefix("Vec < ").and_then(|x|x.strip_suffix(" >")).is_some_and(scalar_type)||s.strip_prefix("Option < ").and_then(|x|x.strip_suffix(" >")).is_some_and(scalar_type)}
fn py_annotation(v:&Value)->Result<String,String>{let k=v["_type"].as_str().unwrap_or("");match k{"Name"=>nonempty(v,"id"),"Constant" if v["value"].is_null()=>Ok("None".into()),"Subscript"=>Ok(format!("{}[{}]",py_annotation(&v["value"])?,py_annotation(&v["slice"])?)),"Tuple"=>Ok(v["elts"].as_array().ok_or("E_SCOPE: original tuple annotation")?.iter().map(py_annotation).collect::<Result<Vec<_>,_>>()?.join(", ")),_=>Err("E_SCOPE: unsupported original Python feature annotation".into())}}
#[derive(Clone)]struct Interface{params:Vec<(String,String)>,result:String,asyncness:bool}
fn interface(snapshot:&Value,s:&Symbol,memory:u64)->Result<Interface,String>{
 match s.language.as_str(){
 "rust"=>{let f=rust_function(snapshot,s)?;let p=rust_params(&f).ok_or("E_SCOPE: actual original Rust feature ABI")?;let order=rust_order(&f).ok_or("E_SCOPE: original Rust parameter order")?;let syn::ReturnType::Type(_,ret)=&f.sig.output else{return Err("E_SCOPE: no actual original Rust value output".into())};let result=ret.to_token_stream().to_string();if !scalar_type(&result)||p.values().any(|t|!scalar_type(t)){return Err("E_SCOPE: original Rust named or borrowed type ownership migration unresolved".into());}Ok(Interface{params:order.into_iter().map(|n|(n.clone(),p[&n].clone())).collect(),result,asyncness:f.sig.asyncness.is_some()})},
 "python"=>{let f=py_function(snapshot,s,memory)?;let(p,order,ret)=py_signature(&f).ok_or("E_SCOPE: original Python feature interface annotations")?;if !p.values().all(py_builtin_annotation)||!py_builtin_annotation(&ret){return Err("E_SCOPE: custom Python annotation ownership unresolved".into());}Ok(Interface{params:order.iter().map(|n|Ok((n.clone(),py_annotation(&p[n])?))).collect::<Result<Vec<_>,String>>()?,result:py_annotation(&ret)?,asyncness:py_kind(&f)=="AsyncFunctionDef"})},
 _=>Err("E_SCOPE: direct feature source ABI not admitted".into())
 }}
#[derive(Clone)]enum Binding{Public(String),Prior(usize,Option<String>)}
struct Stage<'a>{source:&'a Symbol,port:source_port_inventory::Port,interface:Interface,span:(usize,usize),bindings:BTreeMap<String,Binding>}
fn binding_row(binding:&Binding)->Value{match binding{Binding::Public(n)=>json!({"publicParameter":n}),Binding::Prior(i,k)=>json!({"actualPriorStage":i,"exactOutputField":k})}}
fn source_roles<'a>(q:&Value,objective:&str,request:&Request,symbols:&'a BTreeMap<String,Symbol>,b:&mut Budget,c:&AtomicBool,memory:u64)->Result<(Vec<Stage<'a>>,Vec<(String,String)>,Value),String>{
 let rest=&objective[request.role_start..];let mut names=vec![];
 for s in symbols.values(){if s.name==request.name||sensitive(s)||!matches!(s.language.as_str(),"rust"|"python"){continue;}
 let spans=name_spans(rest,&s.name);if spans.len()>1{return Err(format!("E_SCOPE: repeated original source role {} requires explicit branch/loop",s.name));}
 if let Some((a,z))=spans.first(){names.push(((*a+request.role_start,*z+request.role_start),s));}}
 names.sort_by_key(|v|v.0);if names.len()<2||names.len()>12||names.windows(2).any(|p|p[0].0.1>p[1].0.0){return Err("E_SCOPE: two to twelve unambiguous original operation roles required".into());}
 let language=names[0].1.language.clone();
 if names.iter().any(|r|r.1.language!=language){return Err("E_SCOPE: actual cross-language ABI bridge for original feature unresolved".into());}
 let mut stage=Vec::<Stage>::new();let mut public=Vec::<(String,String)>::new();let mut public_shapes=BTreeMap::<String,Value>::new();
 for (i,(loc,s))in names.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original repository feature roles".into());}let spoken=if i==0{""}else{&objective[stage[i-1].span.1..loc.0]};let words=super::super::repository_autodiscovery::words(spoken);
 if i>0&&!words.iter().any(|w|matches!(w.as_str(),"then"|"next"|"after"|"followed"|"subsequently")){return Err("E_SCOPE: actual original feature sequencing not established".into());}
 let port=actual_import(&q["snapshot"],s,&q["grant"],b,c)?.ok_or("E_SCOPE: actual original source role did not link as independent pure typed mechanism")?;
 let intf=interface(&q["snapshot"],s,memory)?;let shape=&port.signature["inputProjection"]["shape"];let mut bindings=BTreeMap::new();
 for (key,t)in &intf.params{let arg=shape["fields"].get(key).ok_or("E_TYPE: actual original typed parameter and projection differ")?;let mut alternatives=vec![];
 if language=="python"{for(j,prior)in stage.iter().enumerate(){let v=&prior.port.signature["returnProjection"]["shape"];if v["fields"].get(key)==Some(arg)&&!source_projection::record_field_optional(v,key){alternatives.push(Binding::Prior(j,Some(key.clone())));}}}
 if i>0&&alternatives.is_empty()&&intf.params.len()==1&&stage[i-1].interface.result==*t&&stage[i-1].port.signature["returnProjection"]["shape"]==*arg&&words.iter().any(|x|matches!(x.as_str(),"result"|"output"|"produced"|"returned")){alternatives.push(Binding::Prior(i-1,None));}
 if alternatives.len()>1{return Err(format!("E_SCOPE: multiple actual source producers for parameter {key}"));}
 let selected=if let Some(v)=alternatives.pop(){v}else{
 if let Some((_,old))=public.iter().find(|(n,_)|n==key){if old!=t||public_shapes.get(key)!=Some(arg){return Err(format!("E_SCOPE: conflicting inherited public feature field {key}"));}}
 else{public.push((key.clone(),t.clone()));public_shapes.insert(key.clone(),arg.clone());}
 Binding::Public(key.clone())};bindings.insert(key.clone(),selected);}
 if i>0&&bindings.values().all(|f|matches!(f,Binding::Public(_))){return Err("E_SCOPE: independent side-by-side tasks or unestablished original semantic data linkage".into());}
 stage.push(Stage{source:s,port,interface:intf,span:loc,bindings});}
 Ok((stage,public,json!({"kind":"record","fields":public_shapes,"additional":false})))
}
fn normal_module(s:&str)->String{s.replace("::",".")}
fn rust_module(snapshot:&Value,root:&str,requested:&str)->Result<(String,String,Option<(String,String)>),String>{
 let req=normal_module(requested);let parts=req.split('.').collect::<Vec<_>>();if parts.first()!=Some(&"crate"){return Err("E_SCOPE: actual Rust feature module must be in the original crate".into());}if parts.len()==1{return Ok((root.to_owned(),"crate".into(),None));}
 let base=root.rsplit_once('/').map(|r|r.0).unwrap_or("");let prefix=if base.is_empty(){String::new()}else{format!("{base}/")};
 let mut dir=prefix;let mut parent=root.to_owned();
 for (i,leaf) in parts.iter().skip(1).enumerate(){let ast=syn::parse_file(file(snapshot,&parent)?).map_err(|e|format!("E_SOURCE: original feature module owner AST {e}"))?;let normal=format!("{dir}{leaf}.rs");let nested=format!("{dir}{leaf}/mod.rs");
 let declarations=ast.items.iter().filter_map(|n|if let syn::Item::Mod(m)=n{if m.ident==*leaf{Some(m)}else{None}}else{None}).collect::<Vec<_>>();
 if declarations.is_empty(){if i+2!=parts.len()||file(snapshot,&normal).is_ok()||file(snapshot,&nested).is_ok(){return Err("E_SCOPE: original intermediate module or target path ownership unresolved".into());}return Ok((normal,req.replace('.', "::"),Some((parent,(*leaf).into()))));}
 let [m]=declarations.as_slice()else{return Err("E_SCOPE: ambiguous original Rust module declaration".into())};if m.content.is_some()||!m.attrs.is_empty()||matches!(m.vis,syn::Visibility::Inherited){return Err("E_SCOPE: original non-public/attributed/inline module route unresolved".into());}
 parent=match(file(snapshot,&normal).is_ok(),file(snapshot,&nested).is_ok()){(true,false)=>normal,(false,true)=>nested,_=>return Err("E_SCOPE: actual Rust module file ownership ambiguous".into())};dir.push_str(leaf);dir.push('/');}
 Ok((parent,req.replace('.', "::"),None))
}
fn rust_root_owned(snapshot:&Value,path:&str)->Option<String>{rust_root(snapshot,path).or_else(||{let roots=snapshot["files"].as_array()?.iter().filter_map(|r|r["path"].as_str()).filter(|p|matches!(*p,"lib.rs"|"main.rs")).collect::<Vec<_>>();if roots.len()==1{Some(roots[0].into())}else{None}})}
fn rust_owner_owned(snapshot:&Value,path:&str,root:&str)->Result<String,String>{if path==root{return Ok("crate".into());}if root.contains('/'){return rust_owner(snapshot,path,root);}let stem=path.strip_suffix(".rs").ok_or("E_SCOPE: actual Rust source module")?.trim_end_matches("/mod");let requested=format!("crate.{}",stem.replace('/','.'));let(p,o,new)=rust_module(snapshot,root,&requested)?;if p!=path||new.is_some(){return Err("E_SCOPE: actual top-level Rust module route not established".into());}Ok(o)}
fn emit(snapshot:&Value,req:&Request,stages:&[Stage],public:&[(String,String)],existing:Option<&Symbol>,memory:u64)->Result<(String,String,Option<(String,String)>,Option<Edit>,String),String>{
 let lang=stages[0].source.language.as_str();let ret=stages.last().unwrap().interface.result.as_str();let asynchronous=stages.iter().any(|s|s.interface.asyncness);if asynchronous{return Err("E_SCOPE: original async repository feature ownership migration unresolved".into());}
 let mut attach=None;
 let (target_path,owner)=if let Some(s)=existing{let actual=interface(snapshot,s,memory)?;let public_map=public.iter().cloned().collect::<BTreeMap<_,_>>();if actual.params.iter().cloned().collect::<BTreeMap<_,_>>()!=public_map||actual.result!=ret||actual.asyncness!=asynchronous{return Err("E_SCOPE: derived feature interface differs from existing original ABI".into());}
 (s.path.clone(),if lang=="rust"{rust_owner_owned(snapshot,&s.path,&rust_root_owned(snapshot,&s.path).ok_or("E_SCOPE: original crate ownership")?)?}else{py_module(snapshot,s).ok_or("E_SCOPE: original Python module ownership")?})}
 else if lang=="rust"{let root=rust_root_owned(snapshot,&stages[0].source.path).ok_or("E_SCOPE: actual original Rust source crate")?;
 let module=req.module.clone().unwrap_or_else(||format!("crate.{}",req.name));let (p,o,a)=rust_module(snapshot,&root,&module)?;attach=a;(p,o)}
 else{let first=py_module(snapshot,stages[0].source).ok_or("E_SCOPE: original Python package ownership")?;let prefix=first.rsplit_once('.').map(|r|r.0).unwrap_or("");let module=req.module.clone().unwrap_or_else(||if prefix.is_empty(){req.name.clone()}else{format!("{prefix}.{}",req.name)});
 if module.rsplit_once('.').map(|r|r.0).unwrap_or("")!=prefix{return Err("E_SCOPE: new Python source module must share actual existing source package".into());}
 let parent=stages[0].source.path.rsplit_once('/').map(|x|x.0).unwrap_or("");let leaf=module.rsplit('.').next().unwrap();let target=if parent.is_empty(){format!("{leaf}.py")}else{format!("{parent}/{leaf}.py")};(target,module)};
 if let Some(module)=&req.module{if normal_module(&owner)!=*module{return Err("E_SCOPE: original requested feature module and actual owner differ".into());}}
 let mut body=String::new();let indent=if lang=="rust"{"    "}else{"    "};
 let used=public.iter().map(|(n,_)|n.clone()).collect::<BTreeSet<_>>();let locals=(0..stages.len()).map(|i|format!("control_feature_stage_{i}")).collect::<Vec<_>>();if locals.iter().any(|n|used.contains(n)){return Err("E_SCOPE: inferred feature temporary name collides with original public ABI".into());}
 for (i,s)in stages.iter().enumerate(){let call=if lang=="rust"{
 let root=rust_root_owned(snapshot,&s.source.path).ok_or("E_SCOPE: actual original stage crate")?;if rust_root_owned(snapshot,&stages[0].source.path)!=Some(root.clone()){return Err("E_SCOPE: actual source roles belong to different Rust crates".into());}
 let actual=rust_function(snapshot,s.source)?;if s.source.path!=target_path&&matches!(actual.vis,syn::Visibility::Inherited){return Err("E_SCOPE: original stage function is not visible to new source owner".into());}
 format!("{}::{}",rust_owner_owned(snapshot,&s.source.path,&root)?,s.source.name)}
 else{let module=py_module(snapshot,s.source).ok_or("E_SCOPE: actual original Python source module")?;if s.source.path==target_path{s.source.name.clone()}else{if s.source.name.starts_with('_'){return Err("E_SCOPE: private original Python callable cannot be cross-module feature mechanism".into());}
 let alias=format!("control_feature_call_{i}");if used.contains(&alias){return Err("E_SCOPE: original public feature identifier collision".into());}body.push_str(&format!("{indent}from {module} import {} as {alias}\n",s.source.name));alias}};
 let args=s.interface.params.iter().map(|(n,t)|{
 let binding=&s.bindings[n];match binding{Binding::Public(k)=>if lang=="rust"&&!matches!(t.as_str(),"i8"|"i16"|"i32"|"i64"|"u8"|"u16"|"u32"|"u64"|"bool"|"f32"|"f64"){format!("{k}.clone()")}else{k.clone()},Binding::Prior(j,None)=>locals[*j].clone(),Binding::Prior(j,Some(k))=>format!("{}[{}]",locals[*j],serde_json::to_string(k).unwrap())}
 }).collect::<Vec<_>>().join(", ");
 if lang=="rust"{body.push_str(&format!("{indent}let {} = {call}({args});\n",locals[i]));}else{body.push_str(&format!("{indent}{} = {call}({args})\n",locals[i]));}}
 let last=locals.last().unwrap();if lang=="rust"{body.push_str(&format!("{indent}{last}\n"));}else{body.push_str(&format!("{indent}return {last}\n"));}
 let mut edit=None;let mut source=String::new();
 if let Some(s)=existing{let src=file(snapshot,&s.path)?;
 if lang=="rust"{let f=rust_function(snapshot,s)?;if !rust_stub(&f){return Err("E_SCOPE: original target already has behavior; replacement requires independent failing behavioral evidence and interpretation".into());}let range=f.block.span().byte_range();let before=src.get(range.clone()).ok_or("E_INTEGRITY: exact original feature placeholder extent")?;
 edit=Some(Edit{path:s.path.clone(),start:range.start,end:range.end,before:before.into(),after:format!("{{\n{body}}}"),source:s.id.clone(),target:req.name.clone(),reason:json!({"actualOriginalFeaturePlaceholder":true,"originalPublicInterfacePreserved":true})});}
 else{let f=py_function(snapshot,s,memory)?;let statements=f["body"].as_array().ok_or("E_SCOPE: original Python feature body")?;let [statement]=statements.as_slice()else{return Err("E_SCOPE: original Python feature behavior not empty".into())};let ex=&statement["exc"];if py_kind(statement)!="Pass"&&!(py_kind(statement)=="Raise"&&(ex["id"]=="NotImplementedError"||ex["func"]["id"]=="NotImplementedError")){return Err("E_SCOPE: Python original feature placeholder not established".into());}
 let(a,z)=py_span(src,statement).ok_or("E_INTEGRITY: actual original Python placeholder extent")?;let start=src[..a].rfind('\n').map_or(0,|p|p+1);if src[start..a].chars().any(|x|x!=' '){return Err("E_SCOPE: original Python indentation ownership unresolved".into());}let new=body.lines().map(|line|format!("{}{}",&src[start..a],line.trim_start())).collect::<Vec<_>>().join("\n");
 edit=Some(Edit{path:s.path.clone(),start,end:z,before:src[start..z].into(),after:new,source:s.id.clone(),target:req.name.clone(),reason:json!({"actualOriginalFeaturePlaceholder":true,"originalPublicInterfacePreserved":true})});}}
 else{let params=public.iter().map(|(n,t)|format!("{n}: {t}")).collect::<Vec<_>>().join(", ");source=if lang=="rust"{format!("pub fn {}({params}) -> {ret} {{\n{body}}}\n",req.name)}else{format!("def {}({params}) -> {ret}:\n{body}",req.name)};
 if let Ok(old)=file(snapshot,&target_path){edit=Some(Edit{path:target_path.clone(),start:old.len(),end:old.len(),before:String::new(),after:format!("\n\n{source}"),source:req.name.clone(),target:owner.clone(),reason:json!({"originalOwnedFeatureModule":owner,"newPublicFeature":req.name})});source.clear();}}
 Ok((target_path,owner,attach,edit,source))
}
struct RustCalls<'a>{calls:Vec<&'a syn::ExprCall>}
impl<'ast> syn::visit::Visit<'ast> for RustCalls<'ast>{fn visit_expr_call(&mut self,call:&'ast syn::ExprCall){self.calls.push(call);syn::visit::visit_expr_call(self,call);}}
fn diagnostic_caller_edits(q:&Value,req:&Request,owner:&str,public:&[(String,String)],symbols:&BTreeMap<String,Symbol>,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Edit>,Value),String>{
 let observation=&q["compilerObservation"];if observation.is_null(){return Ok((vec![],json!({"state":"original-compiler-observation-not-supplied"})));}
 let files=q["snapshot"]["files"].as_array().ok_or("E_SCOPE: original compiler source extent")?.iter().map(|f|Ok((nonempty(f,"path")?,f["source"].as_str().ok_or("E_SCOPE: exact compiler original source bytes")?.to_owned()))).collect::<Result<BTreeMap<_,_>,String>>()?;
 let normalized=super::super::compiler_diagnostic_adapter::normalize(observation,&files,b,c)?;let mut edits=vec![];let mut rows=vec![];
 for d in normalized["diagnostics"].as_array().into_iter().flatten().filter(|d|d["compilerCode"]=="E0425"&&d["exactToken"]==req.name){
 let path=nonempty(d,"path")?;let a=d["startByte"].as_u64().ok_or("E_SCOPE: exact original compiler diagnostic start")? as usize;let z=d["endByte"].as_u64().ok_or("E_SCOPE: exact compiler diagnostic end")? as usize;
 let candidates=symbols.values().filter(|s|s.path==path&&s.language=="rust"&&!sensitive(s)&&span(s).is_some_and(|(x,y)|x<=a&&z<=y)).collect::<Vec<_>>();
 let [s]=candidates.as_slice()else{rows.push(json!({"diagnostic":d,"state":"actual caller ownership unresolved"}));continue;};
 let f=rust_function(&q["snapshot"],s)?;let Some(types)=rust_params(&f)else{continue;};let mut calls=RustCalls{calls:vec![]};syn::visit::Visit::visit_item_fn(&mut calls,&f);
 let actual=calls.calls.iter().filter(|call|if let syn::Expr::Path(p)=call.func.as_ref(){p.path.is_ident(req.name.as_str())&&p.span().byte_range()==(a..z)}else{false}).collect::<Vec<_>>();
 let [call]=actual.as_slice()else{rows.push(json!({"diagnostic":d,"state":"compiler span does not select exactly one ordinary unqualified source call"}));continue;};
 if call.args.len()!=public.len()||!call.args.iter().zip(public).all(|(expression,(_,expected))|if let syn::Expr::Path(e)=expression{e.path.get_ident().is_some_and(|n|types.get(&n.to_string())==Some(expected))}else{false}){rows.push(json!({"diagnostic":d,"state":"actual caller argument types not established from original parameters"}));continue;}
 edits.push(Edit{path:path.clone(),start:a,end:z,before:req.name.clone(),after:format!("{owner}::{}",req.name),source:s.id.clone(),target:req.name.clone(),reason:json!({"actualOriginalCompilerSourceDiagnostic":d,"actualOriginalOrdinaryCallArgumentTypes":types,"qualifiedNewFeatureSourceRoute":owner,"compilerWorkerReceiptAuthenticatedByNative":false})});
 rows.push(json!({"diagnostic":d,"state":"original unresolved direct call source candidate repaired","originalCaller":symbol_row(s)}));}
 Ok((edits,json!({"actualNormalizedCompilerEvidence":normalized,"originalFeatureCallerDiagnosis":rows})))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,symbols:&BTreeMap<String,Symbol>,edges:&BTreeMap<String,Vec<(String,Value)>>,index:&Value,b:&mut Budget,c:&AtomicBool,memory:u64)->Result<Option<Value>,String>{
 let Some(req)=parse(objective)else{return Ok(None);};let snapshot=&q["snapshot"];
 let mut report=json!({"schema":"asterion.control.original-repository-feature-composition/1","originalObjective":objective,"originalObligationContract":obligations,"sourceRoot":nonempty(q,"sourceRoot")?,"originalFeatureName":req.name,"originalFeatureSpan":req.feature_span,"state":"native-original-repository-feature-architecture-unresolved","actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 let made=source_roles(q,objective,&req,symbols,b,c,memory);let(stages,public,input)=match made{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{report["unresolvedOriginalFeatureArchitecture"]=json!(e);return Ok(Some(report));}};
 let candidates=symbols.values().filter(|s|s.name==req.name&&s.language==stages[0].source.language).collect::<Vec<_>>();if candidates.len()>1||candidates.first().is_some_and(|s|sensitive(s)){report["unresolvedOriginalFeatureArchitecture"]=json!("existing actual target feature is ambiguous or needs authorization-specific review");return Ok(Some(report));}let existing=candidates.first().copied();
 if let Some(target)=existing{if stages.iter().any(|r|path(edges,&r.source.id,&target.id).is_some()){report["unresolvedOriginalFeatureArchitecture"]=json!("actual proposed feature source dependency cycle");return Ok(Some(report));}}
 let (target,owner,attach,edit,new_source)=match emit(snapshot,&req,&stages,&public,existing,memory){Ok(v)=>v,Err(e)=>{report["unresolvedOriginalFeatureArchitecture"]=json!(e);return Ok(Some(report));}};
 let mut edits=vec![];if let Some(e)=edit{edits.push(e);}if let Some((parent,leaf))=attach{let original=file(snapshot,&parent)?;edits.push(Edit{path:parent,start:original.len(),end:original.len(),before:String::new(),after:format!("\npub mod {leaf};\n"),source:req.name.clone(),target:owner.clone(),reason:json!({"actualOriginalParentModule":true,"newModuleAttachment":leaf})});}
 let (caller_edits,compiler_evidence)=if stages[0].source.language=="rust"{diagnostic_caller_edits(q,&req,&owner,&public,symbols,b,c)?}else{(vec![],json!({"state":"original-compiler-caller-repair-not-admitted-for-this-language"}))};
 let changed_callers=caller_edits.iter().map(|e|e.source.clone()).collect::<BTreeSet<_>>();edits.extend(caller_edits);
 let(mut next,mut tx)=materialize(snapshot,&edits,memory,c)?;
 if !new_source.is_empty(){if file(snapshot,&target).is_ok(){return Err("E_INTEGRITY: new actual feature source already exists".into());}
 if target.ends_with(".rs"){syn::parse_file(&new_source).map_err(|e|format!("E_SOURCE: generated original feature module {e}"))?;}else{super::super::python_syntax::module(&new_source,memory/4)?;}
 let row=if target.ends_with(".py"){json!({"path":target,"module":owner,"source":new_source,"sha256":hash(&new_source)})}else{json!({"path":target,"source":new_source,"sha256":hash(&new_source)})};
 next["files"].as_array_mut().ok_or("E_SCOPE: actual original feature source inventory")?.push(row);
 tx["sourceEdits"].as_array_mut().ok_or("E_SCOPE: actual original feature source transaction")?.push(json!({"path":target,"beforeSource":null,"beforeSha256":null,"afterSource":new_source,"afterSha256":hash(&new_source),"actualOriginalInventoryPathAbsent":true,"workerMustEstablishFullGitPathAbsent":true}));
 tx["candidateSourceManifest"]=json!(source_port_inventory::manifest(&next)?);}
 next["revision"]=json!(format!("isolated-feature:{}",digest("control.original-feature-source",&tx)?));
 let frozen=digest("control.original-repository-composed-feature",&json!({"originalObjectiveSha256":hash(objective),"actualCandidateSourceTransaction":tx,"newFeatureOwner":owner}))?;
 let mut affected=changed_callers;if let Some(s)=existing{affected.insert(s.id.clone());}
 let mut callsites=vec![];
 for link in index["links"].as_array().into_iter().flatten().filter(|l|l["kind"]=="call-site"&&l["target"]==req.name){let caller=link["caller"].as_str();if let Some(id)=caller.filter(|id|symbols.contains_key(*id)){affected.insert(id.into());}callsites.push(link.clone());}
 let mut queue=VecDeque::from_iter(affected.iter().cloned());while let Some(t)=queue.pop_front(){for (from,targets)in edges{if targets.iter().any(|r|r.0==t)&&affected.insert(from.clone()){queue.push_back(from.clone());}}}
 let language=stages[0].source.language.clone();
 let feature=Symbol{id:existing.map(|s|s.id.clone()).unwrap_or_else(||format!("new:{owner}:{}",req.name)),name:req.name.clone(),path:target.clone(),language:language.clone(),raw:Value::Null};
 let imported=actual_import(&next,&feature,&q["grant"],b,c)?;
 let mut acceptance=vec![];let mut observed=BTreeSet::new();let mut preservation_count=0;let mut all=true;
 if !q["independentEvaluationDocument"].is_null(){let doc=&q["independentEvaluationDocument"];let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective){return Err("E_PROVENANCE: separately authored original feature acceptance required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-source-project-acceptance/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|x|(2..=128).contains(&x.len())).ok_or("E_EVIDENCE: original independently authored feature and preservation cases")?;let mut seen=BTreeSet::new();
 for r in cases{let symbol=nonempty(r,"symbol")?;let module=nonempty(r,"module")?;if !seen.insert(json!([module,symbol,r["input"]]).to_string())||r.get("expected").is_none(){return Err("E_EVIDENCE: original acceptance case missing expected output or repeated input".into());}
 let is_feature=symbol==req.name&&(module==owner||module==target||normal_module(&owner)==normal_module(&module));let mut before=None;
 let actual=if is_feature{imported.clone()}else{let choices=symbols.values().filter(|s|s.name==symbol&&(s.path==module||s.path.rsplit_once('.').is_some_and(|(x,_)|x.replace('/',".")==module))).collect::<Vec<_>>();if let [s]=choices.as_slice(){before=actual_import(snapshot,s,&q["grant"],b,c)?;actual_import(&next,s,&q["grant"],b,c)?}else{None}};
 let value=if let Some(port)=actual{match b.run(&port.program,&r["input"],c){Ok(v)=>Some(v["output"].clone()),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>None,Err(e)=>return Err(e)}}else{None};
 let old=if let Some(port)=before{match b.run(&port.program,&r["input"],c){Ok(v)=>Some(v["output"].clone()),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>None,Err(e)=>return Err(e)}}else{None};
 let matched=value.as_ref()==Some(&r["expected"]);all&=matched;if matched{observed.insert((module.clone(),symbol.clone()));if !is_feature&&old==value&&old.is_some(){preservation_count+=1;}}
 acceptance.push(json!({"originalCase":r,"isNewFeatureCase":is_feature,"actualCandidateSourceReimportOutput":value,"actualPriorSourceOutput":old,"matched":matched}));
 }}}}
 report["state"]=json!("native-original-repository-feature-source-candidate-frozen-host-unverified");
 report["actualDerivedSourceArchitecture"]=json!(stages.iter().map(|s|json!({"source":symbol_row(s.source),"originalObjectiveRoleSpan":s.span,"actualTypedSourceSignature":s.port.signature,"actualIndependentSourceProgramDigest":s.port.program_digest,"derivedBindings":s.bindings.iter().map(|(k,v)|(k,binding_row(v))).collect::<BTreeMap<_,_>>() })).collect::<Vec<_>>());
 report["newFeaturePublicInterface"]=json!({"module":owner,"path":target,"name":req.name,"actualDerivedNamedParameters":public,"inputShape":input,"returnShape":stages.last().unwrap().port.signature["returnProjection"]["shape"]});
 report["actualOriginalCompilerCallerEvidence"]=compiler_evidence;report["actualSourceTransaction"]=tx;report["candidateSnapshot"]=next;report["frozenCandidateDigest"]=json!(frozen);report["actualOriginalFeatureSourceCallsites"]=json!(callsites);report["actualAffectedOriginalSourceSymbols"]=json!(affected);
 report["actualNewFeatureSourceReimportEstablished"]=json!(imported.is_some());report["nativeIndependentOriginalFeatureAcceptance"]=json!({"actualCandidateSourceCases":acceptance,"allSubmittedCasesMatched":all&&!observed.is_empty(),"actualPriorBehaviorPreservationCount":preservation_count,"affectedCallersStillRequireIndependentOriginalEvidence":true});
 report["receipt"]=b.receipt();Ok(Some(report))
}
