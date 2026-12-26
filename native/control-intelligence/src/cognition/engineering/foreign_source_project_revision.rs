//! Existing foreign-language source project reconstruction. Actual source
//! declarations and compiler-owned body spans determine placement; newly
//! generated ordinary source is attached to the original owners and the
//! entire candidate source closure is independently reimported afterwards.
use super::{digest,nonempty,source_port_inventory,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
pub(super) type Key=(String,String);
#[derive(Clone)]pub(super) struct Target{pub module:String,pub name:String,pub path:String,pub owner:String,pub original:Option<source_port_inventory::Port>,pub representative:source_port_inventory::Port}
#[derive(Clone,Debug)]pub(super) struct NewModule{pub path:String,pub owner:String,pub parent:Option<String>,pub leaf:String,pub package:Option<String>}
pub(super) struct Plan{pub new_modules:BTreeMap<String,NewModule>,pub targets:BTreeMap<Key,Target>,pub original_ports:BTreeMap<Key,source_port_inventory::Port>,pub unsupported:Vec<Value>,pub affected:BTreeSet<Key>,pub original_manifest:BTreeMap<String,String>}
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn file<'a>(snapshot:&'a Value,path:&str)->Result<&'a str,String>{snapshot["files"].as_array().into_iter().flatten().find(|r|r["path"]==path).and_then(|r|r["source"].as_str()).ok_or("E_SCOPE: exact source owner bytes".into())}
fn identity(p:&source_port_inventory::Port)->Result<(String,String,String),String>{let bind=&p.actual_source_binding["originalEntryBinding"];let path=nonempty(&p.declaration.entry,"path")?;let name=nonempty(&p.declaration.entry,"symbol")?;
 let owner=match p.declaration.language.as_str(){"rust"=>nonempty(bind,"module")?,"java"=>nonempty(bind,"type")?,"kotlin"=>bind["package"].as_str().unwrap_or("").into(),_=>path.clone()};Ok((path,name,owner))}
fn aliases(path:&str,owner:&str)->BTreeSet<String>{let mut a=BTreeSet::new();let name=path.rsplit('/').next().unwrap_or(path).split('.').next().unwrap_or(path);
 for x in [path.to_owned(),name.to_owned(),owner.to_owned(),owner.replace("::","."),owner.rsplit('.').next().unwrap_or(owner).to_owned(),owner.rsplit("::").next().unwrap_or(owner).to_owned(),path.rsplit_once('.').map(|x|x.0).unwrap_or(path).replace('/',".")]{if !x.is_empty(){a.insert(x);}}
 for prefix in ["src.","src.main.java.","src.main.kotlin.","crate."]{for x in a.clone(){if let Some(y)=x.strip_prefix(prefix){a.insert(y.to_owned());}}}a}
fn matches_module(module:&str,path:&str,owner:&str)->bool{aliases(path,owner).contains(module)}
fn owned_key(p:&source_port_inventory::Port)->Result<Key,String>{let(path,name,owner)=identity(p)?;let module=if owner==path{path.rsplit_once('.').map(|x|x.0).unwrap_or(&path).replace('/',".")}else if owner.is_empty(){path.rsplit_once('.').map(|x|x.0).unwrap_or(&path).replace('/',".")}else{owner.replace("::",".")};Ok((module,name))}
fn compatible_type(declared:&str,shape:&Value,language:&str)->bool{if let Some(inner)=declared.strip_suffix(" | None").or_else(||declared.strip_prefix("Optional[").and_then(|v|v.strip_suffix(']'))){let Some(options)=shape["options"].as_array().filter(|x|x.len()==2)else{return false};if shape["kind"]!="union"{return false;}return options.iter().any(|o|o["kind"]=="null")&&options.iter().any(|o|o["kind"]!="null"&&compatible_type(inner.trim(),o,language));}

 if let Some(inner)=declared.strip_prefix("list[").and_then(|x|x.strip_suffix(']')){return shape["kind"]=="array"&&compatible_type(inner.trim(),&shape["items"],language);}
 if let Some(inner)=declared.strip_prefix("dict[str,").and_then(|x|x.strip_suffix(']')){return shape["kind"]=="record"&&shape["fields"].as_object().is_some_and(|o|!o.is_empty()&&o.values().all(|x|compatible_type(inner.trim(),x,language)));}
 match declared{"int"=>shape["kind"]=="integer"&&shape["minimum"].as_i64().is_none_or(|x|x<i32::MIN as i64)&&shape["maximum"].as_i64().is_none_or(|x|x>i32::MAX as i64),"int32"=>shape["kind"]=="integer"&&shape["minimum"].as_i64()==Some(i32::MIN as i64)&&shape["maximum"].as_i64()==Some(i32::MAX as i64)||language=="typescript"&&shape["kind"]=="number","float"=>shape["kind"]=="number","str"=>shape["kind"]=="string","bool"=>shape["kind"]=="boolean","None"=>shape["kind"]=="null","list"=>shape["kind"]=="array","dict"=>shape["kind"]=="record","object"=>shape["kind"]=="any",_=>false}
}
fn ordered_params(p:&source_port_inventory::Port)->Option<Vec<String>>{let b=&p.actual_source_binding["originalEntryBinding"];let ps=b["parameters"].as_array().or_else(||b["originalDeclaredValueSignature"]["parameters"].as_array())?;ps.iter().map(|x|x.as_str().or_else(||x["name"].as_str()).map(str::to_owned)).collect()}
fn original_signature_matches(row:&Value,p:&source_port_inventory::Port)->bool{
 let Some(params)=row["declaredParameters"].as_array()else{return false;};let Some(order)=ordered_params(p)else{return false;};let Some(fields)=p.signature["inputProjection"]["shape"]["fields"].as_object()else{return false;};
 if params.len()!=fields.len()||params.len()!=order.len(){return false;}
 params.iter().zip(order).all(|(r,n)|r["name"]==n&&r["type"].as_str().zip(fields.get(&n)).is_some_and(|(t,s)|compatible_type(t,s,&p.declaration.language)))&&
 row["declaredResult"].as_str().is_some_and(|t|compatible_type(t,&p.signature["returnProjection"]["shape"],&p.declaration.language))
}
fn overloaded_key(p:&source_port_inventory::Port)->Result<Key,String>{let(module,name)=owned_key(p)?;let signature=digest("control.original-source-overload",&p.signature)?;Ok((module,format!("{name}@{}",&signature[..12])))}
fn original_source_path_ok(p:&str)->bool{!p.is_empty()&&!p.starts_with('/')&&!p.contains('\\')&&p.split('/').all(|x|!x.is_empty()&&x!=".."&&x!=".")}
// New physical module paths must be proven absent in the reviewed source
// inventory. Rust roots/parent file ownership and Java package roots come
// from actual source identities, never a guessed output project namespace.
fn new_module(snapshot:&Value,manifest:&BTreeMap<String,String>,original:&[source_port_inventory::Port],module:&str,language:&str)->Result<Option<(NewModule,source_port_inventory::Port)>,String>{
 let parts=module.split('.').collect::<Vec<_>>();if parts.len()<2||parts.iter().any(|n|n.is_empty()||!n.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')||!n.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')){return Ok(None);}
 let leaf=parts.last().unwrap().to_string();
 if language=="rust"{
  if parts[0]!="crate"{return Ok(None);}let parent_owner=parts[..parts.len()-1].join("::");let owner=parts.join("::");
  let explicit_parent=if parts.len()==2{None}else{let mut choices=BTreeSet::new();for p in original{let(path,_,owned)=identity(p)?;if owned==parent_owner{choices.insert(path);}}if choices.len()!=1{return Ok(None);}choices.into_iter().next()};
  let mut roots=manifest.keys().filter(|p|p.ends_with("/src/lib.rs")||p.ends_with("/src/main.rs")||*p=="src/lib.rs"||*p=="src/main.rs").filter(|p|explicit_parent.as_ref().is_none_or(|parent|p.rsplit_once('/').is_some_and(|(dir,_)|parent.starts_with(&format!("{dir}/"))))).cloned().collect::<Vec<_>>();roots.sort_by_key(|p|std::cmp::Reverse(p.len()));let Some(root)=roots.first().cloned()else{return Ok(None)};
  let dir=root.rsplit_once('/').unwrap().0;if roots.iter().filter(|p|p.rsplit_once('/').is_some_and(|(d,_)|d==dir)).count()!=1||explicit_parent.is_none()&&roots.len()!=1{return Ok(None);}
  let parent=explicit_parent.unwrap_or_else(||root.clone());
  let root_dir=root.rsplit_once('/').ok_or("E_SCOPE: original Rust crate root path")?.0;let parent_rel=parts[1..parts.len()-1].join("/");
  let expected_base=if parent_rel.is_empty(){root_dir.to_owned()}else{format!("{root_dir}/{parent_rel}")};
  if parts.len()>2&&parent!=format!("{expected_base}.rs")&&parent!=format!("{expected_base}/mod.rs"){return Ok(None);}
  let path=format!("{expected_base}/{leaf}.rs");if manifest.contains_key(&path)||manifest.contains_key(&format!("{expected_base}/{leaf}/mod.rs")){return Err("E_SCOPE: intended new Rust module already exists in original inventory".into());}
  let source=file(snapshot,&parent)?;let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: original Rust module owner: {e}"))?;if parsed.items.iter().any(|i|matches!(i,syn::Item::Mod(m)if m.ident==leaf.as_str())){return Err("E_SCOPE: original Rust module attachment already exists".into());}
  let representative=original.iter().find(|p|identity(p).is_ok_and(|(_,_,o)|o==parent_owner)).or_else(||original.first()).ok_or("E_SCOPE: actual original Rust source ownership absent")?.clone();
  return Ok(Some((NewModule{path,owner,parent:Some(parent),leaf,package:None},representative)));
 }
 if language=="java"{
  let package=parts[..parts.len()-1].join(".");let owner=module.to_owned();let package_path=package.replace('.',"/");let mut roots=BTreeMap::<String,source_port_inventory::Port>::new();
  for p in original{let(path,_,owned)=identity(p)?;let Some((actual_package,actual_class))=owned.rsplit_once('.')else{continue};if actual_package!=package||!path.ends_with(&format!("/{package_path}/{actual_class}.java"))&&path!=format!("{package_path}/{actual_class}.java"){continue;}
    let Some((dir,_))=path.rsplit_once('/')else{continue};roots.entry(dir.into()).or_insert(p.clone());}
  if roots.len()!=1{return Ok(None);}let(dir,representative)=roots.into_iter().next().unwrap();let path=format!("{dir}/{leaf}.java");if manifest.contains_key(&path){return Err("E_SCOPE: intended new Java class source already exists".into());}
  return Ok(Some((NewModule{path,owner,parent:None,leaf,package:Some(package)},representative)));
 }
 Ok(None)
}
pub(super) fn plan(snapshot:&Value,intent:&[Value],language:&str,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Plan,String>{
 let manifest=source_port_inventory::manifest(snapshot)?;if manifest.keys().any(|p|!original_source_path_ok(p)){return Err("E_SCOPE: original repository source path inventory is not canonical".into());}
 let declarations=source_port_inventory::declarations(snapshot,grant,b,c)?;let mut original=vec![];let mut unsupported=vec![];
 for d in declarations.iter().filter(|d|d.language==language){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source project ownership".into());}match source_port_inventory::link(snapshot,d,grant,b,c){Ok(p)=>original.push(p),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>unsupported.push(json!({"entry":d.entry,"reason":e}))}}
 if original.is_empty(){return Err("E_SCOPE: no actual original source declarations could be semantically linked".into());}
 let mut targets=BTreeMap::new();let mut new_modules=BTreeMap::<String,NewModule>::new();let mut original_ports=BTreeMap::new();let mut semantic_identities=BTreeSet::new();
 let mut original_groups=BTreeMap::<Key,Vec<source_port_inventory::Port>>::new();for p in &original{original_groups.entry(owned_key(p)?).or_default().push(p.clone());}
 for (key,group)in original_groups{if group.len()==1{original_ports.insert(key,group[0].clone());}else{for p in group{let key=overloaded_key(&p)?;if original_ports.insert(key,p).is_some(){return Err("E_SCOPE: duplicate exact original overload signature".into());}}}}
 for row in intent{let module=nonempty(row,"module")?;let name=nonempty(row,"symbol")?;let key=(module.clone(),name.clone());
 let mut options=vec![];for p in &original{let(path,symbol,owner)=identity(p)?;if symbol==name&&matches_module(&module,&path,&owner)&&original_signature_matches(row,p){options.push(p.clone());}}
 let existing=if options.len()==1{Some(options.remove(0))}else if options.len()>1{return Err(format!("E_SCOPE: original function ownership ambiguous for {module}.{name}"));}else{None};
 let mut new_owner=None;let representative=if let Some(p)=&existing{p.clone()}else{
 if original.iter().any(|p|identity(p).is_ok_and(|(path,symbol,owner)|symbol==name&&matches_module(&module,&path,&owner))){return Err(format!("E_SCOPE: original declared interface of {module}.{name} differs from requested source signature; explicit ABI migration required"));}
 // New declaration is permitted only inside one actual original owned
 // module/class, never as a guessed replacement for an unlinked function.
 if declarations.iter().any(|d|d.language==language&&d.entry["symbol"]==name&&d.entry["path"].as_str().is_some_and(|p|matches_module(&module,p,d.entry["type"].as_str().or_else(||d.entry["module"].as_str()).unwrap_or(p)))){return Err(format!("E_SCOPE: original declaration {module}.{name} exists but could not be linked"));}
 let mut owners=BTreeMap::new();for p in &original{let(path,_,owner)=identity(p)?;if matches_module(&module,&path,&owner){owners.entry((path,owner)).or_insert(p.clone());}}
 if owners.len()==1{owners.into_values().next().unwrap()}else if owners.is_empty(){let Some((new,representative))=new_module(snapshot,&manifest,&original,&module,language)?else{return Err(format!("E_SCOPE: new function {module}.{name} has no uniquely owned original module/class or explicit new source route"));};if let Some(old)=new_modules.insert(new.path.clone(),new.clone()){if old.owner!=new.owner{return Err("E_SCOPE: two new modules map to same original source path".into());}}new_owner=Some(new);representative}else{return Err(format!("E_SCOPE: new function {module}.{name} has ambiguous original module/class"));}};
 let(path,owner)=if let Some(n)=new_owner{(n.path,n.owner)}else{let(path,_,owner)=identity(&representative)?;(path,owner)};if existing.is_none()&&declarations.iter().any(|d|d.language==language&&d.entry["path"]==path&&d.entry["symbol"]==name){return Err("E_SCOPE: original same-file declaration is not admitted for replacement".into());}
 if !semantic_identities.insert((path.clone(),owner.clone(),name.clone())){return Err("E_SCOPE: two original requirements name the same source declaration".into());}
 let p=Target{module:module.clone(),name:name.clone(),path,owner,original:existing,representative};targets.insert(key,p);}
 // Retain original alias names for independent acceptance. Same owner can
 // be addressed by the original objective module spelling as well as native
 // source identity, but never by a conflicting original declaration.
 for (k,t)in &targets{if let Some(p)=&t.original{if let Some(old)=original_ports.insert(k.clone(),p.clone()){if old.declaration.entry!=p.declaration.entry{return Err("E_SCOPE: original objective alias conflicts with another source declaration".into());}}}}
 let changed=targets.values().filter_map(|t|t.original.as_ref().map(|p|p.declaration.entry.clone())).collect::<Vec<_>>();let mut affected=BTreeSet::new();
 for (k,p)in &original_ports{if changed.iter().any(|r|r["path"]==p.declaration.entry["path"]&&r["symbol"]==p.declaration.entry["symbol"]||p.actual_source_binding["actualResolvedSymbols"].as_array().into_iter().flatten().any(|s|s["path"]==r["path"]&&s["symbol"]==r["symbol"])){affected.insert(k.clone());}}
 for(k,p)in &original_ports{if new_modules.values().filter_map(|m|m.parent.as_ref()).any(|parent|p.declaration.entry["path"]==*parent||p.actual_source_binding["actualSourceClosure"].as_array().into_iter().flatten().any(|r|r["path"]==*parent)){affected.insert(k.clone());}}
 Ok(Plan{new_modules,targets,original_ports,unsupported,affected,original_manifest:manifest})
}
/// Exact brace span within a declaration already independently owned by
/// the language frontend. Lexing excludes comments and quoted literals;
/// no heuristic raw character edit or caller-provided span participates.
fn final_braces(source:&str,start:usize,end:usize,c:&AtomicBool)->Result<(usize,usize),String>{
 let exact=source.get(start..end).ok_or("E_INTEGRITY: original owned declaration byte span")?;let tokens=super::typescript_repository::lex(exact,c)?;let last=tokens.last().filter(|t|t.text=="}").ok_or("E_SCOPE: original declared body does not end at a lexical brace")?;let mut nesting=0usize;
 for t in tokens.iter().rev(){if t.text=="}"{nesting+=1;}else if t.text=="{"{nesting=nesting.checked_sub(1).ok_or("E_SOURCE: original declaration braces")?;if nesting==0{return Ok((start+t.a,start+last.b));}}}Err("E_SOURCE: original declared function body not found".into())
}
fn body_span(snapshot:&Value,p:&source_port_inventory::Port,c:&AtomicBool)->Result<(usize,usize),String>{
 let(path,_,_)=identity(p)?;let source=file(snapshot,&path)?;let b=&p.actual_source_binding["originalEntryBinding"];if b["sourceSha256"]!=hash(source){return Err("E_INTEGRITY: original declaration source hash changed".into());}
 if let Some((a,z))=b["bodyStartByte"].as_u64().zip(b["bodyEndByte"].as_u64()){let span=(a as usize,z as usize);let text=source.get(span.0..span.1).ok_or("E_INTEGRITY: exact original body span")?;
 if let Some(expected)=b["originalBody"].as_str(){if text!=expected{return Err("E_INTEGRITY: exact original body preimage changed".into());}}
 if p.declaration.language=="kotlin"&&b["expressionBody"]==true&&b["explicitReturnType"]!=true{return Err("E_SCOPE: original Kotlin expression-body return type cannot change implicitly".into());}return Ok(span);}
 let(a,z)=b["definitionStartByte"].as_u64().zip(b["definitionEndByte"].as_u64()).ok_or("E_SCOPE: exact original declaration lexical identity unavailable")?;final_braces(source,a as usize,z as usize,c)
}
/// Find the exact enclosing original Java class closing brace from a
/// source-bound member body, rather than appending a fake top-level class.
fn java_class_end(snapshot:&Value,t:&Target,c:&AtomicBool)->Result<usize,String>{let src=file(snapshot,&t.path)?;let (body_start,_)=body_span(snapshot,&t.representative,c)?;let tokens=super::typescript_repository::lex(src,c)?;let mut stack=vec![];
 for (i,tok)in tokens.iter().enumerate(){if tok.a>=body_start{break;}if tok.text=="{"{stack.push(i);}else if tok.text=="}"{stack.pop().ok_or("E_SOURCE: original Java lexical braces")?;}}
 let i=*stack.last().ok_or("E_SCOPE: original Java enclosing class ownership unavailable")?;let mut depth=0;for tok in &tokens[i..]{if tok.text=="{"{depth+=1;}else if tok.text=="}"{depth-=1;if depth==0{return Ok(tok.a);}}}Err("E_SOURCE: original Java class closing brace unavailable".into())}
fn relative(from:&str,to:&str)->String{let a=from.rsplit_once('/').map(|x|x.0).unwrap_or("").split('/').filter(|x|!x.is_empty()).collect::<Vec<_>>();let b=to.split('/').collect::<Vec<_>>();let common=a.iter().zip(&b).take_while(|(x,y)|x==y).count();let mut out=vec!["..";a.len()-common];out.extend_from_slice(&b[common..]);let joined=out.join("/");if joined.starts_with('.') {joined}else{format!("./{joined}")}}
/// Derive concrete call spelling and source attachment for a generated
/// reference to an actual original target. The emitter does not invent a
/// module path or use a generated namespace in an existing project.
pub(super) fn call_route(language:&str,from:&Target,to:&Target)->Result<(String,Option<String>),String>{
 if from.path==to.path&&from.owner==to.owner{return Ok((to.name.clone(),None));}
 match language{
 "rust"=>Ok((format!("{}::{}",to.owner,to.name),None)),
 "java"=>Ok((format!("{}.{}",to.owner,to.name),None)),
 "kotlin"=>Ok((if to.owner.is_empty(){to.name.clone()}else{format!("{}.{}",to.owner,to.name)},None)),
 "typescript"=>{if let Some(route)=from.representative.actual_source_binding["actualDependencyRoutes"].as_array().into_iter().flatten().find(|r|r["fromPath"]==from.path&&r["targetPath"]==to.path&&r["targetSymbol"]==to.name){if let Some(call)=route["originalCall"].as_str(){return Ok((call.into(),None));}}
 let alias=format!("control_owned_{}",&hash(&format!("{}:{}",to.path,to.name))[..12]);let path=relative(&from.path,&to.path);let path=if let Some(x)=path.strip_suffix(".ts"){format!("{x}.js")}else if let Some(x)=path.strip_suffix(".mts"){format!("{x}.mjs")}else{path};
 Ok((alias.clone(),Some(format!("import {{ {} as {alias} }} from {path:?};",to.name))))},
 "c"|"cpp"=>{if from.representative.actual_source_binding["actualDependencyRoutes"].as_array().into_iter().flatten().any(|r|r["fromPath"]==from.path&&r["targetPath"]==to.path&&r["symbol"]==to.name&&r["visiblePrototypePath"].as_str().is_some()){Ok((to.name.clone(),None))}else{Err("E_SCOPE: cross-file C/C++ call requires an independently resolved original header declaration; no invented external ABI".into())}},
 _=>Err("E_UNSUPPORTED: existing source call target".into())
 }
}
pub(super) struct Body{pub key:Key,pub signature:String,pub block:String,pub attachments:BTreeSet<String>,pub parameter_types:Vec<String>}
pub(super) fn materialize(snapshot:&Value,plan:&Plan,bodies:Vec<Body>,language:&str,c:&AtomicBool)->Result<(Value,Vec<Value>,BTreeMap<Key,Value>),String>{
 let mut patches=BTreeMap::<String,Vec<(usize,usize,String)>>::new();let mut attachments=BTreeMap::<String,BTreeSet<String>>::new();let mut entries=BTreeMap::new();let mut added=BTreeMap::<String,Vec<(usize,String)>>::new();let mut new_bodies=BTreeMap::<String,Vec<Body>>::new();
 for b in bodies{let t=plan.targets.get(&b.key).ok_or("E_INTEGRITY: generated body has no exact original source owner")?;if plan.new_modules.contains_key(&t.path){new_bodies.entry(t.path.clone()).or_default().push(b);continue;}let source=file(snapshot,&t.path)?;
 if let Some(p)=&t.original{let(a,z)=body_span(snapshot,p,c)?;patches.entry(t.path.clone()).or_default().push((a,z,b.block));entries.insert(b.key,p.declaration.entry.clone());}
 else{let position=if language=="java"{java_class_end(snapshot,t,c)?}else if matches!(language,"c"|"cpp"){return Err("E_SCOPE: new C/C++ source declaration needs an original header/prototype ownership witness".into());}else{source.len()};
 added.entry(t.path.clone()).or_default().push((position,format!("\n{} {}\n",b.signature,b.block)));let mut entry=t.representative.declaration.entry.clone();entry["symbol"]=json!(t.name);if matches!(language,"java"|"kotlin"){entry["parameterTypes"]=json!(b.parameter_types);}entries.insert(b.key,entry);}
 attachments.entry(t.path.clone()).or_default().extend(b.attachments);}
for m in plan.new_modules.values(){if let Some(parent)=&m.parent{let source=file(snapshot,parent)?;added.entry(parent.clone()).or_default().push((source.len(),format!("\npub mod {};\n",m.leaf)));}}
 // Group additions at identical offsets so multiple new functions are an
 // atomic source transaction rather than overlapping edits.
 for(path,rows)in added{let mut offsets=BTreeMap::<usize,String>::new();for(at,text)in rows{offsets.entry(at).or_default().push_str(&text);}for(at,text)in offsets{patches.entry(path.clone()).or_default().push((at,at,text));}}
 let mut next=snapshot.clone();let mut changes=vec![];
 for(path,mut rows)in patches{let source=file(snapshot,&path)?;let mut revised=source.to_owned();rows.sort_by_key(|r|std::cmp::Reverse((r.0,r.1)));let mut edge=source.len();for(a,z,block)in rows{if a>z||z>edge||source.get(a..z).is_none(){return Err("E_INTEGRITY: overlapping or invalid original body edit".into());}revised.replace_range(a..z,&block);edge=a;}
 if let Some(imports)=attachments.get(&path){let mut prefix=String::new();for i in imports{if !source.lines().any(|l|l.trim()==i){if let Some(alias)=i.split_once(" as ").and_then(|(_,x)|x.split_whitespace().next()){if source.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').any(|s|s==alias){return Err("E_SCOPE: inferred TypeScript import alias already exists in original module".into());}}prefix.push_str(i);prefix.push('\n');}}
 if !prefix.is_empty(){if language!="typescript"{return Err("E_SCOPE: source attachment placement not admitted for target".into());}revised.insert_str(0,&prefix);}}
 let row=next["files"].as_array_mut().and_then(|a|a.iter_mut().find(|r|r["path"]==path)).ok_or("E_INTEGRITY: candidate source owner disappeared")?;row["source"]=json!(revised);row["sha256"]=json!(hash(&revised));changes.push(json!({"path":path,"beforeSource":source,"beforeSha256":hash(source),"afterSource":revised,"afterSha256":hash(&revised)}));}
for(path,bs)in new_bodies{let m=&plan.new_modules[&path];let mut text=if language=="java"{format!("package {};\n\npublic final class {} {{\n",m.package.as_ref().ok_or("E_INTEGRITY: original Java package route missing")?,m.leaf)}else{String::new()};
 for b in bs{if !b.attachments.is_empty(){return Err("E_SCOPE: unexpected attachment in new Rust or Java source module".into());}let t=&plan.targets[&b.key];let mut entry=json!({"language":language,"path":path,"symbol":t.name});if language=="java"{entry["type"]=json!(m.owner);entry["parameterTypes"]=json!(b.parameter_types);}if language=="rust"{entry["module"]=json!(m.owner);}entries.insert(b.key,entry);text.push_str(&format!("{} {}\n\n",b.signature,b.block));}
 if language=="java"{text.push_str("}\n");}else{syn::parse_file(&text).map_err(|e|format!("E_SOURCE: generated original-owned Rust module: {e}"))?;}
 if plan.original_manifest.contains_key(&path){return Err("E_INTEGRITY: newly generated module path had original preimage".into());}
 next["files"].as_array_mut().ok_or("E_SCOPE: original candidate file inventory")?.push(json!({"path":path,"sha256":hash(&text),"source":text}));
 changes.push(json!({"path":path,"beforeSource":null,"beforeSha256":null,"afterSource":text,"afterSha256":hash(&text),"newOwnedSourceModule":true,"originalAttachmentPath":m.parent,"actualOwnedModule":m.owner}));}
 next["revision"]=json!(format!("isolated-ordinary-source-revision:{}",digest("control.foreign-source-project.revision",&json!(changes))?));
 for(k,p)in &plan.original_ports{entries.entry(k.clone()).or_insert_with(||p.declaration.entry.clone());}source_port_inventory::manifest(&next)?;Ok((next,changes,entries))
}

pub(super) fn verify_relinked(snapshot:&Value,plan:&Plan,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let mut examined=BTreeSet::new();let mut qualified=vec![];let mut blocked=vec![];
 for key in &plan.affected{let p=&plan.original_ports[key];let id=p.declaration.entry.to_string();if !examined.insert(id){continue;}
 match source_port_inventory::link(snapshot,&p.declaration,grant,b,c){Ok(actual)=>{if actual.signature["inputProjection"]!=p.signature["inputProjection"]||actual.signature["returnProjection"]!=p.signature["returnProjection"]{blocked.push(json!({"entry":p.declaration.entry,"reason":"exact original declared callable interface changed"}));}else{qualified.push(json!({"entry":p.declaration.entry,"beforeProgramDigest":p.program_digest,"afterProgramDigest":actual.program_digest,"actualCandidateSourceClosure":actual.actual_source_binding["actualSourceClosure"],"actualCandidateDependencyRoutes":actual.actual_source_binding["actualDependencyRoutes"]}));}},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>blocked.push(json!({"entry":p.declaration.entry,"reason":e}))}}
 Ok(json!({"actualAffectedOriginalSourceClosuresRelinked":qualified,"unresolvedAffectedOriginalSourceClosures":blocked,"actualAffectedOriginalPortCount":examined.len(),"allAffectedOriginalSourceInterfacesRelinked":blocked.is_empty(),"actualHostCompilationEstablished":false}))
}
pub(super) fn resolve_case_entry(plan:&Plan,entries:&BTreeMap<Key,Value>,module:&str,symbol:&str)->Result<Option<Value>,String>{let key=(module.to_owned(),symbol.to_owned());if let Some(x)=entries.get(&key){return Ok(Some(x.clone()));}
 let mut found=BTreeMap::new();for p in plan.original_ports.values(){let(path,name,owner)=identity(p)?;if name==symbol&&matches_module(module,&path,&owner){found.insert(p.declaration.entry.to_string(),p.declaration.entry.clone());}}
 if found.len()==1{Ok(found.into_values().next())}else{Ok(None)}
}
