//! Learn an independently reusable executable procedure from distinct actual
//! source implementations. Align typed roles, normalize lexical/control
//! structure, abstract genuinely varying source literals, and, for differently
//! implemented but observationally equivalent procedures, synthesize a fresh
//! shared mechanism with the ordinary native grammar. Original target fit or
//! independent labels never supply these prior source observations.
use super::*;
#[path="repository_structural_source_lenses.rs"] mod structural_lenses;

fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())}
fn pins(v:&Value,out:&mut BTreeSet<String>,depth:usize){if depth>12{return;}match v{
 Value::Object(o)=>for(k,v)in o{if matches!(k.as_str(),"sourceSha256"|"sha256"|"originalSourceContentPins"|"actualOriginalSourceContentPins"|"sourceContentLineage"|"originalIndependentWitnessSha256s"|"inheritedOriginalSourceIdentities"){collect_pins(v,out,0);}else if !matches!(k.as_str(),"program"|"input"|"output"|"actualPriorSourceReplay"){pins(v,out,depth+1);}},
 Value::Array(a)=>for v in a{pins(v,out,depth+1)},_=>{}}}
fn collect_pins(v:&Value,out:&mut BTreeSet<String>,d:usize){if d>8{return;}match v{Value::String(s)if hex(s)=>{out.insert(s.clone());},Value::Array(a)=>for v in a{collect_pins(v,out,d+1)},Value::Object(o)=>for v in o.values(){collect_pins(v,out,d+1)},_=>{}}}
fn identity(d:&Donor)->Value{let mut p=BTreeSet::new();pins(&d.source_binding,&mut p,0);json!({"actualOriginalSourceRoot":d.root,"actualOriginalSourcePort":d.symbol,"actualOriginalLanguage":d.language,"actualOriginalProgramDigest":d.pin,"actualOriginalSourceContentPins":p})}
fn disjoint(a:&Donor,z:&Donor)->bool{if a.root==z.root||a.pin==z.pin{return false;}let (xr,xp)=lineage(a);let (yr,yp)=lineage(z);let x=xp.into_iter().collect::<BTreeSet<_>>();let y=yp.into_iter().collect::<BTreeSet<_>>();!x.is_empty()&&!y.is_empty()&&x.is_disjoint(&y)&&xr.into_iter().collect::<BTreeSet<_>>().is_disjoint(&yr.into_iter().collect())}
fn shape_intersection(a:&Value,b:&Value,depth:usize)->Option<Value>{if depth>8||a["kind"]!=b["kind"]{return None;}match a["kind"].as_str()?{
 "integer"=>{let min=a["minimum"].as_i64().unwrap_or(i64::MIN).max(b["minimum"].as_i64().unwrap_or(i64::MIN));let max=a["maximum"].as_i64().unwrap_or(i64::MAX).min(b["maximum"].as_i64().unwrap_or(i64::MAX));(min<=max).then_some(json!({"kind":"integer","minimum":min,"maximum":max}))},
 "string"|"boolean"|"null"=>Some(json!({"kind":a["kind"]})),
 "record"=>{let x=a["fields"].as_object()?;let y=b["fields"].as_object()?;if x.len()!=y.len()||x.keys().ne(y.keys())||x.keys().any(|k|source_projection::record_field_optional(a,k)||source_projection::record_field_optional(b,k)){return None;}Some(json!({"kind":"record","fields":x.iter().map(|(k,v)|Some((k.clone(),shape_intersection(v,&y[k],depth+1)?))).collect::<Option<BTreeMap<_,_>>>()?,"additional":false}))},
 "array"=>{let len=match(a["length"].as_u64(),b["length"].as_u64()){(Some(x),Some(y))if x!=y=>return None,(Some(n),_)|(_,Some(n))=>Some(n),_=>None};let mut s=json!({"kind":"array","items":shape_intersection(&a["items"],&b["items"],depth+1)?});if let Some(n)=len{s["length"]=json!(n);}Some(s)},_=>None}}
fn common_output(a:&Value,b:&Value,depth:usize)->Option<Value>{if depth>8||a["kind"]!=b["kind"]{return None;}match a["kind"].as_str()?{
 "integer"|"string"|"boolean"|"null"=>Some(json!({"kind":a["kind"]})),
 "record"=>{let x=a["fields"].as_object()?;let y=b["fields"].as_object()?;if x.keys().ne(y.keys())||x.keys().any(|k|source_projection::record_field_optional(a,k)||source_projection::record_field_optional(b,k)){return None;}Some(json!({"kind":"record","fields":x.iter().map(|(k,v)|Some((k.clone(),common_output(v,&y[k],depth+1)?))).collect::<Option<BTreeMap<_,_>>>()?,"additional":false}))},
 "array"=>Some(json!({"kind":"array","items":common_output(&a["items"],&b["items"],depth+1)?})),_=>None}}
#[derive(Clone)]struct Alignment{fields:Vec<(String,String,String,Value)>,score:usize}
/// Renewable depth-first search over type-compatible bijections. Exact-name
/// roles lead each local branch, but no role count or permutation is excluded.
#[derive(Clone,Default,serde::Serialize,serde::Deserialize)]
struct AlignmentCursor{selected:Vec<usize>,next:Vec<usize>,done:bool}
fn role_options(a:&Donor,z:&Donor,i:usize)->Vec<(usize,Value)>{let mut out=z.names.iter().enumerate().filter_map(|(j,(_,t))|Some((j,shape_intersection(&a.names[i].1,t,0)?))).collect::<Vec<_>>();out.sort_by_key(|(j,_)|(a.names[i].0!=z.names[*j].0,*j));out}
fn alignment_for(a:&Donor,z:&Donor,selected:&[usize])->Option<Alignment>{if a.names.len()!=z.names.len()||selected.len()!=a.names.len()||selected.iter().collect::<BTreeSet<_>>().len()!=selected.len(){return None;}let mut score=0;let mut fields=Vec::new();for(i,j)in selected.iter().copied().enumerate(){let(name,t)=z.names.get(j)?;let shape=shape_intersection(&a.names[i].1,t,0)?;score+=usize::from(a.names[i].0==*name);fields.push((format!("source_role_{i}"),a.names[i].0.clone(),name.clone(),shape));}Some(Alignment{fields,score})}
fn validate_cursor(a:&Donor,z:&Donor,x:&AlignmentCursor)->bool{x.selected.len()<=a.names.len()&&x.selected.iter().collect::<BTreeSet<_>>().len()==x.selected.len()&&x.selected.iter().enumerate().all(|(i,j)|z.names.get(*j).is_some_and(|(_,t)|shape_intersection(&a.names[i].1,t,0).is_some()))&&(x.done||x.next.len()==x.selected.len()+1||x.selected.is_empty()&&x.next.is_empty())}
fn next_alignment(a:&Donor,z:&Donor,x:&mut AlignmentCursor,work:&mut u64,b:&mut Budget,c:&AtomicBool)->Result<Option<Alignment>,String>{if a.names.len()!=z.names.len(){x.done=true;}if x.next.is_empty()&&!x.done{x.next.push(0);}while !x.done&&*work>0{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source role search".into());}if b.spend(0,1).is_err(){*work=0;return Ok(None);}*work-=1;let i=x.selected.len();if i==a.names.len(){let result=alignment_for(a,z,&x.selected);x.next.pop();if x.selected.pop().is_none(){x.done=true;}return Ok(result);}let options=role_options(a,z,i);let k=x.next[i];if k>=options.len(){x.next.pop();if x.selected.pop().is_none(){x.done=true;}continue;}x.next[i]+=1;let j=options[k].0;if x.selected.contains(&j){continue;}x.selected.push(j);x.next.push(0);}Ok(None)}
fn validate_alignment(a:&Donor,z:&Donor,alignment:&Alignment)->bool{let selected=alignment.fields.iter().map(|(_,_,name,_)|z.names.iter().position(|(n,_)|n==name)).collect::<Option<Vec<_>>>();selected.and_then(|rows|alignment_for(a,z,&rows)).is_some_and(|expected|map_report(&expected)==map_report(alignment))}
fn sample(shape:&Value,seed:usize,depth:usize)->Option<Value>{if depth>8{return None;}Some(match shape["kind"].as_str()?{
 "integer"=>{let lo=shape["minimum"].as_i64().unwrap_or(i64::MIN);let hi=shape["maximum"].as_i64().unwrap_or(i64::MAX);let candidates=[0,1,-1,2,-2,7,-7,11,19,-13,31,-31,lo,hi,((lo as i128+hi as i128)/2)as i64];json!(candidates[seed%candidates.len()].clamp(lo,hi))},
 "boolean"=>json!(seed%2==0),"string"=>json!(["","a","b","alpha","0","one two","é","a/b","東京"," x ","AA","xyy"][seed%12]),"null"=>Value::Null,
 "array"=>{let n=shape["length"].as_u64().unwrap_or((seed%4)as u64)as usize;if n>8{return None;}Value::Array((0..n).map(|i|sample(&shape["items"],seed.wrapping_mul(3).wrapping_add(i*7+1),depth+1)).collect::<Option<Vec<_>>>()?)},
 "record"=>Value::Object(shape["fields"].as_object()?.iter().enumerate().map(|(i,(k,t))|Some((k.clone(),sample(t,seed.wrapping_mul(5+i*2).wrapping_add(i+1),depth+1)?))).collect::<Option<serde_json::Map<String,Value>>>()?),_=>return None})}
fn probe(alignment:&Alignment,seed:usize)->Option<Value>{Some(Value::Object(alignment.fields.iter().enumerate().map(|(i,(k,_,_,t))|Some((k.clone(),sample(t,seed.wrapping_mul(1+i*2).wrapping_add(i*i+1),0)?))).collect::<Option<serde_json::Map<String,Value>>>()?))}
fn mapped(a:&Alignment,v:&Value,side:usize)->Option<Value>{Some(Value::Object(a.fields.iter().map(|(k,x,z,_)|Some((if side==0{x.clone()}else{z.clone()},v.get(k)?.clone()))).collect::<Option<serde_json::Map<String,Value>>>()?))}
fn map_report(a:&Alignment)->Value{json!(a.fields.iter().map(|(role,a,z,t)|json!({"abstractRole":role,"firstOriginalRole":a,"secondOriginalRole":z,"commonOriginalInputType":t})).collect::<Vec<_>>())}
fn read_alignment(v:&Value)->Option<Alignment>{Some(Alignment{fields:v.as_array()?.iter().map(|r|Some((r["abstractRole"].as_str()?.into(),r["firstOriginalRole"].as_str()?.into(),r["secondOriginalRole"].as_str()?.into(),r["commonOriginalInputType"].clone()))).collect::<Option<Vec<_>>>()?,score:0})}
fn normalize_input(path:&str,fields:&BTreeMap<String,String>)->Option<Value>{if path.is_empty(){return Some(json!({"op":"record","fields":fields.iter().map(|(k,v)|(k.clone(),json!({"op":"input","path":format!("/{}",escape(v))}))).collect::<BTreeMap<_,_>>() }));}let tail=path.strip_prefix('/')?;let (head,rest)=tail.split_once('/').map_or((tail,None),|(a,z)|(a,Some(z)));let name=head.replace("~1","/").replace("~0","~");let role=fields.get(&name)?;Some(json!({"op":"input","path":if let Some(rest)=rest{format!("/{}/{}",escape(role),rest)}else{format!("/{}",escape(role))}}))}
struct Normalizer<'a>{defs:&'a serde_json::Map<String,Value>,fields:BTreeMap<String,String>,active:BTreeSet<String>,fuel:usize,scope_serial:usize}
impl Normalizer<'_>{
 fn nested(&mut self,v:&Value,env:&BTreeMap<String,Value>,depth:usize)->Option<Value>{if v["op"].is_string(){return self.expr(v,env,depth);}Some(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Some((k.clone(),self.nested(x,env,depth+1)?))).collect::<Option<serde_json::Map<String,Value>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|self.nested(x,env,depth+1)).collect::<Option<Vec<_>>>()?),_=>v.clone()})}
 fn expr(&mut self,v:&Value,env:&BTreeMap<String,Value>,depth:usize)->Option<Value>{if depth>96||self.fuel==0{return None;}self.fuel-=1;let op=v["op"].as_str()?;match op{
 "const"=>Some(v.clone()),"input"=>normalize_input(v["path"].as_str().unwrap_or(""),&self.fields),"var"=>env.get(v["name"].as_str()?).cloned(),
 "call"=>{let n=v["name"].as_str()?;if !self.active.insert(n.into()){return None;}let f=self.defs.get(n)?.clone();let args=v["args"].as_array()?;let params=f["parameters"].as_array()?;if params.len()!=args.len(){return None;}let mut scope=BTreeMap::new();for(p,a)in params.iter().zip(args){scope.insert(p.as_str()?.into(),self.expr(a,env,depth+1)?);}let result=self.expr(&f["body"],&scope,depth+1);self.active.remove(n);result},
 "let"=>{let mut scope=env.clone();for b in v["bindings"].as_array()?{let value=self.expr(&b["value"],&scope,depth+1)?;scope.insert(b["name"].as_str()?.into(),value);}self.expr(&v["body"],&scope,depth+1)},
 "get"=>{if v.get("default").is_some(){return None;}let base=self.expr(&v["value"],env,depth+1)?;let path=v["path"].as_str()?;if path.is_empty(){return Some(base);}if base["op"]=="input"{return Some(json!({"op":"input","path":format!("{}{path}",base["path"].as_str()?) }));}if base["op"]=="record"{let mut current=base.clone();let mut ok=true;for token in path.strip_prefix('/')?.split('/'){let k=token.replace("~1","/").replace("~0","~");if current["op"]!="record"||current["fields"].get(&k).is_none(){ok=false;break;}current=current["fields"][&k].clone();}if ok{return Some(current);}}Some(json!({"op":"get","value":base,"path":path}))},
 "fold"|"map"|"filter"|"sort"|"unique"|"iterate"=>{let mut out=v.clone();let mut scope=env.clone();let scope_id=self.scope_serial;self.scope_serial+=1;let pairs:Vec<(&str,&str)>=if op=="iterate"{vec![("stateName","state"),("indexName","iteration")]}else{let mut p=vec![("itemName","item"),("indexName","index")];if op=="fold"{p.push(("accumulatorName","acc"));}p};for(k,default)in pairs{let name=v[k].as_str().unwrap_or(default);let alias=format!("abstract_scope_{scope_id}_{default}");out[k]=json!(alias);scope.insert(name.into(),json!({"op":"var","name":alias}));}for k in ["value","initial","maximum"]{if let Some(node)=v.get(k){out[k]=self.expr(node,env,depth+1)?;}}for k in ["body","condition","key"]{if let Some(node)=v.get(k){out[k]=self.expr(node,&scope,depth+1)?;}}Some(out)},
 _=>{let mut out=serde_json::Map::new();for(k,x)in v.as_object()?{out.insert(k.clone(),self.nested(x,env,depth+1)?);}Some(Value::Object(out))}
 }}
}
fn normalized(d:&Donor,alignment:&Alignment,side:usize,fuel:usize)->Option<Value>{let mut n=Normalizer{defs:d.program["functions"].as_object()?,fields:alignment.fields.iter().map(|(r,a,z,_)|(if side==0{a.clone()}else{z.clone()},r.clone())).collect(),active:BTreeSet::new(),fuel,scope_serial:0};n.expr(&d.program["body"],&BTreeMap::new(),0)}
#[derive(Clone)]struct Variation{role:String,first:Value,second:Value,shape:Value}
struct Anti{vars:Vec<Variation>,shared:usize,fuel:usize}
impl Anti{
 fn unify(&mut self,a:&Value,b:&Value,depth:usize)->Option<Value>{if depth>96||self.fuel==0{return None;}self.fuel-=1;if a["op"]=="const"&&b["op"]=="const"{if a==b{return Some(a.clone());}let x=&a["value"];let z=&b["value"];if x.is_object()||z.is_object()||x.is_array()||z.is_array(){return None;}let ty=shape(&[x.clone(),z.clone()]);if ty["kind"]=="any"||ty["kind"]=="null"{return None;}let role=if let Some(v)=self.vars.iter().find(|r|r.first==*x&&r.second==*z){v.role.clone()}else{let role=format!("source_variation_{}",self.vars.len());self.vars.push(Variation{role:role.clone(),first:x.clone(),second:z.clone(),shape:ty});role};return Some(json!({"op":"input","path":format!("/{role}")}));}
 if a["op"].is_string(){if a["op"]!=b["op"]{return None;}if !matches!(a["op"].as_str(),Some("const"|"var"|"input")){self.shared+=1;}}
 match(a,b){(Value::Object(x),Value::Object(y))if x.keys().eq(y.keys())=>Some(Value::Object(x.iter().map(|(k,v)|Some((k.clone(),self.unify(v,&y[k],depth+1)?))).collect::<Option<serde_json::Map<String,Value>>>()?)),(Value::Array(x),Value::Array(y))if x.len()==y.len()=>Some(Value::Array(x.iter().zip(y).map(|(v,z)|self.unify(v,z,depth+1)).collect::<Option<Vec<_>>>()?)),_ if a==b=>Some(a.clone()),_=>None}
 }}
fn varied_input(input:&Value,vars:&[Variation],side:usize)->Value{let mut input=input.as_object().cloned().unwrap_or_default();for v in vars{input.insert(v.role.clone(),if side==0{v.first.clone()}else{v.second.clone()});}Value::Object(input)}
#[derive(Clone)]struct Observation{input:Value,outputs:[Value;2],receipts:[Value;2]}
struct ProbeCache{rows:BTreeMap<(String,String),Option<Value>>,remaining:usize,executions:usize}
impl ProbeCache{fn run(&mut self,d:&Donor,input:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{let key=(d.pin.clone(),input.to_string());if let Some(v)=self.rows.get(&key){return Ok(v.clone());}if self.remaining==0{return Ok(None);}self.remaining-=1;self.executions+=1;let value=match b.run(&d.program,input,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>None};self.rows.insert(key,value.clone());Ok(value)}}
fn observe(a:&Donor,z:&Donor,alignment:&Alignment,seeds:impl Iterator<Item=usize>,excluded:&BTreeSet<String>,limit:usize,cache:&mut ProbeCache,b:&mut Budget,c:&AtomicBool)->Result<Vec<Observation>,String>{let mut seen=excluded.clone();let mut rows=vec![];for seed in seeds{if rows.len()>=limit{break;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source abstraction observation".into());}let Some(input)=probe(alignment,seed)else{continue;};if !seen.insert(input.to_string()){continue;}let mut results=vec![];for (i,d)in [a,z].iter().enumerate(){let actual=mapped(alignment,&input,i).ok_or("E_INTEGRITY: source alignment input projection")?;let fields=json!({"kind":"record","fields":d.names.iter().cloned().collect::<BTreeMap<_,_>>(),"additional":false});if !source_projection::matches_value_shape(&fields,&actual)?{break;}match cache.run(d,&actual,b,c)?{Some(v)=>results.push(v),None=>break,}}
 if results.len()==2{rows.push(Observation{input,outputs:[results[0]["output"].clone(),results[1]["output"].clone()],receipts:[results[0]["receipt"].clone(),results[1]["receipt"].clone()]});}}
 Ok(rows)}
// A structural correspondence chosen among permutations needs evidence
// that independently changes each nonconstant source role. Correlated
// seed-only probes may leave a wrong mapping observationally invisible.
fn singleton_shape(shape:&Value)->bool{
 match shape["kind"].as_str(){
    Some("null")=>true,Some("integer")=>shape["minimum"].is_i64()&&shape["minimum"]==shape["maximum"],Some("unsignedInteger")=>shape["minimum"].is_u64()&&shape["minimum"]==shape["maximum"],
    Some("array")=>shape["length"].as_u64()==Some(0)||shape["length"].is_u64()&&singleton_shape(&shape["items"]),
    Some("record")=>shape["additional"]!=true&&shape["fields"].as_object().is_some_and(|f|f.iter().all(|(k,v)|!source_projection::record_field_optional(shape,k)&&singleton_shape(v))),
    _=>false
 }
}
fn coordinate_coverage(alignment:&Alignment,inputs:&[Value])->Option<Value>{
 let mut covered=vec![];
 for(role,_,_,shape)in &alignment.fields{
    if singleton_shape(shape){covered.push(json!({"abstractRole":role,"actualOriginalTypeIsSingleton":true}));continue;}
    let mut groups=BTreeMap::<String,usize>::new();let mut pair=None;
    for(i,v)in inputs.iter().enumerate(){let fields=v.as_object()?;
        let key=json!(fields.iter().filter(|(k,_)|*k!=role).collect::<BTreeMap<_,_>>()).to_string();
        if let Some(old)=groups.get(&key){if inputs[*old].get(role)!=v.get(role){pair=Some((*old,i));break;}}else{groups.insert(key,i);}
    }
    let(before,after)=pair?;
    covered.push(json!({"abstractRole":role,"actualOriginalTypeIsSingleton":false,"actualFirstDistinctOriginalProbeOrdinal":before,"actualSecondDistinctOriginalProbeOrdinal":after,"allOtherOriginalInputRoleValuesUnchanged":true}));
 }
 Some(json!(covered))
}
fn finite_cardinality(shape:&Value)->Option<u128>{
 match shape["kind"].as_str()?{
    "null"=>Some(1),"boolean"=>Some(2),
    "integer"=>{let low=shape["minimum"].as_i64().unwrap_or(i64::MIN)as i128;let high=shape["maximum"].as_i64().unwrap_or(i64::MAX)as i128;u128::try_from(high-low+1).ok()},
    "unsignedInteger"=>{let low=shape["minimum"].as_u64().unwrap_or(0)as i128;let high=shape["maximum"].as_u64().unwrap_or(u64::MAX)as i128;u128::try_from(high-low+1).ok()},
    "array"=>{let size=shape["length"].as_u64()?;if size==0{return Some(1);}finite_cardinality(&shape["items"])?.checked_pow(u32::try_from(size).ok()?)},
    "record"=>{if shape["additional"]==true{return None;}shape["fields"].as_object()?.iter().try_fold(1u128,|size,(k,v)|{if source_projection::record_field_optional(shape,k){return None;}size.checked_mul(finite_cardinality(v)?)})},
    _=>None
 }
}
fn structural_sample(shape:&Value,seed:usize,remaining:&mut usize)->Option<Value>{
 if *remaining==0{return None;}*remaining-=1;
 match shape["kind"].as_str()?{
    "integer"|"unsignedInteger" if seed>=15=>{
       let(low,high)=if shape["kind"]=="unsignedInteger"{(shape["minimum"].as_u64().unwrap_or(0)as i128,shape["maximum"].as_u64().unwrap_or(u64::MAX)as i128)}else{(shape["minimum"].as_i64().unwrap_or(i64::MIN)as i128,shape["maximum"].as_i64().unwrap_or(i64::MAX)as i128)};if high<low{return None;}
       let width=u128::try_from(high-low+1).ok()?;
       let small=if seed%2==0{seed as i128}else{-(seed as i128)};
       let candidate=if seed%3==0{let residue=(seed as u128).wrapping_mul(11400714819323198485u128)%width;low+i128::try_from(residue).ok()?}else{small.clamp(low,high)};
       if shape["kind"]=="unsignedInteger"{Some(json!(u64::try_from(candidate).ok()?))}else{Some(json!(i64::try_from(candidate).ok()?))}
    },
    "number" if seed>=12=>Some(json!((if seed%2==0{seed as f64}else{-(seed as f64)})/4.0)),
    "string" if seed>=12=>Some(json!(format!("source-probe-{seed}"))),
    "array"=>{let n=shape["length"].as_u64().map(usize::try_from).transpose().ok()?.unwrap_or(seed%5);if n>*remaining{return None;}
       Some(Value::Array((0..n).map(|i|structural_sample(&shape["items"],seed.wrapping_mul(3).wrapping_add(i*7+1),remaining)).collect::<Option<Vec<_>>>()?))},
    "record"=>Some(Value::Object(shape["fields"].as_object()?.iter().enumerate().map(|(i,(k,t))|Some((k.clone(),structural_sample(t,seed.wrapping_mul(5+i*2).wrapping_add(i+1),remaining)?))).collect::<Option<serde_json::Map<String,Value>>>()?)),
    _=>sample(shape,seed,0)
 }
}
fn coordinate_probe(alignment:&Alignment,seed:usize,role_index:Option<usize>,memory:u64)->Option<Value>{
 let mut remaining=(memory/512).min(usize::MAX as u64)as usize;
 let mut value=BTreeMap::new();
 for(i,(key,_,_,shape))in alignment.fields.iter().enumerate(){
    let base_seed=seed.wrapping_mul(1+i*2).wrapping_add(i*i+1);
    let initial=structural_sample(shape,base_seed,&mut remaining)?;
    let v=if role_index==Some(i){
        let mut alternative=None;
        // Exact finite typed probes are derived, not additional guessed
        // source values. Try alternate source-native type representatives.
        for offset in 1..=16{let mut room=remaining;if let Some(next)=structural_sample(shape,base_seed.wrapping_add(offset),&mut room){if next!=initial{alternative=Some(next);remaining=room;break;}}}
        alternative?
    }else{initial};
    value.insert(key.clone(),v);
 }
 Some(json!(value))
}
fn observe_coordinates(a:&Donor,z:&Donor,alignment:&Alignment,start:usize,excluded:&BTreeSet<String>,minimum:usize,cache:&mut ProbeCache,b:&mut Budget,c:&AtomicBool)->Result<Vec<Observation>,String>{
 let mut seen=excluded.clone();let mut rows=vec![];let mut seed=start;let memory=b.memory_limit()/8;
 let cardinality=alignment.fields.iter().try_fold(1u128,|size,(_,_,_,shape)|size.checked_mul(finite_cardinality(shape)?));
 if coordinate_probe(alignment,start,None,memory).is_none(){return Ok(rows);}
 let active=alignment.fields.iter().enumerate().filter(|(_,r)|!singleton_shape(&r.3)).map(|(i,_)|i).collect::<Vec<_>>();
 // Each incomplete physical grant resumes the exact existing probe cache.
 // The next traversal may reopen those inputs and continue toward a full
 // coordinate coverage witness without opening independent target labels.
 loop{
    if cache.remaining==0||cardinality.is_some_and(|n|seen.len()as u128>=n){return Ok(rows);}
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native structural original role probes".into());}
    for role in std::iter::once(None).chain(active.iter().copied().map(Some)){
       if cache.remaining==0{return Ok(rows);}b.spend(1,1)?;
       let Some(input)=coordinate_probe(alignment,seed,role,memory)else{continue;};
       if !seen.insert(input.to_string()){continue;}
       let mut results=vec![];
       for (i,d)in [a,z].iter().enumerate(){
          let actual=mapped(alignment,&input,i).ok_or("E_INTEGRITY: exact structural source input role projection")?;
          let fields=json!({"kind":"record","fields":d.names.iter().cloned().collect::<BTreeMap<_,_>>(),"additional":false});
          if !source_projection::matches_value_shape(&fields,&actual)?{break;}
          match cache.run(d,&actual,b,c)?{Some(v)=>results.push(v),None=>break}
       }
       if results.len()==2{
          rows.push(Observation{input,outputs:[results[0]["output"].clone(),results[1]["output"].clone()],receipts:[results[0]["receipt"].clone(),results[1]["receipt"].clone()]});
          if rows.len()>=minimum&&coordinate_coverage(alignment,&rows.iter().map(|r|r.input.clone()).collect::<Vec<_>>()).is_some(){return Ok(rows);}
       }
    }
    seed=seed.checked_add(1).ok_or("E_RESOURCE: native structural source probe ordinal")?;
 }
}
fn assess(p:&Value,alignment:&Alignment,vars:&[Variation],rows:&[Observation],b:&mut Budget,c:&AtomicBool)->Result<Option<Vec<Value>>,String>{let mut reports=vec![];for row in rows{for side in 0..2{let input=varied_input(&row.input,vars,side);let actual=match b.run(p,&input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};if actual["output"]!=row.outputs[side]{return Ok(None);}reports.push(json!({"actualSourcePairIndex":side,"anonymousSourceProbe":row.input,"actualOriginalSourceInput":mapped(alignment,&row.input,side),"actualOriginalSourceOutput":row.outputs[side],"actualOriginalSourceNativeReceipt":row.receipts[side],"actualAbstractionInput":input,"actualAbstractionOutput":actual["output"],"actualAbstractionNativeReceipt":actual["receipt"],"matched":true}));}}Ok(Some(reports))}
fn donor(artifact:&Value)->Result<Donor,String>{let body=&artifact["body"];let id=nonempty(artifact,"digest")?;if artifact["digest"]!=digest("control.cross-source-executable-abstraction",body)?||body["schema"]!="asterion.control.cross-source-executable-abstraction/1"||body["actualSourceDerivedReservedReplayMatched"]!=true||body["actualIndependentOriginalTargetMeaningEstablished"]!=false||body["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact native source abstraction evidence changed".into());}let program=body["program"].clone();analysis::pure_closed(&program)?;let pin=digest("control.target-source-program",&program)?;if body["frozenProgramDigest"]!=pin{return Err("E_INTEGRITY: exact frozen source abstraction program changed".into());}
 let names=body["inputShape"]["fields"].as_object().ok_or("E_SCOPE: actual source abstraction interface")?.iter().map(|(k,s)|(k.clone(),s.clone())).collect();let root=format!("native-cross-source-abstraction:{id}");let symbol=format!("shared_source_relation_{}",&id[..16]);let(link,entry)=mechanism_linker::link(&program,&format!("repository-cross-source:{id}"))?;let mut source_binding=json!({"actualCrossSourceAbstractionDigest":id,"originalSourceEvidence":body["sourceImplementations"],"actualAuxiliaryOriginalSourceMechanisms":body["auxiliaryOriginalMechanisms"],"actualSourceRoleAlignment":body["sourceRoleAlignment"],"actualTypedVariationRoles":body["variationRoles"],"actualSourceDerivedIndependentProbeQualification":body["actualSourceDerivedReservedReplayMatched"],"actualIndependentOriginalTargetMeaningEstablished":false,"externalEffectsAuthorized":false});
 if body["actualOriginalStructuralSourceLens"].is_object(){source_binding["actualOriginalStructuralSourceLens"]=body["actualOriginalStructuralSourceLens"].clone();}
 Ok(Donor{root,symbol,language:"native-cross-source-abstraction".into(),program,names,return_shape:body["outputShape"].clone(),source_binding,link,entry,pin})}
/// A bounded separate native acquisition tranche cannot consume the current
/// objective's entire remaining synthesis grant. All actual consumed native
/// work is charged back to the original parent budget exactly once.
pub(super) fn acquire(q:&Value,donors:&[Donor],capacity:usize,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Donor>,Vec<Value>,Value),String>{
 if capacity==0||donors.len()<2||q["grant"]["disableCrossSourceAbstractionAcquisition"]==true{return Ok((vec![],vec![],Value::Null));}
 let corpus=digest("control.cross-source-discovery.original-source-corpus",&json!(donors.iter().map(identity).collect::<Vec<_>>()))?;
 let supplied=&q["crossSourceAbstractionCheckpoint"];
 let combined=supplied["body"]["schema"]=="asterion.control.cross-source-combined-discovery-cursor/1";
 let mut old_cursor=supplied.clone();let mut lens_cursor=Value::Null;let mut legacy_complete=false;let mut saved_legacy=vec![];let mut lens_complete=false;let mut saved_lens=vec![];
 if combined{
    let body=&supplied["body"];
    if supplied["digest"]!=digest("control.cross-source-combined-discovery.cursor",body)?||body["originalSourceCorpusDigest"]!=corpus||body["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact combined native source abstraction continuation changed".into());}
    old_cursor=body["originalSourceDiscoveryCheckpoint"].clone();lens_cursor=body["structuralSourceLensCheckpoint"].clone();
    legacy_complete=body["actualOriginalSourceDiscoveryComplete"]==true;lens_complete=body["actualStructuralLensDiscoveryComplete"]==true;
    saved_legacy=body["actualRetainedOriginalSourceArtifacts"].as_array().cloned().ok_or("E_INTEGRITY: exact combined retained original source artifacts")?;
    saved_lens=body["actualRetainedStructuralLensArtifacts"].as_array().cloned().ok_or("E_INTEGRITY: exact combined retained source lens artifacts")?;
 }
 let steps=b.remaining_steps()/8;let primitive=b.remaining_primitive()/8;
 if steps<512||primitive<16384{return Ok((vec![],vec![],json!({"actualCrossSourceAbstractionAcquisitionUnresolved":"remaining native acquisition grant insufficient","crossSourceAbstractionCheckpoint":supplied})));}
 let mut task=q.clone();if !task["grant"].is_object(){task["grant"]=json!({});}task["grant"]["steps"]=json!(steps);task["grant"]["primitiveWork"]=json!(primitive);
 task["crossSourceAbstractionCheckpoint"]=old_cursor;
 let mut child=Budget::new(&task)?;
 let lens_possible=!lens_complete&&donors.iter().enumerate().any(|(i,a)|donors.iter().skip(i+1).any(|z|disjoint(a,z)&&(a.names.len()!=z.names.len()||common_output(&a.return_shape,&z.return_shape,0).is_none()||
       a.names.iter().any(|(_,t)|!z.names.iter().any(|(_,s)|shape_intersection(t,s,0).is_some()))||
       z.names.iter().any(|(_,t)|!a.names.iter().any(|(_,s)|shape_intersection(t,s,0).is_some())))));
 let legacy_capacity=if lens_possible&&capacity>1{capacity-1}else{capacity};
 let legacy=if legacy_complete{
    match reopen(&json!(saved_legacy),donors,&mut child,c){
        Ok(ds)=>Ok((ds,saved_legacy.clone(),json!({"actualRetainedOriginalSourceAbstractionsReopened":true,"crossSourceAbstractionCheckpoint":Value::Null}))),
        Err(e)if e.starts_with("E_RESOURCE")=>Ok((vec![],saved_legacy.clone(),json!({"actualRetainedOriginalSourceAbstractionsRenewalRequired":e,"crossSourceAbstractionCheckpoint":Value::Null}))),
        Err(e)=>Err(e)
    }
 }else{acquire_under_grant(&task,donors,legacy_capacity,&mut child,c)};
 let legacy_used=child.receipt();b.settle_investigation(&child)?;
 let (mut admitted,legacy_artifacts,mut report)=legacy?;
 if !report.is_object(){report=json!({});}
 let old_cursor=report["crossSourceAbstractionCheckpoint"].clone();
 legacy_complete=old_cursor.is_null();
 let legacy_reopen_pending=report["actualRetainedOriginalSourceAbstractionsRenewalRequired"].is_string();
 let remaining_capacity=capacity.saturating_sub(legacy_artifacts.len());
 // Continue the same source-abstraction path for differently grouped
 // structural records that the original top-level typed alignment cannot
 // admit. Isolate real acquisition computation from the target task.
 let lens_trial=if lens_complete{
    match b.investigation_slice(8){
        Ok(mut child)=>{let r=reopen(&json!(saved_lens),donors,&mut child,c);let used=child.receipt();b.settle_investigation(&child)?;
            match r{Ok(ds)=>Ok((ds,saved_lens.clone(),json!({"actualStructuralSourceLensArtifactsReopened":true,"actualStructuralSourceLensSearchIncomplete":false,"actualResourceReceipt":used,"structuralSourceLensCheckpoint":Value::Null}))),Err(e)=>Err(e)}},
        Err(e)=>Err(e)
    }
 }else if remaining_capacity>0{
    match b.investigation_slice(8){
        Ok(mut child)=>{let result=structural_lenses::acquire(q,donors,remaining_capacity,&lens_cursor,&mut child,c);let used=child.receipt();b.settle_investigation(&child)?;
            result.map(|(ds,artifacts,mut r)|{if r.is_object(){r["actualResourceReceipt"]=used;}(ds,artifacts,r)})},
        Err(e)=>Err(e)
    }
 }else{Ok((vec![],saved_lens.clone(),json!({"actualStructuralSourceLensSearchIncomplete":true,"actualNativeSourceRoleCapacityRenewalRequired":true,"structuralSourceLensCheckpoint":lens_cursor})))};
 let previously_lens_complete=lens_complete;
 let (lens_donors,lens_artifacts,lens_report)=match lens_trial{
    Ok(r)=>r,
    Err(e)if e.starts_with("E_RESOURCE")=>(vec![],saved_lens,json!({"actualStructuralSourceLensRenewalRequired":e,"actualStructuralSourceLensSearchIncomplete":!previously_lens_complete,"actualStructuralSourceLensReopenPending":previously_lens_complete,"structuralSourceLensCheckpoint":lens_cursor})),
    Err(e)=>return Err(e)
 };
 let lens_cursor=lens_report["structuralSourceLensCheckpoint"].clone();
 lens_complete=lens_report["actualStructuralSourceLensSearchIncomplete"]!=true&&lens_cursor.is_null();
 admitted.extend(lens_donors);
 let mut artifacts=legacy_artifacts.clone();artifacts.extend(lens_artifacts.iter().cloned());
 let pending=if !legacy_complete||!lens_complete||legacy_reopen_pending||lens_report["actualStructuralSourceLensReopenPending"]==true{
    let body=json!({"schema":"asterion.control.cross-source-combined-discovery-cursor/1","originalSourceCorpusDigest":corpus,
      "originalSourceDiscoveryCheckpoint":old_cursor,"actualOriginalSourceDiscoveryComplete":legacy_complete,"actualRetainedOriginalSourceArtifacts":if legacy_complete{legacy_artifacts}else{vec![]},
      "structuralSourceLensCheckpoint":lens_cursor,"actualStructuralLensDiscoveryComplete":lens_complete,"actualRetainedStructuralLensArtifacts":if lens_complete{lens_artifacts}else{vec![]},"externalEffectsAuthorized":false});
    b.memory(&body)?;json!({"digest":digest("control.cross-source-combined-discovery.cursor",&body)?,"body":body})
 }else{Value::Null};
 report["actualBoundedNativeAcquisitionReceipt"]=legacy_used;
 report["actualStructuralSourceLensAcquisition"]=lens_report;
 report["actualAdmittedExecutableAbstractionCount"]=json!(admitted.len());
 report["actualSourceRoleSearchIncomplete"]=json!(!legacy_complete||!lens_complete||legacy_reopen_pending||report["actualStructuralSourceLensAcquisition"]["actualStructuralSourceLensReopenPending"]==true);
 report["crossSourceAbstractionCheckpoint"]=pending;
 Ok((admitted,artifacts,report))
}
fn acquire_under_grant(q:&Value,donors:&[Donor],capacity:usize,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Donor>,Vec<Value>,Value),String>{if capacity==0||donors.len()<2||q["grant"]["disableCrossSourceAbstractionAcquisition"]==true{return Ok((vec![],vec![],Value::Null));}
 let mut pairs=vec![];for i in 0..donors.len(){for j in i+1..donors.len(){let a=&donors[i];let z=&donors[j];if !disjoint(a,z)||a.names.len()!=z.names.len()||common_output(&a.return_shape,&z.return_shape,0).is_none(){continue;}let score=a.names.iter().filter(|(name,t)|z.names.iter().any(|(n,s)|n==name&&shape_intersection(t,s,0).is_some())).count();pairs.push((usize::from(a.language!=z.language),score,i,j));}}
 pairs.sort_by_key(|(different,score,i,j)|(std::cmp::Reverse(*different),std::cmp::Reverse(*score),*i,*j));
 let exact_sources=json!(donors.iter().map(identity).collect::<Vec<_>>());let identity_pin=digest("control.cross-source-discovery.original-source-corpus",&exact_sources)?;let checkpoint=&q["crossSourceAbstractionCheckpoint"];let mut pair_index=0usize;let mut cursor=AlignmentCursor::default();let mut pending_alignment:Option<Alignment>=None;let mut viable:Vec<Value>=vec![];let mut artifacts=vec![];let mut gaps=vec![];let mut assessed_alignment_count=0usize;
 if !checkpoint.is_null(){let body=&checkpoint["body"];if body["schema"]!="asterion.control.cross-source-discovery-cursor/1"||checkpoint["digest"]!=digest("control.cross-source-discovery.cursor",body)?||body["originalSourceCorpusDigest"]!=identity_pin||body["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact source abstraction discovery continuation changed".into());}pair_index=body["nextPairIndex"].as_u64().ok_or("E_INTEGRITY: source discovery pair index")? as usize;cursor=serde_json::from_value(body["alignmentCursor"].clone()).map_err(|_|"E_INTEGRITY: source discovery role cursor")?;pending_alignment=read_alignment(&body["pendingAlignment"]);viable=body["currentPairAlternatives"].as_array().cloned().ok_or("E_INTEGRITY: current source discovery alternatives")?;artifacts=body["completedArtifacts"].as_array().cloned().ok_or("E_INTEGRITY: retained discovered abstractions")?;assessed_alignment_count=body["assessedAlignmentsCurrentPair"].as_u64().unwrap_or(0)as usize;if pair_index>pairs.len(){return Err("E_INTEGRITY: source discovery pair cursor outside corpus".into());}if let Some((_,_,i,j))=pairs.get(pair_index){if !validate_cursor(&donors[*i],&donors[*j],&cursor)||pending_alignment.as_ref().is_some_and(|x|!validate_alignment(&donors[*i],&donors[*j],x)){return Err("E_INTEGRITY: original typed role continuation changed".into());}}}
 let max=capacity;let mut work=q["grant"]["primitiveWork"].as_u64().unwrap_or(500000)/32;let initial_work=work;let mut cache=ProbeCache{rows:BTreeMap::new(),remaining:q["grant"]["maxCrossSourceAbstractionObservations"].as_u64().unwrap_or_else(||q["grant"]["steps"].as_u64().unwrap_or(12000)/128).max(1)as usize,executions:0};let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 if pending_alignment.is_some(){for row in checkpoint["body"]["pendingProbeRows"].as_array().into_iter().flatten(){let source=nonempty(row,"sourceProgramDigest")?;let input=nonempty(row,"inputJson")?;if pairs.get(pair_index).is_none_or(|(_,_,i,j)|source!=donors[*i].pin&&source!=donors[*j].pin)||serde_json::from_str::<Value>(&input).is_err(){return Err("E_INTEGRITY: pending source abstraction observation identity".into());}cache.rows.insert((source,input),row.get("nativeOutcome").filter(|v|!v.is_null()).cloned());}}
 'pairs:while pair_index<pairs.len()&&artifacts.len()<max&&work>0&&cache.remaining>0{let (_,_,i,j)=pairs[pair_index];let a=&donors[i];let z=&donors[j];
 while !cursor.done||pending_alignment.is_some(){if cache.remaining==0||work==0||serde_json::to_vec(&viable).map_err(|e|e.to_string())?.len()as u64>memory/8{break 'pairs;}let alignment=match pending_alignment.take(){Some(a)=>a,None=>match next_alignment(a,z,&mut cursor,&mut work,b,c)?{Some(a)=>a,None=>{if cursor.done{break;}else{break 'pairs;}}}};let align_retry=alignment.clone();let result=(||->Result<Option<Value>,String>{let fuel=(work.min(memory/128)).max(1)as usize;let normal_a=normalized(a,&alignment,0,fuel);let normal_z=normalized(z,&alignment,1,fuel);let mut anti=Anti{vars:vec![],shared:0,fuel};let shared=normal_a.as_ref().zip(normal_z.as_ref()).and_then(|(a,z)|anti.unify(a,z,0)).filter(|_|anti.shared>=2);
 let require_coordinates=q["actualStructuralSourceLensRequiresCoordinateCoverage"]==true;
 let rows=if require_coordinates{observe_coordinates(a,z,&alignment,0,&BTreeSet::new(),3,&mut cache,b,c)?}else{observe(a,z,&alignment,0..18,&BTreeSet::new(),5,&mut cache,b,c)?};
 let coordinate_fit=if require_coordinates{let Some(v)=coordinate_coverage(&alignment,&rows.iter().map(|r|r.input.clone()).collect::<Vec<_>>())else{return Ok(None);};v}else{Value::Null};
 if rows.len()<3||rows.iter().flat_map(|r|r.outputs.iter().map(Value::to_string)).collect::<BTreeSet<_>>().len()<2{return Ok(None);}
 let mut mechanism=Value::Null;let mut auxiliary_original_mechanisms=vec![];let mut vars=vec![];let mut route=Value::Null;let mut development_replay=None;
 if let Some(body)=shared{let p=program(body,&BTreeMap::new());if analysis::pure_closed(&p).is_ok(){if let Some(replay)=assess(&p,&alignment,&anti.vars,&rows,b,c)?{development_replay=Some(replay);mechanism=p;vars=anti.vars;route=json!({"kind":"source-structural-semantic-anti-unification","preservedInteriorOperationCount":anti.shared,"abstractedTypedSourceLiteralRelations":vars.len(),"differentSourceLexicalAndCallStructuresNormalized":true});}}}
 if mechanism.is_null()&&rows.iter().all(|r|r.outputs[0]==r.outputs[1]){let ins=rows.iter().map(|r|r.input.clone()).collect::<Vec<_>>();let outs=rows.iter().map(|r|r.outputs[0].clone()).collect::<Vec<_>>();let mut task=q.clone();for key in ["actualUnifiedExperienceDeficiency","hostOriginalUnifiedExperienceDeficiencyRevalidated","independentEvaluationDocument","independentEffectWorkflowDocument"]{if let Some(o)=task.as_object_mut(){o.remove(key);}}task["sourceRoot"]=json!(format!("source-equivalence-construction:{}:{}",a.pin,z.pin));task["grant"]["maxSharedTypedSynthesisSteps"]=json!(q["grant"]["maxSharedTypedSynthesisSteps"].as_u64().unwrap_or(1024));let mut auxiliary:Vec<Donor>=vec![];for d in donors{if disjoint(a,d)&&disjoint(z,d)&&auxiliary.iter().all(|other|disjoint(other,d)){auxiliary.push(d.clone());}}let term=repository_shared_synthesis_kernel::search(&ins,&outs,&auxiliary,&task,"Construct the common executable input-output relation observed from distinct original source implementations",b,c)?;if let Some(t)=term.filter(|t|!t.ambiguous){let mut defs=BTreeMap::new();for i in &t.sources{for(k,v)in &auxiliary[*i].link{if defs.insert(k.clone(),v.clone()).is_some_and(|old|old!=*v){return Err("E_INTEGRITY: independent auxiliary source callable collision".into());}}}let p=program(t.code,&defs);if analysis::pure_closed(&p).is_ok(){if let Some(replay)=assess(&p,&alignment,&[],&rows,b,c)?{development_replay=Some(replay);mechanism=p;auxiliary_original_mechanisms=auxiliary.iter().map(identity).collect();route=json!({"kind":"independent-common-typed-program-synthesis-from-different-source-implementations","actualNativeSynthesis":t.description,"actualAuxiliaryOriginalSourceOperatorCallsReused":!t.sources.is_empty(),"originalComparedSourceOperatorCallsReused":false});}}}}
 if mechanism.is_null(){gaps.push(json!({"actualOriginalSourceImplementations":[identity(a),identity(z)],"actualTypedRoleAlignment":map_report(&alignment),"actualDifferingSourceMechanismStructure":normal_a!=normal_z,"actualCommonObservedBehavior":rows.iter().all(|r|r.outputs[0]==r.outputs[1]),"actualOriginalSourceMechanismAbstractionUnresolved":true,"requiredNativeSemanticAcquisition":"new typed executable operator or common structural relation","actualCurrentObjectiveHoldoutUsed":false}));return Ok(None);}
 let development=development_replay.ok_or("E_INTEGRITY: actual source abstraction development replay absent")?;let excluded=rows.iter().map(|r|r.input.to_string()).collect::<BTreeSet<_>>();let frozen=digest("control.target-source-program",&mechanism)?;
 let reserved=if require_coordinates{observe_coordinates(a,z,&alignment,19,&excluded,2,&mut cache,b,c)?}else{observe(a,z,&alignment,19..43,&excluded,4,&mut cache,b,c)?};
 let coordinate_reserved=if require_coordinates{let Some(v)=coordinate_coverage(&alignment,&reserved.iter().map(|r|r.input.clone()).collect::<Vec<_>>())else{return Ok(None);};v}else{Value::Null};
 if reserved.len()<2{return Ok(None);}let Some(reserved_replay)=assess(&mechanism,&alignment,&vars,&reserved,b,c)?else{return Ok(None);};let mut fields=alignment.fields.iter().map(|(r,_,_,t)|(r.clone(),t.clone())).collect::<BTreeMap<_,_>>();for v in &vars{fields.insert(v.role.clone(),v.shape.clone());}let Some(output_shape)=common_output(&a.return_shape,&z.return_shape,0)else{return Ok(None);};
 let mut body=json!({"schema":"asterion.control.cross-source-executable-abstraction/1","sourceImplementations":[identity(a),identity(z)],"auxiliaryOriginalMechanisms":auxiliary_original_mechanisms,"sourceRoleAlignment":map_report(&alignment),"variationRoles":vars.iter().map(|v|json!({"abstractRole":v.role,"shape":v.shape,"firstOriginalSourceLiteral":v.first,"secondOriginalSourceLiteral":v.second})).collect::<Vec<_>>(),"actualNormalizedSourceProgramDigests":[normal_a.as_ref().map(|v|digest("control.source-abstraction.normalized",v)).transpose()?,normal_z.as_ref().map(|v|digest("control.source-abstraction.normalized",v)).transpose()?],"actualConstructionRoute":route,"program":mechanism,"frozenProgramDigest":frozen,"inputShape":{"kind":"record","fields":fields,"additional":false},"outputShape":output_shape,"sourceDevelopmentReplay":development,"sourceDerivedReservedReplay":reserved_replay,"actualSourceDerivedReservedReplayMatched":true,"reservedSourceInputsAreIndependentOriginalTargetAcceptance":false,"actualIndependentOriginalTargetMeaningEstablished":false,"originalTargetFitOrHoldoutUsed":false,"universalSourceEquivalenceProven":false,"externalEffectsAuthorized":false});if require_coordinates{body["actualIndependentSourceInputCoordinateDevelopmentCoverage"]=coordinate_fit;body["actualIndependentSourceInputCoordinateReservedCoverage"]=coordinate_reserved;}
 let artifact=json!({"digest":digest("control.cross-source-executable-abstraction",&body)?,"body":body});Ok(Some(artifact))})();match result{Ok(Some(artifact))=>{viable.push(artifact);assessed_alignment_count+=1;},Ok(None)if cache.remaining==0=>{pending_alignment=Some(align_retry);break 'pairs;},Ok(None)=>{assessed_alignment_count+=1;},Err(e)if e.starts_with("E_RESOURCE")=>{pending_alignment=Some(align_retry);break 'pairs;},Err(e)=>return Err(e)}}
 // Do not arbitrarily choose between equally observable yet distinct role
 // mappings. Retain alternatives as a semantic acquisition gap.
 if viable.len()==1{artifacts.push(viable.remove(0));}else if !viable.is_empty(){let first=&viable[0]["body"];if viable.iter().all(|r|r["body"]["frozenProgramDigest"]==first["frozenProgramDigest"]&&r["body"]["variationRoles"]==first["variationRoles"]){artifacts.push(viable.remove(0));}else{gaps.push(json!({"actualOriginalSourceImplementations":[identity(a),identity(z)],"competingActualSourceRoleAbstractionDigests":viable.iter().map(|r|r["digest"].clone()).collect::<Vec<_>>(),"actualRetainedCompetingSourceRoleAbstractions":viable,"actualSourceRoleGeneralizationAmbiguous":true}));}}pair_index+=1;cursor=AlignmentCursor::default();assessed_alignment_count=0;viable=vec![];
 }
 let incomplete=pair_index<pairs.len();let pending_probe_rows=if pending_alignment.is_some(){pairs.get(pair_index).map(|(_,_,i,j)|cache.rows.iter().filter(|((pin,_),_)|pin==&donors[*i].pin||pin==&donors[*j].pin).map(|((pin,input),outcome)|json!({"sourceProgramDigest":pin,"inputJson":input,"nativeOutcome":outcome})).collect::<Vec<_>>()).unwrap_or_default()}else{vec![]};let cursor_body=json!({"schema":"asterion.control.cross-source-discovery-cursor/1","originalSourceCorpusDigest":identity_pin,"nextPairIndex":pair_index,"alignmentCursor":cursor,"pendingAlignment":pending_alignment.as_ref().map(map_report),"pendingProbeRows":pending_probe_rows,"currentPairAlternatives":viable,"completedArtifacts":artifacts,"assessedAlignmentsCurrentPair":assessed_alignment_count,"externalEffectsAuthorized":false});let retained=if incomplete{json!({"digest":digest("control.cross-source-discovery.cursor",&cursor_body)?,"body":cursor_body})}else{Value::Null};
 // Previously retained evidence, if supplied, must be replayed against the
 // exact original source before any mechanism can enter the current corpus.
 let role_work=initial_work-work;let admitted=if checkpoint.is_null(){artifacts.iter().map(donor).collect::<Result<Vec<_>,_>>()?}else{match reopen(&json!(artifacts),donors,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)}};let admitted_count=admitted.len();Ok((admitted,artifacts,json!({"schema":"asterion.control.cross-source-abstraction-acquisition/1","actualAdmittedExecutableAbstractionCount":admitted_count,"actualDistinctOriginalSourceProbeExecutions":cache.executions,"actualSourceProbeCacheEntries":cache.rows.len(),"actualRemainingSourceProbeGrant":cache.remaining,"actualMissingSharedOperatorOrRoleEvidence":gaps,"actualTargetFitOrIndependentLabelsUsed":false,"actualNativeSourceMechanismsIndependentlyObserved":true,"actualOriginalTargetBehaviorEstablished":false,"actualSourceRoleSearchIncomplete":incomplete,"actualResumedDiscoveryHypothesesRevalidatedBeforeAdmission":!checkpoint.is_null(),"actualRoleFrontierWork":role_work,"actualCompletedSourcePairCount":pair_index,"actualCandidateSourcePairCount":pairs.len(),"crossSourceAbstractionCheckpoint":retained})))}
pub(super) fn reopen(artifacts:&Value,originals:&[Donor],b:&mut Budget,c:&AtomicBool)->Result<Vec<Donor>,String>{let mut out=vec![];if artifacts.is_null(){return Ok(out);}let artifacts=artifacts.as_array().ok_or("E_INTEGRITY: retained actual source abstractions")?;for artifact in artifacts{let body=&artifact["body"];if body["actualOriginalStructuralSourceLens"].is_object(){out.push(structural_lenses::reopen_lensed(artifact,originals,b,c)?);continue;}let d=donor(artifact)?;let source=body["sourceImplementations"].as_array().filter(|a|a.len()==2).ok_or("E_INTEGRITY: actual abstraction original source pair")?;let find=|s:&Value|originals.iter().find(|d|identity(d)==*s);let a=find(&source[0]).ok_or("E_PROVENANCE: source abstraction first actual original closure unavailable")?;let z=find(&source[1]).ok_or("E_PROVENANCE: source abstraction second actual original closure unavailable")?;if !disjoint(a,z){return Err("E_PROVENANCE: source abstraction prior source disjointness changed".into());}let mut auxiliaries=Vec::<&Donor>::new();let mut original_defs=BTreeMap::new();for row in body["auxiliaryOriginalMechanisms"].as_array().into_iter().flatten(){let extra=find(row).ok_or("E_PROVENANCE: exact original auxiliary source mechanism unavailable")?;if !disjoint(a,extra)||!disjoint(z,extra)||auxiliaries.iter().any(|d|!disjoint(d,extra)){return Err("E_PROVENANCE: source abstraction auxiliary original scope overlaps comparison sources".into());}auxiliaries.push(extra);for(k,v)in &extra.link{if original_defs.insert(k.clone(),v.clone()).is_some_and(|old|old!=*v){return Err("E_INTEGRITY: exact auxiliary callable identity collision".into());}}}if d.program["functions"].as_object().is_none_or(|defs|defs.iter().any(|(k,v)|original_defs.get(k)!=Some(v))){return Err("E_INTEGRITY: retained auxiliary callable source closure changed".into());}let alignment=read_alignment(&body["sourceRoleAlignment"]).ok_or("E_INTEGRITY: exact retained original typed input alignment")?;if !validate_alignment(a,z,&alignment){return Err("E_INTEGRITY: retained original typed source alignment changed".into());}let vars=body["variationRoles"].as_array().ok_or("E_INTEGRITY: actual source variation extent")?.iter().map(|r|{let role=nonempty(r,"abstractRole")?;let first=r["firstOriginalSourceLiteral"].clone();let second=r["secondOriginalSourceLiteral"].clone();let ty=shape(&[first.clone(),second.clone()]);if first==second||ty!=r["shape"]||ty["kind"]=="any"{return Err("E_INTEGRITY: exact typed source variation changed".into());}Ok(Variation{role,first,second,shape:ty})}).collect::<Result<Vec<_>,String>>()?;let mut fields=alignment.fields.iter().map(|(r,_,_,t)|(r.clone(),t.clone())).collect::<BTreeMap<_,_>>();for v in &vars{if fields.insert(v.role.clone(),v.shape.clone()).is_some(){return Err("E_INTEGRITY: original abstraction variation role collision".into());}}if body["inputShape"]!=json!({"kind":"record","fields":fields,"additional":false})||common_output(&a.return_shape,&z.return_shape,0).as_ref()!=Some(&body["outputShape"]){return Err("E_INTEGRITY: original abstraction typed interface changed".into());}let mut used=BTreeSet::new();for key in ["sourceDevelopmentReplay","sourceDerivedReservedReplay"]{let rows=body[key].as_array().filter(|r|r.len()>=4).ok_or("E_INTEGRITY: actual prior source abstraction behavior evidence absent")?;let mut section=BTreeMap::<String,BTreeSet<usize>>::new();for row in rows{let side=row["actualSourcePairIndex"].as_u64().filter(|i|*i<2).ok_or("E_INTEGRITY: original abstraction source operand identity")?as usize;let input=mapped(&alignment,&row["anonymousSourceProbe"],side).ok_or("E_INTEGRITY: original abstraction role binding changed")?;if row["actualOriginalSourceInput"]!=input||row["actualAbstractionInput"]!=varied_input(&row["anonymousSourceProbe"],&vars,side)||used.contains(&row["anonymousSourceProbe"].to_string()){return Err("E_PROVENANCE: source abstraction original development/assessment source roles overlap or changed".into());}let original=b.run(if side==0{&a.program}else{&z.program},&input,c)?;let derived=b.run(&d.program,&row["actualAbstractionInput"],c)?;if original["output"]!=row["actualOriginalSourceOutput"]||derived["output"]!=original["output"]||row["matched"]!=true{return Err("E_EVIDENCE: exact original source abstraction behavior changed".into());}if !section.entry(row["anonymousSourceProbe"].to_string()).or_default().insert(side){return Err("E_INTEGRITY: duplicate source abstraction witness".into());}}if section.len()<2||section.values().any(|s|s.len()!=2){return Err("E_INTEGRITY: actual source pair witness coverage changed".into());}used.extend(section.into_keys());}out.push(d);}Ok(out)}

fn roots(v:&Value,out:&mut BTreeSet<String>,depth:usize){if depth>10{return;}match v{Value::Object(o)=>for(k,v)in o{if matches!(k.as_str(),"sourceRoot"|"sourceId"|"actualOriginalSourceRoot"|"originalObjectiveSourceRoot"|"objectiveSourceRoot"|"independentSourceRoot"){if let Some(s)=v.as_str().filter(|s|!s.is_empty()){out.insert(s.into());}}else if matches!(k.as_str(),"sourceDependencies"|"derivedSkillSources"|"inheritedOriginalSourceIdentities"){for s in v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|!s.is_empty()&&!hex(s)){out.insert(s.into());}}else if !matches!(k.as_str(),"program"|"input"|"output"){roots(v,out,depth+1);}},Value::Array(a)=>for v in a{roots(v,out,depth+1)},_=>{}}}
pub(super) fn lineage(d:&Donor)->(Vec<String>,Vec<String>){let mut source=BTreeSet::new();pins(&d.source_binding,&mut source,0);let mut original_roots=BTreeSet::from([d.root.clone()]);roots(&d.source_binding,&mut original_roots,0);(original_roots.into_iter().collect(),source.into_iter().collect())}
