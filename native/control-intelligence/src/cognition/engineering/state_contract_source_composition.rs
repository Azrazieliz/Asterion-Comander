//! Compose exact original callable dependencies into one atomic durable operation.
//! The original ordered source declarations establish the graph; typed ports
//! establish value flow. Intermediate state never reaches the host journal.
use super::*;

struct Produced { stage:usize, field:String, shape:Value }

fn compatible_binding(input:&str, output:&str)->bool {
 if input==output {return true;}
 let (a,t)=role(input);let (z,u)=role(output);
 !a.is_empty()&&a==z&&t==TimeRole::Before&&u==TimeRole::After
}

// Only accept explicitly ordered source calls, not arbitrary name mentions.
fn ordered_symbols(text:&str,first:&str,catalog:&[Owned])->Result<Vec<String>,Value>{
 let rows=token_rows(text);
 let Some(start)=rows.iter().position(|(_,_,w)|matches!(w.as_str(),"uses"|"calls"|"invokes"|"delegates"))else{return Ok(vec![first.to_owned()]);};
 let mut i=start+1;if rows.get(i).is_some_and(|r|r.2=="to"){i+=1;}
 if rows.get(i).is_none_or(|(a,z,_)|&text[*a..*z]!=first){return Err(json!({"actualOriginalOrderedSourceCallUnresolved":text}));}
 let mut symbols=vec![first.to_owned()];i+=1;
 while i<rows.len(){
  if rows[i].2=="and"&&rows.get(i+1).is_some_and(|r|r.2=="then"){i+=1;}
  if rows[i].2!="then" {
   // Single calls retain the existing original interpretation only when
   // no additional exact source identity or sequence marker is present.
   if symbols.len()==1&&!rows[i..].iter().any(|(a,z,w)|w=="then"||catalog.iter().any(|o|source_name(o)==&text[*a..*z])){break;}
   return Err(json!({"actualOriginalSourceCompositionOrderingOrRemainingClauseUnresolved":&text[rows[i].0..]}));
  }
  i+=1;
  if rows.get(i).is_some_and(|r|matches!(r.2.as_str(),"uses"|"calls"|"invokes"|"delegates")){i+=1;if rows.get(i).is_some_and(|r|r.2=="to"){i+=1;}}
  let Some((a,z,_))=rows.get(i)else{return Err(json!({"actualOriginalSourceCompositionMissingSuccessor":text}));};
  symbols.push(text[*a..*z].to_owned());i+=1;
 }
 Ok(symbols)
}

pub(super) fn acquire(cl:&Clause,objective:&str,first:&str,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Option<Result<ConstructiveOperation,Value>>,String>{
 let original=&objective[cl.span.0..cl.span.1];
 let symbols=match ordered_symbols(original,first,catalog){Ok(v)=>v,Err(e)=>return Ok(Some(Err(e)))};
 if symbols.len()<2{return Ok(None);}
 let mut defs=BTreeMap::new();let mut external=BTreeMap::<String,Value>::new();let mut available=BTreeMap::<String,Produced>::new();let mut bindings=vec![];let mut evidence=vec![];
 for (stage,symbol) in symbols.iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original durable source dependency construction".into());}
  let candidates=catalog.iter().filter(|o|source_name(o)==symbol&&analysis::pure_closed(&o.port.program).is_ok()).collect::<Vec<_>>();
  if candidates.len()!=1{return Ok(Some(Err(json!({"actualOriginalOrderedStage":stage,"actualSourceSymbol":symbol,"actualOriginalSourceAlternatives":candidates.iter().map(|o|owned_row(o)).collect::<Vec<_>>()}))));}
  let source=candidates[0];let ins=&source.port.signature["inputProjection"]["shape"];let outs=&source.port.signature["returnProjection"]["shape"];
  let (Some(inputs),Some(outputs))=(ins["fields"].as_object(),outs["fields"].as_object())else{return Ok(Some(Err(json!({"actualOriginalSourceStageNamedTypedInterfaceUnresolved":symbol}))));};
  let mut args=BTreeMap::new();let mut origins=BTreeMap::new();let mut consumed=BTreeSet::new();
  for (name,shape) in inputs{
   b.spend(1,1)?;
   if source_projection::record_field_optional(ins,name)||shape["kind"]=="any"{return Ok(Some(Err(json!({"actualOriginalSourceStageInputTypeUnresolved":name,"actualOriginalSourceStage":symbol}))));}
   let candidates=available.values().filter(|p|compatible_binding(name,&p.field)).collect::<Vec<_>>();
   if candidates.len()>1{return Ok(Some(Err(json!({"actualOriginalOrderedSourceStageAmbiguousInput":name,"actualOriginalSourceStage":symbol,"actualSourceAlternatives":candidates.iter().map(|p|json!({"stage":p.stage,"field":p.field})).collect::<Vec<_>>()}))));}
   if let Some(p)=candidates.first(){
    if !implies(&p.shape,shape).unwrap_or(false){return Ok(Some(Err(json!({"actualOriginalSourceStageDependencyTypeConflict":name,"actualOriginalSourceStage":symbol,"producerShape":p.shape,"consumerShape":shape}))));}
    args.insert(name.clone(),field(v(&format!("ordered_source_{:04}",p.stage)),&p.field));origins.insert(name.clone(),json!({"producerStage":p.stage,"producerField":p.field}));consumed.insert(p.field.clone());
   }else{
    if external.get(name).is_some_and(|prior|!same_type(prior,shape)){return Ok(Some(Err(json!({"actualOriginalSharedPublicArgumentTypeConflict":name}))));}
    external.entry(name.clone()).or_insert_with(||shape.clone());args.insert(name.clone(),field(input(""),name));origins.insert(name.clone(),json!({"originalPublicInput":name}));
   }
  }
  let (linked,entry)=mechanism_linker::link(&source.port.program,&format!("original-atomic-source-composition:{}:{stage}",hash(original)))?;
  for (name,f) in linked{if defs.insert(name,f).is_some(){return Err("E_INTEGRITY: original composed source namespace collision".into());}}
  bindings.push((format!("ordered_source_{stage:04}"),call(&entry,vec![record(args)])));
  for(name,shape)in outputs{
   b.spend(1,1)?;
   if source_projection::record_field_optional(outs,name)||shape["kind"]=="any"{return Ok(Some(Err(json!({"actualOriginalSourceStageOutputTypeUnresolved":name,"actualOriginalSourceStage":symbol}))));}
   if let Some(previous)=available.get(name){
    if !consumed.contains(name)||!same_type(&previous.shape,shape){return Ok(Some(Err(json!({"actualOrderedSourceResultIdentityConflict":name,"actualOriginalSourceStage":symbol,"previousStage":previous.stage}))));}
   }
   available.insert(name.clone(),Produced{stage,field:name.clone(),shape:shape.clone()});
  }
  evidence.push(json!({"actualOriginalSourceStage":stage,"actualOriginalSourceSymbol":symbol,"actualSourceCallableEvidence":owned_row(source),"actualUnmodifiedSourceProgram":source.port.program,"actualSourceInputBindings":origins,"actualTypedOutputShape":outs}));
 }
 // Preserve every distinct observable output; a repeatedly updated identity
 // is exposed only at its most recent stage. No arbitrary result is lost.
 let output_shape=object(available.iter().map(|(name,p)|(name.clone(),p.shape.clone())));
 let output=record(available.iter().map(|(name,p)|(name.clone(),field(v(&format!("ordered_source_{:04}",p.stage)),&p.field))));
 let body=json!({"op":"let","bindings":bindings.into_iter().map(|(name,value)|json!({"name":name,"value":value})).collect::<Vec<_>>(),"body":output});
 let checked=program(body,&defs);analysis::pure_closed(&checked)?;
 let guard=program(val(json!(true)),&BTreeMap::new());
 let input_shape=object(external);
 let evidence=json!({"actualOriginalOrderedSourceOperation":original,"actualOriginalUnmodifiedCallablesAndDataflow":evidence,"actualOriginalSourceMeaningIndependentAssessmentRequired":true,"actualOriginalComposedIntermediateStateNotCommitted":true,"actualOriginalOutputIdentityPreservation":"latest explicitly consumed same-type identity; all other distinct outputs retained","actualIndependentOriginalStageAndJointBehaviorRequired":true});
 Ok(Some(Ok(ConstructiveOperation{input_shape,output_shape,checked,original_precondition:guard.clone(),original_postcondition:guard,evidence})))
}
