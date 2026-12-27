//! Schema-directed higher-order grammar for new state/control mechanisms.
//! Complete input, output and reviewed donor schemas supply state hypotheses;
//! lexical condition, update, transition and result expressions are searched,
//! not taken from a domain-specific implementation. Every realized loop is
//! bounded by a searched original-input-derived expression and must finish.
use super::*;
#[path="repository_latent_state_types.rs"] mod latent_state_types;
#[path="repository_dynamic_collection_grammar.rs"] mod dynamic_collections;
fn hole(id:&str,t:&str,scope:&BTreeMap<String,String>)->Value{json!({"$hole":id,"type":t,"bind":scope})}
fn unbound(id:&str,t:&str)->Value{hole(id,t,&BTreeMap::new())}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn kind(s:&Value)->String{grammar_type(s)}
fn states(s:&Value,rows:&mut BTreeMap<String,Value>){if let Some(k)=s["kind"].as_str(){if k=="record"||k=="array"||matches!(k,"integer"|"number"|"boolean"|"string"){
 rows.entry(s.to_string()).or_insert_with(||s.clone());}if let Some(f)=s["fields"].as_object(){for v in f.values(){states(v,rows);}}if k=="array"{states(&s["items"],rows);}}}
fn state_type(s:&Value)->Result<String,String>{Ok(format!("repository-carried-state-{}",&digest("control.repository.control-state-shape",s)?[..20]))}
fn field_projection(s:&Value,p:&str,rows:&mut Vec<(String,String)>){if let Some(f)=s["fields"].as_object(){for(k,t)in f{if !source_projection::record_field_optional(s,k){let path=format!("{p}/{}",escape(k));rows.push((path.clone(),kind(t)));field_projection(t,&path,rows);}}}}
fn record_body(s:&Value,scope:&BTreeMap<String,String>)->Value{let mut n=0usize;fn lower(s:&Value,n:&mut usize,scope:&BTreeMap<String,String>)->Value{if let Some(f)=s["fields"].as_object(){if s["kind"]=="record"{return json!({"op":"record","fields":f.iter().map(|(k,t)|(k.clone(),lower(t,n,scope))).collect::<BTreeMap<_,_>>()});}}let id=format!("state_field_{}",*n);*n+=1;hole(&id,&kind(s),scope)}lower(s,&mut n,scope)}
struct GrammarBuilder{rows:Vec<Value>,roots:Vec<String>,seen:BTreeSet<String>,bytes:u64,limit:u64,work:u64,max_work:u64,pending:u64}
impl GrammarBuilder{fn add(&mut self,ty:&str,template:Value,requires:&BTreeMap<String,String>)->Result<(),String>{let signature=digest("control.repository.native-control-production",&json!([ty,template,requires]))?;if !self.seen.insert(signature.clone()){return Ok(());}let row=json!({"id":signature,"resultType":ty,"template":template,"requires":requires,"sourceRoots":self.roots});let bytes=row.to_string().len()as u64*4;if self.work>=self.max_work||self.bytes.saturating_add(bytes)>self.limit{self.pending+=1;return Ok(());}self.bytes+=bytes;self.work+=1;self.rows.push(row);Ok(())}}
/// Distinct state shapes receive nominal search roles even though the
/// interpreter representation is ordinary portable records/scalars/arrays.
/// A typed transition cannot satisfy another state's role by generic shape
/// alone; the eventual original-source replay still checks actual behavior.
pub(super) fn augment(prior:&Value,input:&Value,output:&Value,donors:&[Donor],source_root:&str,fit_pin:&str,steps:u64,memory:u64,c:&AtomicBool)->Result<(Value,Value),String>{
 let mut schemas=BTreeMap::new();states(input,&mut schemas);states(output,&mut schemas);for d in donors{states(&d.return_shape,&mut schemas);for(_,t)in &d.names{states(t,&mut schemas);}if needs_observed_port_guard(d){states(&donor_input_contract(d),&mut schemas);}}
 let (latent,latent_report)=latent_state_types::derive(input,output,donors,&schemas,(steps/8).max(1),memory,c)?;
 let mut observed=schemas.values().collect::<Vec<_>>();observed.sort_by_key(|s|(std::cmp::Reverse(usize::from(**s==*output)),std::cmp::Reverse(usize::from(s["kind"]=="record")),s.to_string()));
 let mut ordered=vec![];let mut observed=observed.into_iter();let mut latent_iter=latent.iter();loop{let a=observed.next();let z=latent_iter.next();if a.is_none()&&z.is_none(){break;}if let Some(v)=a{ordered.push(v);}if let Some(v)=z{ordered.push(v);}}
 let scope_root=format!("original-repository-control-state-schema:{fit_pin}");let roots=std::iter::once(source_root.to_owned()).chain(std::iter::once(scope_root.clone())).chain(donors.iter().map(|d|d.root.clone())).collect::<BTreeSet<_>>().into_iter().collect();let mut roots:Vec<String>=roots;if let Some(source_roots)=prior["sourceDigests"].as_object(){roots.extend(source_roots.keys().filter(|k|k.starts_with("owned-wp09-pure-language:")).cloned());}roots.sort();roots.dedup();
 // The existing shared search refinement appends grammar productions.
 // Previously admitted exact production identities cost no additional
 // construction quantum, so a same-sized renewed grant can reach the
 // deferred structural alternatives rather than rebuild its old prefix.
 let mut prior_ids=BTreeSet::new();for row in prior["productions"].as_array().into_iter().flatten(){if let Some(id)=row["id"].as_str(){prior_ids.insert(id.to_owned());}prior_ids.insert(digest("control.repository.native-control-production",&json!([row["resultType"],row["template"],row["requires"]]))?);}
 let dynamic_work=(steps/3).max(1);let (dynamic_rows,dynamic_report)=dynamic_collections::augment(input,output,donors,&latent,roots.clone(),&prior_ids,dynamic_work,memory/24,c)?;
 let mut b=GrammarBuilder{rows:vec![],roots,seen:prior_ids,bytes:0,limit:memory/8,work:0,max_work:steps.saturating_sub(dynamic_work).max(1),pending:0};let empty=BTreeMap::new();let mut considered=0usize;for s in ordered{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native repository control grammar".into());}let nominal=state_type(s)?;let base=kind(s);let state=format!("native_state_{}",&nominal[nominal.len()-20..]);let index=format!("native_iteration_{}",&nominal[nominal.len()-20..]);let scope=BTreeMap::from([(state.clone(),nominal.clone()),(index.clone(),"integer".into())]);
  // The initializer and transition are independent effect-free holes. Exact
  // record fields and operand shapes derive from original source declarations.
  if s["kind"]=="record"{b.add(&nominal,record_body(s,&empty),&empty)?;}else{b.add(&nominal,unbound("initial_value",&base),&empty)?;}
  b.add(&nominal,var(&state),&BTreeMap::from([(state.clone(),nominal.clone())]))?;
  if let Some(fields)=s["fields"].as_object(){if fields.keys().all(|k|!source_projection::record_field_optional(s,k)){
   let state_requires=BTreeMap::from([(state.clone(),nominal.clone())]);
   for (changed,shape) in fields{let updated=fields.keys().map(|key|(key.clone(),if key==changed{unbound("new_register_value",&kind(shape))}else{json!({"op":"get","value":var(&state),"path":format!("/{}",escape(key))})})).collect::<BTreeMap<_,_>>();
    b.add(&nominal,json!({"op":"record","fields":updated}),&state_requires)?;
   }
  }}
  b.add(&base,var(&state),&BTreeMap::from([(state.clone(),nominal.clone())]))?;
  b.add("integer",var(&index),&BTreeMap::from([(index.clone(),"integer".into())]))?;
  let mut projections=vec![];field_projection(s,"",&mut projections);for(path,ty)in &projections{b.add(ty,json!({"op":"get","value":var(&state),"path":path}),&BTreeMap::from([(state.clone(),nominal.clone())]))?;}
  // Every synthesized state transition can be a new record construction,
  // reuse the old state, or choose strictly between two valid state values.
  b.add(&nominal,json!({"op":"if","condition":unbound("test","boolean"),"then":unbound("true_state",&nominal),"else":unbound("false_state",&nominal)}),&empty)?;
  let raw=json!({"op":"iterate","stateName":state,"indexName":index,"initial":unbound("initial",&nominal),"maximum":unbound("resource_bound","integer"),"condition":hole("continue_condition","boolean",&scope),"body":hole("next_state",&nominal,&scope)});
  let done=format!("native_completed_{}",&nominal[nominal.len()-20..]);let completed=json!({"op":"let","bindings":[{"name":done,"value":raw}],"body":{"op":"assert","condition":{"op":"get","value":var(&done),"path":"/complete"},"code":"E_ORIGINAL_SYNTHESIZED_LOOP_DID_NOT_TERMINATE","value":{"op":"get","value":var(&done),"path":"/state"}}});
  b.add(&base,completed.clone(),&empty)?;if base=="object"{for(path,ty)in &projections{b.add(ty,json!({"op":"get","value":completed,"path":path}),&empty)?;}}
  // Lexically scoped folds can carry precisely the same state and compose
  // with the data-dependent iterate or another fold. Actual input and donor
  // observed sequence shapes determine item types; no particular task family.
  let items=schemas.values().filter(|v|v["kind"]=="array").map(|v|&v["items"]);for item in items{let item_type=kind(item);let item_pin=digest("control.repository.control-item-shape",item)?;let item_name=format!("native_item_{}",&item_pin[..16]);let mut fold_scope=scope.clone();fold_scope.insert(item_name.clone(),item_type.clone());b.add(&item_type,var(&item_name),&BTreeMap::from([(item_name.clone(),item_type.clone())]))?;let mut item_fields=vec![];field_projection(item,"",&mut item_fields);for(path,t)in item_fields{b.add(&t,json!({"op":"get","value":var(&item_name),"path":path}),&BTreeMap::from([(item_name.clone(),item_type.clone())]))?;}
   let fold=json!({"op":"fold","value":unbound("original_sequence","array"),"initial":unbound("initial",&nominal),"itemName":item_name,"indexName":index,"accumulatorName":state,"body":hole("next_state",&nominal,&fold_scope)});
   b.add(&base,fold.clone(),&empty)?;if base=="object"{for(path,ty)in &projections{b.add(ty,json!({"op":"get","value":fold,"path":path}),&empty)?;}}
   if b.work>=b.max_work||b.bytes>=b.limit{break;}
  }
  considered+=1;if b.work>=b.max_work||b.bytes>=b.limit{break;}
 }
 let mut grammar=prior.clone();let productions=grammar["productions"].as_array_mut().ok_or("E_SCHEMA: native original source production inventory")?;let mut existing=productions.iter().map(|p|json!([p["resultType"],p["template"],p["requires"]]).to_string()).collect::<BTreeSet<_>>();for row in b.rows.into_iter().chain(dynamic_rows){if existing.insert(json!([row["resultType"],row["template"],row["requires"]]).to_string()){productions.push(row);}}
 // The stable source pin concerns exact original observed/source types,
 // not how many speculative state representations fit one work grant.
 // A resumed exact source-scoped grammar retains its already admitted pin.
 if grammar["sourceDigests"][scope_root.as_str()].is_null(){grammar["sourceDigests"][scope_root.as_str()]=json!(digest("control.repository.control-shape-evidence",&json!({"source":source_root,"fit":fit_pin,"shapes":schemas}))?);}
 Ok((grammar,json!({"actualOriginalTypedStateShapeCount":schemas.len(),"actualLatentStateRepresentationSearch":latent_report,"actualDynamicCollectionMechanismGrammar":dynamic_report,"actualNewCandidateStateShapeCount":latent.len(),"actualStateShapesConsidered":considered,"actualIntroducedLexicalControlProductions":b.work,"actualApproximateGrammarMemoryBytes":b.bytes,"actualDeferredControlProductionCountLowerBound":b.pending,"actualControlGrammarInventoryIncomplete":considered<schemas.len()+latent.len()||b.pending>0||dynamic_report["actualDynamicGrammarInventoryIncomplete"]==true,"actualLoopTerminationRequired":true,"actualOriginalIndependentEvaluationOpened":false})))
}
