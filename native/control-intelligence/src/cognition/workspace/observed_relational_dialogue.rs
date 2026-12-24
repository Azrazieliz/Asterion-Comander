//! General relational reasoning over actual admitted JSON tool observations.
//! Discover rows and scalar fields from original payloads, infer filters,
//! groups and numeric roles from the owner's question. All computed values
//! are anchored to exact observed field/count facts, not service-specific
//! response templates or a second external invocation.
use super::*;
#[derive(Clone)]struct Source{root:String,id:String,sha:String,capability:String,payload:Value}
#[derive(Clone)]struct Rows{path:String,rows:Vec<Value>,fields:BTreeSet<String>}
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
fn facts_for<'a>(s:&'a Interaction,root:&str,id:&str)->Vec<&'a Fact>{s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.sources.iter().any(|v|v==root)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.predicate.starts_with("tool_observed_")).collect()}
fn admitted(s:&Interaction,root:&str,r:&Value)->Option<Source>{
 let id=r["requestId"].as_str()?;let raw=r["payloadJson"].as_str()?;let sha=r["payloadSha256"].as_str()?;
 if r["schema"]!="asterion.control.integration-observation/1"||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||asterion_store::persistence::hash(raw.as_bytes())!=sha||facts_for(s,root,id).is_empty(){return None;}
 let payload:Value=serde_json::from_str(raw).ok()?;if r["payload"]!=payload{return None;}
 Some(Source{root:root.into(),id:id.into(),sha:sha.into(),capability:r["capability"].as_str()?.into(),payload})
}
fn sources(s:&Interaction)->Vec<Source>{
 if s.discourse["lastEvidenceObservationKind"]=="skill"{
  let saved=&s.discourse["lastIntegrationSkillRun"];let roots=saved["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let mut result=Vec::new();
  for v in saved["run"]["observations"].as_array().into_iter().flatten(){let r=&v["observation"];let admitted=roots.iter().filter_map(|root|admitted(s,root,r)).collect::<Vec<_>>();if admitted.len()==1{result.extend(admitted);}}
  return result
 }
 let v=&s.discourse["lastIntegrationObservation"];v["sourceRoot"].as_str().and_then(|root|admitted(s,root,&v["receipt"])).into_iter().collect()
}
fn flatten(v:&Value,path:&str,out:&mut BTreeMap<String,Value>,depth:usize){if depth>20||out.len()>512{return;}match v{Value::Object(m)=>for(k,v)in m{flatten(v,&format!("{path}/{}",esc(k)),out,depth+1);},Value::Array(_)=>{},_=>{out.insert(path.into(),v.clone());}}}
fn collections(v:&Value,path:&str,out:&mut Vec<Rows>,depth:usize){if depth>16||out.len()>64{return;}match v{
 Value::Object(m)=>for(k,v)in m{collections(v,&format!("{path}/{}",esc(k)),out,depth+1);},
 Value::Array(a)=>{if !a.is_empty()&&a.len()<=512&&a.iter().all(Value::is_object){let mut fields=BTreeSet::new();for row in a{let mut map=BTreeMap::new();flatten(row,"",&mut map,0);fields.extend(map.into_keys());}if !fields.is_empty(){out.push(Rows{path:path.into(),rows:a.clone(),fields});}}
 for(i,v)in a.iter().take(64).enumerate(){collections(v,&format!("{path}/{i}"),out,depth+1);}},_=>{}
}}
fn evidence<'a>(facts:&[&'a Fact],path:&str,value:&Value,count:bool)->Option<&'a Fact>{
 let predicate=if count{"tool_observed_collection_count"}else{"tool_observed_field"};
 facts.iter().copied().find(|f|f.atom.predicate==predicate&&f.atom.arguments.get(1).and_then(Value::as_str)==Some(path)&&f.atom.arguments.get(2)==Some(value))
}
fn witness(f:&Fact,path:&str)->Value{json!({"factId":f.id,"path":path,"observedValue":f.atom.arguments.get(2),"sourceRoots":f.sources})}
fn field_score(phrase:&str,path:&str)->usize{let query=query_terms(phrase);let scoped=terms(path);let terminal=terms(path.rsplit('/').next().unwrap_or(""));query.intersection(&scoped).count()+2*query.intersection(&terminal).count()}
fn unique_field(phrase:&str,fields:impl Iterator<Item=String>)->Option<String>{let mut ranked=fields.map(|p|{let s=field_score(phrase,&p);(p,s)}).filter(|(_,s)|*s>0).collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.cmp(&a.1));let first=ranked.first()?;if ranked.get(1).is_some_and(|p|p.1==first.1){None}else{Some(first.0.clone())}}
fn row_field_score(question:&str,rows:&Rows)->usize{let mut score=field_score(question,&rows.path);score+=rows.fields.iter().map(|p|field_score(question,p)).max().unwrap_or(0);score}
fn named_value(question:&str,v:&Value)->bool{let Some(text)=v.as_str()else{return false;};let tokens=words(text);if tokens.is_empty(){return false;}let q=words(question);q.windows(tokens.len()).any(|x|x==tokens)}
fn filters(question:&str,rows:&Rows)->Result<Vec<(String,Value,String)>,String>{
 let mut selected=BTreeMap::<String,Value>::new();let mut matches=BTreeMap::<String,BTreeSet<String>>::new();for field in &rows.fields{
  for row in &rows.rows{let Some(v)=row.pointer(field)else{continue;};if !named_value(question,v){continue;}let k=serde_json::to_string(v).map_err(|e|e.to_string())?;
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
fn ratio_query(question:&str,source:&Source,facts:&[&Fact])->Result<Option<(Value,String,Vec<Value>)>,String>{
 let q=question.to_lowercase();if !q.contains("percentage")&&!q.contains("ratio"){return Ok(None);}
 let (num,den)=if let Some((a,b))=q.split_once(" to "){(a,b)}else if let Some((_,rest))=q.split_once(" of "){if let Some((den,num))=rest.split_once(" is ").or_else(||rest.split_once(" are ")){(num,den)}else{return Ok(None)}}else{return Ok(None)};
 let mut fields=BTreeMap::new();flatten(&source.payload,"",&mut fields,0);let numeric=fields.iter().filter(|(_,v)|v.is_number()).map(|(p,_)|p.clone()).collect::<Vec<_>>();
 let Some(a)=unique_field(num,numeric.clone().into_iter())else{return Ok(None)};let Some(b)=unique_field(den,numeric.into_iter())else{return Ok(None)};
 if a==b{return Ok(None);}let av=&fields[&a];let bv=&fields[&b];let x=av.as_f64().unwrap_or(0.);let y=bv.as_f64().unwrap_or(0.);if !x.is_finite()||!y.is_finite()||y==0.{return Ok(None);}
 let Some(af)=evidence(facts,&a,av,false)else{return Ok(None)};let Some(bf)=evidence(facts,&b,bv,false)else{return Ok(None)};
 let percent=q.contains("percentage");let v=x/y*if percent{100.}else{1.};if !v.is_finite(){return Ok(None);}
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
fn collection_query(question:&str,source:&Source,facts:&[&Fact])->Result<Option<(Value,String,Vec<Value>)>,String>{
 let q=question.to_lowercase();let op=if q.contains("average")||q.contains("mean "){ "mean" }else if q.contains("sum "){ "sum" }else if q.contains("highest")||q.contains("largest")||q.contains("maximum"){ "max" }else if q.contains("lowest")||q.contains("smallest")||q.contains("minimum"){ "min" }else if q.contains("how many")||q.contains("number of")||q.contains("count "){ "count" }else{return Ok(None)};
 let mut rows=Vec::new();collections(&source.payload,"",&mut rows,0);if rows.is_empty(){return Ok(None);}
 rows.sort_by(|a,b|row_field_score(&q,b).cmp(&row_field_score(&q,a)));
 if rows.len()>1&&row_field_score(&q,&rows[0])==row_field_score(&q,&rows[1]){return Ok(None);}let rows=&rows[0];let Some(count_fact)=evidence(facts,&rows.path,&json!(rows.rows.len()),true)else{return Ok(None)};
 let filters=filters(&q,rows)?;if op=="count"&&filters.is_empty()&&q.contains(" are ")&&!q.contains(" are there"){return Err("E_INPUT: conditional count needs a uniquely established observed field/value predicate".into());}
 let mut selected=Vec::new();let mut witnesses=vec![witness(count_fact,&rows.path)];
 for(i,row)in rows.rows.iter().enumerate(){let mut include=true;for(field,value,op)in &filters{let Some(v)=row.pointer(field)else{include=false;continue;};let path=format!("{}/{i}{field}",rows.path);let Some(f)=evidence(facts,&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));include&=matches_filter(v,value,op);}if include{selected.push((i,row));}}
 let (group,measure_phrase)=if let Some((a,b))=q.rsplit_once(" by "){(unique_field(b,rows.fields.iter().cloned()),a)}else{(None,q.as_str())};
 if q.contains(" by ")&&group.is_none(){return Ok(None);}
 let measure=if op=="count"{None}else{let numeric=rows.fields.iter().filter(|p|rows.rows.iter().all(|r|r.pointer(p).is_some_and(Value::is_number))).cloned();unique_field(measure_phrase,numeric)};
 if op!="count"&&measure.is_none(){return Ok(None);}
 let mut groups=BTreeMap::<String,Vec<(usize,&Value)>>::new();
 for(i,row)in selected.iter().copied(){if let Some(group)=&group{let Some(v)=row.pointer(group)else{return Ok(None)};let path=format!("{}/{i}{group}",rows.path);let Some(f)=evidence(facts,&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));groups.entry(group_key(v)).or_default().push((i,row));}else{groups.entry("all".into()).or_default().push((i,row));}}
 if group.is_none()&&groups.is_empty(){groups.insert("all".into(),vec![]);}
 let mut results=Vec::new();for(label,rows_out)in groups{
  let mut values=Vec::new();for(i,row)in &rows_out{if let Some(measure)=&measure{let Some(v)=row.pointer(measure)else{return Ok(None)};let path=format!("{}/{i}{measure}",rows.path);let Some(f)=evidence(facts,&path,v,false)else{return Ok(None)};witnesses.push(witness(f,&path));values.push(v);}else{values.push(*row);}}
  let Some(result)=aggregate(op,&values)else{return Ok(None)};
  let mut extrema=vec![];if matches!(op,"min"|"max"){for(i,row)in &rows_out{if row.pointer(measure.as_ref().unwrap()).and_then(Value::as_f64)==result.as_f64(){let identity=row.pointer("/id").or_else(||row.pointer("/name"));if let Some(id)=identity{let field=if row.pointer("/id").is_some(){"/id"}else{"/name"};let path=format!("{}/{i}{field}",rows.path);let Some(f)=evidence(facts,&path,id,false)else{return Ok(None)};witnesses.push(witness(f,&path));extrema.push(json!({"rowPath":format!("{}/{i}",rows.path),"identity":id}));}else{extrema.push(json!({"rowPath":format!("{}/{i}",rows.path)}));}}}}
  results.push(json!({"group":label,"rowCount":rows_out.len(),"value":result,"extremaRows":extrema}));
 }
 let filter_rows=filters.iter().map(|(p,v,op)|json!({"field":p,"comparisonValue":v,"operator":op})).collect::<Vec<_>>();
 let plan=json!({"operation":op,"collectionPath":rows.path,"originalCollectionCount":rows.rows.len(),"matchedRows":selected.len(),"filters":filter_rows,"groupBy":group,"measure":measure,"results":results});
 let mut answer=format!("From the actual {} observation: ",source.capability);if results.is_empty(){answer.push_str("no matching observed rows.");}else{for(i,result)in results.iter().take(12).enumerate(){if i>0{answer.push_str("; ");}if group.is_some(){answer.push_str(&format!("{}: ",result["group"].as_str().unwrap_or("")));}answer.push_str(&format!("{} {}",result["value"],if op=="count"{"matching rows"}else{op}));if let Some(extrema)=result["extremaRows"].as_array(){if !extrema.is_empty(){answer.push_str(&format!(" ({})",extrema.iter().map(|v|v.get("identity").map(group_key).unwrap_or_else(||v["rowPath"].as_str().unwrap_or("").into())).collect::<Vec<_>>().join(", ")));}}}answer.push('.');}
 Ok(Some((plan,answer,witnesses)))
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}let q=s.text.trim();
 if !["how many","number of","count ","average","mean ","sum ","highest","lowest","largest","smallest","maximum","minimum","percentage","ratio"].iter().any(|x|q.to_lowercase().contains(x)){return Ok(false);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: observed relational reasoning".into());}
 let mut candidates=Vec::new();for source in sources(s){let facts=facts_for(s,&source.root,&source.id);let result=ratio_query(q,&source,&facts)?.or(collection_query(q,&source,&facts)?);if let Some((plan,answer,witnesses))=result{
  if (witnesses.len()as u64).saturating_mul(512)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){continue;}candidates.push((source,plan,answer,witnesses));}}
 if candidates.len()!=1{return Ok(false);}let (source,plan,answer,witnesses)=candidates.remove(0);
 s.meaning=json!({"act":"observed-relational-query","composition":"actual-tool-observation-relational-reasoning/1","utteranceSource":s.source,"operandSources":[source.root]});
 s.answers=json!({"status":"observed-relational-query-result","schema":"asterion.control.observed-relational-query/1","sourceRoot":source.root,"requestId":source.id,"originalReceiptSha256":source.sha,"capability":source.capability,"derivedQuery":plan,"observationWitnesses":witnesses,"sourceTruthIndependentlyEstablished":false,"additionalToolInvocation":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer}));s.phase="done".into();s.blocker=Value::Null;experience(s,"integration.observed-relational-reasoning",1,Some(true),Value::Null);Ok(true)
}
