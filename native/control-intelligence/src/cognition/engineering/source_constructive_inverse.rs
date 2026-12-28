//! Construct a genuine inverse algorithm from the actual forward source
//! computation, not a finite owner-supplied search domain or a library of
//! reversible application templates. Structural information preservation,
//! exact affine elimination, ordered elementwise transformations, framing,
//! and source-defined disjoint branch tags are composable proof mechanisms.
//! An executable original-source round trip rejects values outside the
//! admitted forward image. Unsupported loss or ambiguity remains explicit.
use super::*;
type R<T>=Result<T,String>;
fn cn(v:Value)->Value{json!({"op":"const","value":v})}
fn inp(path:&str)->Value{json!({"op":"input","path":path})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn int(op:&str,a:Value,z:Value)->Value{json!({"op":"integer","operator":op,"args":[a,z]})}
fn cmp(op:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":op,"args":[a,z]})}
fn obj(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn scoped(n:&str,v:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":v}],"body":body})}
fn checked(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"value":value,"code":code})}
fn stop(b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native constructive source inversion".into())}else{b.spend(1,1)}}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn source_path(v:&Value)->Option<&str>{(v["op"]=="input").then(||v["path"].as_str()).flatten()}
fn shape_path<'a>(mut shape:&'a Value,path:&str)->Option<&'a Value>{
 if path.is_empty(){return Some(shape);}
 for p in path.strip_prefix('/')?.split('/'){
  let key=p.replace("~1","/").replace("~0","~");
  match shape["kind"].as_str()?{
   "record"=>{if source_projection::record_field_optional(shape,&key){return None;}shape=shape["fields"].get(&key)?;},
   "array"=>{let index=key.parse::<u64>().ok()?;if shape["length"].as_u64().is_some_and(|n|index>=n){return None;}shape=&shape["items"];},
   _=>return None
  }
 }
 Some(shape)
}
fn integer_constant(v:&Value)->Option<i128>{if v["op"]!="const"{return None;}v["value"].as_i64().map(|x|x as i128).or_else(||v["value"].as_u64().map(|x|x as i128))}
fn integer_shape(v:&Value)->bool{matches!(v["kind"].as_str(),Some("integer"|"unsignedInteger"))}
fn lookup(known:&BTreeMap<String,Value>,path:&str)->Option<Value>{
 let (base,value)=known.iter().filter(|(p,_)|p.as_str()==path||path.strip_prefix(p.as_str()).is_some_and(|q|q.starts_with('/'))).max_by_key(|(p,_)|p.len())?;
 Some(get(value.clone(),path.strip_prefix(base.as_str())?))
}
fn reconstruct(shape:&Value,path:&str,known:&BTreeMap<String,Value>)->Option<Value>{
 if let Some(value)=lookup(known,path){return Some(value);}
 match shape["kind"].as_str()?{
  "record"=>{if shape["additional"]!=false{return None;}let fields=shape["fields"].as_object()?;if fields.keys().any(|k|source_projection::record_field_optional(shape,k)){return None;}
   Some(obj(fields.iter().map(|(k,s)|Some((k.clone(),reconstruct(s,&format!("{path}/{}",esc(k)),known)?))).collect::<Option<BTreeMap<_,_>>>()?))},
  "array"=>{let n=shape["length"].as_u64()?;let items=(0..n).map(|i|reconstruct(&shape["items"],&format!("{path}/{i}"),known)).collect::<Option<Vec<_>>>()?;Some(json!({"op":"array","items":items}))},
  _=>None
 }
}

/// Exact rational arithmetic is a compile-time proof domain, not the
/// runtime floating approximations that make inverse algorithms unreliable.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Fraction{n:i128,d:i128}
fn gcd(mut a:i128,mut z:i128)->Option<i128>{a=a.checked_abs()?;z=z.checked_abs()?;while z!=0{let r=a%z;a=z;z=r;}Some(a.max(1))}
impl Fraction{
 fn new(n:i128,d:i128)->Option<Self>{if d==0{return None;}if n==0{return Some(Self{n:0,d:1});}let g=gcd(n,d)?;let mut n=n.checked_div(g)?;let mut d=d.checked_div(g)?;if d<0{n=n.checked_neg()?;d=d.checked_neg()?;}Some(Self{n,d})}
 fn whole(n:i128)->Self{Self{n,d:1}}
 fn add(self,z:Self)->Option<Self>{let g=gcd(self.d,z.d)?;let a=self.d/g;let b=z.d/g;Self::new(self.n.checked_mul(b)?.checked_add(z.n.checked_mul(a)?)?,a.checked_mul(z.d)?)}
 fn neg(self)->Option<Self>{Self::new(self.n.checked_neg()?,self.d)}
 fn sub(self,z:Self)->Option<Self>{self.add(z.neg()?)}
 fn mul(self,z:Self)->Option<Self>{let g=gcd(self.n,z.d)?;let h=gcd(z.n,self.d)?;Self::new((self.n/g).checked_mul(z.n/h)?,(self.d/h).checked_mul(z.d/g)?)}
 fn div(self,z:Self)->Option<Self>{self.mul(Self::new(z.d,z.n)?)}
 fn zero(self)->bool{self.n==0}
}
#[derive(Clone,Default)]
struct Linear{unknown:BTreeMap<String,i128>,known:BTreeMap<String,(Value,i128)>,constant:i128}
fn accumulate(map:&mut BTreeMap<String,i128>,key:String,value:i128)->Option<()>{let sum=map.get(&key).copied().unwrap_or(0).checked_add(value)?;if sum==0{map.remove(&key);}else{map.insert(key,sum);}Some(())}
fn accumulate_known(map:&mut BTreeMap<String,(Value,i128)>,expr:Value,value:i128)->Option<()>{let key=expr.to_string();let sum=map.get(&key).map(|r|r.1).unwrap_or(0).checked_add(value)?;if sum==0{map.remove(&key);}else{map.insert(key,(expr,sum));}Some(())}
impl Linear{
 fn add(mut self,z:Self)->Option<Self>{self.constant=self.constant.checked_add(z.constant)?;for(k,v)in z.unknown{accumulate(&mut self.unknown,k,v)?;}for(_, (e,v))in z.known{accumulate_known(&mut self.known,e,v)?;}Some(self)}
 fn scale(mut self,n:i128)->Option<Self>{self.constant=self.constant.checked_mul(n)?;for v in self.unknown.values_mut(){*v=v.checked_mul(n)?;}for (_,v)in self.known.values_mut(){*v=v.checked_mul(n)?;}self.unknown.retain(|_,v|*v!=0);self.known.retain(|_,(_,v)|*v!=0);Some(self)}
 fn scalar(&self)->Option<i128>{(self.unknown.is_empty()&&self.known.is_empty()).then_some(self.constant)}
}
fn known_expression(v:&Value,known:&BTreeSet<String>)->bool{
 if v["op"]=="const"{return true;}
 if v["op"]=="input"{return false;}
 if v["op"]=="var"{return v["name"].as_str().is_some_and(|n|known.contains(n));}
 if v["op"]=="call"{return false;}
 match v{Value::Object(o)=>o.values().all(|v|known_expression(v,known)),Value::Array(a)=>a.iter().all(|v|known_expression(v,known)),_=>true}
}
fn linear(v:&Value,shape:&Value,known:&BTreeSet<String>)->Option<Linear>{
 if let Some(n)=integer_constant(v){return Some(Linear{constant:n,..Linear::default()});}
 if let Some(path)=source_path(v){
  if !integer_shape(shape_path(shape,path)?){return None;}
  return Some(Linear{unknown:BTreeMap::from([(path.into(),1)]),..Linear::default()});
 }
 let op=v["op"].as_str()?;
 if op=="integer"{
  let args=v["args"].as_array()?;if args.len()!=2{return None;}
  let a=linear(&args[0],shape,known)?;let z=linear(&args[1],shape,known)?;
  return match v["operator"].as_str()?{
   "add"=>a.add(z),"sub"=>a.add(z.scale(-1)?),
   "mul"=>if let Some(n)=a.scalar(){z.scale(n)}else if let Some(n)=z.scalar(){a.scale(n)}else{None},
   "div"=>match z.scalar(){Some(1)=>Some(a),Some(-1)=>a.scale(-1),_=>None},_=>None
  };
 }
 if known_expression(v,known){return Some(Linear{known:BTreeMap::from([(v.to_string(),(v.clone(),1))]),..Linear::default()});}
 None
}
#[derive(Clone)]struct Equation{lhs:Linear,rhs:Value}
struct MatrixRow{a:Vec<Fraction>,rhs:Vec<Fraction>}
fn add_fraction(map:&mut BTreeMap<String,(Value,Fraction)>,v:Value,coefficient:Fraction)->Option<()>{
 let k=v.to_string();let previous=map.get(&k).map(|r|r.1).unwrap_or(Fraction::whole(0));let sum=previous.add(coefficient)?;
 if sum.zero(){map.remove(&k);}else{map.insert(k,(v,sum));}Some(())
}
fn integer_expression(constant:Fraction,terms:&BTreeMap<String,(Value,Fraction)>)->Option<Value>{
 let mut denominator=constant.d;
 for(_,r)in terms.values(){denominator=(denominator/gcd(denominator,r.d)?).checked_mul(r.d)?;}
 let mut expressions=vec![];
 let c=constant.n.checked_mul(denominator/constant.d)?;
 if c!=0{expressions.push(cn(json!(i64::try_from(c).ok()?)));}
 for (value,weight) in terms.values(){
  let numerator=weight.n.checked_mul(denominator/weight.d)?;
  if numerator==0{continue;}
  let n=i64::try_from(numerator).ok()?;
  expressions.push(if n==1{value.clone()}else if n==-1{int("sub",cn(json!(0)),value.clone())}else{int("mul",cn(json!(n)),value.clone())});
 }
 let mut result=expressions.into_iter().reduce(|a,z|int("add",a,z)).unwrap_or_else(||cn(json!(0)));
 if denominator!=1{result=int("div",result,cn(json!(i64::try_from(denominator).ok()?)));}
 Some(result)
}
/// Joint multivariate elimination, rather than a predeclared formula family.
/// Coefficients and rank are proved from the original executable program.
/// Any arithmetic representation failure or rank deficiency remains unknown.
fn solve_linear(equations:&[Equation],recovered:&mut BTreeMap<String,Value>,proof:&mut Vec<Value>,b:&mut Budget,c:&AtomicBool)->R<()>{
 let mut rows=vec![];
 for equation in equations{
  let mut lhs=equation.lhs.clone();
  for (path,coefficient) in equation.lhs.unknown.iter(){
   if let Some(value)=lookup(recovered,path){
    lhs.unknown.remove(path);
    if accumulate_known(&mut lhs.known,value,*coefficient).is_none(){return Ok(());}
   }
  }
  if !lhs.unknown.is_empty(){rows.push(Equation{lhs,rhs:equation.rhs.clone()});}
 }
 let unknowns=rows.iter().flat_map(|r|r.lhs.unknown.keys().cloned()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 if unknowns.is_empty(){return Ok(());}
 let n=unknowns.len();let m=rows.len();
 let cells=m.checked_mul(m.checked_add(n).ok_or("E_RESOURCE: original source inverse matrix extent")?).ok_or("E_RESOURCE: original source inverse matrix extent")?;
 b.spend(cells as u64,cells as u64)?;
 b.memory(&json!({"actualUnknownRoles":unknowns,"actualAffineEquationCount":m,"actualOriginalAffineTerms":rows.iter().map(|e|json!({"unknown":e.lhs.unknown,"right":e.rhs})).collect::<Vec<_>>() }))?;
 let result=(||->R<Option<BTreeMap<String,Value>>>{
  let mut matrix=rows.iter().enumerate().map(|(i,row)|MatrixRow{
   a:unknowns.iter().map(|k|Fraction::whole(row.lhs.unknown.get(k).copied().unwrap_or(0))).collect(),
   rhs:(0..m).map(|j|Fraction::whole(if i==j{1}else{0})).collect(),
  }).collect::<Vec<_>>();
  let mut pivots=vec![];let mut rank=0usize;
  for col in 0..n{
   if rank>=m{break;}
   let Some(pivot)=(rank..m).find(|i|!matrix[*i].a[col].zero())else{continue;};
   matrix.swap(rank,pivot);let divisor=matrix[rank].a[col];
   {let row=&mut matrix[rank];for v in row.a.iter_mut().chain(row.rhs.iter_mut()){if let Some(z)=v.div(divisor){*v=z;}else{return Ok(None);}}}
   let base=matrix[rank].a.clone();let reference=matrix[rank].rhs.clone();
   for i in 0..m{
    stop(b,c)?;if i==rank{continue;}let factor=matrix[i].a[col];if factor.zero(){continue;}
    for(j,v)in matrix[i].a.iter_mut().enumerate(){let Some(z)=factor.mul(base[j]).and_then(|z|v.sub(z))else{return Ok(None);};*v=z;}
    for(j,v)in matrix[i].rhs.iter_mut().enumerate(){let Some(z)=factor.mul(reference[j]).and_then(|z|v.sub(z))else{return Ok(None);};*v=z;}
   }
   pivots.push((col,rank));rank+=1;
  }
  let mut solutions=BTreeMap::new();
  for (col,row_index) in pivots.iter().copied(){
   // A rank-deficient system can still determine a subset of its original
   // inputs. A pivot with nonzero free-variable coefficients does not.
   if matrix[row_index].a.iter().enumerate().any(|(i,v)|i!=col&&!v.zero()){continue;}
   let path=&unknowns[col];
   let mut terms=BTreeMap::<String,(Value,Fraction)>::new();let mut offset=Fraction::whole(0);
   for(j,weight)in matrix[row_index].rhs.iter().copied().enumerate(){
    if weight.zero(){continue;}
    let row=&rows[j];
    if add_fraction(&mut terms,row.rhs.clone(),weight).is_none(){return Ok(None);}
    let Some(c)=weight.mul(Fraction::whole(row.lhs.constant)).and_then(|z|offset.sub(z))else{return Ok(None);};offset=c;
    for (expr,coefficient) in row.lhs.known.values(){
     let Some(w)=weight.mul(Fraction::whole(*coefficient)).and_then(Fraction::neg)else{return Ok(None);};
     if add_fraction(&mut terms,expr.clone(),w).is_none(){return Ok(None);}
    }
   }
   let Some(expression)=integer_expression(offset,&terms)else{return Ok(None);};
   solutions.insert(path.clone(),expression);
  }
  if solutions.is_empty(){return Ok(None);}
  proof.push(json!({"kind":"exact-original-integer-equation-elimination","actualOriginalInputRoles":unknowns,"actualOriginalEquationCount":m,"actualExactRationalRank":pivots.len(),"actualFullRank":pivots.len()==unknowns.len(),"actualRecoveredInputExpressions":solutions,"actualNativeRoundTripStillRequired":true}));
  Ok(Some(solutions))
 })();
 if let Some(solutions)=result?{recovered.extend(solutions);}
 Ok(())
}

#[derive(Clone)]
struct MapTask{source:String,output:Value,body:Value,item:String,index:String,source_item:Value}
#[derive(Default)]
struct Equations{direct:BTreeMap<String,Value>,linear:Vec<Equation>,maps:Vec<MapTask>,proof:Vec<Value>,serial:u64}
fn literal_array(v:&Value)->Option<usize>{
 if v["op"]=="const"{return v["value"].as_array().map(Vec::len);}
 if v["op"]=="array"&&v["items"].as_array()?.iter().all(|v|v["op"]=="const"){return Some(v["items"].as_array()?.len());}
 None
}
fn collect(expr:&Value,out:Value,shape:&Value,known:&BTreeSet<String>,e:&mut Equations,b:&mut Budget,c:&AtomicBool)->R<()>{
 stop(b,c)?;
 if let Some(path)=source_path(expr){
  if shape_path(shape,path).is_some(){
   e.direct.entry(path.to_owned()).or_insert_with(||out.clone());
   e.proof.push(json!({"kind":"original-information-preserving-projection","actualOriginalInputPath":path,"actualForwardResultProjection":out}));
  }
  return Ok(());
 }
 match expr["op"].as_str(){
  Some("record")=>{for(k,v)in expr["fields"].as_object().into_iter().flatten(){collect(v,get(out.clone(),&format!("/{}",esc(k))),shape,known,e,b,c)?;}},
  Some("array")=>{for(i,v)in expr["items"].as_array().into_iter().flatten().enumerate(){collect(v,get(out.clone(),&format!("/{i}")),shape,known,e,b,c)?;}},
  Some("map")=>{
   if let Some(path)=source_path(&expr["value"]){
    if let Some(s)=shape_path(shape,path).filter(|s|s["kind"]=="array"){
     e.maps.push(MapTask{source:path.into(),output:out,body:expr["body"].clone(),item:expr["itemName"].as_str().unwrap_or("item").into(),index:expr["indexName"].as_str().unwrap_or("index").into(),source_item:s["items"].clone()});
    }
   }
  },
  Some("concat")=>{
   if let Some(args)=expr["args"].as_array(){
    let sources=args.iter().enumerate().filter_map(|(i,v)|source_path(v).map(|p|(i,p))).collect::<Vec<_>>();
    if let [(i,path)]=sources.as_slice(){
     if shape_path(shape,path).is_some_and(|s|s["kind"]=="array"){
      let prefix=args[..*i].iter().map(literal_array).collect::<Option<Vec<_>>>().map(|r|r.into_iter().sum::<usize>());
      let suffix=args[*i+1..].iter().map(literal_array).collect::<Option<Vec<_>>>().map(|r|r.into_iter().sum::<usize>());
      if let(Some(prefix),Some(suffix))=(prefix,suffix){
       e.serial+=1;let name=format!("inverse_framing_index_{}",e.serial);
       let end=int("sub",json!({"op":"length","value":out}),cn(json!(suffix)));
       let array=json!({"op":"map","value":{"op":"range","start":cn(json!(prefix)),"end":end},"itemName":name,"indexName":format!("inverse_framing_ordinal_{}",e.serial),"body":{"op":"at","value":out,"key":var(&name)}});
       e.direct.entry(path.to_string()).or_insert(array);
       e.proof.push(json!({"kind":"original-order-preserving-constant-array-framing","actualOriginalInputPath":path,"actualSourcePrefixExtent":prefix,"actualSourceSuffixExtent":suffix,"actualForwardResultProjection":out}));
      }
     }
    }
   }
  },
  Some("integer")=>{if let Some(lhs)=linear(expr,shape,known){if !lhs.unknown.is_empty(){e.linear.push(Equation{lhs,rhs:out});}}},
  _=>{}
 }
 Ok(())
}

struct Localize<'a>{task:&'a MapTask,recovered:&'a BTreeMap<String,Value>,index:String,prefix:String,external:BTreeMap<String,(String,Value)>}
impl Localize<'_>{
 fn transform(&mut self,v:&Value)->Option<Value>{
  if v["op"]=="const"{return Some(v.clone());}
  if let Some(path)=source_path(v){
   let value=lookup(self.recovered,path)?;
   let next=self.external.len();let proposed=format!("{}_external_{next}",self.prefix);
   let name=self.external.entry(path.into()).or_insert((proposed,value)).0.clone();
   return Some(var(&name));
  }
  if v["op"]=="var"{
   let name=v["name"].as_str()?;
   if name==self.task.item{return Some(inp(""));}
   if name==self.task.index{return Some(var(&self.index));}
  }
  if v["op"]=="get"&&v.get("default").is_none(){
   let value=self.transform(&v["value"])?;let path=v["path"].as_str()?;
   if let Some(base)=source_path(&value){return Some(inp(&format!("{base}{path}")));}
   return Some(get(value,path));
  }
  Some(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Some((k.clone(),self.transform(v)?))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|v|self.transform(v)).collect::<Option<Vec<_>>>()?),_=>v.clone()})
 }
}
fn branch_fact(condition:&Value,truth:bool,shape:&Value,out:&mut BTreeMap<String,Value>){
 if let Some(p)=source_path(condition){if shape_path(shape,p).is_some_and(|s|s["kind"]=="boolean"){out.insert(p.into(),cn(json!(truth)));}return;}
 if condition["op"]=="not"{branch_fact(&condition["value"],!truth,shape,out);return;}
 if condition["op"]!="compare"||!matches!(condition["operator"].as_str(),Some("eq"|"ne")){return;}
 let Some(args)=condition["args"].as_array().filter(|x|x.len()==2)else{return;};
 let pair=source_path(&args[0]).zip((args[1]["op"]=="const").then_some(&args[1]["value"])).or_else(||source_path(&args[1]).zip((args[0]["op"]=="const").then_some(&args[0]["value"])));
 if let Some((p,value))=pair{
  let equality=truth==(condition["operator"]=="eq");
  if equality&&shape_path(shape,p).is_some_and(|s|source_projection::matches_value_shape(s,value).unwrap_or(false)){out.insert(p.into(),cn(value.clone()));}
  else if !equality&&shape_path(shape,p).is_some_and(|s|s["kind"]=="boolean"){if let Some(v)=value.as_bool(){out.insert(p.into(),cn(json!(!v)));}}
 }
}
fn tag_candidates(a:&Value,z:&Value,path:&str,out:&mut Vec<(String,Value,Value)>){
 if a["op"]=="const"&&z["op"]=="const"&&a["value"]!=z["value"]{out.push((path.into(),a["value"].clone(),z["value"].clone()));return;}
 if a["op"]=="record"&&z["op"]=="record"{
  if let Some(fields)=a["fields"].as_object(){for(k,v)in fields{if let Some(other)=z["fields"].get(k){tag_candidates(v,other,&format!("{path}/{}",esc(k)),out);}}}
 }
}
fn derive(expr:&Value,out:Value,shape:&Value,known:&BTreeSet<String>,initial:BTreeMap<String,Value>,prefix:&str,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Vec<Value>)>>{
 stop(b,c)?;
 // The forward branch exposes a disjoint original output discriminator.
 // Infer otherwise missing Boolean/constant input roles from the actual
 // branch condition, not a supplied reverse example.
 if expr["op"]=="if"{
  let mut tags=vec![];tag_candidates(&expr["then"],&expr["else"],"",&mut tags);
  if let Some((path,a,z))=tags.first(){
   let mut yes=initial.clone();let mut no=initial;
   branch_fact(&expr["condition"],true,shape,&mut yes);branch_fact(&expr["condition"],false,shape,&mut no);
   let Some((y,yp))=derive(&expr["then"],out.clone(),shape,known,yes,&format!("{prefix}_yes"),b,c)?else{return Ok(None);};
   let Some((n,np))=derive(&expr["else"],out.clone(),shape,known,no,&format!("{prefix}_no"),b,c)?else{return Ok(None);};
   let discriminator=get(out,path);
   let code=json!({"op":"if","condition":cmp("eq",discriminator.clone(),cn(a.clone())),"then":y,"else":checked(cmp("eq",discriminator,cn(z.clone())),n,"E_ORIGINAL_SOURCE_INVERSE_BRANCH_TAG")});
   return Ok(Some((code,vec![json!({"kind":"actual-disjoint-source-result-branch-tags","actualOutputDiscriminatorPath":path,"actualSourceThenTag":a,"actualSourceElseTag":z,"actualOriginalThenInverseProof":yp,"actualOriginalElseInverseProof":np})])));
  }
 }
 let initial_proof=if initial.is_empty(){vec![]}else{vec![json!({"kind":"original-source-branch-input-constraints","actualEntailedOriginalInputValues":initial})]};
 let mut equations=Equations{direct:initial,proof:initial_proof,..Equations::default()};
 collect(expr,out,shape,known,&mut equations,b,c)?;
 solve_linear(&equations.linear,&mut equations.direct,&mut equations.proof,b,c)?;
 let mut pending=equations.maps;
 loop{
  let mut remaining=vec![];let mut changed=false;
  for task in pending{
   stop(b,c)?;
   if lookup(&equations.direct,&task.source).is_some(){continue;}
   equations.serial+=1;
   let scope=format!("{prefix}_ordered_{}",equations.serial);
   let index=format!("{scope}_index");let item=format!("{scope}_item");
   let mut localize=Localize{task:&task,recovered:&equations.direct,index:index.clone(),prefix:scope.clone(),external:BTreeMap::new()};
   let Some(body)=localize.transform(&task.body)else{remaining.push(task);continue;};
   let mut lexical=known.clone();lexical.insert(index.clone());lexical.extend(localize.external.values().map(|r|r.0.clone()));
   let Some((inverse,proof))=derive(&body,var(&item),&task.source_item,&lexical,BTreeMap::new(),&scope,b,c)?else{remaining.push(task);continue;};
   let mut code=json!({"op":"map","value":task.output,"itemName":item,"indexName":index,"body":inverse});
   for(name,value)in localize.external.into_values().rev(){code=scoped(&name,value,code);}
   equations.proof.push(json!({"kind":"actual-original-order-preserving-elementwise-inversion","actualOriginalInputCollectionPath":task.source,"actualOriginalElementInverseProof":proof,"actualCollectionCardinalityPreserved":true}));
   equations.direct.insert(task.source,code);changed=true;
  }
  // Recovering an array can establish newly known structural roles used
  // by other inversions; no domain-specific architecture is assumed.
  solve_linear(&equations.linear,&mut equations.direct,&mut equations.proof,b,c)?;
  if !changed||remaining.is_empty(){break;}pending=remaining;
 }
 let Some(candidate)=reconstruct(shape,"",&equations.direct)else{return Ok(None);};
 if equations.proof.is_empty(){return Ok(None);}
 Ok(Some((candidate,equations.proof)))
}

pub(super) fn requested(objective:&str)->bool{
 let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();
 ["recover original input","recover the original input","reconstruct original input","reconstruct the original input","invert the transformation","invert this transformation","reverse transformation","inverse transformation","reverse mapping","inverse mapping","inverse function","inverse operation","reversible transformation","round trip reconstruction","round-trip reconstruction","recover the original data"].iter().any(|phrase|prose.contains(*phrase))
}
fn inverse_program(p:&Value,in_shape:&Value,out_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{
 let Some(symbolic)=super::super::whole_project_goal::normalize_original_source(p,b,c)?else{return Ok(None);};
 let Some((candidate,proof))=derive(&symbolic,inp(""),in_shape,&BTreeSet::new(),BTreeMap::new(),"constructive_source_inverse",b,c)?else{return Ok(None);};
 let (functions,forward)=mechanism_linker::link(p,"actual-original-forward-source-inverse-round-trip")?;
 let target="actual_inverse_requested_source_output";let value="actual_inverse_reconstructed_source_input";let restored="actual_inverse_original_forward_result";
 let out_guard=repository_observed_port_guard::condition_for_shape(out_shape,var(target),"constructive_inverse_output")?;
 let in_guard=repository_observed_port_guard::condition_for_shape(in_shape,var(value),"constructive_inverse_input")?;
 let roundtrip=checked(cmp("eq",var(restored),var(target)),var(value),"E_ORIGINAL_SOURCE_INVERSE_OUTPUT_NOT_IN_FORWARD_IMAGE");
 let replay=scoped(restored,json!({"op":"call","name":forward,"args":[var(value)]}),roundtrip);
 let body=scoped(target,inp(""),checked(out_guard,scoped(value,candidate.clone(),checked(in_guard,replay,"E_ORIGINAL_SOURCE_RECONSTRUCTED_INPUT_TYPE")),"E_ORIGINAL_SOURCE_INVERSE_REQUESTED_OUTPUT_TYPE"));
 let inverse=program(body,&functions);analysis::pure_closed(&inverse)?;b.memory(&inverse)?;
 let evidence=json!({"actualOriginalForwardSourceDigest":digest("control.target-source-program",p)?,"actualOriginalSymbolicallyNormalizedForwardComputation":symbolic,"actualIndependentConstructiveInverseProofGraph":proof,"actualConstructedInputReconstructionExpression":candidate,"actualConstructiveInverseProgramDigest":digest("control.target-source-program",&inverse)?,"actualOriginalForwardSourceReexecutionRequiredForEveryRecoveredInput":true,"actualFiniteOwnerInputDomainSearchUsed":false,"actualArithmeticDomainQualificationRequired":true,"actualLossyOriginalOperationsNotSilentlyInverted":true});
 Ok(Some((inverse,evidence)))
}
fn roundtrip(p:&Value,inverse:&Value,input:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let forward=match b.run(p,input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};
 let recovered=match b.run(inverse,&forward["output"],c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>return Ok(Some(json!({"actualOriginalInput":input,"actualOriginalForwardSourceOutput":forward["output"],"actualOriginalForwardReceipt":forward["receipt"],"actualInverseReconstructionRejected":e,"matched":false})))};
 let matched=recovered["output"]==*input;
 Ok(Some(json!({"actualOriginalInput":input,"actualOriginalForwardSourceOutput":forward["output"],"actualOriginalForwardReceipt":forward["receipt"],"actualNativeRecoveredInput":recovered["output"],"actualNativeInverseReceipt":recovered["receipt"],"matched":matched})))
}
fn file(path:String,source:String)->Value{json!({"path":path,"sha256":sha(&source),"source":source})}

fn finite_cardinality(shape:&Value)->Option<u64>{
 match shape["kind"].as_str()?{
  "null"=>Some(1),"boolean"=>Some(2),
  "integer"=>{let lo=shape["minimum"].as_i64()? as i128;let hi=shape["maximum"].as_i64()? as i128;u64::try_from(hi.checked_sub(lo)?.checked_add(1)?).ok()},
  "unsignedInteger"=>{let lo=shape["minimum"].as_u64()?;let hi=shape["maximum"].as_u64()?;hi.checked_sub(lo)?.checked_add(1)},
  "record"=>{
   if shape["additional"]!=false{return None;}let fields=shape["fields"].as_object()?;
   fields.iter().try_fold(1u64,|acc,(k,s)|{
    let n=finite_cardinality(s)?;acc.checked_mul(if source_projection::record_field_optional(shape,k){n.checked_add(1)?}else{n})
   })
  },
  "array"=>{let n=u32::try_from(shape["length"].as_u64()?).ok()?;finite_cardinality(&shape["items"])?.checked_pow(n)},
  _=>None
 }
}
/// Integrate the derived inverse into the actual generated source package.
/// Development data never determines the inverse expression. Separately
/// partitioned source inputs and original forward author assessments
/// qualify the frozen algorithm without claiming an all-domain theorem.
pub(super) fn augment(q:&Value,objective:&str,p:&Value,input_shape:&Value,output_shape:&Value,fit:&[Example],independent:&[Value],language:&Value,files:&mut Vec<Value>,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective){return Ok(None);}
 let mut result=json!({"schema":"asterion.control.original-source-constructive-inverse/1","state":"native-original-source-constructive-inverse-unresolved","actualOriginalObjectiveSha256":sha(objective),"actualOriginalForwardProgramDigest":digest("control.target-source-program",p)?,"actualOriginalInputShape":input_shape,"actualOriginalOutputShape":output_shape,"actualIndependentReverseObjectiveEstablished":false,"actualHostCompilationEstablished":false,"actualExternalEffectsAuthorized":false,"publicationAuthorized":false});
 let Some((inverse,proof))=inverse_program(p,input_shape,output_shape,b,c)?else{
  result["actualSourceConstructiveInverseUnresolved"]="Original source does not establish a complete information-preserving reconstruction in the admitted symbolic algebra".into();return Ok(Some(result));
 };
 let frozen=digest("control.original-source-constructive-inverse-frozen",&json!({"original":p,"inverse":inverse,"input":input_shape,"output":output_shape,"objective":sha(objective)}))?;
 result["actualFrozenConstructiveInverseProgramDigest"]=json!(frozen);
 result["actualOriginalConstructiveInverseEvidence"]=proof;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let probes=super::super::repository_probes::probes(input_shape,&json!({"actualOriginalForwardSourceDigest":result["actualOriginalForwardProgramDigest"],"actualInverseCandidateDigest":frozen,"purpose":"original-source-inverse-round-trip"}),&[],memory/8,c)?;
 let mut seen=BTreeSet::new();let mut development=vec![];let mut passed=true;
 for original in fit{
  if !seen.insert(original.input.to_string()){continue;}
  if let Some(row)=roundtrip(p,&inverse,&original.input,b,c)?{passed&=row["matched"]==true;development.push(row);}
 }
 for probe in probes.iter().filter(|r|matches!(r["partition"].as_str(),Some("fit"|"finite-domain-probe"|"candidate-selection"))){
  let x=&probe["input"];if !seen.insert(x.to_string()){continue;}
  if let Some(row)=roundtrip(p,&inverse,x,b,c)?{passed&=row["matched"]==true;development.push(row);}
 }
 result["actualSourceDerivedInverseDevelopmentRoundTrips"]=json!(development);
 if !passed||development.is_empty(){result["state"]="native-frozen-source-constructive-inverse-failed-forward-round-trip".into();result["actualSourceConstructiveInverseUnresolved"]="Exact original input reconstruction was not established on admitted original source values".into();return Ok(Some(result));}
 let lang=language["selectedLanguage"].as_str().unwrap_or("");
 let emitted=match super::super::source_backends::emit(&json!({"program":inverse,"language":lang})){
  Ok(v)=>v,Err(e)=>{result["actualSourceConstructiveInverseUnresolved"]=json!(e);return Ok(Some(result));}
 };
 // Preserve the actual target filename (including generated public Java
 // class identity) inside a separate source component directory.
 let mut source_files=vec![];
 for row in emitted["generatedFiles"].as_array().into_iter().flatten(){
  let name=nonempty(row,"path")?;let mut source=nonempty(row,"source")?;
  let path=if lang=="javascript"{source.push_str("\nmodule.exports={solve};\n");"constructive_inverse/source_program.cjs".into()}else{format!("constructive_inverse/{name}")};
  if lang=="python"{
   if emitted["pythonInputAbi"]!="exact complete native input value"{result["actualSourceConstructiveInverseUnresolved"]="Original inverse Python input ABI unresolved".into();return Ok(Some(result));}
   source.push_str("\n\nif __name__ == '__main__':\n    import json, sys\n    print(json.dumps(solve(json.load(sys.stdin)), ensure_ascii=False, allow_nan=False))\n");
  }
  source_files.push(file(path,source));
 }
 if source_files.is_empty(){result["actualSourceConstructiveInverseUnresolved"]="No ordinary target source could be lowered".into();return Ok(Some(result));}
 if lang=="python"{source_files.push(file("constructive_inverse/__init__.py".into(),"from .source_program import solve\n".into()));}
 // The program and actual source manifest are frozen before reserved inputs
 // or independently authored forward assessment rows enter the inverse.
 let source_manifest=digest("control.constructive-source-inverse-artifacts",&json!(source_files.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>()))?;
 result["actualFrozenInverseSourceManifestDigest"]=json!(source_manifest);
 let mut reserved=vec![];let mut original_held=vec![];
 for probe in probes.iter().filter(|r|r["partition"]=="final-evaluation"){
  let x=&probe["input"];if !seen.insert(x.to_string()){continue;}
  if let Some(row)=roundtrip(p,&inverse,x,b,c)?{passed&=row["matched"]==true;reserved.push(row);}
 }
 for row in independent{
  if row["matched"]!=true{continue;}let Some(input)=row.get("input")else{continue;};
  if !seen.insert(input.to_string()){continue;}
  if let Some(actual)=roundtrip(p,&inverse,input,b,c)?{
   // The original authored evidence concerned the forward behavior;
   // recovering its input is additional source-backed inverse evidence.
   let original_match=actual["actualOriginalForwardSourceOutput"]==row["expected"];
   passed&=actual["matched"]==true&&original_match;
   original_held.push(json!({"actualOriginalAuthoredForwardSourceEvidence":row["sourceSha256"],"actualOriginalAuthoredForwardBehaviorMatched":original_match,"actualConstructiveInverseRoundTrip":actual}));
  }
 }
 let finite_qualified=finite_cardinality(input_shape).is_some_and(|count|{
  count>0&&count==(development.len()+reserved.len()+original_held.len())as u64&&passed&&development.iter().chain(reserved.iter()).all(|r|source_projection::matches_value_shape(input_shape,&r["actualOriginalInput"]).unwrap_or(false))
 });
 result["actualFiniteDeclaredInputDomainCompletelyRoundTripped"]=json!(finite_qualified);
 result["actualFrozenReservedSourceInverseRoundTrips"]=json!(reserved);
 result["actualOriginalIndependentForwardEvidenceInverseRoundTrips"]=json!(original_held);
 if !passed||reserved.is_empty()&&original_held.is_empty()&&!finite_qualified{
  result["actualSourceConstructiveInverseUnresolved"]="Reserved original source inverse evaluation did not establish exact reconstruction".into();return Ok(Some(result));
 }
 result["state"]="native-original-source-constructive-inverse-candidate".into();
 result["actualNativeConstructiveSourceInverseProgram"]=inverse;
 result["actualConstructiveInverseSourceFiles"]=json!(source_files.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>());
 result["actualInverseSourceOutputValidatedByOriginalForwardProgram"]=json!(true);
 result["actualFiniteOwnerInputDomainSearchUsed"]=json!(false);
 result["actualNativeArithmeticRangeAndRepresentationStillApply"]=json!(true);
 let manifest=file("constructive_inverse/manifest.json".into(),result.to_string());
 source_files.push(manifest);
 for source in source_files{
  if files.iter().any(|r|r["path"]==source["path"]){return Err("E_INTEGRITY: constructive inverse source package collision".into());}
  files.push(source);
 }
 Ok(Some(result))
}
