//! Consumer-derived structural result obligations and exact source repair.
//! Preserve the original container identity, field evaluation order, source
//! comments and all unrelated expressions. New nested fields or indexed
//! values are constructed from actual typed lexical operands, not schema
//! templates; competing field types and inaccessible source remain unresolved.
use super::*;
use serde::Serialize;

#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize)]
pub(super) enum Step{Field(String),Index(usize)}
pub(super) fn step(node:&Value)->Option<Step>{let value=&node["value"];if k(node)!="Constant"{return None;}if let Some(name)=value.as_str(){Some(Step::Field(name.to_owned()))}else{Some(Step::Index(usize::try_from(value.as_u64()?).ok()?))}}
pub(super) fn shape_at<'a>(mut shape:&'a Value,path:&[Step])->Option<&'a Value>{for step in path{shape=match step{Step::Field(key)=>{if shape["kind"]!="record"||source_projection::record_field_optional(shape,key){return None;}shape["fields"].get(key)?},Step::Index(index)=>{if shape["kind"]!="array"||shape["length"].as_u64().is_none_or(|n|(*index as u64)>=n){return None;}&shape["items"]}};}Some(shape)}
pub(super) fn value_at<'a>(mut value:&'a Value,path:&[Step])->Option<&'a Value>{for step in path{value=match step{Step::Field(key)=>value.get(key)?,Step::Index(i)=>value.get(*i)?};}Some(value)}
fn leaf(path:&[Step])->Option<&str>{match path.last()?{Step::Field(k)=>Some(k),Step::Index(_)=>None}}
fn path_canonical(path:&[Step])->String{path.iter().map(|step|match step{Step::Field(k)=>format!("[{}]",json!(k)),Step::Index(i)=>format!("[{i}]")}).collect::<Vec<_>>().join("")}
#[derive(Default)]struct RequirementTree{direct:Option<ResultRequirement>,children:BTreeMap<Step,RequirementTree>}
fn expand_declared_children(tree:&mut RequirementTree,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original consumer result obligation tree".into());}b.spend(1,1)?;
 if let Some(parent)=tree.direct.clone(){if parent.shape["kind"]=="record"{if let Some(fields)=parent.shape["fields"].as_object(){for(k,shape)in fields{if source_projection::record_field_optional(&parent.shape,k){continue;}let child=tree.children.entry(Step::Field(k.clone())).or_default();if let Some(r)=child.direct.as_mut(){if compatible(&r.shape,shape,0){}else if compatible(shape,&r.shape,0){r.shape=shape.clone();}else if let Some(meet)=crate::cognition::engineering::repository_system_invention::source_shape_intersection(&r.shape,shape,0){r.shape=meet;}else{return Ok(false);}r.evidence.extend(parent.evidence.iter().cloned());}else{child.direct=Some(ResultRequirement{shape:shape.clone(),evidence:parent.evidence.clone()});}}}}}
 for child in tree.children.values_mut(){if !expand_declared_children(child,b,c)?{return Ok(false);}}Ok(true)
}
fn tree(required:&BTreeMap<Vec<Step>,ResultRequirement>,b:&mut Budget,c:&AtomicBool)->Result<Option<RequirementTree>,String>{let mut result=RequirementTree::default();for(path,requirement)in required{let mut current=&mut result;for step in path{current=current.children.entry(step.clone()).or_default();}current.direct=Some(requirement.clone());}Ok(expand_declared_children(&mut result,b,c)?.then_some(result))}
fn direct_shape(tree:&RequirementTree)->Option<Value>{if let Some(r)=&tree.direct{return Some(r.shape.clone());}if tree.children.is_empty(){return None;}
 if tree.children.keys().all(|s|matches!(s,Step::Field(_))){Some(json!({"kind":"record","fields":tree.children.iter().map(|(step,r)|{let Step::Field(k)=step else{return None;};Some((k.clone(),direct_shape(r)?))}).collect::<Option<BTreeMap<_,_>>>()?,"additional":true}))}else if tree.children.keys().all(|s|matches!(s,Step::Index(_))){let mut shapes=Vec::new();for(i,(step,r))in tree.children.iter().enumerate(){if step!=&Step::Index(i){return None;}shapes.push(direct_shape(r)?);}let first=shapes.first()?.clone();if shapes.iter().any(|t|!compatible(t,&first,0)||!compatible(&first,t,0)){return None;}Some(json!({"kind":"array","items":first,"length":shapes.len()}))}else{None}}
fn operands(site:&ReturnSite,b:&mut Budget,c:&AtomicBool)->Result<Vec<Operand>,String>{
 let mut out=Vec::new();for(name,value)in &site.scope{let mut stack=vec![(name.clone(),name.clone(),value.fact.shape.clone(),0usize)];while let Some((source,role,shape,depth))=stack.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nested result lexical role discovery".into());}b.spend(1,1)?;
   out.push(Operand{source:source.clone(),fact:typed(shape.clone(),"actual original lexical result projection",value.fact.declared),role,basis:json!({"actualOriginalRootOperand":value.source,"actualOriginalLexicalTypeEvidence":value.fact.provenance,"actualExactValueProjection":source}),cost:depth});
   if shape["kind"]=="record"{for(k,t)in shape["fields"].as_object().into_iter().flatten(){if !source_projection::record_field_optional(&shape,k){stack.push((format!("{source}[{}]",json!(k)),k.clone(),t.clone(),depth+1));}}}else if shape["kind"]=="array"{if let Some(n)=shape["length"].as_u64(){if n.saturating_mul(512)>b.memory_limit()/8{return Err("E_RESOURCE: original declared sequence role projection inventory".into());}for i in 0..n{b.spend(0,1)?;stack.push((format!("{source}[{i}]"),format!("{name}_{i}"),shape["items"].clone(),depth+1));}}}
   if (out.len()as u64).saturating_mul(512)>b.memory_limit()/8{return Err("E_RESOURCE: original nested lexical result role inventory".into());}
 }}Ok(out)
}
fn choose(values:&[Operand],path:&[Step],shape:&Value,evidence:&[Value])->Option<Operand>{
 let labels=leaf(path).map(|k|BTreeSet::from([k.to_owned()])).unwrap_or_else(||evidence.iter().filter_map(|row|row["actualDestinationFormal"].as_str().map(str::to_owned)).collect());if labels.is_empty(){return None;}
 let suffix=path_canonical(path);let mut rows=values.iter().filter(|v|(labels.iter().any(|label|exact_identity(&v.role,label))||!suffix.is_empty()&&v.source.ends_with(&suffix))&&compatible(&v.fact.shape,shape,0)).map(|v|((usize::from(!v.fact.declared),usize::from(suffix.is_empty()||!v.source.ends_with(&suffix)),usize::from(v.fact.shape!=*shape),v.cost),v)).collect::<Vec<_>>();
 rows.sort_by(|(a,x),(z,y)|a.cmp(z).then(x.source.cmp(&y.source)));rows.dedup_by(|a,b|a.1.source==b.1.source);let (score,value)=rows.first()?;if rows.get(1).is_some_and(|(z,_)|z==score){return None;}let mut value=(**value).clone();value.basis["actualExactOriginalRequiredResultPath"]=json!(path);value.basis["actualSourceOperandStillInferred"]=json!(!value.fact.declared);Some(value)
}
fn append_step(path:&[Step],step:Step)->Vec<Step>{let mut r=path.to_vec();r.push(step);r}
fn construct(values:&[Operand],path:&[Step],tree:&RequirementTree,b:&mut Budget,c:&AtomicBool)->Result<Option<(String,Value)>,String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nested return construction".into());}b.spend(1,1)?;
 let Some(shape)=direct_shape(tree)else{return Ok(None);};let evidence=tree.direct.as_ref().map(|r|r.evidence.as_slice()).unwrap_or(&[]);
 if let Some(value)=choose(values,path,&shape,evidence){return Ok(Some((value.source,value.basis)));}
 if shape["kind"]=="array"{let Some(n)=shape["length"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Ok(None);};if tree.children.len()!=n{return Ok(None);}let mut rows=Vec::new();let mut proof=Vec::new();for i in 0..n{let step=Step::Index(i);let Some(child)=tree.children.get(&step)else{return Ok(None);};let Some((value,source))=construct(values,&append_step(path,step),child,b,c)?else{return Ok(None);};rows.push(value);proof.push(source);}return Ok(Some((format!("[{}]",rows.join(", ")),json!({"actualOriginalRequiredIndexedResultConstructedFromLexicalSource":proof,"actualNoUnspecifiedPositionsInvented":true}))));}
 if shape["kind"]!="record"{return Ok(None);}let Some(fields)=shape["fields"].as_object()else{return Ok(None);};let mut parts=Vec::new();let mut proof=Vec::new();
 for(k,t)in fields{if source_projection::record_field_optional(&shape,k){return Ok(None);}let step=Step::Field(k.clone());let fallback=RequirementTree{direct:Some(ResultRequirement{shape:t.clone(),evidence:evidence.to_vec()}),children:BTreeMap::new()};let target=tree.children.get(&step).unwrap_or(&fallback);
  let Some((value,source))=construct(values,&append_step(path,step),target,b,c)?else{return Ok(None);};parts.push(format!("{}: {value}",json!(k)));proof.push(json!({"actualConstructedNestedField":k,"actualSourceOperand":source}));}
 Ok(Some((format!("{{{}}}",parts.join(", ")),json!({"actualOriginalNestedRequiredRecordConstructedFromLexicalSource":proof,"actualOriginalConsumerFieldPath":path}))))
}
#[derive(Clone)]struct Patch{start:usize,end:usize,prior:String,after:String,evidence:Value}
fn source_patch(src:&str,node:&Value,after:String,evidence:Value)->Option<Patch>{let(start,end)=py_span(src,node)?;Some(Patch{start,end,prior:src.get(start..end)?.to_owned(),after,evidence})}
fn original_shape(node:&Value,src:&str,site:&ReturnSite,d:&Definition,defs:&BTreeMap<String,Definition>,edges:&BTreeMap<String,Vec<(String,Value)>>)->Value{
 if let Some(actual)=infer(node,&site.scope,d,defs,edges,0){return actual.shape;}
 if k(node)=="Dict"{let mut fields=BTreeMap::new();for(key,value)in body(node,"keys").iter().zip(body(node,"values")){let Some(name)=key["value"].as_str()else{return json!({"kind":"any"});};if fields.insert(name.to_owned(),original_shape(value,src,site,d,defs,edges)).is_some(){return json!({"kind":"any"});}}return json!({"kind":"record","fields":fields,"additional":false});}
 if matches!(k(node),"List"|"Tuple"){let rows=body(node,"elts");let mut types=rows.iter().map(|x|original_shape(x,src,site,d,defs,edges)).collect::<Vec<_>>();types.sort_by_key(Value::to_string);types.dedup();let items=if types.len()==1{types.remove(0)}else{json!({"kind":"any"})};return json!({"kind":"array","items":items,"length":rows.len()});}
 let _=src;json!({"kind":"any"})
}
fn append_literal(src:&str,node:&Value,last:Option<&Value>,new_fields:&[String],close:char,evidence:Value)->Option<Vec<Patch>>{
 if new_fields.is_empty(){return Some(vec![]);}let(a,z)=py_span(src,node)?;let text=src.get(a..z)?;if !text.ends_with(close){return None;}let close_at=z-close.len_utf8();
 let content=new_fields.join(", ");let mut edits=vec![];
 let last_end=last.and_then(|v|py_span(src,v).map(|(_,z)|z));if let Some(end)=last_end{let gap=src.get(end..close_at)?;let has_comma=gap.lines().map(|line|line.split('#').next().unwrap_or("")).collect::<String>().contains(',');
  if !has_comma{if end==close_at{return Some(vec![Patch{start:end,end,prior:String::new(),after:format!(", {content}"),evidence}]);}edits.push(Patch{start:end,end,prior:String::new(),after:",".into(),evidence:json!({"actualOriginalContainerSeparatorInsertion":true})});}
 }
 // Preserve every original whitespace/comment byte. If the closing
 // delimiter already has a separate line, insert a new field line before
 // its original indentation rather than moving its trailing comment.
 let line_start=src[..close_at].rfind('\n').map(|i|i+1).unwrap_or(a);let own_line=line_start>=a&&src.get(line_start..close_at)?.chars().all(|x|x==' '||x=='\t');
 let (at,after)=if own_line{let indent=src.get(line_start..close_at)?;let field_indent=last.and_then(|v|py_span(src,v).map(|(start,_)|start)).and_then(|start|{let a=src[..start].rfind('\n').map(|i|i+1).unwrap_or(0);let prefix=src.get(a..start)?;prefix.chars().all(|x|x==' '||x=='\t').then_some(prefix)}).unwrap_or(indent);
  (line_start,format!("{field_indent}{content}{}\n",if content.ends_with(','){""}else{","}))
 }else{(close_at,format!(" {content}"))};
 edits.push(Patch{start:at,end:at,prior:String::new(),after,evidence});Some(edits)
}
#[allow(clippy::too_many_arguments)]
fn repair_node(src:&str,node:&Value,path:&[Step],tree:&RequirementTree,site:&ReturnSite,d:&Definition,defs:&BTreeMap<String,Definition>,edges:&BTreeMap<String,Vec<(String,Value)>>,values:&[Operand],b:&mut Budget,c:&AtomicBool)->Result<Option<Vec<Patch>>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nested producer result repair".into());}b.spend(1,1)?;let actual=original_shape(node,src,site,d,defs,edges);let mut result=Vec::new();
 if let Some(r)=&tree.direct{if concrete(&actual,0)&&!compatible(&actual,&r.shape,0)&&!(actual["kind"]=="record"&&r.shape["kind"]=="record"){
   let Some((after,evidence))=construct(values,path,tree,b,c)?else{return Ok(None);};let Some(patch)=source_patch(src,node,after,json!({"actualOriginalIncompatibleResultPath":path,"actualConsumerTypeRequirement":r.evidence,"actualSelectedOriginalLexicalReplacement":evidence}))else{return Ok(None);};return Ok(Some(vec![patch]));
 }}
 if tree.children.is_empty(){return Ok(Some(result));}
 if k(node)=="Dict"{let keys=body(node,"keys");let nodes=body(node,"values");if keys.len()!=nodes.len(){return Ok(None);}let mut existing=BTreeMap::new();for(key,value)in keys.iter().zip(nodes){let Some(name)=key["value"].as_str()else{return Ok(None);};if existing.insert(name,value).is_some(){return Ok(None);}}
  let mut additions=Vec::new();let mut proofs=Vec::new();for (step,child)in &tree.children{let Step::Field(key)=step else{return Ok(None);};let sub=append_step(path,step.clone());if let Some(original)=existing.get(key.as_str()){let Some(mut patches)=repair_node(src,original,&sub,child,site,d,defs,edges,values,b,c)?else{return Ok(None);};result.append(&mut patches);}else{let Some((value,proof))=construct(values,&sub,child,b,c)?else{return Ok(None);};additions.push(format!("{}: {value}",json!(key)));proofs.push(json!({"actualOriginalMissingReturnPath":sub,"actualOriginalLexicalConstruction":proof}));}}
  let Some(mut inserts)=append_literal(src,node,nodes.last(),&additions,'}',json!({"actualOriginalMissingNestedRecordFieldConstruction":proofs,"actualOriginalOtherFieldEvaluationOrderPreserved":true}))else{return Ok(None);};result.append(&mut inserts);
 }else if matches!(k(node),"List"|"Tuple"){
  let nodes=body(node,"elts");let mut additions=Vec::new();let mut proofs=Vec::new();for(step,child)in &tree.children{let Step::Index(index)=step else{return Ok(None);};let sub=append_step(path,step.clone());if let Some(original)=nodes.get(*index){let Some(mut patches)=repair_node(src,original,&sub,child,site,d,defs,edges,values,b,c)?else{return Ok(None);};result.append(&mut patches);}else{if *index!=nodes.len().saturating_add(additions.len()){return Ok(None);}let Some((value,proof))=construct(values,&sub,child,b,c)?else{return Ok(None);};additions.push(value);proofs.push(json!({"actualOriginalMissingReturnPosition":sub,"actualOriginalLexicalConstruction":proof}));}}
  if k(node)=="Tuple"&&nodes.is_empty()&&additions.len()==1{additions[0].push(',');}
  let Some(mut inserts)=append_literal(src,node,nodes.last(),&additions,if k(node)=="Tuple"{')'}else{']'},json!({"actualOriginalMissingSourceResultPositions":proofs,"actualExistingSourceSequenceOrderPreserved":true}))else{return Ok(None);};result.append(&mut inserts);
 }else{
  // A nonliteral object might be an aliased or custom mutable structure.
  // Never synthesize an update that silently replaces its identity.
  if tree.children.iter().any(|(step,r)|shape_at(&actual,&[step.clone()]).is_none_or(|s|direct_shape(r).is_some_and(|t|!compatible(s,&t,0)))){return Ok(None);}
 }
 Ok(Some(result))
}
pub(super) fn propose(site:&ReturnSite,d:&Definition,required:&BTreeMap<Vec<Step>,ResultRequirement>,snapshot:&Value,defs:&BTreeMap<String,Definition>,edges:&BTreeMap<String,Vec<(String,Value)>>,b:&mut Budget,c:&AtomicBool)->Result<Option<Edit>,String>{
 if !site.pure||sensitive(&d.symbol){return Ok(None);}let unmet=unmet_consumer_requirements(site,required);if unmet.is_empty(){return Ok(None);}let src=file(snapshot,&d.symbol.path)?;if src.get(site.span.0..site.span.1)!=Some(site.original.as_str()){return Err("E_INTEGRITY: original producer return preimage changed".into());}let values=operands(site,b,c)?;let Some(requirements)=tree(required,b,c)?else{return Ok(None);};
 let Some(mut patches)=repair_node(src,&site.node,&[],&requirements,site,d,defs,edges,&values,b,c)?else{return Ok(None);};if patches.is_empty(){return Ok(None);}
 patches.sort_by_key(|r|(std::cmp::Reverse(r.start),std::cmp::Reverse(r.end)));let mut original=site.original.clone();let mut edge=site.span.1;let mut proof=Vec::new();for patch in patches{if patch.start<site.span.0||patch.end>edge||patch.start>patch.end||src.get(patch.start..patch.end)!=Some(patch.prior.as_str()){return Err("E_INTEGRITY: nested producer exact source patch overlap or preimage changed".into());}original.replace_range(patch.start-site.span.0..patch.end-site.span.0,&patch.after);edge=patch.start;proof.push(json!({"actualOriginalSourceSpan":[patch.start,patch.end],"actualExactOriginalSourcePreimage":patch.prior,"actualNewSourceExpression":patch.after,"actualNestedOriginalRequirementProof":patch.evidence}));}
 if original==site.original{return Ok(None);}Ok(Some(Edit{path:d.symbol.path.clone(),start:site.span.0,end:site.span.1,before:site.original.clone(),after:original,source:site.caller.clone(),target:site.caller.clone(),reason:json!({"actualConsumerDerivedProducerFieldRequirements":unmet,"actualExactNestedResultSourceEdits":proof,"actualUnchangedOriginalSourceOutsideExactNestedEdits":true,"actualOriginalFieldEvaluationOrderPreserved":true,"actualOriginalProducerPublicDeclarationPreserved":true,"actualOriginalRuntimeSourceBehaviorEstablished":false,"actualNativeCallerExecutionStillRequired":true})}))
}
