//! Productive native grammar sorts and carrier abstractions derived from
//! the original fitting source's actual structural roles. This is a
//! refinement of ordinary source-program synthesis, not a second solver.
//! Concrete target values and held outcomes never become representation
//! types or literal operators. All generated constructions require actual
//! whole fit and independently observed original outcome qualification.
use super::{engineering,native_skill};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
const SCHEMA:&str="asterion.control.renewable-source-shaped-native-grammar/1";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn esc(v:&str)->String{v.replace('~',"~0").replace('/',"~1")}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source representation growth".into())}else{Ok(())}}
fn value_shape(s:&Value)->Value{let mut v=s.clone();if let Some(o)=v.as_object_mut(){o.remove("optional");}v}
fn nonnull(s:&Value)->Value{let mut v=value_shape(s);if let Some(o)=v.as_object_mut(){o.remove("nullable");}v}
fn base(s:&Value)->Option<&'static str>{if s["nullable"]==true{return Some("any");}match s["kind"].as_str()?{"integer"=>Some("integer"),"number"=>Some("number"),"boolean"=>Some("boolean"),"string"=>Some("string"),"null"=>Some("null"),"array"=>Some("array"),"record"=>Some("object"),"union"=>Some("any"),_=>None}}
fn sort(s:&Value)->Option<String>{let s=value_shape(s);let t=base(&s)?;if matches!(s["kind"].as_str(),Some("record"|"array"|"union"))||s["nullable"]==true{Some(format!("source-shape/{}",hash(&s)))}else{Some(t.to_owned())}}
fn unknown(s:&Value)->bool{s["kind"]=="unobserved"||s["kind"].is_null()}
fn hole(name:&str,t:&str)->Value{json!({"$hole":name,"type":t,"bind":{}})}
fn bound(name:&str,t:&str,scope:&BTreeMap<String,String>)->Value{json!({"$hole":name,"type":t,"bind":scope})}
fn cn(v:Value)->Value{json!({"op":"const","value":v})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn get(v:Value,path:&str)->Value{json!({"op":"get","value":v,"path":path})}
fn call(n:&str,v:Value)->Value{json!({"op":"call","name":n,"args":[v]})}
fn typed(v:Value,t:&str)->Value{get(json!({"op":"match","value":v,"pattern":{"$var":"source_shape_subject","$type":t}}),"/matched")}
fn present(v:Value,key:&str)->Value{json!({"op":"compare","operator":"in","args":[cn(json!(key)),{"op":"keys","value":v}]})}
fn iff(c:Value,t:Value,e:Value)->Value{json!({"op":"if","condition":c,"then":t,"else":e})}
fn and(mut xs:Vec<Value>)->Value{match xs.len(){0=>cn(json!(true)),1=>xs.pop().unwrap(),_=>json!({"op":"and","items":xs})}}
fn or(mut xs:Vec<Value>)->Value{match xs.len(){0=>cn(json!(false)),1=>xs.pop().unwrap(),_=>json!({"op":"or","items":xs})}}
fn subset(fields:&BTreeMap<String,Value>)->Value{json!({"kind":"record","fields":fields})}
fn pair_groups(s:&Value)->Option<(Value,Value)>{
 if s["kind"]!="record"||s["nullable"]==true{return None;}
 let fields=s["fields"].as_object()?;if fields.len()<2{return None;}
 let at=fields.len()/2;let first=fields.iter().take(at).map(|(k,v)|(k.clone(),v.clone())).collect();let second=fields.iter().skip(at).map(|(k,v)|(k.clone(),v.clone())).collect();
 Some((subset(&first),subset(&second)))
}
fn entries_shape(s:&Value)->Value{
 // A JSON object may have unfamiliar keys and value types. Preserve each
 // raw entry without inventing a known value subtype or a closed key list.
 json!({"kind":"array","item":{"kind":"record","fields":{"key":{"kind":"string"},"value":{"kind":"unobserved"}}},"actualSourceCarrierRecordShapeDigest":hash(s)})
}
fn actual_union(values:Vec<&Value>)->R<Option<Value>>{
 let mut types=BTreeMap::<String,Value>::new();for v in values{let s=value_shape(&native_skill::shape(&[v])?);types.entry(hash(&s)).or_insert(s);}
 if types.len()<2{return Ok(None);}Ok(Some(json!({"kind":"union","variants":types.into_values().collect::<Vec<_>>()})))
}
struct Inventory{shapes:Vec<Value>,ports:Vec<Value>,carrier_by_shape:BTreeMap<String,Value>,root:Value,root_pin:String}
fn inventory(mapping:&Value,fit:&Value,c:&AtomicBool)->R<Inventory>{
 let rows=fit.as_array().filter(|r|!r.is_empty()).ok_or("E_SCOPE: original fitting representation rows required")?;
 if rows.iter().any(|r|r["partition"]!="fit"||r["sourceRoot"].as_str().is_none_or(str::is_empty)){return Err("E_SCOPE: independently held outcomes cannot supply source grammar representations".into());}
 let mut original=VecDeque::new();let mut ports=vec![];
 for r in mapping["inputRoles"].as_array().into_iter().flatten(){
  stop(c)?;let name=r["role"].as_str().ok_or("E_SCOPE: original input role identity")?;let shape=value_shape(&r["shape"]);if sort(&shape).is_none(){continue;}original.push_back(shape.clone());
  let variant=actual_union(rows.iter().filter_map(|row|row["input"].get(name)).collect())?;
  if let Some(v)=&variant{original.push_back(v.clone());}
  ports.push(json!({"actualOriginalRole":name,"actualOriginalShape":shape,"actualOriginalObservedShapeAlternatives":variant,"actualOriginalOptionalRole":r["shape"]["optional"]==true}));
 }
 original.push_back(value_shape(&mapping["outputShape"]));let output_variants=actual_union(rows.iter().map(|r|&r["output"]).collect())?;
 if let Some(v)=&output_variants{original.push_back(v.clone());}
 let mut shapes=BTreeMap::<String,Value>::new();let mut carrier_by_shape=BTreeMap::new();let mut added=VecDeque::new();
 // First preserve actual original type forms. No literal observed values.
 while let Some(s)=original.pop_front(){
  stop(c)?;let s=value_shape(&s);let id=hash(&s);if unknown(&s)||sort(&s).is_none()||shapes.contains_key(&id){continue;}
  shapes.insert(id.clone(),s.clone());
  if s["nullable"]==true{original.push_back(nonnull(&s));original.push_back(json!({"kind":"null"}));continue;}
  match s["kind"].as_str(){
   Some("record")=>{
    original.extend(s["fields"].as_object().into_iter().flatten().map(|(_,x)|value_shape(x)));
    if let Some((a,b))=pair_groups(&s){added.push_back(a);added.push_back(b);}
    let entries=entries_shape(&s);carrier_by_shape.insert(id,entries.clone());added.push_back(entries);
   }
   Some("array")=>{if !unknown(&s["item"]){original.push_back(value_shape(&s["item"]));}}
   Some("union")=>original.extend(s["variants"].as_array().into_iter().flatten().map(value_shape)),
   _=>{}
  }
 }
 // New carrier and product fragments have finite exact source-shaped
 // definitions. Do not endlessly create metadata about these metadata.
 while let Some(s)=added.pop_front(){stop(c)?;let id=hash(&s);if unknown(&s)||sort(&s).is_none()||shapes.contains_key(&id){continue;}shapes.insert(id,s.clone());
  if s["kind"]=="record"{if let Some((a,b))=pair_groups(&s){added.push_back(a);added.push_back(b);}added.extend(s["fields"].as_object().into_iter().flatten().map(|(_,v)|value_shape(v)));}
  if s["kind"]=="array"&&!unknown(&s["item"]){added.push_back(value_shape(&s["item"]));}
 }
 let shapes=shapes.into_values().collect::<Vec<_>>();
 let fit_sources=super::mapping_tables(mapping,false).iter().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"scopeDigest":r["scopeDigest"],"collectionPointer":r["collectionPointer"]})).collect::<Vec<_>>();
 if fit_sources.is_empty(){return Err("E_SCOPE: original source fitting table identity required".into());}
 let root=json!({"schema":"asterion.control.source-shaped-role-ontology/1","actualOriginalFitSourceTables":fit_sources,"actualOriginalRolePorts":ports,"actualOriginalRequestedOutputShape":mapping["outputShape"],"actualOriginalObservedOutputShapeAlternatives":output_variants,"actualNativeStructuralSorts":shapes,"actualLosslessOriginalCarrierRepresentations":carrier_by_shape,"actualNoIndependentOutcomeLabelsRead":true,"actualOpaqueLeavesNotInvented":true});
 let root_pin=hash(&root);Ok(Inventory{shapes,ports,carrier_by_shape,root,root_pin})
}
fn guard_name(s:&Value)->String{format!("shape_guard_{}",&hash(&value_shape(s))[..40])}
fn guard(s:&Value,functions:&mut BTreeMap<String,Value>)->R<String>{
 let s=value_shape(s);let name=guard_name(&s);if functions.contains_key(&name){return Ok(name);}
 let v=var("source_shape_value");
 let body=if unknown(&s){cn(json!(true))}
 else if s["nullable"]==true{let child=guard(&nonnull(&s),functions)?;iff(typed(v.clone(),"null"),cn(json!(true)),call(&child,v))}
 else{match s["kind"].as_str(){
  Some("union")=>{let mut branches=vec![];for a in s["variants"].as_array().into_iter().flatten(){branches.push(call(&guard(a,functions)?,v.clone()));}or(branches)}
  Some("record")=>{let mut branches=vec![];for(k,t)in s["fields"].as_object().into_iter().flatten(){let check=call(&guard(t,functions)?,get(v.clone(),&format!("/{}",esc(k))));branches.push(iff(present(v.clone(),k),check,cn(json!(t["optional"]==true))));}iff(typed(v.clone(),"object"),and(branches),cn(json!(false)))}
  Some("array")=>{let item=&s["item"];let body=if unknown(item){cn(json!(true))}else{let check=call(&guard(item,functions)?,var("source_shape_item"));json!({"op":"fold","value":v,"initial":cn(json!(true)),"itemName":"source_shape_item","indexName":"source_shape_index","accumulatorName":"source_shape_valid","body":and(vec![var("source_shape_valid"),check])})};iff(typed(var("source_shape_value"),"array"),body,cn(json!(false)))}
  _=>typed(v,base(&s).ok_or("E_TYPE: actual original structural guard kind")?),
 }};
 let function=json!({"parameters":["source_shape_value"],"body":body});
 functions.insert(name.clone(),function);Ok(name)
}
#[derive(Default)]
struct Batch{productions:Vec<(String,Value,BTreeMap<String,String>)>,functions:BTreeMap<String,Value>}
impl Batch{
 fn p(&mut self,t:&str,body:Value){self.productions.push((t.into(),body,BTreeMap::new()));}
 fn scoped(&mut self,t:&str,body:Value,scope:BTreeMap<String,String>){self.productions.push((t.into(),body,scope));}
 fn variable(&mut self,t:&str,name:&str){self.scoped(t,var(name),BTreeMap::from([(name.into(),t.into())]));}
 fn predicate(&mut self,s:&Value)->R<String>{guard(s,&mut self.functions)}
}
fn port_batch(port:&Value)->R<Batch>{
 let mut b=Batch::default();let name=port["actualOriginalRole"].as_str().ok_or("E_SCOPE: actual original source role")?;
 for shape in [&port["actualOriginalShape"],&port["actualOriginalObservedShapeAlternatives"]]{let Some(t)=sort(shape)else{continue;};
  let input=json!({"op":"input","path":format!("/{}",esc(name))});
  let body=if port["actualOriginalOptionalRole"]==true{iff(present(json!({"op":"input","path":""}),name),input,hole("original_optional_fallback",&t))}else{input};
  b.p(&t,body);
 }
 Ok(b)
}
fn shape_batch(s:&Value,carriers:&BTreeMap<String,Value>)->R<Batch>{
 let mut b=Batch::default();let Some(t)=sort(s)else{return Ok(b);};let coarse=base(s).unwrap_or("any");
 if t!=coarse{b.p(coarse,hole("erase_source_shape",&t));}
 let predicate=b.predicate(s)?;b.p("boolean",call(&predicate,hole("observed_shape_candidate","any")));
 if s["nullable"]==true{if let Some(nonnull)=sort(&nonnull(s)){b.p(&t,hole("nonnull_variant",&nonnull));}b.p(&t,cn(Value::Null));return Ok(b);}
 match s["kind"].as_str(){
  Some("union")=>{for v in s["variants"].as_array().into_iter().flatten(){if let Some(a)=sort(v){if a!=t{b.p(&t,hole("typed_source_variant",&a));}}}}
  Some("record")=>{
   let fields=s["fields"].as_object().ok_or("E_TYPE: observed source product fields")?;
   // Build large products as a tree of disjoint exact field groups, not
   // a fixed-arity all-fields production or fabricated schema.
   if fields.is_empty(){b.p(&t,cn(json!({})));}else if let Some((a,c))=pair_groups(s){if let(Some(a),Some(c))=(sort(&a),sort(&c)){b.p(&t,json!({"op":"merge","replace":false,"args":[hole("left_source_product",&a),hole("right_source_product",&c)]}));}}
   else if let Some((k,v))=fields.iter().next(){if let Some(kind)=sort(v){b.p(&t,json!({"op":"record","fields":{(k):hole("observed_field",&kind)}}));}
     else if unknown(v){b.p(&t,json!({"op":"record","fields":{(k):hole("opaque_original_value","any")}}));}
     if v["optional"]==true{b.p(&t,cn(json!({})));}}
   for(k,v)in fields{if v["optional"]==true{continue;}let child=sort(v).unwrap_or_else(||"any".into());b.p(&child,get(hole("source_product",&t),&format!("/{}",esc(k))));}
   b.p("integer",json!({"op":"length","value":hole("source_product",&t)}));b.p("array",json!({"op":"keys","value":hole("source_product",&t)}));
   if let Some(carrier)=carriers.get(&hash(s)){let ct=sort(carrier).ok_or("E_TYPE: generated original entry carrier")?;let item="shape_wire_original_entry";let i=var(item);
    b.p(&ct,json!({"op":"map","value":{"op":"entries","value":hole("source_record",&t)},"itemName":item,"indexName":"shape_wire_entry_index","body":{"op":"record","fields":{"key":{"op":"at","value":i,"key":cn(json!(0))},"value":{"op":"at","value":i,"key":cn(json!(1))}}}}));
    // Reconstruction preserves arbitrary entry keys and values. It cannot
    // promise every original required named field after a transformation.
    b.p("object",json!({"op":"object","entries":{"op":"map","value":hole("source_entries",&ct),"itemName":item,"indexName":"shape_wire_entry_index","body":{"op":"array","items":[get(var(item),"/key"),get(var(item),"/value")]}}}));
   }
  }
  Some("array")=>{
   b.p(&t,cn(json!([])));b.p("integer",json!({"op":"length","value":hole("source_collection",&t)}));b.p(&t,json!({"op":"concat","args":[hole("left_collection",&t),hole("right_collection",&t)]}));
   if let Some(item)=sort(&s["item"]){let name=format!("shape_item_{}",&hash(s)[..20]);let index=format!("shape_index_{}",&hash(s)[..20]);let scope=BTreeMap::from([(name.clone(),item.clone()),(index.clone(),"integer".into())]);b.variable(&item,&name);b.variable("integer",&index);
    b.p(&t,json!({"op":"array","items":[hole("source_element",&item)]}));b.p(&item,json!({"op":"at","value":hole("typed_collection",&t),"key":hole("source_index","integer")}));
    b.p(&t,json!({"op":"filter","value":hole("source_collection",&t),"itemName":name,"indexName":index,"body":bound("element_predicate","boolean",&scope)}));
   }
   // Unknown elements remain opaque; only proven outer container
   // operations appear before another original observation supplies type.
  }
  _=>{}
 }
 Ok(b)
}
fn pair_batch(source:&Value,target:&Value)->R<Batch>{
 let mut b=Batch::default();let(Some(st),Some(tt))=(sort(source),sort(target))else{return Ok(b);};
 if source["kind"]=="array"&&source["nullable"]!=true{if let Some(item)=sort(&source["item"]){
  let pin=hash(&json!([source,target]));let suffix=&pin[..20];let name=format!("shape_item_{suffix}");let index=format!("shape_index_{suffix}");let accumulator=format!("shape_accumulator_{suffix}");let scope=BTreeMap::from([(name.clone(),item.clone()),(index.clone(),"integer".into())]);b.variable(&item,&name);b.variable("integer",&index);
  if target["kind"]=="array"&&target["nullable"]!=true{if let Some(result)=sort(&target["item"]){b.p(&tt,json!({"op":"map","value":hole("source_sequence",&st),"itemName":name,"indexName":index,"body":bound("typed_element_transformation",&result,&scope)}));}}
  let mut folded=scope;folded.insert(accumulator.clone(),tt.clone());b.variable(&tt,&accumulator);
  b.p(&tt,json!({"op":"fold","value":hole("source_sequence",&st),"initial":hole("initial_original_role",&tt),"itemName":name,"indexName":index,"accumulatorName":accumulator,"body":bound("typed_accumulation",&tt,&folded)}));
 }}
 if source["kind"]=="union"||source["nullable"]==true{
  let variants=if source["nullable"]==true{vec![nonnull(source),json!({"kind":"null"})]}else{source["variants"].as_array().cloned().unwrap_or_default()};
  for arm in variants{let Some(at)=sort(&arm)else{continue;};let name=format!("source_shape_arm_{}",&hash(&json!([source,target,arm]))[..20]);let test=b.predicate(&arm)?;b.variable(&at,&name);
   let then_scope=BTreeMap::from([(name.clone(),at)]);
   b.p(&tt,json!({"op":"let","bindings":[{"name":name,"value":hole("original_sum_value",&st)}],"body":{"op":"if","condition":call(&test,var(&name)),"then":bound("guarded_original_variant",&tt,&then_scope),"else":hole("remaining_original_variant",&tt)}}));
  }
 }
 Ok(b)
}

/// Only an originally required outer collection contract can accept an
/// opaque collection shape; missing element evidence cannot satisfy a known
/// subtype, and ordinary exact native skill compatibility remains intact.
pub(super) fn structural_contract_only(source:&Value,target:&Value)->bool{
 if source["kind"]=="unobserved"||target["kind"]=="unobserved"||source["optional"]==true&&target["optional"]!=true||source["nullable"]==true&&target["nullable"]!=true{return false;}
 match target["kind"].as_str(){
  Some("array") if source["kind"]=="array"&&unknown(&target["item"])=>true,
  Some("record") if source["kind"]=="record"&&target["fields"].as_object().is_none_or(|m|m.is_empty())=>true,
  _=>false,
 }
}
fn add_batch(grammar:&mut Value,b:Batch,root:&Inventory,memory:u64,pins:&mut BTreeSet<String>,extent:&mut u64)->R<Result<usize,u64>>{
 let root_id=format!("original-source-role-representation:{}",root.root_pin);
 let mut functions=BTreeMap::new();for(name,v)in b.functions{if grammar["functions"].get(&name).is_some_and(|x|x!=&v){return Err("E_INTEGRITY: derived source shape predicate identity changed".into());}if grammar["functions"].get(&name).is_none(){functions.insert(name,v);}}
 let mut rows=vec![];let mut pending=BTreeSet::new();
 for(t,node,requires)in b.productions{let pin=hash(&json!([t,node,requires,root_id]));let id=format!("source-shaped-{}",&pin[..32]);if pins.contains(&id)||!pending.insert(id.clone()){continue;}
  let mut roots=vec![root_id.clone()];roots.extend(root.root["actualOriginalFitSourceTables"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.sort();roots.dedup();
  rows.push(json!({"id":id,"resultType":t,"template":node,"requires":requires,"sourceRoots":roots}));
 }
 let additional=engineering::resident_bytes(&json!([functions,rows]))?.saturating_mul(2);
 if extent.saturating_add(additional)>memory{return Ok(Err(extent.saturating_add(additional)));}
 let count=rows.len();grammar["functions"].as_object_mut().ok_or("E_TYPE: actual source grammar callable inventory")?.extend(functions);
 grammar["productions"].as_array_mut().ok_or("E_TYPE: actual source grammar productions")?.extend(rows);pins.extend(pending);
 *extent=extent.saturating_add(additional);Ok(Ok(count))
}
pub(super) fn advance(grammar:&Value,mapping:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let root=inventory(mapping,fit,c)?;let fit_digest=hash(fit);
 let mut v=if checkpoint.is_null(){json!({"schema":SCHEMA,"originalFitDigest":fit_digest,"originalSourceRepresentationDigest":root.root_pin,"grammarDigest":hash(grammar),"phase":"ports","at":0,"other":0,"actualAddedProductions":0})}else{checkpoint.clone()};
 if v["schema"]!=SCHEMA||v["originalFitDigest"]!=fit_digest||v["originalSourceRepresentationDigest"]!=root.root_pin||v["grammarDigest"]!=hash(grammar){return Err("E_REVISION: original source representation grammar scope changed".into());}
 let mut output=grammar.clone();let root_id=format!("original-source-role-representation:{}",root.root_pin);
 if output["sourceDigests"].get(&root_id).is_some_and(|v|v!=root.root_pin.as_str()){return Err("E_INTEGRITY: original role representation source digest changed".into());}
 output["sourceDigests"][root_id.as_str()]=json!(root.root_pin);
 for r in root.root["actualOriginalFitSourceTables"].as_array().into_iter().flatten(){if let Some(source)=r["sourceId"].as_str(){if output["sourceDigests"].get(source).is_some_and(|v|v!=&r["sourceSha256"]){return Err("E_INTEGRITY: source representation original fitting content changed".into());}output["sourceDigests"][source]=r["sourceSha256"].clone();}}
 let mut pins=output["productions"].as_array().ok_or("E_TYPE: acquired source grammar productions")?.iter().filter_map(|r|r["id"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut work=grant["steps"].as_u64().or_else(||grant["work"].as_u64()).unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let inventory_bytes=engineering::resident_bytes(&root.root)?.saturating_mul(3);let mut extent=engineering::resident_bytes(&output)?.saturating_mul(2).saturating_add(inventory_bytes);
 let sources=root.shapes.iter().filter(|s|s["kind"]=="array"&&!unknown(&s["item"])||s["kind"]=="union"||s["nullable"]==true).collect::<Vec<_>>();
 let mut added=0usize;let mut blocker=Value::Null;
 while work>0{
  stop(c)?;if extent>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":extent.saturating_add(1),"actualSourceShapeGrammarFrontierRetained":true});break;}let at=v["at"].as_u64().unwrap_or(u64::MAX)as usize;let other=v["other"].as_u64().unwrap_or(u64::MAX)as usize;
  let task=match v["phase"].as_str(){
   Some("ports")=>{if at>root.ports.len(){return Err("E_INTEGRITY: original role port representation position".into());}if at==root.ports.len(){v["phase"]=json!("shapes");v["at"]=json!(0);continue;}port_batch(&root.ports[at])?}
   Some("shapes")=>{if at>root.shapes.len(){return Err("E_INTEGRITY: original source shape representation position".into());}if at==root.shapes.len(){v["phase"]=json!("compositions");v["at"]=json!(0);v["other"]=json!(0);continue;}shape_batch(&root.shapes[at],&root.carrier_by_shape)?}
   Some("compositions")=>{if at>sources.len()||other>root.shapes.len(){return Err("E_INTEGRITY: source shape composition frontier position".into());}if at==sources.len(){v["phase"]=json!("complete");continue;}if other==root.shapes.len(){v["at"]=json!(at+1);v["other"]=json!(0);continue;}pair_batch(sources[at],&root.shapes[other])?}
   Some("complete")=>break,
   _=>return Err("E_INTEGRITY: native structural representation grammar frontier".into())
  };
  if extent>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":extent.saturating_add(1),"actualSourceShapeGrammarFrontierRetained":true});break;}
  let amount=match add_batch(&mut output,task,&root,memory,&mut pins,&mut extent)?{Ok(a)=>a,Err(required)=>{blocker=json!({"kind":"memory","minimumMemoryBytes":required,"actualSourceShapeGrammarFrontierRetained":true});break;}};

  work-=1;added+=amount;v["actualAddedProductions"]=json!(v["actualAddedProductions"].as_u64().unwrap_or(0).saturating_add(amount as u64));
  if v["phase"]=="compositions"{v["other"]=json!(other+1);}else{v["at"]=json!(at+1);}
 }
 let complete=v["phase"]=="complete";v["grammarDigest"]=json!(hash(&output));
 let study=json!({"actualOriginalSourceRepresentationDigest":root.root_pin,"actualOriginalSourceRepresentationRoot":root_id,"actualOriginalFitSourceTablePins":root.root["actualOriginalFitSourceTables"],"actualOriginalTypedRoleCount":root.ports.len(),"actualSourceDerivedShapeSortCount":root.shapes.len(),"actualOriginalStructuralCarrierCount":root.carrier_by_shape.len(),"actualNewNativeProductionCount":v["actualAddedProductions"],"actualSourceShapeGrammarFrontierComplete":complete,"actualCurrentGrammarIsNotQualification":true,"actualOpaqueLeafTypesRemainUnknown":true,"actualIndependentOutcomeLabelsRead":false,"actualNoPredeterminedShapeOrRoleCountCeiling":true,"externalEffectsAuthorized":false});
 let state=if complete{"acquired"}else if added>0{"yielded"}else{"suspended"};
 if blocker.is_null()&&!complete{blocker=json!({"kind":"work-grant","actualSourceShapeGrammarFrontierRetained":true});}
 Ok(json!({"state":state,"grammar":output,"checkpoint":if complete{Value::Null}else{v},"study":study,"blocker":blocker}))
}
