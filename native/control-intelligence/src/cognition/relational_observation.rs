//! Shared actual-observation relational computation for native receipt sources and exact original Office data.
//! Every result uses typed observed source witnesses; no domain-specific operator or external inference.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::AtomicBool;
#[derive(Clone)]pub(crate) struct Source{pub root:String,pub id:String,pub sha:String,pub capability:String,pub payload:Value}
#[derive(Clone)]pub(crate) struct EvidenceFact{pub id:String,pub predicate:String,pub arguments:Vec<Value>,pub sources:Vec<String>}
#[derive(Clone)]struct Rows<'a>{path:String,rows:&'a [Value],fields:BTreeSet<String>}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn terms(s:&str)->BTreeSet<String>{
 let mut out=BTreeSet::new();let mut word=String::new();let mut prior_lower=false;
 for c in s.chars(){
  if !c.is_alphanumeric(){if !word.is_empty(){out.insert(std::mem::take(&mut word));}prior_lower=false;continue;}
  if c.is_uppercase()&&prior_lower&&!word.is_empty(){out.insert(std::mem::take(&mut word));}
  prior_lower=c.is_lowercase();for x in c.to_lowercase(){word.push(x);}
 }if !word.is_empty(){out.insert(word);}out
}
fn query_terms(s:&str)->BTreeSet<String>{terms(s).into_iter().filter(|v|!matches!(v.as_str(),"the"|"a"|"an"|"of"|"is"|"are"|"by"|"which"|"what"|"how"|"many"|"number"|"count"|"sum"|"average"|"mean"|"highest"|"largest"|"lowest"|"smallest"|"percentage"|"ratio"|"to"|"with"|"have"|"has"|"in"|"items"|"records"|"total"|"all")||v=="total").collect()}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
/// Lexical operators must occupy complete words; an operation name inside
/// an unrelated concept does not constitute a computation request.
pub(crate) fn relational_operation_requested(question:&str)->bool{
 let q=words(question);
 q.iter().any(|w|matches!(w.as_str(),"average"|"mean"|"sum"|"highest"|"largest"|"lowest"|"smallest"|"maximum"|"minimum"|"count"|"percentage"|"ratio"))
 ||q.windows(2).any(|w|matches!((w[0].as_str(),w[1].as_str()),("how","many")|("number","of")))
}
/// Internal observation capsules contain computational implementation metadata,
/// not an owner's tabular document. A precise selected field is different.
pub(crate) fn structured_original_selected(row:&Value)->bool{
 if row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return false;}
 match row["sourceKind"].as_str(){
  Some("reviewed-original-document")=>true,
  Some("reviewed-original-visual-observation"|"reviewed-repository-observation"|"reviewed-connector-observation")=>row["selectedPointers"].as_array().is_some_and(|p|!p.is_empty()),
  Some(super::source_acoustic_workflow_fields::KIND)=>row["sourceJson"].as_str().and_then(|raw|serde_json::from_str::<Value>(raw).ok()).is_some_and(|doc|super::source_acoustic_workflow_fields::checked(row,&doc).is_some()),
  _=>false
 }
}
/// Enumerate *admitted* source rows, not every array in the raw payload.
fn observed_collections<'a>(source:&'a Source,facts:&[EvidenceFact])->Vec<Rows<'a>>{
 let mut collections=BTreeMap::<String,(&[Value],BTreeSet<String>)>::new();
 for f in facts{
  if !matches!(f.predicate.as_str(),"tool_observed_collection_count"|"office_observed_collection_count"|"original_json_observed_collection_count"){continue;}
  let Some(p)=f.arguments.get(1).and_then(Value::as_str)else{continue;};
  let Some(a)=source.payload.pointer(p).and_then(Value::as_array)else{continue;};
  if f.arguments.get(2).and_then(Value::as_u64)!=Some(a.len() as u64){continue;}
  collections.entry(p.into()).or_insert((a.as_slice(),BTreeSet::new()));
 }
 // Each observed field contributes only to its physically admitted parent
 // collection(s). Nested arrays are not flattened into their parent row.
 for f in facts{
  if !matches!(f.predicate.as_str(),"tool_observed_field"|"office_observed_field"|"office_derived_formula_field"|"original_json_observed_field"){continue;}
  let Some(p)=f.arguments.get(1).and_then(Value::as_str)else{continue;};
  let Some((parent,field))=p.rsplit_once('/')else{continue;};
  if let Some((rows,fields))=collections.get_mut(parent){if let Ok(i)=field.parse::<usize>(){if !rows.is_empty()&&rows.iter().all(Value::is_number)&&rows.get(i)==f.arguments.get(2){fields.insert(String::new());continue;}}}
  if field.is_empty(){continue;}
  let mut prefix=parent;
  while let Some((ancestor,segment))=prefix.rsplit_once('/'){
   if let Some((rows,fields))=collections.get_mut(ancestor){
    if let Ok(i)=segment.parse::<usize>(){
     let relative=&p[prefix.len()..];
     if rows.get(i).and_then(|r|r.pointer(relative)).is_some_and(|v|Some(v)==f.arguments.get(2)){
      fields.insert(relative.to_owned());
     }
    }
    break;
   }
   prefix=ancestor;
  }
 }
 collections.into_iter().filter_map(|(path,(rows,fields))|(!fields.is_empty()).then_some(Rows{path,rows,fields})).collect()
}
struct EvidenceIndex<'a>{fields:BTreeMap<&'a str,&'a EvidenceFact>,counts:BTreeMap<&'a str,&'a EvidenceFact>}
impl<'a> EvidenceIndex<'a>{
 fn new(facts:&'a [EvidenceFact])->Self{
  let mut index=Self{fields:BTreeMap::new(),counts:BTreeMap::new()};
  for f in facts{
   let Some(p)=f.arguments.get(1).and_then(Value::as_str)else{continue;};
   let slot=match f.predicate.as_str(){
    "tool_observed_collection_count"|"office_observed_collection_count"|"original_json_observed_collection_count"=>&mut index.counts,
    "tool_observed_field"|"office_observed_field"|"office_derived_formula_field"|"original_json_observed_field"=>&mut index.fields,
    _=>continue
   };
   slot.entry(p).or_insert(f);
  }index
 }
 fn find(&self,path:&str,value:&Value,count:bool)->Option<&'a EvidenceFact>{
  let f=if count{self.counts.get(path)}else{self.fields.get(path)}?;
  (f.arguments.get(2)==Some(value)).then_some(*f)
 }
}
fn witness(f:&EvidenceFact,path:&str)->Value{json!({"factId":f.id,"path":path,"observedValue":f.arguments.get(2),"evidenceKind":if f.predicate=="office_derived_formula_field"{"native-computed-source-value"}else{"original-observed-source-value"},"sourceRoots":f.sources})}
fn field_score(phrase:&str,path:&str)->usize{let query=query_terms(phrase);let scoped=terms(path);let terminal=terms(path.rsplit('/').next().unwrap_or(""));query.intersection(&scoped).count()+2*query.intersection(&terminal).count()}
fn unique_field(phrase:&str,fields:impl Iterator<Item=String>)->Option<String>{let mut ranked=fields.map(|p|{let s=field_score(phrase,&p);(p,s)}).filter(|(_,s)|*s>0).collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.cmp(&a.1));let first=ranked.first()?;if ranked.get(1).is_some_and(|p|p.1==first.1){None}else{Some(first.0.clone())}}
fn row_field_score(question:&str,rows:&Rows)->usize{let mut score=field_score(question,&rows.path);score+=rows.fields.iter().map(|p|field_score(question,p)).max().unwrap_or(0);score}
fn named_value(question:&str,v:&Value)->bool{let Some(text)=v.as_str()else{return false;};let tokens=words(text);if tokens.is_empty(){return false;}let q=words(question);q.windows(tokens.len()).any(|x|x==tokens)}
fn filters(question:&str,rows:&Rows)->Result<Vec<(String,Value,String)>,String>{
 let mut selected=BTreeMap::<String,Value>::new();let mut matches=BTreeMap::<String,BTreeSet<String>>::new();for field in &rows.fields{
  for row in rows.rows{let Some(v)=row.pointer(field)else{continue;};if !named_value(question,v){continue;}let k=serde_json::to_string(v).map_err(|e|e.to_string())?;
   matches.entry(k).or_default().insert(field.clone());if let Some(old)=selected.get(field){if old!=v{return Err("E_INPUT: multiple observed alternatives for one field; clarify conjunction or disjunction".into());}}else{selected.insert(field.clone(),v.clone());}
  }
 }
 for(k,fields)in matches{if fields.len()>1{
  let best=unique_field(question,fields.iter().cloned());let Some(best)=best else{return Err(format!("E_INPUT: observed value {k} occurs in multiple fields"));};for field in fields{if field!=best{selected.remove(&field);}}
 }}
 let mut result=selected.into_iter().map(|(p,v)|(p,v,"equals".to_owned())).collect::<Vec<_>>();
 // A numeric comparison is derived from the owner's actual threshold and
 // unique numeric field, never from a service vocabulary or guessed range.
 for (word,op) in [(" greater than ","gt"),(" more than ","gt"),(" above ","gt"),(" less than ","lt"),(" below ","lt"),(" at least ","ge"),(" at most ","le")]{
  if let Some((before,after))=question.split_once(word){let token=after.split_whitespace().next().unwrap_or("").trim_matches([',','?','.',';']);let Ok(threshold)=token.parse::<f64>()else{return Err("E_INPUT: numeric comparison threshold not established".into());};if !threshold.is_finite(){return Err("E_TYPE: finite threshold required".into());}
   let candidates=rows.fields.iter().filter(|p|rows.rows.iter().all(|r|r.pointer(p).is_some_and(Value::is_number))).cloned();let path=unique_field(before,candidates).ok_or("E_INPUT: numeric comparison field is not unique")?;
   result.push((path,json!(threshold),op.into()));
  }
 }
 Ok(result)
}
fn matches_filter(actual:&Value,expected:&Value,op:&str)->bool{
 if op=="equals"{return actual==expected;}
 let Some(a)=actual.as_f64()else{return false;};let Some(b)=expected.as_f64()else{return false;};
 match op{"gt"=>a>b,"lt"=>a<b,"ge"=>a>=b,"le"=>a<=b,_=>false}
}
pub(crate) fn ratio_query(question:&str,source:&Source,facts:&[EvidenceFact])->Result<Option<(Value,String,Vec<Value>)>,String>{
 let q=question.to_lowercase();let tokens=words(&q);let percent=tokens.iter().any(|w|w=="percentage");if !percent&&!tokens.iter().any(|w|w=="ratio"){return Ok(None);}
 let (num,den)=if let Some((a,b))=q.split_once(" to "){(a,b)}else if let Some((_,rest))=q.split_once(" of "){if let Some((den,num))=rest.split_once(" is ").or_else(||rest.split_once(" are ")){(num,den)}else{return Ok(None)}}else{return Ok(None)};
 let collection_paths=facts.iter().filter(|f|matches!(f.predicate.as_str(),"tool_observed_collection_count"|"office_observed_collection_count"|"original_json_observed_collection_count")).filter_map(|f|f.arguments.get(1).and_then(Value::as_str)).collect::<BTreeSet<_>>();
 let fields=facts.iter().filter_map(|f|{if !matches!(f.predicate.as_str(),"tool_observed_field"|"office_observed_field"|"office_derived_formula_field"|"original_json_observed_field"){return None;}let p=f.arguments.get(1)?.as_str()?;if p.match_indices('/').any(|(i,_)|collection_paths.contains(&p[..i])){return None;}let v=source.payload.pointer(p)?;if !v.is_number()||Some(v)!=f.arguments.get(2){return None;}Some((p.to_owned(),v.clone()))}).collect::<BTreeMap<_,_>>();let numeric=fields.keys().cloned().collect::<Vec<_>>();
 let Some(a)=unique_field(num,numeric.clone().into_iter())else{return Ok(None)};let Some(b)=unique_field(den,numeric.into_iter())else{return Ok(None)};
 execute_ratio_role_plan(source,facts,percent,a,b)
}
fn execute_ratio_role_plan(source:&Source,facts:&[EvidenceFact],percent:bool,a:String,b:String)->Result<Option<(Value,String,Vec<Value>)>,String>{
 if a==b{return Ok(None);}let Some(av)=source.payload.pointer(&a).filter(|v|v.is_number())else{return Ok(None);};let Some(bv)=source.payload.pointer(&b).filter(|v|v.is_number())else{return Ok(None);};let x=av.as_f64().unwrap_or(0.);let y=bv.as_f64().unwrap_or(0.);if !x.is_finite()||!y.is_finite()||y==0.{return Ok(None);}
 let index=EvidenceIndex::new(facts);let Some(af)=index.find(&a,av,false)else{return Ok(None)};let Some(bf)=index.find(&b,bv,false)else{return Ok(None)};
 let v=x/y*if percent{100.}else{1.};if !v.is_finite(){return Ok(None);}
 let plan=json!({"operation":if percent{"percentage"}else{"ratio"},"numeratorPath":a,"denominatorPath":b,"observedNumerator":av,"observedDenominator":bv,"result":v,"approximateDecimal":true});
 let answer=if percent{format!("The observed {} is {:.2}% of {}.",a,v,b)}else{format!("The observed ratio of {} to {} is {:.4}.",a,b,v)};
 Ok(Some((plan,answer,vec![witness(af,&a),witness(bf,&b)])))
}
fn group_key(v:&Value)->String{v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())}
fn aggregate(op:&str,values:&[&Value])->Option<Value>{
 if op=="count"{return Some(json!(values.len()));}
 if values.is_empty(){return None;}
 if op=="sum"&&values.iter().all(|v|v.as_i64().is_some()){let mut n=0i128;for v in values{n=n.checked_add(v.as_i64()? as i128)?;}return Some(if let Ok(n)=i64::try_from(n){json!(n)}else{json!(n.to_string())});}
 let numbers=values.iter().map(|v|v.as_f64().filter(|n|n.is_finite())).collect::<Option<Vec<_>>>()?;
 let v=match op{"sum"=>numbers.iter().sum(),"mean"=>numbers.iter().sum::<f64>()/numbers.len()as f64,"max"=>numbers.iter().copied().fold(f64::NEG_INFINITY,f64::max),"min"=>numbers.iter().copied().fold(f64::INFINITY,f64::min),_=>return None};
 if v.is_finite(){Some(json!(v))}else{None}
}
pub(crate) fn collection_query(question:&str,source:&Source,facts:&[EvidenceFact])->Result<Option<(Value,String,Vec<Value>)>,String>{
 let q=question.to_lowercase();let t=words(&q);let has=|choices:&[&str]|t.iter().any(|w|choices.contains(&w.as_str()));
 let op=if has(&["average","mean"]){"mean"}else if has(&["sum"]){"sum"}else if has(&["highest","largest","maximum"]){"max"}else if has(&["lowest","smallest","minimum"]){"min"}else if has(&["count"])||t.windows(2).any(|w|matches!((w[0].as_str(),w[1].as_str()),("how","many")|("number","of"))){"count"}else{return Ok(None)};
 let mut rows=observed_collections(source,facts);if rows.is_empty(){return Ok(None);}
 rows.sort_by(|a,b|row_field_score(&q,b).cmp(&row_field_score(&q,a)));
 if rows.len()>1&&row_field_score(&q,&rows[0])==row_field_score(&q,&rows[1]){return Ok(None);}let rows=&rows[0];
 let filters=filters(&q,rows)?;if op=="count"&&filters.is_empty()&&q.contains(" are ")&&!q.contains(" are there"){return Err("E_INPUT: conditional count needs a uniquely established observed field/value predicate".into());}
 let (group,measure_phrase)=if let Some((a,b))=q.rsplit_once(" by "){(unique_field(b,rows.fields.iter().cloned()),a)}else{(None,q.as_str())};
 if q.contains(" by ")&&group.is_none(){return Ok(None);}
 let measure=if op=="count"{None}else if rows.fields.len()==1&&rows.fields.contains("")&&rows.rows.iter().all(Value::is_number){
    // The independently selected original collection can consist of
    // numeric items rather than named record fields. Empty pointer is its
    // exact item itself, not an invented column. An unrelated requested
    // named quantity is still unresolved rather than inferred from type.
    let requested=query_terms(measure_phrase);let label=terms(&format!("{} {}",rows.path,source.capability));
    if requested.is_empty()||!requested.is_disjoint(&label){Some(String::new())}else{None}
 }else{let numeric=rows.fields.iter().filter(|p|rows.rows.iter().all(|r|r.pointer(p).is_some_and(Value::is_number))).cloned();unique_field(measure_phrase,numeric)};
 if op!="count"&&measure.is_none(){return Ok(None);}
 execute_collection_role_plan(source,facts,op,&rows.path,&filters,group,measure)
}
/// Execute an independently current-bound source role graph. No query text,
/// historical role values or source provider invocation are needed.
fn execute_collection_role_plan(source:&Source,facts:&[EvidenceFact],op:&str,collection:&str,filters:&[(String,Value,String)],group:Option<String>,measure:Option<String>)->Result<Option<(Value,String,Vec<Value>)>,String>{
 if !matches!(op,"count"|"sum"|"mean"|"min"|"max"){return Ok(None);}
 let collections=observed_collections(source,facts);let Some(rows)=collections.iter().find(|r|r.path==collection)else{return Ok(None);};
 if filters.iter().any(|(path,value,operator)|!rows.fields.contains(path)||!matches!(operator.as_str(),"equals"|"gt"|"ge"|"lt"|"le")||operator!="equals"&&!value.is_number())||group.as_ref().is_some_and(|p|!rows.fields.contains(p))||
   (op!="count"&&measure.as_ref().is_none_or(|p|!rows.fields.contains(p)||rows.rows.iter().any(|r|!r.pointer(p).is_some_and(Value::is_number)))){return Ok(None);}
 let index=EvidenceIndex::new(facts);let Some(count_fact)=index.find(&rows.path,&json!(rows.rows.len()),true)else{return Ok(None);};
 let mut selected=Vec::new();let mut witnesses=vec![witness(count_fact,&rows.path)];
 for(i,row)in rows.rows.iter().enumerate(){let mut include=true;for(field,value,op)in filters{let Some(v)=row.pointer(field)else{return Ok(None);};let path=format!("{}/{i}{field}",rows.path);let Some(f)=index.find(&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));include&=matches_filter(v,value,op);}if include{selected.push((i,row));}}
 let mut groups=BTreeMap::<String,Vec<(usize,&Value)>>::new();
 for(i,row)in selected.iter().copied(){if let Some(group)=&group{let Some(v)=row.pointer(group)else{return Ok(None)};let path=format!("{}/{i}{group}",rows.path);let Some(f)=index.find(&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));groups.entry(group_key(v)).or_default().push((i,row));}else{groups.entry("all".into()).or_default().push((i,row));}}
 if group.is_none()&&groups.is_empty(){groups.insert("all".into(),vec![]);}
 let mut results=Vec::new();for(label,rows_out)in groups{
  let mut values=Vec::new();for(i,row)in &rows_out{if let Some(measure)=&measure{let Some(v)=row.pointer(measure)else{return Ok(None)};let path=format!("{}/{i}{measure}",rows.path);let Some(f)=index.find(&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));values.push(v);}else{values.push(*row);}}
  let Some(result)=aggregate(op,&values)else{return Ok(None)};
  let mut extrema=vec![];if matches!(op,"min"|"max"){for(i,row)in &rows_out{if row.pointer(measure.as_ref().unwrap()).and_then(Value::as_f64)==result.as_f64(){let identity=row.pointer("/id").or_else(||row.pointer("/name"));if let Some(id)=identity{let field=if row.pointer("/id").is_some(){"/id"}else{"/name"};let path=format!("{}/{i}{field}",rows.path);let Some(f)=index.find(&path,id,false)else{return Ok(None)};witnesses.push(witness(f,&path));extrema.push(json!({"rowPath":format!("{}/{i}",rows.path),"identity":id}));}else{extrema.push(json!({"rowPath":format!("{}/{i}",rows.path)}));}}}}
  results.push(json!({"group":label,"rowCount":rows_out.len(),"value":result,"extremaRows":extrema}));
 }
 let filter_rows=filters.iter().map(|(p,v,op)|json!({"field":p,"comparisonValue":v,"operator":op})).collect::<Vec<_>>();
 let plan=json!({"operation":op,"collectionPath":rows.path,"originalCollectionCount":rows.rows.len(),"actualCollectionItemShape":if rows.rows.is_empty(){"empty-observed"}else if rows.rows.iter().all(Value::is_number){"numeric-scalar"}else if rows.rows.iter().all(Value::is_object){"record"}else{"mixed-observed"},"matchedRows":selected.len(),"filters":filter_rows,"groupBy":group,"measure":measure,"results":results});
 let mut answer=format!("From the actual {} observation: ",source.capability);if results.is_empty(){answer.push_str("no matching observed rows.");}else{for(i,result)in results.iter().enumerate(){if i>0{answer.push_str("; ");}if group.is_some(){answer.push_str(&format!("{}: ",result["group"].as_str().unwrap_or("")));}answer.push_str(&format!("{} {}",result["value"],if op=="count"{"matching rows"}else{op}));if let Some(extrema)=result["extremaRows"].as_array(){if !extrema.is_empty(){answer.push_str(&format!(" ({})",extrema.iter().map(|v|v.get("identity").map(group_key).unwrap_or_else(||v["rowPath"].as_str().unwrap_or("").into())).collect::<Vec<_>>().join(", ")));}}}answer.push('.');}
 Ok(Some((plan,answer,witnesses)))
}
/// Preserve the actually executed operator topology and required role kinds,
/// including signed criterion operator. No previous filter criterion, numeric
/// answer, row identity, or provider capability is carried into a new request.
pub(crate) fn portable_role_contract(plan:&Value)->Option<Value>{
 let op=plan["operation"].as_str()?;if !matches!(op,"ratio"|"percentage"|"count"|"sum"|"mean"|"min"|"max"){return None;}
 let role=|kind:&str|plan[kind].as_str().map(|_|json!({"role":kind,"requiredType":match kind{"collectionPath"=>if plan["actualCollectionItemShape"]=="numeric-scalar"{"numeric-scalar-collection"}else if plan["actualCollectionItemShape"]=="empty-observed"||plan["actualCollectionItemShape"]=="mixed-observed"{"observed-collection"}else{"record-collection"},"groupBy"=>"scalar",_=>"numeric"}}));
 let roles=["collectionPath","numeratorPath","denominatorPath","groupBy","measure"].iter().filter_map(|kind|role(kind)).collect::<Vec<_>>();
 let mut filters=plan["filters"].as_array().into_iter().flatten().map(|f|json!({"operator":f["operator"],"criterionRoleType":if f["comparisonValue"].is_number(){"numeric"}else if f["comparisonValue"].is_boolean(){"boolean"}else{"scalar"},"freshOriginalCriterionRequired":true})).collect::<Vec<_>>();filters.sort_by_key(Value::to_string);
 let body=json!({"schema":"asterion.control.portable-observed-relational-procedure/1","operation":op,"roles":roles,"criterionOperators":filters,
   "actualOperatorGraph":if matches!(op,"ratio"|"percentage"){json!(["bind-two-current-numeric-source-fields","verify-original-field-witnesses","checked-ratio"])}else{json!(["bind-current-observed-collection","verify-original-collection-and-filter-witnesses","select-current-rows","bind-current-group-and-measure","checked-aggregate"])},
   "historicalValuesRetained":false,"connectorInvocationAuthorityRetained":false});
 Some(json!({"body":body,"digest":asterion_store::persistence::hash(body.to_string().as_bytes())}))
}
/// Independently interpret the current request into its source role graph
/// using the frozen prior computational topology only. Field names and
/// thresholds are bound from this original request and fresh observed data;
/// unresolved alternatives never choose the older path or prior answer.
pub(crate) fn execute_portable_role_contract(question:&str,operation:&str,source:&Source,facts:&[EvidenceFact],contract:&Value,role_hints:&BTreeMap<String,BTreeSet<String>>)->Result<Option<(Value,String,Vec<Value>)>,String>{
 let body=&contract["body"];if body["schema"]!="asterion.control.portable-observed-relational-procedure/1"||contract["digest"]!=asterion_store::persistence::hash(body.to_string().as_bytes())||
   body["operation"]!=operation||body["historicalValuesRetained"]!=false||body["connectorInvocationAuthorityRetained"]!=false{return Ok(None);}
 let has=|role:&str|body["roles"].as_array().into_iter().flatten().any(|r|r["role"]==role);
 let phrases=|role:&str|->String{role_hints.get(role).map(|p|p.iter().cloned().collect::<Vec<_>>().join(" ")).filter(|s|!s.is_empty()).unwrap_or_else(||question.to_owned())};
 if matches!(operation,"ratio"|"percentage"){
  // Only an independently grounded ordered current numerator/denominator
  // role is sufficient; historical role order cannot determine a ratio.
  if !has("numeratorPath")||!has("denominatorPath")||!role_hints.contains_key("numeratorPath")||!role_hints.contains_key("denominatorPath"){return Ok(None);}
  let collections=facts.iter().filter(|f|matches!(f.predicate.as_str(),"tool_observed_collection_count"|"original_json_observed_collection_count"|"office_observed_collection_count")).filter_map(|f|f.arguments.get(1).and_then(Value::as_str)).collect::<BTreeSet<_>>();
  let paths=facts.iter().filter(|f|matches!(f.predicate.as_str(),"tool_observed_field"|"original_json_observed_field"|"office_observed_field"|"office_derived_formula_field")).filter_map(|f|f.arguments.get(1)?.as_str()).filter(|p|source.payload.pointer(p).is_some_and(Value::is_number)&&!p.match_indices('/').any(|(i,_)|collections.contains(&p[..i]))).map(str::to_owned).collect::<BTreeSet<_>>();
  let Some(a)=unique_field(&phrases("numeratorPath"),paths.iter().cloned())else{return Ok(None);};let Some(b)=unique_field(&phrases("denominatorPath"),paths.into_iter())else{return Ok(None);};
  return execute_ratio_role_plan(source,facts,operation=="percentage",a,b);
 }
 if !has("collectionPath"){return Ok(None);}
 let q=question.to_lowercase();let tokens=words(&q);
 // The inherited procedure does not resolve a negation, disjunction,
 // grouped predicate or comparative threshold that the fresh request did not.
 if tokens.iter().any(|w|matches!(w.as_str(),"not"|"except"|"unless"|"or"|"nein"|"nicht"|"sans"|"sauf"|"ou")){return Ok(None);}
 let kind=body["roles"].as_array().into_iter().flatten().find(|r|r["role"]=="collectionPath").and_then(|r|r["requiredType"].as_str()).unwrap_or("record-collection");
 let mut candidates=observed_collections(source,facts);candidates.retain(|r|match kind{"record-collection"=>!r.rows.is_empty()&&r.rows.iter().all(Value::is_object),"numeric-scalar-collection"=>!r.rows.is_empty()&&r.rows.iter().all(Value::is_number)&&r.fields.contains(""),"observed-collection"=>operation=="count",_=>false});candidates.sort_by_key(|r|std::cmp::Reverse(row_field_score(&phrases("collectionPath"),r)));
 if candidates.is_empty()||candidates.get(1).is_some_and(|r|row_field_score(&phrases("collectionPath"),r)==row_field_score(&phrases("collectionPath"),&candidates[0])){return Ok(None);}
 let rows=&candidates[0];let current_filters=filters(&q,rows)?;
 let mut observed_types=current_filters.iter().map(|(_,v,op)|json!({"operator":op,"criterionRoleType":if v.is_number(){"numeric"}else if v.is_boolean(){"boolean"}else{"scalar"},"freshOriginalCriterionRequired":true})).collect::<Vec<_>>();observed_types.sort_by_key(Value::to_string);
 // Match criterion structure, not the historical value. A newly expressed
 // different filter is not a license to reuse a previous topology.
 if json!(observed_types)!=body["criterionOperators"]{return Ok(None);}
 if operation=="count"&&current_filters.is_empty()&&q.contains(" are ")&&!q.contains(" are there"){return Ok(None);}
 let grouped=role_hints.contains_key("groupBy")||q.contains(" by ");
 if grouped!=has("groupBy"){return Ok(None);}
 let group=if grouped{let phrase=role_hints.get("groupBy").map(|_|phrases("groupBy")).or_else(||q.rsplit_once(" by ").map(|(_,b)|b.to_owned())).unwrap_or_default();let Some(p)=unique_field(&phrase,rows.fields.iter().cloned())else{return Ok(None);};Some(p)}else{None};
 let measure=if operation=="count"{if has("measure"){return Ok(None);}None}else{if !has("measure"){return Ok(None);}
  let measure_phrase=role_hints.get("measure").map(|_|phrases("measure")).unwrap_or_else(||q.rsplit_once(" by ").map(|(a,_)|a).unwrap_or(&q).to_owned());
  if kind=="numeric-scalar-collection"{
      let requested=query_terms(&measure_phrase);let label=terms(&format!("{} {}",rows.path,source.capability));if !requested.is_empty()&&requested.is_disjoint(&label){return Ok(None);}Some(String::new())
  }else{let Some(p)=unique_field(&measure_phrase,rows.fields.iter().filter(|p|rows.rows.iter().all(|r|r.pointer(p).is_some_and(Value::is_number))).cloned())else{return Ok(None);};Some(p)}};
 execute_collection_role_plan(source,facts,operation,&rows.path,&current_filters,group,measure)
}
// Used only by the native exact-byte Office observer. Each projected scalar
// and collection count is paired with original package/part/cell evidence
// derived by that observer, not arbitrary supplied worker receipt claims.
pub(crate) fn analyze_office_projection(objective:&str,root:&str,sha:&str,payload:Value,provenance:&BTreeMap<String,Value>,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: original Office relational analysis".into());}
 let source=Source{root:root.into(),id:format!("office-original:{sha}"),sha:sha.into(),capability:"owner-reviewed original workbook".into(),payload};
 let mut facts=vec![];let mut witness_map=BTreeMap::new();
 for (path,row) in provenance{let value=if row["kind"]=="collection-count"{let actual=source.payload.pointer(path).and_then(Value::as_array).ok_or("E_EVIDENCE: exact Office collection path absent")?;json!(actual.len())}else{source.payload.pointer(path).cloned().ok_or("E_EVIDENCE: exact Office scalar path absent")?};
  if row["value"]!=value{return Err("E_INTEGRITY: original Office projected value changed".into());}
  let predicate=if row["kind"]=="collection-count"{"office_observed_collection_count"}else if row["kind"]=="native-derived-formula-cell"{"office_derived_formula_field"}else{"office_observed_field"};
  let id=asterion_store::operative::digest("control.office.original-relational-observation",&json!({"root":root,"originalSha256":sha,"path":path,"actualValue":value,"originalEvidence":row})).map_err(|e|e.to_string())?;
  facts.push(EvidenceFact{id:id.clone(),predicate:predicate.into(),arguments:vec![json!(source.id),json!(path),value],sources:vec![root.into()]});witness_map.insert(id,row.clone());
 }
 if (facts.len()as u64).saturating_mul(1024)>memory{return Err("E_RESOURCE: original Office relational witness extent".into());}
 let answer=match ratio_query(objective,&source,&facts).and_then(|r|if r.is_some(){Ok(r)}else{collection_query(objective,&source,&facts)}){
 Ok(Some(value))=>value,Ok(None)=>return Ok(json!({"state":"unresolved","reason":"No unique observed table/field/aggregate could be established from the original objective.","externalEffectsAuthorized":false})),
 Err(error)if error.starts_with("E_INPUT:")=>return Ok(json!({"state":"unresolved","reason":error,"externalEffectsAuthorized":false})),Err(error)=>return Err(error)};
 let(plan,text,mut rows)=answer;for row in &mut rows{let id=row["factId"].as_str().ok_or("E_EVIDENCE: original Office witness id")?;row["originalCellOrRowEvidence"]=witness_map.get(id).cloned().ok_or("E_EVIDENCE: original Office witness source")?;}
 Ok(json!({"state":"answered","schema":"asterion.control.original-office-relational-answer/1","originalSource":root,"originalSha256":sha,"originalObjective":objective,"answer":text,"derivedQuery":plan,"observationWitnesses":rows,"formulaExecutionEstablished":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false}))
}

/// Exact selected source JSON is an observation of its own bytes, not of
/// external truth. Produce scoped scalar and collection witnesses using only
/// original pointers. Same relation operators can now process a source from
/// a document, engineering result or connector without relabeling its origin.
/// Shared physical-bounded projection of exact current JSON values. Source
/// scope is enforced before traversing a child, not only after discovering
/// every unrelated field. The original source identity and receipt remain
/// separate from any derived local wrapper used in a reviewed document.
pub(crate) fn collect_scoped_json_facts(payload:&Value,root:&str,id:&str,pin:&str,scope:&str,selected:Option<&Value>,memory:u64,c:Option<&AtomicBool>)->Result<Vec<EvidenceFact>,String>{
 let selected=if let Some(paths)=selected{Some(paths.as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: exact selected original JSON pointers")?.iter().map(|p|p.as_str().filter(|s|s.is_empty()||s.starts_with('/')).ok_or("E_SCOPE: exact selected original JSON pointer")).collect::<Result<Vec<_>,_>>()?)}else{None};
 let selected_below=|path:&str|selected.as_ref().is_none_or(|ps|ps.iter().any(|p|path==*p||path.strip_prefix(*p).is_some_and(|s|s.starts_with('/'))));
 let reachable=|path:&str|selected_below(path)||selected.as_ref().is_some_and(|ps|ps.iter().any(|p|p.strip_prefix(path).is_some_and(|s|s.starts_with('/'))));
 let mut facts=Vec::new();let mut stack=vec![(payload,String::new())];let mut retained=0u64;let mut pending=32u64;
 while let Some((v,path))=stack.pop(){
    if c.is_some_and(|c|c.load(std::sync::atomic::Ordering::Acquire)){return Err("E_CANCELLED: scoped original JSON relational evidence".into());}
    pending=pending.saturating_sub((path.len()as u64).saturating_add(32));if !reachable(&path){continue;}
    let allowed=selected_below(&path);let observed=match v{Value::Array(a) if allowed=>Some(("original_json_observed_collection_count",json!(a.len()))),Value::Object(_)|Value::Array(_)=>None,_ if allowed=>Some(("original_json_observed_field",v.clone())),_=>None};
    if let Some((predicate,value))=observed{let evidence=json!({"sourceRoot":root,"sourceSha256":pin,"sourceScopeDigest":scope,"originalPointer":path,"observedValue":value,"predicate":predicate});
       let bytes=(evidence.to_string().len()as u64).saturating_mul(4).saturating_add(256);if retained.saturating_add(pending).saturating_add(bytes)>memory/4{return Err("E_RESOURCE: original JSON relational witness extent".into());}retained=retained.saturating_add(bytes);
       let fact_id=asterion_store::operative::digest("control.exact-original-json-observation",&evidence).map_err(|e|e.to_string())?;facts.push(EvidenceFact{id:fact_id,predicate:predicate.into(),arguments:vec![json!(id),json!(path),value],sources:vec![root.into()]});
    }
    fn push<'a>(stack:&mut Vec<(&'a Value,String)>,child:&'a Value,path:String,pending:&mut u64,retained:u64,memory:u64,reachable:&impl Fn(&str)->bool)->Result<(),String>{
       if !reachable(&path){return Ok(());}let bytes=(path.len()as u64).saturating_add(32);if retained.saturating_add(*pending).saturating_add(bytes)>memory/4{return Err("E_RESOURCE: original JSON relational traversal reservation".into());}*pending=pending.saturating_add(bytes);stack.push((child,path));Ok(())
    }
    match v{Value::Object(m)=>for(k,v)in m.iter().rev(){push(&mut stack,v,format!("{}/{}",path,esc(k)),&mut pending,retained,memory,&reachable)?;},Value::Array(a)=>for(i,v)in a.iter().enumerate().rev(){push(&mut stack,v,format!("{path}/{i}"),&mut pending,retained,memory,&reachable)?;},_=>{}}
 }Ok(facts)
}
pub(crate) fn exact_json_source(row:&Value,memory:u64)->Result<Option<(Source,Vec<EvidenceFact>)>,String>{
 let kind=row["sourceKind"].as_str().unwrap_or("");
 if !structured_original_selected(row){return Ok(None);}
 let (Some(root),Some(pin),Some(raw),Some(scope))=(row["sourceId"].as_str(),row["sourceSha256"].as_str(),row["sourceJson"].as_str(),row["sourceScopeDigest"].as_str())else{return Ok(None)};
 if (raw.len() as u64)>memory/4{return Err("E_RESOURCE: original JSON source bytes".into());}
 if asterion_store::persistence::hash(raw.as_bytes())!=pin||scope.len()!=64||!scope.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_INTEGRITY: exact selected structured observation changed".into());}
 let payload:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: selected structured original source")?;
 if !payload.is_object()&&!payload.is_array()||payload["openapi"].is_string()&&payload["paths"].is_object(){return Ok(None);}
 if row.get("selectedPointers").is_none()&&payload["schema"].as_str().is_some_and(|v|v.starts_with("asterion.control.")){return Ok(None);}
 let id=format!("original-json:{scope}");let facts=collect_scoped_json_facts(&payload,root,&id,pin,scope,row.get("selectedPointers"),memory,None)?;
 if facts.is_empty(){return Ok(None);}
 Ok(Some((Source{root:root.into(),id,sha:pin.into(),capability:kind.into(),payload},facts)))
}
