//! Infer a reviewable initial typed system contract from ordinary coordinated
//! lifecycle objectives. Domain names and relationships come from original
//! source spans. Engineering defaults are recorded as *proposals*, not
//! fabricated original requirements or asserted user preferences.
use super::{digest,system_contract::{Spec,Entity,Field,Relation,Operation},system_workflows::{Binding,Effect,Workflow}};
use serde_json::{json,Value};use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn singular(w:&str)->String{if let Some(s)=w.strip_suffix("ies"){format!("{s}y")}else if !w.ends_with("ss"){w.strip_suffix('s').unwrap_or(w).to_owned()}else{w.to_owned()}}
fn name(tokens:&[String])->Option<String>{
 let tokens=tokens.iter().filter(|w|!matches!(w.as_str(),"the"|"a"|"an"|"all"|"their")).collect::<Vec<_>>();
 if tokens.is_empty()||tokens.len()>3||tokens.iter().any(|w|!w.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')){return None;}
 let mut names=tokens.iter().map(|w|w.to_string()).collect::<Vec<_>>();let last=names.pop()?;names.push(singular(&last));
 let s=names.join("_");s.chars().next().filter(|v|v.is_ascii_alphabetic()).map(|_|s)
}
fn source_row(original:&str,root:&str,a:usize,b:usize)->Result<Value,String>{
 let text=original.get(a..b).ok_or("E_PRODUCT: original inferred requirement span")?;
 Ok(json!({"id":digest("control.system.original-inferred-requirement",&json!({"root":root,"start":a,"end":b,"text":text}))?,"sourceRoot":root,"sourceSpan":[a,b],"text":text}))
}
fn tokens(original:&str,a:usize,b:usize)->Vec<(String,usize,usize)>{
 let Some(text)=original.get(a..b)else{return vec![];};let mut start=None;let mut result=vec![];
 for(i,c)in text.char_indices(){if c.is_alphanumeric()||c=='_'{if start.is_none(){start=Some(i);}}
  else if let Some(s)=start.take(){result.push((text[s..i].to_lowercase(),a+s,a+i));}}
 if let Some(s)=start{result.push((text[s..].to_lowercase(),a+s,b));}result
}
fn action(w:&str)->bool{matches!(w,"create"|"add"|"register"|"update"|"edit"|"modify"|"rename"|"delete"|"remove"|"list"|"show"|"find"|"retrieve"|"lookup"|"count"|"mark"|"preserve"|"persist"|"save"|"store")}
fn span_rows(text:&str)->Vec<(usize,usize)>{
 let mut rows=vec![];let mut start=0;
 for(i,c)in text.char_indices(){if matches!(c,','|';'|'.'|'\n'){
  if text.get(start..i).is_some_and(|s|!s.trim().is_empty()){rows.push((start,i));}start=i+c.len_utf8();
 }}if text.get(start..).is_some_and(|s|!s.trim().is_empty()){rows.push((start,text.len()));}rows
}
fn add_entity(spec:&mut Spec,name:&str,source:&str){
 if spec.entities.contains_key(name){return;}
 let field=Field{name:"id".into(),kind:"string".into(),unique:true,source:source.into(),initial:None};
 spec.entities.insert(name.into(),Entity{name:name.into(),fields:BTreeMap::from([("id".into(),field)]),key:"id".into(),source:source.into()});
 spec.assumptions.push(json!({"entity":name,"sourceRequirement":source,"proposal":"internal unique string record identity","basis":"typed state ownership and cross-component references require a stable key","originalRequirement":false}));
}
fn add_field(spec:&mut Spec,entity:&str,name:&str,kind:&str,initial:Option<Value>,source:&str)->Result<(),String>{
 let owner=spec.entities.get_mut(entity).ok_or("E_PRODUCT: inferred field owner")?;
 if let Some(old)=owner.fields.get(name){if old.kind!=kind||old.initial!=initial{return Err("E_PRODUCT: conflicting inferred field type or initialization".into());}return Ok(());}
 owner.fields.insert(name.into(),Field{name:name.into(),kind:kind.into(),unique:false,source:source.into(),initial:initial.clone()});
 spec.assumptions.push(json!({"entity":entity,"field":name,"type":kind,"initial":initial,"sourceRequirement":source,"proposal":"typed field derived from the requested state behavior","originalRequirement":false}));Ok(())
}
fn add_op(spec:&mut Spec,entity:&str,kind:&str,field:Option<String>,source:&str){
 if spec.operations.iter().any(|v|v.kind==kind&&v.entity==entity&&v.field==field){return;}
 spec.operations.push(Operation{kind:kind.into(),entity:entity.into(),field,source:source.into(),aggregate:None});
}
fn relation(spec:&mut Spec,child:&str,parent:&str,source:&str)->Result<String,String>{
 add_entity(spec,child,source);add_entity(spec,parent,source);
 if child==parent{return Err("E_PRODUCT: ambiguous self relationship requires original initialization semantics".into());}
 let field=format!("{parent}_id");add_field(spec,child,&field,"string",None,source)?;
 if !spec.relations.iter().any(|r|r.entity==child&&r.field==field&&r.target==parent){spec.relations.push(Relation{entity:child.into(),field:field.clone(),target:parent.into(),target_key:"id".into(),source:source.into()});
 spec.assumptions.push(json!({"entity":child,"field":field,"target":parent,"sourceRequirement":source,"proposal":"explicit parent reference with referential integrity","originalRequirement":false}));}
 Ok(field)
}
fn mutation(spec:&mut Spec,entity:&str,field:&str,kind:&str,initial:Option<Value>,constant:Option<Value>,source:&str)->Result<(),String>{
 add_entity(spec,entity,source);add_field(spec,entity,field,kind,initial,source)?;
 let id=fixed_field("id","string",source);let mut inputs=BTreeMap::from([("id".into(),id)]);
 let operand=if constant.is_some(){String::new()}else{inputs.insert("value".into(),fixed_field("value",kind,source));"value".into()};
 let name=if constant.is_some(){format!("mark_{entity}_{field}")}else{format!("set_{entity}_{field}")};
 let binding=Binding{parameter:"id".into(),entity:entity.into(),key:"id".into(),source:source.into()};
 let effect=Effect{kind:"set".into(),reference:"id".into(),field:field.into(),operand,constant,source:source.into()};
 let workflow=Workflow{name:name.clone(),inputs,bindings:BTreeMap::from([("id".into(),binding)]),guards:vec![],effects:vec![effect],source:source.into()};
 if spec.workflows.insert(name,workflow).is_some(){return Err("E_PRODUCT: conflicting inferred workflow".into());}Ok(())
}
fn fixed_field(name:&str,kind:&str,source:&str)->Field{Field{name:name.into(),kind:kind.into(),unique:false,source:source.into(),initial:None}}
pub(super) fn infer(text:&str,root:&str,c:&AtomicBool)->Result<Option<Spec>,String>{
 let mut spans=span_rows(text);if spans.is_empty(){return Ok(None);}
 let first=tokens(text,spans[0].0,spans[0].1);
 if !first.first().is_some_and(|v|matches!(v.0.as_str(),"build"|"design"|"make"|"create"|"develop")){return Ok(None);}
 let marker=first.iter().position(|v|matches!(v.0.as_str(),"where"|"that"|"which"));
 let target_end=marker.map_or(spans[0].1,|i|first[i].1);let target_start=first[0].1;
 let product_tokens=tokens(text,target_start,target_end);
 if !product_tokens.iter().any(|w|matches!(w.0.as_str(),"app"|"application"|"software"|"system"|"manager"|"tracker"|"registry"|"workspace"|"portal"|"program")){return Ok(None);}
 let target=source_row(text,root,target_start,target_end)?;
 if let Some(i)=marker{
  let Some(next)=first.iter().skip(i+1).find(|v|action(&v.0))else{return Ok(None);};spans[0].0=next.1;
 }else{spans.remove(0);}
 let mut pieces=vec![];
 for (a,b)in spans{let words=tokens(text,a,b);if words.is_empty(){continue;}
  let mut start=0;while words.get(start).is_some_and(|w|matches!(w.0.as_str(),"and"|"then"|"also"|"can"|"should"|"must")){start+=1;}
  if start==words.len(){continue;}
  let mut last=start;
  for i in start+1..words.len(){if words[i].0=="and"&&words.get(i+1).is_some_and(|w|action(&w.0)){
   pieces.push((words[last].1,words[i-1].2));last=i+1;
  }}pieces.push((words[last].1,words.last().unwrap().2));
 }
 let mut spec=Spec{entities:BTreeMap::new(),relations:vec![],operations:vec![],workflows:BTreeMap::new(),persistent:false,persistence_source:None,
  original_root:root.into(),original_sha:hash(text),requirements:vec![json!({"source":target,"role":"product-target"})],unresolved:vec![],assumptions:vec![]};
 // First pass: lifecycle entities, links and field evolution. Queries
 // later resolve only against actual inferred relation owners.
 let mut queries=vec![];
 for (a,b)in pieces{if c.load(Ordering::Acquire){return Err("E_CANCELLED: natural system inference".into());}
  let source=source_row(text,root,a,b)?;let id=source["id"].as_str().unwrap().to_owned();
  let w=tokens(text,a,b).into_iter().map(|v|v.0).collect::<Vec<_>>();let Some(verb)=w.first().map(String::as_str)else{continue;};
  let result:Result<&str,String>=(||{
   match verb{
    "create"|"add"|"register"=>{
     let split=w.iter().skip(1).position(|v|matches!(v.as_str(),"to"|"in"|"under")).map(|i|i+1);
     let entity=name(&w[1..split.unwrap_or(w.len())]).ok_or("E_PRODUCT: unresolved original entity owner")?;add_entity(&mut spec,&entity,&id);
     if let Some(at)=split{let parent=name(&w[at+1..]).ok_or("E_PRODUCT: unresolved original related owner")?;relation(&mut spec,&entity,&parent,&id)?;}
     add_op(&mut spec,&entity,"create",None,&id);Ok("state-operation")
    },
    "rename"=>{let entity=name(&w[1..]).ok_or("E_PRODUCT: unresolved original rename owner")?;mutation(&mut spec,&entity,"name","string",None,None,&id)?;Ok("typed-workflow-contract")},
    "mark"=>{if w.len()<3{return Err("E_PRODUCT: unresolved original state marker".into());}
     let entity=name(&w[1..w.len()-1]).ok_or("E_PRODUCT: unresolved original state marker owner")?;let field=&w[w.len()-1];
     if !field.chars().all(|c|c.is_ascii_alphabetic()){return Err("E_PRODUCT: unresolved boolean state label".into());}
     mutation(&mut spec,&entity,field,"boolean",Some(json!(false)),Some(json!(true)),&id)?;
     spec.assumptions.push(json!({"entity":entity,"field":field,"sourceRequirement":id,"proposal":"initial state is unmarked; requested named action sets it true","originalRequirement":false}));
     Ok("typed-workflow-contract")
    },
    "delete"|"remove"=>{let entity=name(&w[1..]).ok_or("E_PRODUCT: unresolved original removal owner")?;add_entity(&mut spec,&entity,&id);add_op(&mut spec,&entity,"delete",None,&id);Ok("state-operation")},
    "update"|"edit"|"modify"=>{let entity=name(&w[1..]).ok_or("E_PRODUCT: unresolved original mutable entity")?;add_entity(&mut spec,&entity,&id);add_op(&mut spec,&entity,"update",None,&id);Ok("state-operation")},
    "list"|"show"|"find"|"retrieve"|"lookup"|"count"=>{queries.push((w.clone(),source.clone(),id.clone()));Ok("query-later")},
    "preserve"|"persist"|"save"|"store"=>{
     if w.iter().any(|v|matches!(v.as_str(),"restart"|"restarts"|"durably"|"disk"|"persistent")){
      spec.persistent=true;spec.persistence_source=Some(id.clone());Ok("durable-store")
     }else{Err("E_PRODUCT: original persistence target unclear".into())}
    },
    _=>Err("E_PRODUCT: original natural-language clause has no independently derived executable semantics".into()),
   }
  })();
  match result{Ok(role)if role!="query-later"=>spec.requirements.push(json!({"source":source,"role":role})),Ok(_)=>{},Err(error)=>spec.unresolved.push(json!({"source":source,"reason":error}))}
 }
 for (w,source,id)in queries{
  let split=w.iter().position(|v|v=="by");let count=w[0]=="count"||w.get(1..4).is_some_and(|r|r==["the","number","of"])||w.get(1..3).is_some_and(|r|r==["number","of"]);let start=if w.get(1..4).is_some_and(|r|r==["the","number","of"]){4}else if w.get(1..3).is_some_and(|r|r==["number","of"]){3}else{1};let Some(entity)=w.get(start..split.unwrap_or(w.len())).and_then(name)else{spec.unresolved.push(source);continue;};
  let Some(owner)=spec.entities.get(&entity)else{spec.unresolved.push(json!({"source":source,"reason":"query owner not derived from original state requirements"}));continue;};
  let field=if let Some(i)=split{
   let Some(target)=name(&w[i+1..])else{spec.unresolved.push(source);continue;};
   if owner.fields.contains_key(&target){Some(target)}else{
    let Some(rel)=spec.relations.iter().find(|r|r.entity==entity&&r.target==target)else{spec.unresolved.push(json!({"source":source,"reason":"query relation not derived from original source"}));continue;};Some(rel.field.clone())
   }
  }else if matches!(w[0].as_str(),"find"|"retrieve"|"lookup"){Some(owner.key.clone())}else{None};
  let kind=if count{"count"}else if matches!(w[0].as_str(),"find"|"retrieve"|"lookup"){"find"}else{"list"};
  add_op(&mut spec,&entity,kind,field,&id);spec.requirements.push(json!({"source":source,"role":"state-query"}));
 }
 // A reference without creation semantics has an explicit independent
 // architectural proposal; a reviewer may instead supply an existing
 // state source. No source effect is authorized by this proposal.
 for name in spec.entities.keys().cloned().collect::<Vec<_>>(){
  let source=spec.entities[&name].source.clone();
  if !spec.operations.iter().any(|op|op.entity==name&&op.kind=="create"){
   add_op(&mut spec,&name,"create",None,&source);
   spec.assumptions.push(json!({"entity":name,"sourceRequirement":source,"proposal":"provide a creation operation to initialize this inferred state owner","originalRequirement":false}));
  }
  if spec.operations.iter().any(|op|op.entity==name&&op.kind=="update")&&spec.entities[&name].fields.len()==1{
   spec.unresolved.push(json!({"entity":name,"reason":"no original mutable attribute was identified; need further requirement interpretation"}));
  }
 }
 if spec.entities.is_empty()||spec.operations.is_empty(){return Ok(None);}Ok(Some(spec))
}
