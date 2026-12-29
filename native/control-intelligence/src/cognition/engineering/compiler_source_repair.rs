//! Candidate source repair from exact normalized compiler diagnostics. The
//! worker remains the external compiler authority; every edit is an isolated
//! source hypothesis, with exact preimage and no implicit dependency fetch.
use super::{compiler_diagnostic_adapter as adapter,digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[path="compiler_static_symbol_repair.rs"]mod static_symbol;
#[path="compiler_struct_contract_repair.rs"]mod struct_contract;
#[path="compiler_callable_contract_repair.rs"]mod callable_contract;
#[path="compiler_source_repair_frontier.rs"]mod frontier;
pub(super) fn exact_frontier_branch(groups:&Value,proposal:&Value)->Result<bool,String>{frontier::exact_retained_branch(groups,proposal)}
pub(super) fn propose_frontier(normalized:&Value,f:&BTreeMap<String,String>,binding:&Value,checkpoint:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{frontier::run(normalized,f,binding,checkpoint,grant,b,c)}
fn production_source(path:&str)->bool{!path.split('/').any(|p|matches!(p,"test"|"tests"|"fixtures"|"acceptance"|"assessment"))&&!path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.contains("_test.")||matches!(p,"self_assessment.py"|"conftest.py"))}
fn owned_self_source_allowed(path:&str)->bool{
 let name=path.rsplit('/').next().unwrap_or("");
 path.starts_with("native/control-")&&path.contains("/src/")&&path.ends_with(".rs")&&!path.contains("\\")&&!path.contains("//")&&!path.split('/').any(|p|matches!(p,"."|".."|"tests"|"test"|"androidTest"|"assessment"|"acceptance"|".git"|".github"))&&!name.starts_with("independent_")&&!name.contains("activation_authority")&&!name.contains("production_activation")&&!name.contains("approval_policy")
}
fn owned_source_authority_preserved(before:&str,after:&str)->bool{
 // Compiler output cannot relax the original authorization, source review,
 // acceptance or effect gates. Retain the exact source anchors and reject
 // the ENTIRE atomic candidate rather than dropping a disallowed member.
 let anchors=["hostSelfSourceObjectiveAuthority","productionActivationAuthorized","productionKernelActivated","candidateWholeBuildEstablished","independentWholeIntelligenceBehaviorEstablished","ownerReviewedSource","hostOriginalUnifiedExperienceDeficiencyRevalidated","externalEffectsAuthorized","publicationAuthorized","independentAcceptanceSourcesModified"];
 before.lines().map(str::trim).filter(|line|anchors.iter().any(|a|line.contains(a))&&(line.contains("false")||line.contains("SecurityException")||line.contains("return Err")||line.contains("throw")||line.contains("!=")||line.contains("!Boolean."))).all(|line|after.lines().any(|row|row.trim()==line))
}
pub(super) fn owned_source_transaction_authority_preserved(edits:&[Value])->bool{!edits.is_empty()&&edits.iter().all(|r|r["path"].as_str().is_some_and(owned_self_source_allowed)&&owned_source_authority_preserved(r["beforeSource"].as_str().unwrap_or(""),r["afterSource"].as_str().unwrap_or("")))}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]struct Edit{path:String,start:usize,end:usize,before:String,after:String,basis:String}
fn ident(x:&str)->bool{!x.is_empty()&&x.len()<=128&&x.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&x.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn edit_json(e:&Edit)->Value{json!({"path":e.path,"startByte":e.start,"endByte":e.end,"exactBefore":e.before,"replacement":e.after,"basis":e.basis})}
fn insertion(path:&str,src:&str,at:usize,text:String,basis:&str)->Option<Edit>{if !src.is_char_boundary(at)||src.contains(text.trim()){return None;}Some(Edit{path:path.into(),start:at,end:at,before:String::new(),after:text,basis:basis.into()})}
fn package(s:&str,language:&str)->Option<String>{for row in s.lines(){let t=row.trim();if let Some(p)=t.strip_prefix("package "){let p=if language=="java"{p.strip_suffix(';')?}else{p.trim_end_matches(';')};if p.split('.').all(ident){return Some(p.into());}}}None}
fn declared_jvm(s:&str,name:&str,language:&str,c:&AtomicBool)->bool{let Ok(tokens)=super::typescript_repository::lex(s,c)else{return false;};let mut depth=0usize;for(i,t)in tokens.iter().enumerate(){if t.text=="{"{depth+=1;}else if t.text=="}"{depth=depth.saturating_sub(1);}else if depth==0&&(matches!(t.text.as_str(),"class"|"interface"|"enum"|"record"|"object")||language=="kotlin"&&t.text=="fun")&&tokens.get(i+1).is_some_and(|x|x.text==name){return true;}}false}
fn module_stem(path:&str)->Option<String>{let s=path.rsplit('/').next()?.rsplit_once('.')?.0;ident(s).then(||s.to_owned())}
fn relative(from:&str,to:&str)->String{let a=from.rsplit_once('/').map(|x|x.0).unwrap_or("").split('/').filter(|x|!x.is_empty()).collect::<Vec<_>>();let b=to.split('/').collect::<Vec<_>>();let common=a.iter().zip(&b).take_while(|(x,y)|x==y).count();let mut out=vec!["..";a.len()-common];out.extend_from_slice(&b[common..]);let joined=out.join("/");if joined.starts_with('.') {joined}else{format!("./{joined}")}}
/// A diagnostic belongs to a physical source unit, not to an arbitrary
/// crate in the repository. Resolve source-declared ancestry from every
/// nearest plausible root and retain only module bindings common to all
/// actual ownership routes. A Rust workspace with multiple crates no longer
/// disables static aggregate, contract and import diagnosis.
fn rust_owned_modules(f:&BTreeMap<String,String>,target:&str,c:&AtomicBool)->BTreeMap<String,String>{
 let mut roots=f.keys().filter(|p|matches!(p.rsplit('/').next(),Some("lib.rs"|"main.rs"))&&production_source(p)).filter_map(|root|{let dir=root.rsplit_once('/').map(|r|r.0).unwrap_or("");let contains=dir.is_empty()||target==root.as_str()||target.strip_prefix(dir).is_some_and(|s|s.starts_with('/'));contains.then_some((dir.len(),root.clone(),dir.to_owned()))}).collect::<Vec<_>>();
 roots.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));let Some(max)=roots.first().map(|r|r.0)else{return BTreeMap::new();};roots.retain(|r|r.0==max);
 let mut admitted:Vec<BTreeMap<String,String>>=vec![];
 for(_,root,dir)in roots{let mut pending=vec![(root,"crate".to_owned(),dir,BTreeSet::<String>::new())];let mut map=BTreeMap::<String,BTreeSet<String>>::new();let mut routes=BTreeMap::<String,BTreeSet<String>>::new();
  while let Some((path,module,dir,mut ancestry))=pending.pop(){if c.load(Ordering::Acquire){return BTreeMap::new();}if !ancestry.insert(path.clone()){continue;}let names=map.entry(path.clone()).or_default();if !names.insert(module.clone()){continue;}routes.entry(module.clone()).or_default().insert(path.clone());if names.len()!=1{continue;}let Some(source)=f.get(&path)else{continue;};let Ok(ast)=syn::parse_file(source)else{continue;};
   for item in ast.items{let syn::Item::Mod(m)=item else{continue;};if m.content.is_some()||m.attrs.iter().any(|a|!a.path().is_ident("path")&&!a.path().is_ident("doc")&&!a.path().is_ident("allow")){continue;}
    let n=m.ident.to_string();let base=if dir.is_empty(){n.clone()}else{format!("{dir}/{n}")};
    let explicit=match super::rust_linker::explicit_module_path(&path,&m.attrs){Ok(v)=>v,Err(_)=>continue};
    let (picked,next_dir)=if let Some(source)=explicit{if !f.contains_key(&source){continue;}let child_dir=source.rsplit_once('/').map(|r|r.0).unwrap_or("").to_owned();(source,child_dir)}else{let a=format!("{base}.rs");let z=format!("{base}/mod.rs");let picked=match(f.contains_key(&a),f.contains_key(&z)){(true,false)=>a,(false,true)=>z,_=>continue};(picked,base)};
    if !production_source(&picked){continue;}pending.push((picked,format!("{module}::{n}"),next_dir,ancestry.clone()));
   }
  }
  let ambiguous=map.values().filter(|names|names.len()>1).flat_map(|x|x.iter().cloned()).chain(routes.iter().filter(|(_,paths)|paths.len()>1).map(|(m,_)|m.clone())).collect::<BTreeSet<_>>();let exact=map.into_iter().filter_map(|(p,mut m)|{if m.len()!=1{return None;}let module=m.pop_first()?;(!ambiguous.iter().any(|a|module==*a||module.strip_prefix(a.as_str()).is_some_and(|x|x.starts_with("::")))&&routes.get(&module).is_some_and(|paths|paths.len()==1)).then_some((p,module))}).collect::<BTreeMap<_,_>>();
  if exact.contains_key(target){admitted.push(exact);}
 }
 let Some(mut resolved)=admitted.pop()else{return BTreeMap::new();};for alternative in admitted{resolved.retain(|p,m|alternative.get(p).is_some_and(|v|v==&*m));}resolved
}
fn owned_import_candidates(f:&BTreeMap<String,String>,path:&str,name:&str,c:&AtomicBool)->Result<Vec<Edit>,String>{
 if !ident(name){return Ok(vec![]);}let src=&f[path];
 if path.ends_with(".java")||path.ends_with(".kt"){let lang=if path.ends_with(".java"){"java"}else{"kotlin"};let extension=if lang=="java"{".java"}else{".kt"};let found=f.iter().filter(|(p,_)|p.as_str()!=path&&p.ends_with(extension)&&production_source(p)).filter_map(|(_,s)|if declared_jvm(s,name,lang,c){package(s,lang).map(|p|format!("{p}.{name}"))}else{None}).collect::<BTreeSet<_>>();
 let at=if let Some(i)=src.find("package "){if lang=="java"{i+src[i..].find(';').ok_or("E_SCOPE: original Java package declaration")?+1}else{i+src[i..].find('\n').unwrap_or(src.len()-i)}}else{0};return Ok(found.into_iter().filter_map(|owner|{let line=format!("import {owner}{}",if lang=="java"{";"}else{""});insertion(path,src,at,format!("\n{line}\n"),"original-jvm-source-declaration-import-alternative")}).collect());}
 if path.ends_with(".rs"){let modules=rust_owned_modules(f,path,c);if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original Rust source module ownership".into());}let mut found=BTreeSet::new();for(p,owner)in modules{if p==path||!production_source(&p){continue;}let Ok(ast)=syn::parse_file(&f[&p])else{continue;};for i in ast.items{let declaration=match i{syn::Item::Fn(x)=>Some((x.sig.ident.to_string(),x.vis)),syn::Item::Struct(x)=>Some((x.ident.to_string(),x.vis)),syn::Item::Enum(x)=>Some((x.ident.to_string(),x.vis)),syn::Item::Trait(x)=>Some((x.ident.to_string(),x.vis)),syn::Item::Type(x)=>Some((x.ident.to_string(),x.vis)),_=>None};if declaration.is_some_and(|(n,v)|n==name&&!matches!(v,syn::Visibility::Inherited)){found.insert(format!("{owner}::{name}"));}}}
 let mut at=0;for row in src.split_inclusive('\n'){if row.trim_start().starts_with("#![")||row.trim_start().starts_with("//!"){at+=row.len();}else{break;}}return Ok(found.into_iter().filter_map(|target|insertion(path,src,at,format!("use {target};\n"),"original-rust-module-declaration-import-alternative")).collect());}
 if path.ends_with(".ts")||path.ends_with(".js"){let mut found=BTreeSet::new();for(p,s)in f{if p==path||!production_source(p)||![".ts",".js",".mts"].iter().any(|e|p.ends_with(e)){continue;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source imports".into());}let Ok(tokens)=super::typescript_repository::lex(s,c)else{continue;};if tokens.windows(3).any(|a|a[0].text=="export"&&matches!(a[1].text.as_str(),"function"|"class"|"const"|"interface"|"type")&&a[2].text==name){found.insert(p.clone());}}
 return Ok(found.into_iter().filter_map(|p|{let target=relative(path,&p);let target=target.strip_suffix(".ts").map(|p|format!("{p}.js")).unwrap_or(target);insertion(path,src,0,format!("import {{ {name} }} from {target:?};\n"),"original-typescript-export-import-alternative")}).collect());}
 if path.ends_with(".py"){let parent=path.rsplit_once('/').map(|x|x.0).unwrap_or("");let mut found=BTreeSet::new();for(p,s)in f{if p==path||!production_source(p)||!p.ends_with(".py")||p.rsplit_once('/').map(|x|x.0).unwrap_or("")!=parent{continue;}let Some(module)=module_stem(p)else{continue;};if s.lines().any(|l|l.starts_with(&format!("def {name}("))||l.starts_with(&format!("class {name}("))){found.insert(module);}}
 if src.contains("from __future__")||src.starts_with("#!")||src.starts_with("\"\"\"")||src.starts_with("'''"){return Ok(vec![]);}return Ok(found.into_iter().filter_map(|module|insertion(path,src,0,format!("from {}{} import {name}\n",if parent.is_empty(){""}else{"."},module),"original-python-module-import-alternative")).collect());}
 if [".c",".cc",".cpp",".cxx",".h",".hpp"].iter().any(|e|path.ends_with(e)){let mut found=BTreeSet::new();for(p,s)in f{if p==path||!production_source(p)||!p.ends_with(".h")&&!p.ends_with(".hpp"){continue;}let lang=if p.ends_with(".hpp")||[".cc",".cpp",".cxx",".hpp"].iter().any(|e|path.ends_with(e)){"cpp"}else{"c"};let Ok(parsed)=crate::reasoning::source::c_values::declarations(p,s,lang,c)else{continue;};if parsed["symbols"].as_array().into_iter().flatten().any(|r|r["name"]==name&&matches!(r["kind"].as_str(),Some("function"|"struct"|"class"|"enum"|"type"))){found.insert(p.clone());}}
 return Ok(found.into_iter().filter_map(|p|{let target=relative(path,&p);insertion(path,src,0,format!("#include {target:?}\n"),"original-c-family-header-declaration-alternative")}).collect());}
 Ok(vec![])
}
fn owned_import(f:&BTreeMap<String,String>,path:&str,name:&str,c:&AtomicBool)->Result<Option<Edit>,String>{let mut candidates=owned_import_candidates(f,path,name,c)?;if candidates.len()!=1{return Ok(None);}let mut e=candidates.pop().unwrap();e.basis=format!("unique-{}",e.basis.trim_end_matches("-alternative"));Ok(Some(e))}
fn machine_group(row:&Value,f:&BTreeMap<String,String>)->Result<Vec<Edit>,String>{
 let mut out=vec![];for d in row["atomicMachineApplicableSourceEdits"].as_array().ok_or("E_SCOPE: atomic compiler source edits")?{let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: compiler candidate outside source manifest")?;
 let(a,z)=d["startByte"].as_u64().zip(d["endByte"].as_u64()).ok_or("E_SCOPE: machine source span")?;let(a,z)=(a as usize,z as usize);let before=d["exactToken"].as_str().ok_or("E_SCOPE: exact compiler preimage")?;let after=d["suggestedReplacement"].as_str().ok_or("E_SCOPE: exact compiler replacement")?;
 if d["compilerApplicability"]!="MachineApplicable"||d["sourceSha256"]!=adapter::sha(source)||source.get(a..z)!=Some(before)||after.len()>16384{return Err("E_INTEGRITY: exact compiler suggestion source bytes changed".into());}
 if ![".rs",".java",".kt",".ts",".js",".py",".c",".cpp",".cc",".hpp",".h"].iter().any(|e|path.ends_with(e)){return Err("E_SCOPE: generated compiler edit is not an admitted source file".into());}
 out.push(Edit{path,start:a,end:z,before:before.into(),after:after.into(),basis:"actual-machine-applicable-compiler-suggestion".into()});}
 Ok(out)
}
fn human_group(row:&Value,f:&BTreeMap<String,String>)->Result<Vec<Edit>,String>{
 if row["candidateOnly"]!=true{return Err("E_SCOPE: compiler human suggestion must remain a source candidate".into());}let mut out=vec![];
 for d in row["atomicExactHumanReadableCandidateEdits"].as_array().ok_or("E_SCOPE: exact human compiler candidate source edits")?{
    let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: compiler candidate outside source manifest")?;
    let(a,z)=d["startByte"].as_u64().zip(d["endByte"].as_u64()).ok_or("E_SCOPE: exact human compiler candidate extent")?;let(a,z)=(a as usize,z as usize);let before=d["exactToken"].as_str().ok_or("E_SCOPE: exact compiler preimage")?;let after=d["suggestedReplacement"].as_str().ok_or("E_SCOPE: exact compiler replacement")?;
    let actual_line=d["sourceLine"].as_u64().and_then(|n|n.checked_sub(1)).and_then(|n|source.lines().nth(n as usize)).ok_or("E_SCOPE: exact source line for human compiler alternative")?;
    if !path.ends_with(".rs")||d["compilerApplicability"]!="ExactHumanReadableCandidateOnly"||d["candidateOnly"]!=true||d["exactFullOriginalLineRevalidated"]!=true||d["actualFullOriginalLineSha256"]!=adapter::sha(actual_line)||d["sourceSha256"]!=adapter::sha(source)||source.get(a..z)!=Some(before)||after.len()>4096||before.len()>4096{return Err("E_INTEGRITY: exact human compiler alternative candidate changed".into());}
    out.push(Edit{path,start:a,end:z,before:before.into(),after:after.into(),basis:"exact-source-human-readable-compiler-suggestion-candidate-not-yet-verified".into()});
 }Ok(out)
}
fn overlaps(a:&Edit,b:&Edit)->bool{a.path==b.path&&(a.start<b.end&&b.start<a.end||a.start==a.end&&b.start==b.end&&a.start==b.start||a.start==a.end&&b.start<a.start&&a.start<b.end||b.start==b.end&&a.start<b.start&&b.start<a.end)}
fn apply_changes(f:&BTreeMap<String,String>,edits:&[Edit])->Result<Vec<Value>,String>{
 let mut groups=BTreeMap::<String,Vec<&Edit>>::new();for e in edits{groups.entry(e.path.clone()).or_default().push(e);}
 let mut changes=vec![];for(path,mut rows)in groups{let old=&f[&path];let mut new=old.clone();rows.sort_by_key(|r|std::cmp::Reverse((r.start,r.end)));let mut edge=old.len();for e in rows{if e.end>edge||old.get(e.start..e.end)!=Some(e.before.as_str()){return Err("E_INTEGRITY: source edit overlapping or preimage changed".into());}new.replace_range(e.start..e.end,&e.after);edge=e.start;}
 // When original source syntax was already valid, an isolated repair may
 // not introduce new syntax errors before compiler qualification.
 if path.ends_with(".rs")&&syn::parse_file(old).is_ok()&&syn::parse_file(&new).is_err(){return Err("E_SOURCE: repair introduces Rust syntax failure".into());}if path.ends_with(".py")&&super::python_syntax::module(old,32<<20).is_ok()&&super::python_syntax::module(&new,32<<20).is_err(){return Err("E_SOURCE: repair introduces Python syntax failure".into());}
 changes.push(json!({"path":path,"beforeSource":old,"beforeSha256":adapter::sha(old),"afterSource":new,"afterSha256":adapter::sha(&new)}));}
 Ok(changes)
}
fn apply(f:&BTreeMap<String,String>,edits:&[Edit])->Result<(BTreeMap<String,String>,Vec<Value>),String>{let changes=apply_changes(f,edits)?;let mut result=f.clone();for row in &changes{result.insert(nonempty(row,"path")?,row["afterSource"].as_str().ok_or("E_INTEGRITY: exact compiler changed source")?.to_owned());}Ok((result,changes))
}
/// Shared exact primitive transaction admission for source-only hypotheses
/// from the compiler, runtime, and original architecture mechanisms. The
/// compiler worker remains the sole external compilation authority.
fn exact_transaction_edits(f:&BTreeMap<String,String>,rows:&[Value])->Result<Vec<Edit>,String>{
 let mut edits=vec![];
 for row in rows{let path=nonempty(row,"path")?;if !production_source(&path)||!f.contains_key(&path){return Err("E_SCOPE: original repair production source path".into());}
    let start=usize::try_from(row["startByte"].as_u64().ok_or("E_SCOPE: exact source edit start")?).map_err(|_|"E_SCOPE: exact source edit start extent")?;
    let end=usize::try_from(row["endByte"].as_u64().ok_or("E_SCOPE: exact source edit end")?).map_err(|_|"E_SCOPE: exact source edit end extent")?;
    let before=row["exactBefore"].as_str().ok_or("E_SCOPE: exact source edit preimage")?;
    let after=row["replacement"].as_str().ok_or("E_SCOPE: exact source edit replacement")?;
    if f[&path].get(start..end)!=Some(before){return Err("E_INTEGRITY: exact shared source edit preimage changed".into());}
    edits.push(Edit{path,start,end,before:before.into(),after:after.into(),basis:row["basis"].as_str().unwrap_or("original-reviewed-runtime-source-repair").into()});
 }
 Ok(edits)
}
pub(super) fn project_exact_source_transaction(f:&BTreeMap<String,String>,rows:&[Value])->Result<(BTreeMap<String,String>,Vec<Value>),String>{
 let edits=exact_transaction_edits(f,rows)?;let changes=apply_changes(f,&edits)?;let mut manifest=adapter::manifest(f);for row in &changes{let path=nonempty(row,"path")?;let pin=nonempty(row,"afterSha256")?;if manifest.insert(path,pin).is_none(){return Err("E_INTEGRITY: exact compiler transaction changed unknown source".into());}}Ok((manifest,changes))
}
pub(super) fn apply_exact_source_transaction(f:&BTreeMap<String,String>,rows:&[Value])->Result<(BTreeMap<String,String>,Vec<Value>),String>{let edits=exact_transaction_edits(f,rows)?;apply(f,&edits)}
pub(super) fn propose(normalized:&Value,f:&BTreeMap<String,String>,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let mut groups=vec![];let mut unresolved=normalized["unresolvedDiagnostics"].as_array().cloned().unwrap_or_default();
 for r in normalized["atomicMachineApplicableSuggestionGroups"].as_array().into_iter().flatten(){let group=machine_group(r,f)?;if !group.is_empty(){groups.push(group);}}
 for r in normalized["atomicExactHumanReadableCompilerCandidateGroups"].as_array().into_iter().flatten(){let group=human_group(r,f)?;if !group.is_empty(){groups.push(group);}}
 for d in normalized["diagnostics"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source repair".into());}b.spend(1,1)?;let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: diagnostic path absent")?;let(a,z)=d["startByte"].as_u64().zip(d["endByte"].as_u64()).ok_or("E_SCOPE: original diagnostic byte extent")?;let name=d["exactToken"].as_str().ok_or("E_SCOPE: original diagnostic token")?;
 if d["sourceSha256"]!=adapter::sha(source)||source.get(a as usize..z as usize)!=Some(name){return Err("E_INTEGRITY: original diagnostic source span changed".into());}
 if groups.iter().flatten().any(|e|e.path==path&&e.start<=z as usize&&e.end>=a as usize){continue;}
 let mut aggregate=struct_contract::candidates(f,d,c)?;if aggregate.len()==1{groups.push(vec![aggregate.pop().unwrap()]);continue;}
 let call=match callable_contract::bounded_candidates(f,d,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{unresolved.push(json!({"actualOriginalCallableContractRepairPending":e,"diagnostic":d}));vec![]},Err(e)=>return Err(e)};if !call.is_empty(){groups.extend(call.into_iter().map(|e|vec![e]));continue;}
 if d["kind"]=="unresolved-symbol"{if let Some(e)=owned_import(f,&path,name,c)?{groups.push(vec![e]);continue;}}unresolved.push(d.clone());}
 let mut import_insertions=BTreeMap::<(String,usize),Vec<Edit>>::new();let mut other=vec![];
 for g in groups{if g.len()==1&&g[0].start==g[0].end&&g[0].basis.starts_with("unique-original-"){let e=g.into_iter().next().unwrap();import_insertions.entry((e.path.clone(),e.start)).or_default().push(e);}else{other.push(g);}}
 for((path,at),mut edits)in import_insertions{edits.sort_by_key(|e|e.after.clone());edits.dedup_by(|a,b|a.after==b.after);let text=edits.iter().map(|e|e.after.as_str()).collect::<String>();other.push(vec![Edit{path,start:at,end:at,before:String::new(),after:text,basis:"joint-exact-original-source-import-insertions".into()}]);}
 let mut groups=other;let mut selected=vec![];let mut alternatives=vec![];

 // Treat compiler multi-span suggestions atomically. Conflicting
 // alternatives remain counterfactual candidates, not arbitrary winners.
 groups.sort_by_key(|g|g.iter().map(|e|(e.path.clone(),e.start,e.end,e.after.clone())).collect::<Vec<_>>());groups.dedup();
 for(i,g)in groups.iter().enumerate(){if g.iter().enumerate().any(|(i,a)|g.iter().skip(i+1).any(|b|overlaps(a,b)&&a!=b))||groups.iter().enumerate().any(|(j,h)|i!=j&&g.iter().any(|a|h.iter().any(|b|overlaps(a,b)&&a!=b))){alternatives.push(json!(g.iter().map(edit_json).collect::<Vec<_>>()));continue;}selected.extend(g.iter().cloned());}
 selected.sort();selected.dedup();let(next,transaction)=apply(f,&selected)?;
 Ok(json!({"schema":"asterion.control.compiler-derived-source-repair/1","originalSourceManifest":adapter::manifest(f),"candidateSourceManifest":adapter::manifest(&next),"candidateSourceFiles":adapter::pack(&next),"actualSourceTransaction":transaction,"exactSourceExpressionEdits":selected.iter().map(edit_json).collect::<Vec<_>>(),"conflictingSourceRepairAlternatives":alternatives,"unresolvedDiagnostics":unresolved,"frozenCandidateDigest":digest("control.compiler-derived-source-repair",&json!([adapter::manifest(f),adapter::manifest(&next),normalized["normalizationDigest"]]))?,"actualCandidateCompilerExecutionEstablished":false,"actualIndependentBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false}))
}
