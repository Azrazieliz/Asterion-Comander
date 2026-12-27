//! General hierarchical cardinality semantics. Array nesting is taken from
//! the original reviewed source shape, not an application-specific row
//! engine. Native source layout/gather IR and separate recursive reference
//! operate on exact data and preserve empty branches and duplicate values.
use super::*;
type R<T>=Result<T,String>;
pub(super) fn record_leaf(shape:&Value)->Option<(usize,&Value)>{let mut depth=0;let mut s=shape;while s["kind"]=="array"{depth+=1;s=s.get("items")?;}if s["kind"]=="record"{Some((depth,s))}else{None}}
pub(super) fn wrap(value:&Value,depth:usize)->Value{let mut shape=value.clone();for _ in 0..depth{shape=json!({"kind":"array","items":shape});}shape}
pub(super) fn layout_reference(raw:&Value,depth:usize)->R<Vec<(Vec<usize>,Value)>>{
 fn walk(raw:&Value,depth:usize,path:&mut Vec<usize>,out:&mut Vec<(Vec<usize>,Value)>)->R<()>{if depth==0{out.push((path.clone(),raw.clone()));return Ok(());}let items=raw.as_array().ok_or("E_TYPE: original hierarchical source collection")?;for(i,item)in items.iter().enumerate(){path.push(i);walk(item,depth-1,path,out)?;path.pop();}Ok(())}
 let mut out=vec![];walk(raw,depth,&mut vec![],&mut out)?;Ok(out)
}
pub(super) fn gather_reference(raw:&Value,depth:usize,results:&[Value],preserve:bool)->R<Value>{
 fn walk(raw:&Value,depth:usize,results:&[Value],offset:&mut usize)->R<Value>{if depth==0{let r=results.get(*offset).ok_or("E_EVIDENCE: missing original hierarchical occurrence result")?.clone();*offset+=1;return Ok(r);}let list=raw.as_array().ok_or("E_TYPE: original hierarchical source list")?;Ok(json!(list.iter().map(|v|walk(v,depth-1,results,offset)).collect::<R<Vec<_>>>()?))}
 if !preserve{return Ok(json!(results));}let mut offset=0;let out=walk(raw,depth,results,&mut offset)?;if offset!=results.len(){return Err("E_EVIDENCE: original nested gather had surplus occurrence results".into());}Ok(out)
}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn constant(value:Value)->Value{json!({"op":"const","value":value})}
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn field(value:Value,path:&str)->Value{json!({"op":"get","value":value,"path":path})}
fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn arr(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn cat(a:Value,z:Value)->Value{json!({"op":"concat","args":[a,z]})}
fn fold(value:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":item,"indexName":format!("{item}_index"),"accumulatorName":acc,"body":body})}
fn eq(a:Value,z:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,z]})}
fn iff(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn layout(raw:Value,path:Value,depth:usize)->Value{if depth==0{return arr(vec![path]);}let item=format!("source_nested_row_{depth}");let acc=format!("source_path_set_{depth}");let index=var(&format!("{item}_index"));fold(raw,arr(vec![]),&item,&acc,cat(var(&acc),layout(var(&item),cat(path,arr(vec![index])),depth-1)))}
fn gather(raw:Value,offset:Value,depth:usize)->Value{
 if depth==0{return rec(vec![("offset",json!({"op":"integer","operator":"add","args":[offset,constant(json!(1))]})),("value",json!({"op":"at","value":input("/results"),"key":offset}))]);}
 let item=format!("source_nested_gather_row_{depth}");let acc=format!("source_nested_gather_acc_{depth}");let child=format!("source_nested_gather_child_{depth}");let sub=gather(var(&item),field(var(&acc),"/offset"),depth-1);
 let step=json!({"op":"let","bindings":[{"name":child,"value":sub}],"body":rec(vec![("offset",field(var(&child),"/offset")),("value",cat(field(var(&acc),"/value"),arr(vec![field(var(&child),"/value")])) )])});
 fold(raw,rec(vec![("offset",offset),("value",arr(vec![]))]),&item,&acc,step)
}
fn stage_depth(card:&Value)->R<usize>{card["actualSourceCollectionDepth"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_SCOPE: original source collection depth".into())}
pub(super) fn compile(stages:&[Value])->R<Value>{let mut body=json!({"op":"assert","condition":constant(json!(false)),"code":"E_UNKNOWN_ORIGINAL_COLLECTION_STAGE","value":constant(Value::Null)});
 for stage in stages.iter().rev(){let card=&stage["cardinality"];if !card.is_object(){continue;}let id=nonempty(stage,"id")?;let depth=stage_depth(card)?;let paths=layout(input("/sourceList"),arr(vec![]),depth);
 let returned=if card["actualGatherMode"]=="preserve-source-shape"{let name="source_hierarchical_gather";json!({"op":"let","bindings":[{"name":name,"value":gather(input("/sourceList"),constant(json!(0)),depth)}],"body":{"op":"assert","condition":eq(field(var(name),"/offset"),json!({"op":"length","value":input("/results")})),"code":"E_SOURCE_CARDINALITY_MISMATCH","value":field(var(name),"/value")}})}else{json!({"op":"assert","condition":eq(json!({"op":"length","value":paths}),json!({"op":"length","value":input("/results")})),"code":"E_SOURCE_CARDINALITY_MISMATCH","value":input("/results")})};
 let selected=iff(eq(input("/operation"),constant(json!("layout"))),paths,iff(eq(input("/operation"),constant(json!("gather"))),returned,json!({"op":"assert","condition":constant(json!(false)),"code":"E_UNKNOWN_ORIGINAL_CARDINALITY_OPERATION","value":constant(Value::Null)})));
 body=iff(eq(input("/stage"),constant(json!(id))),selected,body);
 }let p=program(body,&BTreeMap::new());super::super::super::analysis::pure_closed(&p)?;Ok(p)
}
pub(super) fn compare(stages:&[Value],p:&Value,records:&[Value],b:&mut Budget,c:&AtomicBool)->R<Vec<Value>>{
 let mut evidence=vec![];for record in records{let id=nonempty(record,"stage")?;let stage=stages.iter().find(|r|r["id"]==id).ok_or("E_INTEGRITY: independently authored source cardinality stage")?;let card=&stage["cardinality"];let raw=&record["sourceList"];let results=record["results"].as_array().ok_or("E_TYPE: independently authored original occurrence results")?;let depth=stage_depth(card)?;let expected_paths=json!(layout_reference(raw,depth)?.into_iter().map(|(path,_)|path).collect::<Vec<_>>());let expected_gather=gather_reference(raw,depth,results,card["actualGatherMode"]=="preserve-source-shape")?;
 for(op,expected)in [("layout",expected_paths),("gather",expected_gather)]{let actual=b.run(p,&json!({"stage":id,"operation":op,"sourceList":raw,"results":results}),c)?;if actual["output"]!=expected{return Err("E_INTEGRITY: synthesized native hierarchical cardinality differs from separate source data traversal".into());}evidence.push(json!({"actualOriginalStage":id,"actualOriginalCardinalityOperation":op,"actualSourceCardinalityInputDigest":digest("control.source.cardinality-input",raw)?,"actualIndependentSourceTraversalOutput":expected,"actualNativeSourceCardinalityReceipt":actual["receipt"]}));}}
 Ok(evidence)
}
