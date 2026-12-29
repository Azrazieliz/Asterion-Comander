//! Derive a single dynamic record-valued recurrence from independently
//! declared original output collections with a shared exact cardinality.
//! Cross-collection equations, previous-row state, and current-row coupled
//! affine constraints are compiled together; each source column is projected
//! from the same reconstructed row stream. No fixed length or example data.
use super::*;

struct Column{path:String,key:String,shape:Value,size_witness:Value}
#[derive(Clone,Copy)]enum ItemBinding<'a>{SourceItem,Ordinal,OutputColumn(&'a str)}
fn col_ref(column:&Column)->Value{reference(&format!("/output/{}",esc(&column.key)))}
fn col_at(v:&Value,columns:&[Column])->Option<usize>{let path=output_path(v)?;columns.iter().position(|c|c.path==path)}
fn source_columns(path:&str,domain:&Value,source:&Value,output:&Value,groups:&mut BTreeMap<String,(Value,Vec<Column>)>){
 let Some(shape)=shape_at(output,path).filter(|s|s["kind"]=="array")else{return;};
 if source_dependent(domain,false){return;}let key=domain.to_string();let group=groups.entry(key).or_insert_with(||(domain.clone(),vec![]));
 if group.1.iter().any(|column|column.path==path){return;}let key=format!("column_{}",group.1.len());
 group.1.push(Column{path:path.to_owned(),key,shape:shape["items"].clone(),size_witness:source.clone()});
}
fn output_length(v:&Value)->Option<String>{if v["op"]!="length"{return None;}output_path(&v["value"])}
/// Cardinality is a transitive source equation, not an independently fixed
/// row count. Connect exact output-to-output equalities; a single anchored
/// input domain can consequently supply an entire interconnected component.
fn cardinality_groups(clauses:&[Value],output:&Value,b:&mut Budget,c:&AtomicBool)->R<(BTreeMap<String,(Value,Vec<Column>)>,Vec<Value>)>{
 let mut paths=BTreeSet::new();collection_paths(output,"/output",&mut paths);
 let mut known=BTreeMap::<String,Vec<(Value,Value)>>::new();let mut edges=BTreeMap::<String,Vec<(String,Value)>>::new();
 for path in &paths{if let Some(n)=shape_at(output,path).and_then(|shape|shape["length"].as_u64()).filter(|n|i64::try_from(*n).is_ok()){known.entry(path.clone()).or_default().push((json!({"op":"range","start":cn(json!(0)),"end":cn(json!(n))}),json!({"actualOriginalDeclaredExactCollectionLength":n,"actualOriginalOutputPath":path})));}}
 for source in clauses{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original coupled collection cardinality source graph".into());}b.spend(1,1)?;
  if let Some((path,domain))=exact_size_relation(source){if paths.contains(&path){known.entry(path).or_default().push((domain,source.clone()));}}
  if source["op"]!="compare"||source["operator"]!="eq"{continue;}let Some(args)=source["args"].as_array().filter(|v|v.len()==2)else{continue;};
  let Some((a,z))=output_length(&args[0]).zip(output_length(&args[1]))else{continue;};if a==z||!paths.contains(&a)||!paths.contains(&z){continue;}
  edges.entry(a.clone()).or_default().push((z.clone(),source.clone()));edges.entry(z).or_default().push((a,source.clone()));
 }
 let mut seen=BTreeSet::new();let mut groups=BTreeMap::new();let mut unresolved=Vec::new();
 for root in paths{if !seen.insert(root.clone()){continue;}let mut stack=vec![root.clone()];let mut component=BTreeSet::from([root]);let mut anchors=BTreeMap::<String,(Value,Vec<Value>)>::new();let mut exact_equations=BTreeMap::<String,Value>::new();
  while let Some(path)=stack.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original coupled collection cardinality closure".into());}b.spend(1,1)?;
   for (domain,witness) in known.get(&path).into_iter().flatten(){anchors.entry(domain.to_string()).or_insert_with(||(domain.clone(),vec![])).1.push(json!({"actualOriginalCardinalityAnchorPath":path,"actualOriginalCardinalityAnchor":witness}));}
   for (next,edge) in edges.get(&path).into_iter().flatten(){exact_equations.insert(edge.to_string(),edge.clone());if seen.insert(next.clone()){component.insert(next.clone());stack.push(next.clone());}}
  }
  if anchors.len()!=1{if !anchors.is_empty()||component.len()>1{unresolved.push(json!({"actualOriginalEqualCardinalityOutputRoles":component,"actualCompetingOriginalSourceCardinalityDomains":anchors.values().collect::<Vec<_>>(),"actualOriginalEqualCardinalitySourceWitnesses":exact_equations.values().collect::<Vec<_>>(),"actualOriginalUniqueInputCardinalityUnresolved":true}));}continue;}
  let Some((domain,anchor))=anchors.into_values().next()else{continue;};
  let witness=json!({"actualOriginalCardinalityAnchors":anchor,"actualOriginalOutputCardinalityEqualities":exact_equations.values().collect::<Vec<_>>(),"actualOriginalCardinalityClosurePaths":component});
  for path in component{source_columns(&path,&domain,&witness,output,&mut groups);}
 }
 Ok((groups,unresolved))
}
fn collection_paths(shape:&Value,path:&str,out:&mut BTreeSet<String>){match shape["kind"].as_str(){Some("array")=>{out.insert(path.to_owned());},Some("record")=>for(k,v)in shape["fields"].as_object().into_iter().flatten(){if !source_projection::record_field_optional(shape,k){collection_paths(v,&format!("{path}/{}",esc(k)),out);}},_=>{}}}
fn earlier_row(key:Value,prefix:&str,column:&Column)->Value{
 let slot=variable("predicate_joint_previous_row_index");let rows=variable(prefix);
 json!({"op":"let","bindings":[{"name":"predicate_joint_previous_row_index","value":key}],"body":{"op":"assert","condition":{"op":"and","items":[{"op":"compare","operator":"ge","args":[slot,cn(json!(0))]},{"op":"compare","operator":"lt","args":[slot,{"op":"length","value":rows}]}]},"code":"E_ORIGINAL_SOURCE_NONCAUSAL_JOINT_COLLECTION_DEPENDENCY","value":{"op":"get","value":{"op":"at","value":rows,"key":slot},"path":format!("/{}",esc(&column.key))}}})
}
/// Project only actual original indexed row references. Other output roles
/// and unknown future references are never guessed. The original source
/// contracts still run against the resulting complete output.
#[allow(clippy::too_many_arguments)]
fn project_joint(v:&Value,columns:&[Column],item:&str,index:&str,binding:ItemBinding<'_>,item_name:&str,index_name:&str,prefix:&str,minimum:i64)->Option<Value>{
 if let Some((base,key))=array_access(v){if let Some(at)=col_at(base,columns){let alias=matches!(binding,ItemBinding::Ordinal).then_some(item);if ordinal(key,index,alias){return Some(col_ref(&columns[at]));}
  if !causal_ordinal(key,index,alias,minimum){return None;}let key=project_joint(key,columns,item,index,binding,item_name,index_name,prefix,minimum)?;return Some(earlier_row(key,prefix,&columns[at]));}}
 if v["op"]=="const"{return Some(v.clone());}
 if v["op"]=="input"{return output_path(v).is_none().then_some(v.clone());}
 if var_name(v,item){return Some(match binding{ItemBinding::SourceItem=>variable(item_name),ItemBinding::Ordinal=>variable(index_name),ItemBinding::OutputColumn(key)=>reference(&format!("/output/{}",esc(key)))});}
 if var_name(v,index){return Some(variable(index_name));}
 if v["op"]=="get"&&v.get("default").is_none(){let base=project_joint(&v["value"],columns,item,index,binding,item_name,index_name,prefix,minimum)?;let path=v["path"].as_str()?;return project(base,path).ok();}
 if v["op"]=="if"{let alias=matches!(binding,ItemBinding::Ordinal).then_some(item);let test=project_joint(&v["condition"],columns,item,index,binding,item_name,index_name,prefix,minimum)?;
  let yes=project_joint(&v["then"],columns,item,index,binding,item_name,index_name,prefix,minimum_ordinal(&v["condition"],index,alias,true,minimum))?;
  let no=project_joint(&v["else"],columns,item,index,binding,item_name,index_name,prefix,minimum_ordinal(&v["condition"],index,alias,false,minimum))?;
  return Some(json!({"op":"if","condition":test,"then":yes,"else":no}));}
 // Preserve exact bound scopes: no nested local or quantified variable is
 // projected unless the native normalizer has already eliminated it.
 if matches!(v["op"].as_str(),Some("map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate"|"let")){return None;}
 Some(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Some((k.clone(),project_joint(x,columns,item,index,binding,item_name,index_name,prefix,minimum)?))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|project_joint(x,columns,item,index,binding,item_name,index_name,prefix,minimum)).collect::<Option<Vec<_>>>()?),_=>v.clone()})
}
fn binder<'a>(traversal:&Value,domain:&Value,columns:&'a[Column])->Option<ItemBinding<'a>>{
 if let Some(i)=col_at(traversal,columns){return Some(ItemBinding::OutputColumn(&columns[i].key));}
 if traversal["op"]=="range"&&traversal["start"]==cn(json!(0))&&traversal.get("step").is_none()&&(traversal==domain||traversal["end"]["op"]=="length"&&(&traversal["end"]["value"]==domain||col_at(&traversal["end"]["value"],columns).is_some())){return Some(ItemBinding::Ordinal);}
 (traversal==domain).then_some(ItemBinding::SourceItem)
}
pub(super) fn derive(symbolic:&Value,output:&Value,b:&mut Budget,c:&AtomicBool)->R<(Equations,Value)>{
 let mut clauses=Vec::new();conjunction(symbolic,&mut clauses);
 let (groups,cardinality_unresolved)=cardinality_groups(&clauses,output,b,c)?;
 let mut eq=Equations::default();let mut evidence=Vec::new();
 for(_, (domain,columns))in groups{if columns.len()<2{continue;}
  let item_name="predicate_joint_collection_source_item";let index_name="predicate_joint_collection_index";let prefix="predicate_joint_collection_prefix";
  let mut projected=Vec::new();let mut witnesses=Vec::new();
  for clause in &clauses{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original coupled collection algorithm acquisition".into());}b.spend(1,1)?;
   if clause["op"]!="fold"||clause["initial"]!=cn(json!(true)){continue;}
   let Some(binding)=binder(&clause["value"],&domain,&columns)else{continue;};
   let acc=clause["accumulatorName"].as_str().unwrap_or("acc");let item=clause["itemName"].as_str().unwrap_or("item");let index=clause["indexName"].as_str().unwrap_or("index");if acc==item||acc==index||item==index{continue;}
   let mut conditions=Vec::new();let body=&clause["body"];
   if body["op"]=="if"&&var_name(&body["condition"],acc)&&body["else"]==cn(json!(false)){conditions.push(variable(acc));conjunction(&body["then"],&mut conditions);}else{conjunction(body,&mut conditions);}
   if !conditions.iter().any(|r|var_name(r,acc)){continue;}
   let terms=conditions.iter().filter(|r|!var_name(r,acc)).collect::<Vec<_>>();if terms.is_empty(){continue;}
   let lower=terms.iter().fold(0i64,|m,v|minimum_ordinal(v,index,matches!(binding,ItemBinding::Ordinal).then_some(item),true,m));
   for term in terms{if contains_var(term,acc){continue;}let Some(value)=project_joint(term,&columns,item,index,binding,item_name,index_name,prefix,lower)else{continue;};if !source_dependent(&value,false){continue;}
    projected.push(value.clone());witnesses.push(json!({"actualOriginalUniversalSourceConstraint":term,"actualOriginalTraversalDomain":clause["value"],"actualProjectedJointRowConstraint":value}));
   }
  }
  if projected.is_empty(){continue;}
  let row_shape=json!({"kind":"record","fields":columns.iter().map(|col|(col.key.clone(),col.shape.clone())).collect::<BTreeMap<_,_>>(),"additional":false});
  let relation=json!({"op":"and","items":projected});let Some((body,proof))=item_equations(&relation,&row_shape,b,c)?else{evidence.push(json!({"actualOriginalCoupledOutputPaths":columns.iter().map(|col|&col.path).collect::<Vec<_>>(),"actualOriginalJointRowContract":relation,"actualCoupledRowMechanismUnresolved":true}));continue;};
  let recurrence=contains_var(&body,prefix);let mechanism=if recurrence{json!({"op":"fold","value":domain,"itemName":item_name,"indexName":index_name,"accumulatorName":prefix,"initial":{"op":"array","items":[]},"body":{"op":"concat","args":[variable(prefix),{"op":"array","items":[body]}]}})}else{json!({"op":"map","value":domain,"itemName":item_name,"indexName":index_name,"body":body})};
  b.memory(&mechanism)?;
  for col in &columns{eq.add(col.path.clone(),json!({"op":"map","value":mechanism,"itemName":"predicate_joint_column_projection","indexName":"predicate_joint_column_projection_index","body":{"op":"get","value":variable("predicate_joint_column_projection"),"path":format!("/{}",esc(&col.key))}}));}
  evidence.push(json!({"actualOriginalSharedCardinalityDomain":domain,"actualOriginalColumnRoles":columns.iter().map(|col|json!({"originalOutputPath":col.path,"actualJointRowField":col.key,"actualOriginalCardinalityEquation":col.size_witness,"actualOriginalTypedItemShape":col.shape})).collect::<Vec<_>>(),"actualOriginalUniversalSourceProjectionWitnesses":witnesses,"actualOriginalCoupledRowContract":relation,"actualOriginalSynthesizedJointRowMechanism":proof,"actualNewJointCollectionAlgorithm":mechanism,"actualCausalSharedPreviousRowState":recurrence,"actualOriginalUnknownCrossCollectionDependenciesNotGuessed":true,"actualOriginalPostconditionStillRequiresExecution":true}));
 }
 let constructed=!eq.assignments.is_empty();Ok((eq,json!({"actualOriginalJointQuantifiedCollectionMechanisms":evidence,"actualOriginalJointCardinalitySourceAmbiguities":cardinality_unresolved,"actualOriginalMultipleOutputCollectionsConstructed":constructed,"actualIndependentOriginalSourceBehaviorEstablished":false})))
}
