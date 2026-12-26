//! Direct source construction from original structured natural-language
//! requirements. Unlike domain generators or native-program wrappers, this
//! emits ordinary functions, statements, imports and modules, then reimports
//! the generated source through the original language source frontend.
//! Unrecognized prose, unsupported declarations and host effects stay open.
use super::{digest,nonempty,python_syntax,repository,source_port_inventory,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Clause{indent:usize,text:String,start:usize,end:usize}
#[derive(Clone)]struct Function{module:String,name:String,parameters:Vec<(String,String)>,result:String,body:Vec<Clause>,source:(usize,usize)}
fn hash(x:&str)->String{asterion_store::persistence::hash(x.as_bytes())}
fn ident(x:&str)->bool{!x.is_empty()&&x.len()<=80&&x.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&x.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')&&!matches!(x,"if"|"else"|"while"|"for"|"def"|"class"|"return"|"import"|"from"|"raise"|"assert"|"try"|"except"|"with"|"async"|"await"|"let"|"const"|"function"|"new"|"var"|"match"|"True"|"False"|"None")}
fn module_name(x:&str)->bool{x.split('.').all(ident)&&!x.is_empty()}
fn lines(s:&str)->Result<Vec<Clause>,String>{let mut out=vec![];let mut pos=0;for row in s.split_inclusive('\n'){let raw=row.trim_end_matches(['\r','\n']);if raw.contains('\t'){return Err("E_SOURCE: explicit indentation required; tabs unresolved".into());}let indent=raw.len()-raw.trim_start().len();let text=raw.trim().to_owned();if !text.is_empty(){out.push(Clause{indent,text,start:pos+indent,end:pos+raw.len()});}pos+=row.len();}Ok(out)}
fn ty(s:&str)->Option<String>{let s=s.trim().to_ascii_lowercase();if let Some(inner)=s.strip_prefix("list of ").or_else(||s.strip_prefix("array of ")){return Some(format!("list[{}]",ty(inner)?));}if let Some(inner)=s.strip_prefix("map of ").or_else(||s.strip_prefix("record of ")){return Some(format!("dict[str, {}]",ty(inner)?));}
 Some(match s.as_str(){"integer"|"int"=>"int","int32"|"32-bit integer"=>"int32","number"|"float"=>"float","string"|"text"|"str"=>"str","boolean"|"bool"=>"bool","list"|"array"=>"list","record"|"dictionary"|"dict"|"object"=>"dict","any"|"value"=>"object","none"|"null"=>"None",_=>return None}.into())}
fn header(text:&str,module:&str,span:(usize,usize))->Option<Function>{
 let s=text.trim_end_matches(':');let s=s.strip_prefix("Function ").or_else(||s.strip_prefix("function ")).or_else(||s.strip_prefix("Define function ")).or_else(||s.strip_prefix("define function "))?;
 let (name,rest)=s.split_once('(')?;let name=name.trim();if !ident(name){return None;}let (params,after)=rest.split_once(')')?;
 let result=ty(after.trim().strip_prefix("returns ").or_else(||after.trim().strip_prefix("returning ")).or_else(||after.trim().strip_prefix("-> "))?)?;
 let mut parameters=vec![];let mut used=BTreeSet::new();for row in params.split(',').map(str::trim).filter(|s|!s.is_empty()){let(n,t)=row.split_once(':').or_else(||row.split_once(" as "))?;let n=n.trim();if !ident(n)||!used.insert(n){return None;}parameters.push((n.to_owned(),ty(t)?.to_owned()));}
 if parameters.len()>12{return None;}Some(Function{module:module.to_owned(),name:name.to_owned(),parameters,result:result.into(),body:vec![],source:span})
}
fn module_declaration(text:&str)->Option<(&str,Option<&'static str>)>{
 let text=text.trim_end_matches(':');let raw=text.strip_prefix("Module ").or_else(||text.strip_prefix("module ")).or_else(||text.strip_prefix("Create module ")).or_else(||text.strip_prefix("create module "))?;
 if let Some((n,l))=raw.rsplit_once(" in "){if module_name(n){return Some((n,Some(super::source_backends::canonical(l)?)));}}module_name(raw).then_some((raw,None))
}
fn parse(s:&str)->Result<(Vec<Function>,Vec<Value>,Vec<Value>),String>{
 let rows=lines(s)?;let mut module=None;let mut fs=vec![];let mut unknown=vec![];let mut clauses=vec![];let mut at=0;
 while at<rows.len(){let row=&rows[at];let declared=module_declaration(&row.text);
 if let Some((name,language))=declared{module=Some(name.to_owned());clauses.push(json!({"span":[row.start,row.end],"originalText":row.text,"role":"module-declaration","module":name,"explicitSourceLanguage":language}));at+=1;continue;}
 if let Some(mut f)=module.as_deref().and_then(|m|header(&row.text,m,(row.start,row.end))){let base=row.indent;let start=at;at+=1;while at<rows.len()&&rows[at].indent>base{f.body.push(rows[at].clone());at+=1;}if f.body.is_empty(){unknown.push(json!({"span":[row.start,row.end],"text":row.text,"reason":"original function body not described"}));continue;}
 f.source.1=rows[at-1].end;clauses.push(json!({"span":[rows[start].start,rows[at-1].end],"originalText":&s[rows[start].start..rows[at-1].end],"role":"function-and-behavior-declaration","module":f.module,"function":f.name}));fs.push(f);continue;}
 unknown.push(json!({"span":[row.start,row.end],"text":row.text,"reason":"not an admitted source statement or declaration"}));at+=1;}
 if fs.is_empty()||fs.len()>64{return Err("E_SCOPE: original objective does not establish one to sixty-four actual function declarations".into());}
 let mut seen=BTreeSet::new();if fs.iter().any(|f|!seen.insert((f.module.clone(),f.name.clone()))){return Err("E_SCOPE: ambiguous original source function identity".into());}Ok((fs,unknown,clauses))
}
fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
const BUILTINS:&[&str]=&["len","range","min","max","sum","abs","all","any","sorted","enumerate","zip","list","dict","str","int","bool","float","reversed"];
fn expression(raw:&str,memory:u64)->Result<(String,Value),String>{
 let mut source=raw.trim().to_owned();if source.is_empty()||source.len()>4096||source.contains('\n'){return Err("E_SOURCE: bounded original expression required".into());}
 // Only whole leading natural-language forms are replaced; string literals
 // are never globally rewritten.
 for (k,v)in [("length of ","len"),("sum of ","sum"),("minimum of ","min"),("maximum of ","max")]{if let Some(rest)=source.strip_prefix(k){source=format!("{v}({rest})");break;}}
 if source=="true"{source="True".into();}else if source=="false"{source="False".into();}else if source=="null"{source="None".into();}
 let parsed=python_syntax::module(&format!("def control_expression():\n    return {source}\n"),memory)?;
 let expr=parsed["body"][0]["body"][0]["value"].clone();if expr.is_null()||parsed["body"].as_array().is_none_or(|x|x.len()!=1)||parsed["body"][0]["body"].as_array().is_none_or(|x|x.len()!=1){return Err("E_SOURCE: original expression does not parse as one value".into());}
 Ok((source,expr))
}
fn inspect_expr(x:&Value,known:&BTreeSet<String>,calls:&mut BTreeSet<String>)->Result<(),String>{
 match kind(x){
 "Constant"=>{if x["value"].is_object(){return Err("E_UNSUPPORTED: original expression literal kind".into());}},
 "Name"=>{let n=nonempty(x,"id")?;if !known.contains(&n){return Err(format!("E_SCOPE: undefined original lexical value {n}"));}},
 "BinOp"=>{inspect_expr(&x["left"],known,calls)?;inspect_expr(&x["right"],known,calls)?;if !matches!(kind(&x["op"]),"Add"|"Sub"|"Mult"|"Div"|"FloorDiv"|"Mod"|"Pow"|"BitAnd"|"BitOr"|"BitXor"){return Err("E_UNSUPPORTED: source binary operator".into());}},
 "UnaryOp"=>{inspect_expr(&x["operand"],known,calls)?;if !matches!(kind(&x["op"]),"Not"|"UAdd"|"USub"|"Invert"){return Err("E_UNSUPPORTED: source unary operator".into());}},
 "BoolOp"=>for v in x["values"].as_array().ok_or("E_SOURCE: boolean expressions")?{inspect_expr(v,known,calls)?;},
 "Compare"=>{inspect_expr(&x["left"],known,calls)?;for v in x["comparators"].as_array().ok_or("E_SOURCE: comparators")?{inspect_expr(v,known,calls)?;}},
 "IfExp"=>for k in ["test","body","orelse"]{inspect_expr(&x[k],known,calls)?;},
 "List"|"Tuple"|"Set"=>for v in x["elts"].as_array().ok_or("E_SOURCE: collection members")?{inspect_expr(v,known,calls)?;},
 "Dict"=>{for k in ["keys","values"]{for v in x[k].as_array().ok_or("E_SOURCE: record members")?{inspect_expr(v,known,calls)?;}}},
 "Subscript"=>{inspect_expr(&x["value"],known,calls)?;inspect_expr(&x["slice"],known,calls)?;},
 "Slice"=>for k in ["lower","upper","step"]{if !x[k].is_null(){inspect_expr(&x[k],known,calls)?;}},
 "Call"=>{if kind(&x["func"])!="Name"||x["keywords"].as_array().is_some_and(|a|!a.is_empty()){return Err("E_SCOPE: original call must resolve to one owned function or admitted pure language primitive".into());}let n=nonempty(&x["func"],"id")?;if !BUILTINS.contains(&n.as_str()){calls.insert(n);}for arg in x["args"].as_array().ok_or("E_SOURCE: original call arguments")?{inspect_expr(arg,known,calls)?;}},
 "Attribute"=>{return Err("E_SCOPE: dynamic member dispatch not yet established; use original typed record key or named owned function".into());},
 other=>return Err(format!("E_UNSUPPORTED: original source expression syntax {other}"))
 }Ok(())
}
fn expr(raw:&str,known:&BTreeSet<String>,calls:&mut BTreeSet<String>,memory:u64)->Result<String,String>{let(s,x)=expression(raw,memory)?;inspect_expr(&x,known,calls)?;Ok(s)}
fn emit_block(rows:&[Clause],at:&mut usize,level:usize,base:usize,known:&mut BTreeSet<String>,calls:&mut BTreeSet<String>,out:&mut String,memory:u64,loop_depth:usize)->Result<(),String>{
 if level>24{return Err("E_RESOURCE: source control nesting".into());}let mut terminal=false;
 while *at<rows.len(){let row=&rows[*at];if row.indent<base{break;}if row.indent>base{return Err("E_SOURCE: original control indentation has no parent".into());}if terminal{return Err("E_SOURCE: original statements after unconditional terminal".into());}
 let pad="    ".repeat(level);let t=row.text.trim_end_matches(':');let emit=if let Some(raw)=t.strip_prefix("return ").or_else(||t.strip_prefix("Return ")){terminal=true;format!("return {}",expr(raw,known,calls,memory)?)}
 else if let Some(raw)=t.strip_prefix("let ").or_else(||t.strip_prefix("Let ")).or_else(||t.strip_prefix("set ")).or_else(||t.strip_prefix("Set ")){
 let (n,v)=raw.split_once(" be ").or_else(||raw.split_once(" to ")).or_else(||raw.split_once(" = ")).ok_or("E_SOURCE: assignment requires original named value and expression")?;let n=n.trim();let (name,annotation)=if let Some((name,t))=n.split_once(':'){(name.trim(),Some(ty(t).ok_or("E_SCOPE: original typed local annotation unresolved")?))}else{(n,None)};if !ident(name){return Err("E_SCOPE: assignment target must be an ordinary local variable".into());}let v=expr(v,known,calls,memory)?;known.insert(name.into());if let Some(t)=annotation{format!("{name}: {t} = {v}")}else{format!("{name} = {v}")}}
 else if let Some(raw)=t.strip_prefix("append ").or_else(||t.strip_prefix("Append ")){let (value,target)=raw.rsplit_once(" to ").ok_or("E_SOURCE: append requires collection target")?;if !known.contains(target){return Err("E_SCOPE: collection assignment target undefined".into());}format!("{target}.append({})",expr(value,known,calls,memory)?)}
 else if let Some(raw)=t.strip_prefix("put ").or_else(||t.strip_prefix("Put ")){let(value,target)=raw.rsplit_once(" into ").ok_or("E_SOURCE: record assignment requires original target")?;let(name,key)=target.split_once('[').ok_or("E_SCOPE: record assignment exact key")?;let key=key.strip_suffix(']').ok_or("E_SCOPE: record assignment exact closing bracket")?;if !known.contains(name){return Err("E_SCOPE: record assignment target undefined".into());}format!("{name}[{}] = {}",expr(key,known,calls,memory)?,expr(value,known,calls,memory)?)}
 else if let Some(raw)=t.strip_prefix("assert ").or_else(||t.strip_prefix("Assert ")){format!("assert {}",expr(raw,known,calls,memory)?)}
 else if let Some(raw)=t.strip_prefix("raise error ").or_else(||t.strip_prefix("Raise error ")){terminal=true;format!("raise ValueError({})",expr(raw,known,calls,memory)?)}
 else if matches!(t,"break"|"continue"){if loop_depth==0{return Err("E_SCOPE: original break/continue outside loop".into());}terminal=true;t.to_owned()}
 else{
 let (head,kind,var_name)=if let Some(x)=t.strip_prefix("if ").or_else(||t.strip_prefix("If ")){(format!("if {}:",expr(x.trim_end_matches(" then"),known,calls,memory)?),"if",None)}
 else if let Some(x)=t.strip_prefix("while ").or_else(||t.strip_prefix("While ")){(format!("while {}:",expr(x,known,calls,memory)?),"loop",None)}
 else if let Some(x)=t.strip_prefix("for each ").or_else(||t.strip_prefix("For each ")){let(n,v)=x.split_once(" in ").ok_or("E_SOURCE: original loop binding and collection")?;if !ident(n){return Err("E_SCOPE: original loop variable".into());} (format!("for {n} in {}:",expr(v,known,calls,memory)?),"loop",Some(n.to_owned()))}
 else if matches!(t,"else"|"otherwise"|"Else"|"Otherwise"){break;}
 else{return Err(format!("E_UNSUPPORTED: original source statement at byte {}: {}",row.start,row.text));};
 out.push_str(&format!("{pad}{head}\n"));*at+=1;let child=rows.get(*at).filter(|v|v.indent>base).ok_or("E_SOURCE: original control block body absent")?.indent;let mut local=known.clone();if let Some(n)=var_name{local.insert(n);}
 emit_block(rows,at,level+1,child,&mut local,calls,out,memory,loop_depth+usize::from(kind=="loop"))?;
 if kind=="if"&&rows.get(*at).is_some_and(|x|x.indent==base&&matches!(x.text.trim_end_matches(':'),"else"|"otherwise"|"Else"|"Otherwise")){out.push_str(&format!("{pad}else:\n"));*at+=1;let child=rows.get(*at).filter(|x|x.indent>base).ok_or("E_SOURCE: original alternate block absent")?.indent;let mut alternate=known.clone();emit_block(rows,at,level+1,child,&mut alternate,calls,out,memory,loop_depth)?;known.extend(local.intersection(&alternate).cloned());}
 continue;
 };
 out.push_str(&format!("{pad}{emit}\n"));*at+=1;
 }Ok(())
}
struct Emitted{body:String,calls:BTreeSet<String>,params:Vec<String>}
fn emit(f:&Function,memory:u64)->Result<Emitted,String>{let mut known=f.parameters.iter().map(|(n,_)|n.clone()).collect::<BTreeSet<_>>();let mut calls=BTreeSet::new();let params=f.parameters.iter().map(|(n,t)|format!("{n}: {t}")).collect::<Vec<_>>().join(", ");let mut body=format!("def {}({params}) -> {}:\n",f.name,f.result);let mut at=0;emit_block(&f.body,&mut at,1,f.body[0].indent,&mut known,&mut calls,&mut body,memory,0)?;
 if at!=f.body.len(){return Err("E_SCOPE: original unmatched alternate or indentation".into());}python_syntax::module(&body,memory)?;Ok(Emitted{body,calls,params:f.parameters.iter().map(|(n,_)|n.clone()).collect()})}
fn path(m:&str)->String{format!("{}.py",m.replace('.',"/"))}
fn source_span(src:&str,node:&Value)->Option<(usize,usize)>{let lines=python_syntax::line_starts(src);let a=usize::try_from(node["lineno"].as_u64()?).ok()?.checked_sub(1)?;let z=usize::try_from(node["end_lineno"].as_u64()?).ok()?.checked_sub(1)?;let start=*lines.get(a)?+node["col_offset"].as_u64()? as usize;let end=*lines.get(z)?+node["end_col_offset"].as_u64()? as usize;src.get(start..end)?;Some((start,end))}
fn source_rows(snapshot:&Value)->Result<BTreeMap<String,Value>,String>{let mut out=BTreeMap::new();for row in snapshot["files"].as_array().into_iter().flatten(){let p=nonempty(row,"path")?;if p.starts_with('/')||p.contains('\\')||p.split('/').any(|x|x==".."||x=="."||x.is_empty())||out.insert(p,row.clone()).is_some(){return Err("E_SCOPE: original source inventory path".into());}}Ok(out)}
fn foreign_intent(fs:&[Function],memory:u64)->Result<(Value,Vec<Value>),String>{
 let mut files=BTreeMap::<String,String>::new();let mut inventory=vec![];
 for f in fs{let e=emit(f,memory)?;files.entry(f.module.clone()).or_default().push_str(&format!("{}\n",e.body));inventory.push(json!({"module":f.module,"symbol":f.name,"path":path(&f.module),"originalRequirementSpan":[f.source.0,f.source.1],"declaredParameters":f.parameters.iter().map(|(n,t)|json!({"name":n,"type":t})).collect::<Vec<_>>(),"declaredResult":f.result,"derivedOwnedCalls":e.calls}));}
 let rows=files.into_iter().map(|(module,source)|json!({"path":path(&module),"module":module,"sha256":hash(&source),"source":source})).collect::<Vec<_>>();Ok((json!({"repositoryId":"control/typed-original-source-intent","revision":"source-intent-only","files":rows}),inventory))
}
fn compose(fs:&[Function],snapshot:&Value,memory:u64)->Result<(Value,Vec<Value>,Vec<Value>),String>{
 let original=source_rows(snapshot)?;let mut generated=BTreeMap::<String,Value>::new();let mut emitted=BTreeMap::new();let mut owners=BTreeMap::<String,Vec<String>>::new();let mut original_modules=BTreeMap::<String,String>::new();
 for (p,row)in &original{if !p.ends_with(".py")&&!p.ends_with(".pyw"){continue;}if let Some(module)=row["module"].as_str().map(str::to_owned).or_else(||repository::implicit_python_module(p)){if original_modules.insert(module.clone(),p.clone()).is_some(){return Err("E_SCOPE: ambiguous original Python module mapping".into());}
 let source=row["source"].as_str().ok_or("E_SCOPE: original source bytes")?;let ast=python_syntax::module(source,memory)?;for node in ast["body"].as_array().into_iter().flatten(){if kind(node)=="FunctionDef"{owners.entry(nonempty(node,"name")?).or_default().push(module.clone());}}}}
 for f in fs{let e=emit(f,memory)?;let rows=owners.entry(f.name.clone()).or_default();if !rows.contains(&f.module){rows.push(f.module.clone());}emitted.insert((f.module.clone(),f.name.clone()),e);}
 let mut imports=BTreeMap::<String,BTreeSet<(String,String)>>::new();let mut graph=BTreeMap::<String,BTreeSet<String>>::new();
 for ((module,name),e)in &emitted{for call in &e.calls{let choices=owners.get(call).ok_or_else(||format!("E_DEPENDENCY: original source call {call} has no owned declaration"))?;
 let owner=if choices.contains(module){module}else if choices.len()==1{&choices[0]}else{return Err(format!("E_DEPENDENCY: original source call {call} is ambiguous"));};
 if owner!=module{imports.entry(module.clone()).or_default().insert((owner.clone(),call.clone()));graph.entry(module.clone()).or_default().insert(owner.clone());}
 let _=name;}}
 // Refuse new circular module imports; source-defined function recursion
 // within a module remains ordinary language behavior.
 fn cycle(n:&str,g:&BTreeMap<String,BTreeSet<String>>,active:&mut BTreeSet<String>,done:&mut BTreeSet<String>)->bool{if done.contains(n){return false;}if !active.insert(n.into()){return true;}if g.get(n).into_iter().flatten().any(|x|cycle(x,g,active,done)){return true;}active.remove(n);done.insert(n.into());false}
 if graph.keys().any(|n|cycle(n,&graph,&mut BTreeSet::new(),&mut BTreeSet::new())){return Err("E_DEPENDENCY: newly inferred cyclic module import; deferred interface design required".into());}
 let mut changes=vec![];let mut inventory=vec![];
 for module in fs.iter().map(|f|f.module.clone()).collect::<BTreeSet<_>>(){let p=original_modules.get(&module).cloned().unwrap_or_else(||path(&module));let old=original.get(&p).and_then(|r|r["source"].as_str()).unwrap_or("");let ast=if old.is_empty(){json!({"body":[]})}else{python_syntax::module(old,memory)?};
 let mut revised=old.to_owned();let mut replacements=vec![];let mut additions=vec![];
 for f in fs.iter().filter(|f|f.module==module){let e=&emitted[&(module.clone(),f.name.clone())];let old_nodes=ast["body"].as_array().into_iter().flatten().filter(|n|kind(n)=="FunctionDef"&&n["name"]==f.name).collect::<Vec<_>>();
 if old_nodes.len()>1{return Err("E_SCOPE: ambiguous existing function definition".into());}
 if let Some(node)=old_nodes.first(){let names=node["args"]["args"].as_array().ok_or("E_SOURCE: existing function ordinary argument list required")?.iter().map(|n|nonempty(n,"arg")).collect::<Result<Vec<_>,_>>()?;
 if node["args"]["args"].as_array().into_iter().flatten().zip(&f.parameters).any(|(arg,(_,t))|!arg["annotation"].is_null()&&(kind(&arg["annotation"])!="Name"||arg["annotation"]["id"]!=*t))||!node["returns"].is_null()&&(kind(&node["returns"])!="Name"||node["returns"]["id"]!=f.result){return Err("E_SCOPE: original declared annotations differ from new source objective; explicit ABI migration required".into());}
 if names!=e.params||node["decorator_list"].as_array().is_some_and(|x|!x.is_empty())||node["args"]["defaults"].as_array().is_some_and(|x|!x.is_empty())||!node["args"]["vararg"].is_null()||!node["args"]["kwarg"].is_null()||node["args"]["kwonlyargs"].as_array().is_some_and(|x|!x.is_empty()){return Err("E_SCOPE: original declaration ABI differs; source interface migration unresolved".into());}
 // Preserve the actual entire existing function header and its annotations.
 let body=node["body"].as_array().filter(|r|!r.is_empty()).ok_or("E_SOURCE: original function body")?;let (a,_)=source_span(old,&body[0]).ok_or("E_SOURCE: original exact body span")?;let (_,z)=source_span(old,body.last().unwrap()).ok_or("E_SOURCE: original exact body end")?;
 let body_start=old[..a].rfind('\n').map_or(0,|x|x+1);
 if old[body_start..a].chars().any(|c|c!=' ')||body[0]["lineno"]==node["lineno"]{return Err("E_SCOPE: original inline function body needs explicit source reconstruction".into());}
 let new_body=e.body.split_once('\n').unwrap().1.trim_end_matches('\n');replacements.push((body_start,z,new_body.to_owned()));}
 else{additions.push(e.body.clone());}
 inventory.push(json!({"module":module,"symbol":f.name,"path":p,"originalRequirementSpan":[f.source.0,f.source.1],"declaredParameters":f.parameters.iter().map(|(n,t)|json!({"name":n,"type":t})).collect::<Vec<_>>(),"declaredResult":f.result,"existingDeclaration":!old_nodes.is_empty(),"derivedOwnedCalls":e.calls}));}
 replacements.sort_by_key(|r|std::cmp::Reverse(r.0));let mut previous=old.len();for(a,z,body)in replacements{if z>previous||a>=z{return Err("E_INTEGRITY: overlapping original source body transactions".into());}revised.replace_range(a..z,&body);previous=a;}
 if !revised.is_empty(){revised.push_str("\n\n");}for(owner,name)in imports.get(&module).into_iter().flatten(){let line=format!("from {owner} import {name}");if !revised.lines().any(|s|s.trim()==line){revised.push_str(&line);revised.push('\n');}}
 for addition in additions{revised.push_str("\n");revised.push_str(&addition);}python_syntax::module(&revised,memory)?;
 let next=json!({"path":p,"module":module,"source":revised,"sha256":hash(&revised)});generated.insert(p.clone(),next);changes.push(json!({"path":p,"beforeSource":original.get(&p).map(|r|r["source"].clone()),"beforeSha256":original.get(&p).and_then(|r|r["source"].as_str()).map(hash),"afterSource":revised,"afterSha256":hash(&revised)}));}
 let mut merged=original.clone();merged.extend(generated);let snapshot=json!({"repositoryId":snapshot["repositoryId"].as_str().unwrap_or("control/invented-ordinary-source"),"revision":"isolated-native-source-candidate","files":merged.into_values().collect::<Vec<_>>()});Ok((snapshot,changes,inventory))
}
pub(super) fn admitted_original_declarations(objective:&str)->bool{parse(objective).is_ok()}
fn actual_import(snapshot:&Value,entry:&Value,memory:u64,c:&AtomicBool)->Result<Value,String>{if entry["language"]=="rust"{super::rust_linker::import(snapshot,&nonempty(entry,"path")?,&nonempty(entry,"symbol")?,memory,c)}else{repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),c)}}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;let mut budget=Budget::new(q)?;budget.memory(q)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let (fs,unresolved,clauses)=match parse(&objective){Ok(v)=>v,Err(original_error)=>{
   use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let contract=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
   if let Some(project)=super::multi_resource_source_architecture::run(q,&objective,&contract,&mut budget,c)?{return Ok(project);}
   if let Some(project)=super::plain_goal_state_architecture::run(q,&objective,&contract,&mut budget,c)?{return Ok(project);}
   if let Some(project)=super::plain_goal_lifecycle_source::run(q,&objective,&contract,&mut budget,c)?{return Ok(project);}return Err(original_error);
 }};let prose=objective.to_ascii_lowercase();
 let mut assignment=BTreeMap::<String,String>::new();for row in &clauses{if let Some(language)=row["explicitSourceLanguage"].as_str(){let m=nonempty(row,"module")?;if assignment.insert(m,language.into()).is_some(){return Err("E_SCOPE: repeated original source language ownership".into());}}}
 let mixed=assignment.values().collect::<BTreeSet<_>>().len()>1;
 if mixed&&(q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty())||q["targetLanguage"].as_str().is_some()){return Err("E_SCOPE: original mixed language partition must not overwrite existing source or a separately selected single-language target".into());}
 let explicit=["typescript","javascript","kotlin","java","rust","c++","golang","python"].iter().filter(|name|prose.lines().take(3).filter(|line|module_declaration(line).is_none()).any(|line|["in ","using "].iter().any(|prefix|line.match_indices(&format!("{prefix}{name}")).any(|(i,m)|line[i+m.len()..].chars().next().is_none_or(|c|!c.is_alphanumeric()&&c!='_'))))).filter_map(|x|super::source_backends::canonical(x)).collect::<BTreeSet<_>>();
 if !assignment.is_empty()&&q["targetLanguage"].as_str().is_some_and(|l|super::source_backends::canonical(l)!=assignment.values().next().map(String::as_str)){return Err("E_SCOPE: original module language and selected backend conflict".into());}
 let target=if mixed{"mixed"}else if assignment.len()>0{assignment.values().next().unwrap().as_str()}else if let Some(language)=q["targetLanguage"].as_str(){super::source_backends::canonical(language).ok_or("E_UNSUPPORTED: original requested ordinary source target language")?}else if explicit.len()==1{*explicit.iter().next().unwrap()}else{"python"};
 if !explicit.is_empty()&&(mixed||explicit.len()!=1||!explicit.contains(target)){return Err("E_SCOPE: original language objective conflicts with selected source backend".into());}
 let original=&q["snapshot"];let original_manifest=if original["files"].as_array().is_some_and(|x|!x.is_empty()){source_port_inventory::manifest(original)?}else{BTreeMap::new()};
 if target=="python"&&fs.iter().any(|f|f.result.contains("int32")||f.parameters.iter().any(|(_,t)|t.contains("int32"))){return Err("E_SCOPE: explicit signed 32-bit original source type has no direct Python runtime annotation contract".into());}
 let foreign_existing=target!="python"&&!original_manifest.is_empty();
 if foreign_existing&&target=="javascript"{return Err("E_UNSUPPORTED: existing JavaScript source frontend ownership is not independently admitted".into());}
 let (intent_snapshot,generated,mut inventory)=if foreign_existing||mixed{let (snapshot,inventory)=foreign_intent(&fs,memory/4)?;(snapshot,vec![],inventory)}else{compose(&fs,original,memory/4)?};
 let mut revision_plan=None;
 let (snapshot,changes,entries)=if foreign_existing{let plan=super::foreign_source_project_revision::plan(original,&inventory,target,&q["grant"],&mut budget,c)?;
 let bodies=super::ordinary_language_ir::emit_existing(&intent_snapshot,&plan,target,memory)?;
 let result=super::foreign_source_project_revision::materialize(original,&plan,bodies,target,c)?;revision_plan=Some(plan);result}
 else if mixed{super::ordinary_language_ir::lower_mixed(&intent_snapshot,&assignment,memory)?}
 else if target=="python"{let entries=inventory.iter().map(|r|Ok(((nonempty(r,"module")?,nonempty(r,"symbol")?),json!({"language":"python","module":r["module"],"symbol":r["symbol"],"path":r["path"]})))).collect::<Result<BTreeMap<_,_>,String>>()?;(intent_snapshot,generated,entries)}else{super::ordinary_language_ir::lower(&intent_snapshot,target,memory)?};
 for row in &mut inventory{let key=(nonempty(row,"module")?,nonempty(row,"symbol")?);if let Some(e)=entries.get(&key){row["path"]=e["path"].clone();row["actualTargetSourceDeclaration"]=e.clone();}}
 let manifest=source_port_inventory::manifest(&snapshot)?;let pin=digest("control.natural-source-project.frozen",&json!({"originalObjectiveSha256":hash(&objective),"candidateManifest":manifest,"sourceChanges":changes}))?;
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let obligations=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 let mut result=json!({"schema":"asterion.control.natural-source-project/1","sourceRoot":root,"originalObjective":objective,"originalObligationContract":obligations,"originalSourceClauses":clauses,"unresolvedOriginalProse":unresolved,"generatedDeclarationInventory":inventory,"originalSourceManifest":original_manifest,"candidateSourceManifest":manifest,"frozenCandidateDigest":pin,"actualSourceTransaction":changes,"candidateSnapshot":snapshot,"directOrdinarySourceGenerated":true,"targetLanguage":target,"explicitOriginalModuleLanguageOwnership":assignment,"crossLanguageDirectSourceBoundary":mixed,"sharedTypedSourceIntentIR":target!="python","targetNumericAndErrorSemanticsRequireIndependentHostQualification":target!="python","domainGeneratorUsed":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 let relink=if let Some(plan)=&revision_plan{result["isolatedSourceTransaction"]=json!({"originalSourceManifest":original_manifest,"candidateSourceManifest":manifest,"sourceEdits":changes,"originalRepositoryWritten":false,"requiresWholeOriginalRepositoryAbsenceVerification":!plan.new_modules.is_empty()});result["newOwnedSourceModules"]=json!(plan.new_modules.values().map(|m|json!({"path":m.path,"sourceOwner":m.owner,"attachmentPath":m.parent,"originalPackage":m.package,"originalReviewedInventoryAbsenceEstablished":true,"wholeOriginalRepositoryPathAbsenceRequiresApprovedWorker":true})).collect::<Vec<_>>());result["originalSourceOwnershipComprehension"]=json!({"originalTypedPortCount":plan.original_ports.len(),"originalAffectedPortCount":plan.affected.len(),"unqualifiedOriginalDeclarations":plan.unsupported,"exactOwnerBindings":plan.targets.iter().map(|(k,t)|json!({"originalRequirementModule":k.0,"originalRequirementCallable":k.1,"actualSourcePath":t.path,"actualLanguageOwner":t.owner,"existingOriginalDeclaration":t.original.is_some()})).collect::<Vec<_>>()});let r=super::foreign_source_project_revision::verify_relinked(&snapshot,plan,&q["grant"],&mut budget,c)?;result["actualAffectedSourceClosureVerification"]=r.clone();Some(r)}else{None};
 let probes=fs.iter().map(|f|{let input=f.parameters.iter().map(|(n,t)|(n.clone(),match t.as_str(){"int"=>json!(0),"float"=>json!(0.0),"str"=>json!(""),"bool"=>json!(false),"list"=>json!([]),"dict"=>json!({}),_=>Value::Null})).collect::<BTreeMap<_,_>>();json!({"module":f.module,"symbol":f.name,"typeBoundaryInput":input,"declaredReturnType":f.result,"expectedBehaviorUnknownWithoutOriginalIndependentRequirement":true})}).collect::<Vec<_>>();result["nativeDerivedIndependentAssessmentRequests"]=json!(probes);
 let doc=&q["independentEvaluationDocument"];if doc.is_null(){result["state"]=json!("native-direct-source-project-awaiting-independent-original-assessment");result["receipt"]=budget.receipt();return Ok(result);}let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==root||sha==hash(&objective){return Err("E_PROVENANCE: separately authored original source-project acceptance required".into());}
 let d:Value=serde_json::from_str(&text).map_err(|_|"E_EVIDENCE: original independently authored source-project cases")?;if d["schema"]!="asterion.control.independent-source-project-acceptance/1"||d["originalObjective"]!=objective{return Err("E_EVIDENCE: original independent source-project objective changed".into());}
 let mut evaluations=vec![];let mut all=true;let mut observed_original_preservations=0;let mut observed_original_changes=0;let mut baseline=BTreeMap::<(String,String),Value>::new();let mut observed=BTreeSet::new();let mut covered=BTreeSet::new();let mut covered_entries=BTreeSet::new();let mut linked=BTreeMap::new();
 for row in d["cases"].as_array().filter(|x|(2..=128).contains(&x.len())).ok_or("E_EVIDENCE: original independent source-project cases required")?{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: natural source project verification".into());}let module=nonempty(row,"module")?;let symbol=nonempty(row,"symbol")?;let key=(module.clone(),symbol.clone());if !observed.insert(json!([module,symbol,row["input"]]).to_string()){return Err("E_PROVENANCE: duplicate independent source-project case".into());}
 if mixed{all=false;evaluations.push(json!({"entry":key,"state":"actual-cross-language-source-execution-requires-joint-toolchain","actualCandidateSourceReimported":false}));continue;}
 if target=="javascript"{all=false;evaluations.push(json!({"entry":key,"state":"actual-javascript-source-frontend-not-admitted","actualCandidateSourceReimported":false}));continue;}
 let entry=if let Some(e)=entries.get(&key){e.clone()}else if target=="python"{json!({"language":"python","module":module,"symbol":symbol})}else if let Some(plan)=&revision_plan{if let Some(e)=super::foreign_source_project_revision::resolve_case_entry(plan,&entries,&module,&symbol)?{e}else{all=false;evaluations.push(json!({"entry":key,"state":"original-independent-case-target-declaration-ownership-unresolved"}));continue;}}else{all=false;evaluations.push(json!({"entry":key,"state":"original-independent-case-target-declaration-not-generated"}));continue;};
 if !linked.contains_key(&key){let actual=match actual_import(&snapshot,&entry,memory/4,c){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{all=false;evaluations.push(json!({"entry":key,"state":"candidate-source-reimport-unresolved","actualImporterError":e}));continue;}};
 if actual["state"]!="linked"{all=false;evaluations.push(json!({"entry":key,"state":"candidate-source-reimport-unresolved","actualImporter":actual}));continue;}linked.insert(key.clone(),actual);}
 let p=&linked[&key];let result=budget.run(&p["program"],&row["input"],c);let (matched,actual)=match result{Ok(v)=>(v["output"]==row["expected"],v["output"].clone()),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>(false,json!({"nativeFailure":e})),Err(e)=>return Err(e)};
 all&=matched;if matched{covered.insert(key.clone());covered_entries.insert(entry.to_string());}
 let mut original_actual=Value::Null;if original["files"].as_array().is_some_and(|x|!x.is_empty()){
 if !baseline.contains_key(&key){match actual_import(original,&entry,memory/4,c){Ok(v)if v["state"]=="linked"=>{baseline.insert(key.clone(),v["program"].clone());},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>{}}}
 if let Some(prior)=baseline.get(&key){match budget.run(prior,&row["input"],c){Ok(v)=>{original_actual=v["output"].clone();if matched{if original_actual==actual{observed_original_preservations+=1;}else{observed_original_changes+=1;}}},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>{}}}}
 evaluations.push(json!({"entry":key,"actualOriginalBefore":original_actual,"expected":row["expected"],"actual":actual,"matched":matched,"sourceSha256":sha,"actualCandidateSourceReimported":true,"originalSourceClosure":p["sourceClosure"]}));}
 let unqualified=fs.iter().filter(|f|!covered.contains(&(f.module.clone(),f.name.clone()))&&!entries.get(&(f.module.clone(),f.name.clone())).is_some_and(|e|covered_entries.contains(&e.to_string()))).map(|f|json!({"module":f.module,"symbol":f.name})).collect::<Vec<_>>();
 let mut unassessed_affected=BTreeSet::new();let mut new_checked=false;let mut unsupported_affected=false;if let Some(plan)=&revision_plan{for key in &plan.affected{let p=&plan.original_ports[key];if !covered_entries.contains(&p.declaration.entry.to_string()){unassessed_affected.insert(p.declaration.entry.to_string());}}
 new_checked=plan.targets.iter().any(|(k,t)|t.original.is_none()&&entries.get(k).is_some_and(|e|covered_entries.contains(&e.to_string())));
 unsupported_affected=plan.unsupported.iter().any(|u|plan.targets.values().any(|t|u["entry"]["path"]==t.path));}
 result["unassessedAffectedOriginalSourceDeclarations"]=json!(unassessed_affected.iter().filter_map(|s|serde_json::from_str::<Value>(s).ok()).collect::<Vec<_>>());result["unqualifiedDeclarationsInEditedOriginalSourceOwners"]=json!(unsupported_affected);
 result["independentActualCandidateSourceEvaluation"]=json!(evaluations);result["unqualifiedDeclaredFunctions"]=json!(unqualified);result["actualCandidateSourceNativeReimportCount"]=json!(linked.len());result["independentActualOriginalPreservationObservations"]=json!(observed_original_preservations);result["independentActualOriginalChangeObservations"]=json!(observed_original_changes);result["receipt"]=budget.receipt();
 result["state"]=json!(if all&&unqualified.is_empty()&&unassessed_affected.is_empty()&&!unsupported_affected&&relink.as_ref().is_none_or(|x|x["allAffectedOriginalSourceInterfacesRelinked"]==true)&&(!original["files"].as_array().is_some_and(|x|!x.is_empty())||(observed_original_changes>0||new_checked)&&observed_original_preservations>0){"native-direct-source-project-independently-reimport-qualified"}else{"native-direct-source-project-candidate-unresolved"});Ok(result)
}
