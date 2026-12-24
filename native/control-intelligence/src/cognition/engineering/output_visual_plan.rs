//! Infer visualization families from observed source output structure and
//! semantic column roles. Do not select by the requested application domain.
//! Unobserved or ambiguous series retain ordinary value-card representation.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn ptr(k:&str)->String{k.replace('~',"~0").replace('/',"~1")}
fn observations<'a>(rows:&'a[Value])->Vec<&'a Value>{rows.iter().filter(|r|r["matched"]==true).filter_map(|r|r.get("actual").or_else(||r.get("expected")).or_else(||r.get("fusedNativeExecution"))).collect()}
fn collect<'a>(value:&'a Value,path:&str,arrays:&mut BTreeMap<String,Vec<&'a Value>>,depth:usize){
 if depth>16{return;}match value{
  Value::Object(m)=>for (k,v)in m{collect(v,&format!("{path}/{}",ptr(k)),arrays,depth+1)},
  Value::Array(a)=>{let rows=arrays.entry(path.into()).or_default();for row in a.iter().take(1000){if rows.len()>=4096{break;}rows.push(row);}},
  _=>{}
 }
}
fn words(s:&str)->Vec<String>{let mut out=vec![];let mut w=String::new();for c in s.chars(){if !c.is_alphanumeric(){if !w.is_empty(){out.push(std::mem::take(&mut w));}}else{if c.is_uppercase()&&!w.is_empty(){out.push(std::mem::take(&mut w));}w.extend(c.to_lowercase());}}if !w.is_empty(){out.push(w);}out}
fn role(key:&str,terms:&[&str])->bool{let tokens=words(key);tokens.iter().any(|w|terms.contains(&w.as_str()))}
fn numeric(v:&Value)->bool{v.as_i64().is_some()||v.as_f64().is_some_and(f64::is_finite)}
fn scalar(v:&Value)->bool{v.is_string()||v.is_boolean()||numeric(v)||v.is_null()}
fn distinct(rows:&[&Value],key:&str)->usize{rows.iter().filter_map(|r|r[key].as_str()).collect::<BTreeSet<_>>().len()}
fn column(rows:&[&Value],key:&str,test:fn(&Value)->bool)->bool{rows.iter().all(|r|r.get(key).is_some_and(test))}
fn label(key:&str)->String{let mut chars=key.replace('_'," ").replace('-'," ").chars().collect::<Vec<_>>();if let Some(first)=chars.first_mut(){*first=first.to_ascii_uppercase();}chars.into_iter().collect()}
fn table_columns(keys:&[String])->Vec<Value>{keys.iter().map(|k|json!({"field":k,"label":label(k)})).collect()}
fn infer(path:&str,rows:&[&Value])->Option<Value>{
 if rows.len()<2||rows.iter().any(|v|!v.is_object()){return None;}
 let first=rows[0].as_object()?;let keys=first.keys().filter(|k|rows.iter().all(|r|r.get(*k).is_some())).cloned().collect::<Vec<_>>();
 let title=path.rsplit('/').find(|x|!x.is_empty()).map(label).unwrap_or_else(||"Results".into());
 let numeric_keys=keys.iter().filter(|k|column(rows,k,numeric)).collect::<Vec<_>>();
 let starts=numeric_keys.iter().filter(|k|role(k,&["start","begin","from","arrival"])).collect::<Vec<_>>();
 let ends=numeric_keys.iter().filter(|k|role(k,&["end","finish","until","completion"])).collect::<Vec<_>>();
 let compatible=starts.iter().flat_map(|start|ends.iter().map(move|end|(*start,*end))).filter(|(start,end)|start!=end&&rows.iter().all(|r|r[start.as_str()].as_f64().unwrap()<=r[end.as_str()].as_f64().unwrap())&&rows.iter().any(|r|r[start.as_str()].as_f64().unwrap()<r[end.as_str()].as_f64().unwrap())).collect::<Vec<_>>();
 if let [(start,end)]=compatible.as_slice(){
  let texts=keys.iter().filter(|k|column(rows,k,Value::is_string)).collect::<Vec<_>>();
  let mut labels=texts.iter().map(|k|(k.as_str(),role(k,&["id","name","label","title","key"]),distinct(rows,k))).collect::<Vec<_>>();labels.sort_by_key(|(_,semantic,unique)|std::cmp::Reverse((*semantic,*unique)));
  let identity=labels.first().filter(|(_,_,unique)|*unique>=2).map(|(k,_,_)|*k);
  let mut groups=texts.iter().filter(|k|Some(k.as_str())!=identity).map(|k|(k.as_str(),distinct(rows,k))).filter(|(_,n)|*n>=2&&*n<rows.len()).collect::<Vec<_>>();
  groups.sort_by_key(|(k,n)|(!role(k,&["group","category","resource","type","class","kind"]),*n));
  let scalars=keys.iter().filter(|k|column(rows,k,scalar)).cloned().collect::<Vec<_>>();
  return Some(json!({"path":path,"title":title,"kind":"interval-timeline","startField":start,"endField":end,"labelField":identity,"groupField":groups.first().map(|(k,_)|*k),"columns":table_columns(&scalars),"observedRows":rows.len(),"basis":"unique observed start/end semantic role pair with ordered numeric intervals; categorical labels and exact-value table"}));
 }
 // Identify nested grouping and measurement records by actual constituent
 // value types, not conventional names such as key or metrics.
 let nested=keys.iter().filter(|k|column(rows,k,Value::is_object)).collect::<Vec<_>>();
 let mut categories=vec![];let mut measures=vec![];
 for key in nested{let m=rows[0][key.as_str()].as_object()?;let names=m.keys().filter(|field|rows.iter().all(|r|r[key.as_str()].get(*field).is_some())).cloned().collect::<Vec<_>>();if names.is_empty(){continue;}
  if names.iter().all(|f|rows.iter().all(|r|numeric(&r[key.as_str()][f]))){measures.push((key,names));}
  else if names.iter().all(|f|rows.iter().all(|r|scalar(&r[key.as_str()][f])))&&names.iter().any(|f|rows.iter().any(|r|r[key.as_str()][f].is_string()||r[key.as_str()][f].is_boolean())){categories.push((key,names));}
 }
 if let ([(group,gfields)],[(metric,mfields)])=(categories.as_slice(),measures.as_slice()){
  let columns=gfields.iter().map(|f|json!({"field":f,"nestedRecord":group,"label":label(f)})).chain(mfields.iter().map(|f|json!({"field":f,"nestedRecord":metric,"label":label(f)}))).collect::<Vec<_>>();
  return Some(json!({"path":path,"title":title,"kind":"grouped-metric-table","groupRecord":group,"metricRecord":metric,"columns":columns,"observedRows":rows.len(),"basis":"unique nested categorical grouping and numeric measurement records"}));
 }
 let scalars=keys.iter().filter(|k|column(rows,k,scalar)).cloned().collect::<Vec<_>>();
 if scalars.len()>=2&&scalars.len()<=12&&scalars.len()==keys.len(){return Some(json!({"path":path,"title":title,"kind":"record-table","columns":table_columns(&scalars),"observedRows":rows.len(),"basis":"consistent named scalar rows"}));}
 None
}
fn declared_tables(shape:&Value,path:&str,plans:&mut Vec<Value>,observed:&BTreeMap<String,usize>,depth:usize){
 if depth>16{return;}match shape["kind"].as_str(){
 Some("record")=>for(k,v)in shape["fields"].as_object().into_iter().flatten(){declared_tables(v,&format!("{path}/{}",ptr(k)),plans,observed,depth+1)},
 Some("array") if shape["item"]["kind"]=="record"=>{let Some(fields)=shape["item"]["fields"].as_object()else{return;};if fields.len()>=2&&fields.len()<=12&&fields.values().all(|v|matches!(v["kind"].as_str(),Some("string"|"integer"|"number"|"boolean")))&&!plans.iter().any(|p|p["path"]==path){
 let keys=fields.keys().cloned().collect::<Vec<_>>();let title=path.rsplit('/').find(|x|!x.is_empty()).map(label).unwrap_or_else(||"Results".into());plans.push(json!({"path":path,"title":title,"kind":"record-table","columns":table_columns(&keys),"observedRows":observed.get(path).copied().unwrap_or(0),"basis":"exact original source-declared typed scalar records; no invented example values"}));}},
 _=>{}
 }
}
pub(super) fn derive(candidate:&Value)->Value{
 let rows=candidate["prospectiveEvaluation"].as_array().map(Vec::as_slice).unwrap_or(&[]);let outputs=observations(rows);let mut arrays=BTreeMap::new();for output in &outputs{collect(output,"",&mut arrays,0);}
 let observed_counts=arrays.iter().map(|(path,rows)|(path.clone(),rows.len())).collect::<BTreeMap<_,_>>();let mut plans=arrays.into_iter().filter_map(|(path,rows)|infer(&path,&rows)).collect::<Vec<_>>();
 let formal=if candidate["typedPorts"].is_object(){&candidate["typedPorts"]}else{&candidate["contract"]["typedPorts"]};if formal["schema"]=="asterion.control.source-typed-ports/1"{declared_tables(&formal["output"],"",&mut plans,&observed_counts,0);}
 json!({"schema":"asterion.control.source-output-visualization-plan/1","originalSourceProgram":candidate["sourceRoot"],"observedOutputCases":outputs.len(),"views":plans,"fallback":"typed result cards for unsupported or ambiguous structure","visualQualityIndependentlyEstablished":false})
}
