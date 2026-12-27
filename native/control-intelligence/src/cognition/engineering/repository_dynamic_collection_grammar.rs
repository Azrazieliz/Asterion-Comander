//! Typed variable-size collection representations inside the common program
//! search. These are language primitives, not task or solution families.
//! Original source and observed interface shapes supply element/role types;
//! new sequence, relation and string-keyed store layouts can then be carried
//! across independently synthesized loops. No output labels enter this code.
use super::*;
type R<T>=Result<T,String>;
#[derive(Clone)]struct Element{shape:Value,nominal:String,sequence:String,store:String}
fn element(shape:Value)->R<Element>{let pin=digest("control.repository.dynamic-element-shape",&shape)?;Ok(Element{shape,nominal:format!("repository-dynamic-item:{pin}"),sequence:format!("repository-dynamic-sequence:{pin}"),store:format!("repository-dynamic-string-store:{pin}")})}
fn seq(s:&Value)->Value{json!({"kind":"array","items":s})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn get(v:Value,p:&str)->Value{json!({"op":"get","value":v,"path":p})}
fn at(v:Value,k:Value)->Value{json!({"op":"at","value":v,"key":k})}
fn array(v:Vec<Value>)->Value{json!({"op":"array","items":v})}
fn cmp(op:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":op,"args":[a,z]})}
fn len(v:Value)->Value{json!({"op":"length","value":v})}
fn bind(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn unique_names(e:&Element,tag:&str)->(String,String){let p=&e.nominal[e.nominal.len()-16..];(format!("native_dynamic_{tag}_item_{p}"),format!("native_dynamic_{tag}_index_{p}"))}
fn local(b:&mut GrammarBuilder,name:&str,t:&str)->R<()>{b.add(t,var(name),&BTreeMap::from([(name.into(),t.into())]))}
fn field_atoms(shape:&Value,base:Value,requires:&BTreeMap<String,String>,b:&mut GrammarBuilder)->R<()>{
 if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{if source_projection::record_field_optional(shape,k){continue;}let next=get(base.clone(),&format!("/{}",escape(k)));b.add(&kind(v),next.clone(),requires)?;let e=element(v.clone())?;b.add(&e.nominal,next.clone(),requires)?;field_atoms(v,next,requires,b)?;}}
 if let Some(items)=shape.get("items"){let e=element(items.clone())?;b.add(&e.sequence,base,requires)?;}Ok(())
}
fn gather(shape:&Value,rows:&mut BTreeMap<String,Value>){if matches!(shape["kind"].as_str(),Some("record"|"array"|"integer"|"unsignedInteger"|"number"|"boolean"|"string"|"null")){rows.entry(shape.to_string()).or_insert_with(||shape.clone());}if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{if !source_projection::record_field_optional(shape,k){gather(v,rows);}}}if let Some(s)=shape.get("items"){gather(s,rows);}for s in shape["options"].as_array().into_iter().flatten(){gather(s,rows);}}
fn construct_item(shape:&Value,prefix:&str)->R<Value>{let e=element(shape.clone())?;if shape["kind"]=="record"{if let Some(fields)=shape["fields"].as_object(){if fields.keys().any(|k|source_projection::record_field_optional(shape,k)){return Ok(unbound(prefix,&element(shape.clone())?.nominal));}let mut rows=BTreeMap::new();for(k,v)in fields{rows.insert(k.clone(),unbound(&format!("{prefix}_{}",escape(k)),&element(v.clone())?.nominal));}return Ok(json!({"op":"record","fields":rows}));}}if shape["kind"]=="array"{return Ok(unbound(prefix,&element(shape["items"].clone())?.sequence));}Ok(unbound(prefix,&kind(&e.shape)))}
fn actual_paths(shape:&Value,path:&str,out:&mut Vec<(String,Value)>){out.push((path.into(),shape.clone()));if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{if !source_projection::record_field_optional(shape,k){actual_paths(v,&format!("{path}/{}",escape(k)),out);}}}}
fn implies(a:&Value,z:&Value)->bool{control_source_compiler::value_projection::implies(a,z).unwrap_or(false)}
fn enough(b:&GrammarBuilder)->bool{b.work<b.max_work&&b.bytes<b.limit}
fn compare_shapes(a:&Value,z:&Value)->bool{implies(a,z)||implies(z,a)}
fn dictionary_source(shape:&Value,value:&Value)->bool{shape["kind"]=="record"&&shape["additional"]==false&&shape["fields"].as_object().is_some_and(|fields|fields.values().all(|field|implies(field,value)))}
fn sequence_ops(e:&Element,b:&mut GrammarBuilder)->R<()>{
 let empty=BTreeMap::new();let collection=&e.sequence;let t=&e.nominal;let(item,index)=unique_names(e,"seq");let item_scope=BTreeMap::from([(item.clone(),t.clone()),(index.clone(),"integer".into())]);
 if !e.shape["fields"].as_object().is_some_and(|fields|fields.keys().any(|k|source_projection::record_field_optional(&e.shape,k))){b.add(t,construct_item(&e.shape,"item_constructor")?,&empty)?;}
 if matches!(e.shape["kind"].as_str(),Some("record"|"array")){b.add(&kind(&e.shape),unbound("typed_item",t),&empty)?;}
 b.add(collection,constant(json!([])),&empty)?;
 b.add(collection,array(vec![unbound("item",t)]),&empty)?;
 b.add(collection,json!({"op":"concat","args":[unbound("first",collection),unbound("second",collection)]}),&empty)?;
 b.add("array",unbound("typed_sequence",collection),&empty)?;
 b.add("integer",len(unbound("sequence",collection)),&empty)?;
 let indexed=at(unbound("sequence",collection),unbound("index","integer"));b.add(t,indexed.clone(),&empty)?;b.add(&kind(&e.shape),indexed,&empty)?;
 b.add("boolean",cmp("in",unbound("member",t),unbound("sequence",collection)),&empty)?;
 local(b,&item,t)?;b.add(&kind(&e.shape),var(&item),&BTreeMap::from([(item.clone(),t.clone())]))?;local(b,&index,"integer")?;field_atoms(&e.shape,var(&item),&BTreeMap::from([(item.clone(),t.clone())]),b)?;
 b.add(collection,json!({"op":"filter","value":unbound("source",collection),"itemName":item,"indexName":index,"body":hole("predicate","boolean",&item_scope)}),&empty)?;
 b.add(collection,json!({"op":"map","value":unbound("source",collection),"itemName":item,"indexName":index,"body":hole("new_item",t,&item_scope)}),&empty)?;
 // Explicit index-based selection and replacement are ordinary structural
 // primitives. Bounds/error behavior comes from the actual native VM.
 let replacement=format!("native_new_value_{}",&t[t.len()-16..]);let position=format!("native_target_index_{}",&t[t.len()-16..]);
 let map=json!({"op":"map","value":unbound("source",collection),"itemName":item,"indexName":index,"body":{"op":"if","condition":cmp("eq",var(&index),var(&position)),"then":var(&replacement),"else":var(&item)}});
 b.add(collection,bind(&position,unbound("position","integer"),bind(&replacement,hole("replacement",t,&BTreeMap::from([(position.clone(),"integer".into())])),map)),&empty)?;
 Ok(())
}
fn store_ops(e:&Element,b:&mut GrammarBuilder)->R<()>{
 let empty=BTreeMap::new();let map=&e.store;let t=&e.nominal;let(item,index)=unique_names(e,"store_entry");
 let key=format!("native_store_key_{}",&t[t.len()-16..]);let key_scope=BTreeMap::from([(key.clone(),"string".into())]);local(b,&key,"string")?;
 b.add(map,constant(json!({})),&empty)?;b.add("object",unbound("typed_store",map),&empty)?;
 let pair=array(vec![unbound("key","string"),unbound("value",t)]);let singleton=json!({"op":"object","entries":array(vec![pair])});
 b.add(map,singleton,&empty)?;
 // Both strict insertion and explicit overwrite are separate semantics.
 // Search must select the mechanism justified by its current source fit.
 for replace in [false,true]{b.add(map,json!({"op":"merge","replace":replace,"args":[unbound("before",map),unbound("changes",map)]}),&empty)?;}
 let lookup=at(unbound("store",map),unbound("key","string"));b.add(t,lookup.clone(),&empty)?;b.add(&kind(&e.shape),lookup,&empty)?;
 b.add("boolean",cmp("in",unbound("key","string"),json!({"op":"keys","value":unbound("store",map)})),&empty)?;
 b.add("integer",len(unbound("store",map)),&empty)?;
 let strings=element(json!({"kind":"string"}))?;b.add(&strings.sequence,json!({"op":"keys","value":unbound("store",map)}),&empty)?;
 // Removal is expressed through exact native object entry semantics and a
 // key predicate, not privileged mutable state or an external data store.
 let filtered=json!({"op":"filter","value":{"op":"entries","value":unbound("store",map)},"itemName":item,"indexName":index,"body":json!({"op":"not","value":cmp("in",at(var(&item),constant(json!(0))),array(vec![var(&key)]))})});
 b.add(map,bind(&key,unbound("key","string"),json!({"op":"object","entries":filtered})),&empty)?;
 // Total lookup with a separately searched default. Key and map are
 // evaluated once; absent-key behavior does not accidentally call at().
 let held=format!("native_store_lookup_{}",&t[t.len()-16..]);let hit=cmp("in",var(&key),json!({"op":"keys","value":var(&held)}));
 let value=json!({"op":"if","condition":hit,"then":at(var(&held),var(&key)),"else":hole("absent",t,&key_scope)});
 let total_lookup=bind(&held,unbound("store",map),bind(&key,unbound("key","string"),value));b.add(t,total_lookup.clone(),&empty)?;b.add(&kind(&e.shape),total_lookup,&empty)?;
 Ok(())
}
fn relation_ops(pair:&Element,key_shape:&Value,value_shape:&Value,b:&mut GrammarBuilder)->R<()>{
 let empty=BTreeMap::new();let key=element(key_shape.clone())?;let value=element(value_shape.clone())?;let seq=&pair.sequence;let(item,index)=unique_names(pair,"relation");let sought=format!("native_relation_key_{}",&pair.nominal[pair.nominal.len()-16..]);
 let filtered=|equal:bool|{let matched=cmp("in",get(var(&item),"/key"),array(vec![var(&sought)]));json!({"op":"filter","value":unbound("relation",seq),"itemName":item,"indexName":index,"body":if equal{matched}else{json!({"op":"not","value":matched})}})};
 b.add(seq,bind(&sought,unbound("key",&key.nominal),filtered(true)),&empty)?;
 b.add(seq,bind(&sought,unbound("key",&key.nominal),filtered(false)),&empty)?;
 let new=array(vec![json!({"op":"record","fields":{"key":var(&sought),"value":unbound("value",&value.nominal)}})]);
 b.add(seq,bind(&sought,unbound("key",&key.nominal),json!({"op":"concat","args":[filtered(false),new]})),&empty)?;
 let found=format!("native_relation_found_{}",&pair.nominal[pair.nominal.len()-16..]);let body=json!({"op":"if","condition":cmp("gt",len(var(&found)),constant(json!(0))),"then":get(at(var(&found),constant(json!(0))),"/value"),"else":unbound("absent",&value.nominal)});
 let total=bind(&sought,unbound("key",&key.nominal),bind(&found,filtered(true),body));b.add(&value.nominal,total.clone(),&empty)?;b.add(&kind(&value.shape),total,&empty)?;
 b.add("boolean",bind(&sought,unbound("key",&key.nominal),cmp("gt",len(filtered(true)),constant(json!(0)))),&empty)?;
 // Explicit reversible representation candidates: string-keyed records
 // and typed rows. The VM's computed object operation rejects duplicate
 // raw keys, so a nonunique relation is never silently collapsed.
 if key_shape["kind"]=="string"{
  let pair_values=json!({"op":"map","value":unbound("relation",seq),"itemName":item,"indexName":index,"body":array(vec![get(var(&item),"/key"),get(var(&item),"/value")])});
  b.add(&value.store,json!({"op":"object","entries":pair_values}),&empty)?;
  let raw_item=format!("native_relation_store_entry_{}",&pair.nominal[pair.nominal.len()-16..]);
  let entries=json!({"op":"map","value":{"op":"entries","value":unbound("store",&value.store)},"itemName":raw_item,"indexName":index,"body":{"op":"record","fields":{"key":at(var(&raw_item),constant(json!(0))),"value":at(var(&raw_item),constant(json!(1)))}}});
  b.add(seq,entries,&empty)?;
 }
 Ok(())
}
fn carried_loop(collection:&Element,state_type:&str,is_store:bool,b:&mut GrammarBuilder)->R<()>{
 let empty=BTreeMap::new();let(item,index)=unique_names(collection,if is_store{"store_fold"}else{"seq_fold"});let acc=format!("native_collection_carry_{}_{}",&collection.nominal[collection.nominal.len()-12..],&state_type[state_type.len()-12..]);
 let scope=BTreeMap::from([(item.clone(),collection.nominal.clone()),(index.clone(),"integer".into()),(acc.clone(),state_type.into())]);
 local(b,&item,&collection.nominal)?;b.add(&kind(&collection.shape),var(&item),&BTreeMap::from([(item.clone(),collection.nominal.clone())]))?;local(b,&index,"integer")?;local(b,&acc,state_type)?;
 field_atoms(&collection.shape,var(&item),&BTreeMap::from([(item.clone(),collection.nominal.clone())]),b)?;
 b.add(state_type,json!({"op":"fold","value":unbound("original_sequence",&collection.sequence),"initial":unbound("initial",state_type),"itemName":item,"indexName":index,"accumulatorName":acc,"body":hole("next_dynamic_state",state_type,&scope)}),&empty)
}
fn iteration(state_type:&str,b:&mut GrammarBuilder)->R<()>{
 let empty=BTreeMap::new();let suffix=&state_type[state_type.len()-18..];let state=format!("native_dynamic_while_state_{suffix}");let index=format!("native_dynamic_while_index_{suffix}");let done=format!("native_dynamic_while_done_{suffix}");let scope=BTreeMap::from([(state.clone(),state_type.into()),(index.clone(),"integer".into())]);
 local(b,&state,state_type)?;local(b,&index,"integer")?;
 let raw=json!({"op":"iterate","stateName":state,"indexName":index,"initial":unbound("initial",state_type),"maximum":unbound("resource_bound","integer"),"condition":hole("condition","boolean",&scope),"body":hole("next_dynamic_state",state_type,&scope)});
 b.add(state_type,bind(&done,raw,json!({"op":"assert","condition":get(var(&done),"/complete"),"code":"E_ORIGINAL_SYNTHESIZED_LOOP_DID_NOT_TERMINATE","value":get(var(&done),"/state")})),&empty)
}
/// Separate memory/work share so collection hypotheses cannot consume the
/// whole existing control grammar budget. Deferred candidates remain visible.
pub(super) fn augment(input:&Value,output:&Value,donors:&[Donor],latent:&[Value],roots:Vec<String>,existing:&BTreeSet<String>,work:u64,memory:u64,c:&AtomicBool)->R<(Vec<Value>,Value)>{
 let mut types=BTreeMap::new();gather(input,&mut types);gather(output,&mut types);for d in donors{gather(&d.return_shape,&mut types);for(_,t)in &d.names{gather(t,&mut types);}}
 // Exact JSON record property identity is a string role even when no
 // original operation accepts a standalone string argument.
 if types.values().any(|s|s["kind"]=="record"){let text=json!({"kind":"string"});types.entry(text.to_string()).or_insert(text);}
 let original_types=types.keys().cloned().collect::<BTreeSet<_>>();for s in latent{gather(s,&mut types);}
 let mut elements=types.values().cloned().map(element).collect::<R<Vec<_>>>()?;
 // Exact collection item shapes come first, then source output-compatible
 // roles, then other original and latent element shapes.
 let mut actual_items=BTreeSet::new();for s in types.values(){if let Some(i)=s.get("items"){actual_items.insert(i.to_string());}}
 elements.sort_by_key(|e|(std::cmp::Reverse(actual_items.contains(&e.shape.to_string())),std::cmp::Reverse(compare_shapes(&e.shape,output)),std::cmp::Reverse(original_types.contains(&e.shape.to_string())&&matches!(e.shape["kind"].as_str(),Some("integer"|"unsignedInteger"|"string"|"boolean"))),std::cmp::Reverse(original_types.contains(&e.shape.to_string())),e.shape.to_string()));
 let key_roles=elements.iter().filter(|e|matches!(e.shape["kind"].as_str(),Some("integer"|"unsignedInteger"|"string"|"boolean"))).map(|e|e.shape.clone()).collect::<Vec<_>>();
 let allow_strings=key_roles.iter().any(|v|v["kind"]=="string");
 let total_work=work.max(1);let mut b=GrammarBuilder{rows:vec![],roots,seen:existing.clone(),bytes:0,limit:memory,work:0,max_work:(total_work/2).max(1),pending:0};let empty=BTreeMap::new();
 let mut paths=vec![];actual_paths(input,"",&mut paths);let mut introduced=vec![];let mut processed=0usize;let mut relations=vec![];
 // Round-robin base representations and their original source producers.
 for e in &elements{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native dynamic collection representations".into());}if !enough(&b){break;}
 sequence_ops(e,&mut b)?;
 for(path,shape)in &paths{let expression=json!({"op":"input","path":path});if implies(shape,&e.shape){b.add(&e.nominal,expression.clone(),&empty)?;}if implies(shape,&seq(&e.shape)){b.add(&e.sequence,expression.clone(),&empty)?;}if dictionary_source(shape,&e.shape){b.add(&e.store,expression,&empty)?;}}
 for d in donors{let item=implies(&d.return_shape,&e.shape);let collection=implies(&d.return_shape,&seq(&e.shape));let store=dictionary_source(&d.return_shape,&e.shape);if !item&&!collection&&!store{continue;}let mut n=0;let args=source_operand_templates(&donor_input_contract(d),&mut n).0;for arg in args{let expression=source_call(d,arg)?;if item{b.add(&e.nominal,expression.clone(),&empty)?;}if collection{b.add(&e.sequence,expression.clone(),&empty)?;}if store{b.add(&e.store,expression,&empty)?;}}}
 if allow_strings{store_ops(e,&mut b)?;}
 iteration(&e.sequence,&mut b)?;if allow_strings{iteration(&e.store,&mut b)?;}
 introduced.push(json!({"actualElementShape":e.shape,"actualNominalSequenceRole":e.sequence,"actualComputedStringStoreRole":if allow_strings{json!(e.store)}else{Value::Null},"actualNewRepresentationBehaviorEstablished":false}));processed+=1;}
 // Cross-shape operations are introduced only after both source and target
 // element types have an admitted grammar role. Generate fair diagonal
 // schedules rather than a full Cartesian-product allocation.
 b.max_work=(total_work.saturating_mul(3)/4).max(b.work).max(1);let admitted=&elements[..processed];let mut scheduled=0u64;let mut possible=0u64;for i in 0..admitted.len(){possible=possible.saturating_add(i as u64+1);}
 'cross:for diagonal in 0..admitted.len().saturating_mul(2){for i in 0..=diagonal{let j=diagonal-i;if i>=admitted.len()||j>=admitted.len(){continue;}if !enough(&b){break 'cross;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native typed collection composition".into());}let source=&admitted[i];let target=&admitted[j];let(item,index)=unique_names(source,"map");let scope=BTreeMap::from([(item.clone(),source.nominal.clone()),(index.clone(),"integer".into())]);local(&mut b,&item,&source.nominal)?;b.add(&kind(&source.shape),var(&item),&BTreeMap::from([(item.clone(),source.nominal.clone())]))?;local(&mut b,&index,"integer")?;field_atoms(&source.shape,var(&item),&BTreeMap::from([(item.clone(),source.nominal.clone())]),&mut b)?;
 b.add(&target.sequence,json!({"op":"map","value":unbound("source",&source.sequence),"itemName":item,"indexName":index,"body":hole("projection",&target.nominal,&scope)}),&empty)?;
 carried_loop(source,&target.sequence,false,&mut b)?;if allow_strings{carried_loop(source,&target.store,true,&mut b)?;}scheduled+=1;}}
 // Arbitrary finite typed key-value relations support non-string keys
 // without coercing them into JSON object property names. Their key and
 // value layouts derive from actual current source role types.
 b.max_work=total_work;let mut relation_examined=0u64;'relations:for diagonal in 0..key_roles.len().saturating_add(admitted.len()){for k in 0..=diagonal{let v=diagonal-k;if k>=key_roles.len()||v>=admitted.len(){continue;}if !enough(&b){break 'relations;}let key=&key_roles[k];let value=&admitted[v];if !admitted.iter().any(|e|e.shape==*key){continue;}let pair=element(json!({"kind":"record","fields":{"key":key,"value":value.shape},"additional":false}))?;
 sequence_ops(&pair,&mut b)?;relation_ops(&pair,key,&value.shape,&mut b)?;carried_loop(value,&pair.sequence,false,&mut b)?;iteration(&pair.sequence,&mut b)?;
 relations.push(json!({"actualKeyShape":key,"actualValueShape":value.shape,"actualDynamicPairLayout":pair.shape,"actualNominalRelationRole":pair.sequence,"actualIndependentBehaviorEstablished":false}));relation_examined+=1;}}
 let report=json!({"actualOriginalAndLatentElementTypes":elements.len(),"actualIntroducedDynamicLayoutHypotheses":introduced,"actualIntroducedKeyValueRelationLayouts":relations,"actualExaminedTypedCollectionCombinations":scheduled,"actualPotentialTypedCollectionCombinations":admitted.len().saturating_mul(admitted.len()),"actualExaminedTypedRelations":relation_examined,"actualPotentialTypedRelationCombinations":key_roles.len().saturating_mul(admitted.len()),"actualPotentialElementPairsLowerBound":possible,"actualDeferredDynamicProductionCountLowerBound":b.pending,"actualDynamicGrammarInventoryIncomplete":processed<elements.len()||scheduled<(admitted.len().saturating_mul(admitted.len())as u64)||relation_examined<(key_roles.len().saturating_mul(admitted.len())as u64)||b.pending>0,"actualAdmittedDynamicGrammarProductions":b.work,"actualApproximateDynamicGrammarBytes":b.bytes,"actualPersistentHostStateOrAuthorityGranted":false,"actualOriginalIndependentEvaluationOpened":false});
 Ok((b.rows,report))
}
