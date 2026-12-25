//! Candidate-independent experiment design. The output only identifies where
//! viable source programs disagree. This mechanism never supplies an oracle.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn complexity(v:&Value)->usize{match v{Value::Array(a)=>1+a.iter().map(complexity).sum::<usize>(),Value::Object(a)=>1+a.values().map(complexity).sum::<usize>(),_=>1}}
fn components(v:&Value,path:&mut Vec<String>,out:&mut Vec<Vec<String>>,limit:usize,depth:usize){if depth>12||out.len()>=limit{return;}out.push(path.clone());match v{
 Value::Object(o)=>for(k,val)in o{path.push(k.clone());components(val,path,out,limit,depth+1);path.pop();if out.len()>=limit{break;}},
 Value::Array(a)=>{for pos in [0,a.len()/2,a.len().saturating_sub(1)].into_iter().collect::<BTreeSet<_>>(){if let Some(val)=a.get(pos){path.push(pos.to_string());components(val,path,out,limit,depth+1);path.pop();}}},_=>{}}}
fn pointer(path:&[String])->String{path.iter().map(|p|format!("/{}",p.replace('~',"~0").replace('/',"~1"))).collect()}
fn value_literals(v:&Value,acc:&mut BTreeMap<String,Value>,c:&AtomicBool,d:usize){
 if d>128||c.load(Ordering::Relaxed)||acc.len()>=64{return;}match v{
 Value::Object(m) if m.get("op").and_then(Value::as_str)==Some("const")=>{if let Some(lit)=m.get("value"){if lit.is_boolean()||lit.is_number()||lit.as_str().is_some_and(|s|s.len()<=256){acc.entry(lit.to_string()).or_insert_with(||lit.clone());}}},
 Value::Object(o)=>for val in o.values(){value_literals(val,acc,c,d+1);},Value::Array(a)=>for val in a{value_literals(val,acc,c,d+1);},_=>{}}
}
fn alternatives(v:&Value,literals:&[Value])->Vec<Value>{
 let mut rows=vec![];match v{
 Value::Bool(b)=>rows.push(json!(!b)),
 Value::Number(_)=>{
  // Retain original arithmetic scales for hypotheses with a stride, modulus,
  // or discrete block size. Pure +/-1 perturbations can stay outside the
  // admitted congruence class and never exercise a disputed branch.
  if let Some(base)=v.as_i64(){let steps=literals.iter().filter_map(Value::as_i64).filter_map(i64::checked_abs).filter(|n|*n>1&&*n<=64).collect::<BTreeSet<_>>();for step in steps.into_iter().take(6){for delta in [step,-step]{if let Some(n)=base.checked_add(delta){rows.push(json!(n));}}}}
  let seeds=std::iter::once(v).chain(literals.iter().filter(|v|v.is_number()));for x in seeds{
  if let Some(n)=x.as_i64(){for d in [0,-1,1,-2,2]{if let Some(n)=n.checked_add(d){rows.push(json!(n));}}}
  else if let Some(n)=x.as_u64(){for d in [0,1,2]{if let Some(q)=n.checked_sub(d){rows.push(json!(q));}if let Some(q)=n.checked_add(d){rows.push(json!(q));}}}
  else if let Some(n)=x.as_f64(){for d in [0.0,-0.5,0.5,-1.0,1.0]{if let Some(n)=serde_json::Number::from_f64(n+d){rows.push(Value::Number(n));}}}
 }rows.extend([json!(0),json!(1),json!(-1)]);},
 Value::String(s)=>{rows.push(json!(""));if !s.is_empty(){let short:String=s.chars().take(s.chars().count()/2).collect();rows.push(json!(short));}rows.push(json!(format!("{s}x")));for x in literals.iter().filter(|v|v.is_string()).take(8){rows.push(x.clone());}},
 Value::Array(a)=>{rows.push(json!([]));if let Some(x)=a.first(){rows.push(json!([x]));rows.push(json!([x,x]));}if a.len()>1{rows.push(json!(a[..a.len()/2]));rows.push(json!(a[a.len()/2..]));}},
 _=>{}}
 let mut seen=BTreeSet::new();rows.retain(|x|*x!=*v&&seen.insert(x.to_string()));rows
}
/// New inputs are generated before seeing their candidate outputs, and
/// exclude all supplied fit/selection/original-probe values. The shared type
/// admission predicate is a caller-provided pure existing source mechanism.
pub fn design<F>(seeds:&[Value],programs:&[Value],max:usize,memory:u64,valid:F,c:&AtomicBool)->Result<Vec<Value>,String>where F:Fn(&Value)->Result<bool,String>{
 if max==0||seeds.is_empty(){return Ok(vec![]);}let mut seen=BTreeSet::new();let mut used=0u64;for s in seeds{let key=s.to_string();used=used.saturating_add(128+key.len()as u64);if used>memory/3{return Err("E_RESOURCE: source competition input history identity".into());}seen.insert(key);}
 let mut ordered=seeds.iter().collect::<Vec<_>>();ordered.sort_by_key(|s|(complexity(s),s.to_string().len(),s.to_string()));ordered.dedup();
 let mut literal=BTreeMap::new();for p in programs{value_literals(p,&mut literal,c,0);}let lits=literal.into_values().collect::<Vec<_>>();
 let mut by_path=BTreeMap::<String,Vec<Value>>::new();let seed_limit=max.clamp(1,12);
 // Cover several independently generated seed shapes and avoid a single
 // wide array monopolising the renewable experiment budget.
 for (i,seed)in ordered.iter().step_by((ordered.len()/seed_limit).max(1)).take(seed_limit).enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source comparison input design".into());}
  // Do not duplicate enormous source values outside the declared grant.
  if seed.to_string().len()as u64>memory/128{continue;}let mut paths=vec![];components(seed,&mut vec![],&mut paths,64,0);
  for segments in paths{let p=pointer(&segments);let Some(v)=seed.pointer(&p)else{continue};let mut compact=alternatives(v,&lits);
   // Cross-source-value recombination is independent of literal vocabulary;
   // full original projection admission still applies.
   if let Some(other)=ordered.get((i+1)%ordered.len()).and_then(|o|o.pointer(&p)){compact.push(other.clone());}
   let bucket=by_path.entry(p.clone()).or_default();for a in compact{if bucket.len()>=max.min(16){break;}let mut next=(**seed).clone();*next.pointer_mut(&p).ok_or("E_INVARIANT: original source probe leaf disappeared")?=a;
    let key=next.to_string();if seen.contains(&key)||!valid(&next)?{continue;}let cost=(key.len()as u64).saturating_mul(16).saturating_add(1024);
    if used.saturating_add(cost)>memory/2{continue;}used+=cost;seen.insert(key);bucket.push(json!({"input":next,"origin":"new-original-projection-admitted-counterfactual","changedPath":p,"usedToFitCandidate":false,"expectedOutputSupplied":false}));
   }
  }
 }
 let mut rows=vec![];for turn in 0..max{let mut added=false;for bucket in by_path.values(){if let Some(row)=bucket.get(turn){rows.push(row.clone());added=true;if rows.len()==max{return Ok(rows);}}}if !added{break;}}
 Ok(rows)
}
fn observably_different(a:&Value,b:&Value)->bool{match(a,b){
 (Value::Number(x),Value::Number(y))=>{let exact=|n:&serde_json::Number|n.as_i64().map(i128::from).or_else(||n.as_u64().map(i128::from));if let Some((u,v))=exact(x).zip(exact(y)){u!=v}else{x.as_f64().zip(y.as_f64()).is_some_and(|(u,v)|u!=v)}},
 (Value::Array(a),Value::Array(b))=>a.len()!=b.len()||a.iter().zip(b).any(|(x,y)|observably_different(x,y)),
 (Value::Object(a),Value::Object(b))=>a.len()!=b.len()||a.iter().any(|(k,x)|b.get(k).is_none_or(|y|observably_different(x,y))),_=>a!=b,
}}
/// Select a small separating set from ACTUAL candidate outputs. Unknown
/// execution and structurally incompatible outputs never become a witness.
pub fn rank(rows:&[Value],candidate_count:usize,max:usize)->Value{
 let mut uncovered=BTreeSet::new();for a in 0..candidate_count{for b in a+1..candidate_count{uncovered.insert((a,b));}}let initial=uncovered.len();let mut selected=vec![];let mut taken=BTreeSet::new();
 for _ in 0..max{
  let mut best:Option<(usize,usize,usize,usize,usize,BTreeSet<(usize,usize)>)>=None;
  for (i,row)in rows.iter().enumerate(){if taken.contains(&i){continue;}let Some(os)=row["outcomes"].as_array()else{continue};if os.len()!=candidate_count{continue;}
   let split=uncovered.iter().filter(|&&(a,b)|os[a]["state"]=="completed"&&os[b]["state"]=="completed"&&observably_different(&os[a]["value"],&os[b]["value"])).copied().collect::<BTreeSet<_>>();
   let score=split.len();if score==0{continue;}let historic=usize::from(row["origin"]!="new-original-projection-admitted-counterfactual");let size=complexity(&row["input"]);let bytes=row["input"].to_string().len();
   let key=(usize::MAX-score,historic,size,bytes,i);if best.as_ref().is_none_or(|(s,h,k,b,j,_)|key<(usize::MAX-*s,*h,*k,*b,*j)){best=Some((score,historic,size,bytes,i,split));}
  }
  let Some((_,_,_,_,i,split))=best else{break;};for pair in &split{uncovered.remove(pair);}taken.insert(i);
  selected.push(json!({"input":rows[i]["input"],"origin":rows[i]["origin"],"actualCandidateOutcomes":rows[i]["outcomes"],"distinctAdditionalCandidatePairs":split.len(),"correctOutcomeKnown":false,"expectedOutput":null}));
 }json!({"candidatePairs":initial,"observationallyDistinguishedPairs":initial-uncovered.len(),"undistinguishedPairsOnExaminedInputs":uncovered.len(),"selectedDiscriminatingInputs":selected,"allCandidateBehaviorsEquivalentEstablished":false,"correctRepairEstablishedByDisagreement":false})
}
/// A source-verified candidate shares most of its actual program with the
/// original closure. Store structural replacements rather than duplicating
/// every unchanged function in every resumable candidate checkpoint.
pub fn program_delta(base:&Value,next:&Value)->Value{
 fn dfs(a:&Value,b:&Value,path:&mut Vec<String>,out:&mut Vec<Value>,depth:usize){
  if out.len()>128||a==b{return;}
  if depth<80{match(a,b){
   (Value::Object(a),Value::Object(b))if a.len()==b.len()&&a.keys().eq(b.keys())=>{for(k,v)in a{path.push(k.clone());dfs(v,&b[k],path,out,depth+1);path.pop();}return;},
   (Value::Array(a),Value::Array(b))if a.len()==b.len()=>{for(i,(x,y))in a.iter().zip(b).enumerate(){path.push(i.to_string());dfs(x,y,path,out,depth+1);path.pop();}return;},_=>{}
  }}out.push(json!({"path":pointer(path),"after":b}));
 }
 let mut edits=vec![];dfs(base,next,&mut vec![],&mut edits,0);let delta=json!({"mode":"original-source-program-delta","edits":edits});
 if edits.len()>128||delta.to_string().len()>=next.to_string().len(){json!({"mode":"complete-source-program","program":next})}else{delta}
}
pub fn materialize_program_delta(base:&Value,delta:&Value)->Result<Value,String>{
 match delta["mode"].as_str(){Some("complete-source-program")=>delta.get("program").cloned().ok_or("E_CHECKPOINT: complete candidate program absent".into()),
 Some("original-source-program-delta")=>{let mut result=base.clone();let edits=delta["edits"].as_array().ok_or("E_CHECKPOINT: source candidate program edits")?;let mut sites=BTreeSet::new();
  for e in edits{let p=e["path"].as_str().ok_or("E_CHECKPOINT: candidate source path")?;if !sites.insert(p){return Err("E_CHECKPOINT: duplicate candidate source location".into());}*result.pointer_mut(p).ok_or("E_CHECKPOINT: original source program delta location absent")?=e["after"].clone();}
  Ok(result)},_=>Err("E_CHECKPOINT: unknown candidate program representation".into())}
}
