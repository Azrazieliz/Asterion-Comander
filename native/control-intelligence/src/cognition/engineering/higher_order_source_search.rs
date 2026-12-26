//! Observation-directed higher-order synthesis. No task-family recipes or
//! output templates: lexical item/index/state bindings, original source
//! producer values, owned pure operations and partial output constraints
//! determine expression search. Full native replay remains authoritative.
use super::*;
#[derive(Clone)]
struct Scoped{code:Value,values:Vec<Value>,cost:usize,sources:BTreeSet<usize>,local:bool,alternatives:Vec<Value>}
fn s_key(values:&[Value])->String{json!(values).to_string()}
fn kind(values:&[Value])->&'static str{if values.iter().all(|v|v.as_i64().is_some()){ "integer" }else if values.iter().all(Value::is_boolean){"boolean"}else if values.iter().all(Value::is_string){"string"}else if values.iter().all(Value::is_array){"array"}else if values.iter().all(Value::is_object){"record"}else if values.iter().all(Value::is_null){"null"}else{"any"}}
fn productive(v:&[Value])->bool{v.windows(2).any(|p|p[0]!=p[1])}
fn variable(n:&str)->Value{json!({"op":"var","name":n})}
fn projection(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn substitute_exact(v:&Value,old:&Value,new:&Value)->Value{if v==old{return new.clone();}if v["op"]=="const"{return v.clone();}match v{Value::Array(a)=>Value::Array(a.iter().map(|x|substitute_exact(x,old,new)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),substitute_exact(x,old,new))).collect()),_=>v.clone()}}
fn construct(code:Value,values:Vec<Value>,operands:&[&Scoped])->Scoped{
 let mut alternatives=vec![];for t in operands{for a in &t.alternatives{let candidate=substitute_exact(&code,&t.code,a);if candidate!=code&&!alternatives.contains(&candidate)&&alternatives.len()<4{alternatives.push(candidate);}}}
 Scoped{code,values,cost:1+operands.iter().map(|t|t.cost).sum::<usize>(),sources:operands.iter().flat_map(|t|t.sources.iter().copied()).collect(),local:operands.iter().any(|t|t.local),alternatives}
}
#[derive(Default)]struct Bank{terms:BTreeMap<String,Scoped>,wanted:BTreeSet<String>,resident:usize}
impl Bank{
 fn prioritize(&mut self,rows:&[Value]){
  fn fields(rows:&[Value],wanted:&mut BTreeSet<String>){if rows.is_empty(){return;}wanted.insert(s_key(rows));if let Some(o)=rows[0].as_object(){for k in o.keys(){if rows.iter().all(|v|v.get(k).is_some()){fields(&rows.iter().map(|v|v[k].clone()).collect::<Vec<_>>(),wanted);}}}}
  fields(rows,&mut self.wanted);
 }
 fn add(&mut self,t:Scoped){let k=s_key(&t.values);let extent=k.len().saturating_mul(2).saturating_add(t.code.to_string().len());if extent>256*1024{return;}
 if let Some(old)=self.terms.get_mut(&k){if t.cost<old.cost{*old=t;}else if t.cost==old.cost&&t.code!=old.code&&!old.alternatives.contains(&t.code)&&old.alternatives.len()<4{old.alternatives.push(t.code);}return;}
 if self.terms.len()>=512||self.resident.saturating_add(extent)>12*1024*1024{
  if !self.wanted.contains(&k){return;}let removable=self.terms.iter().filter(|(k,t)|!self.wanted.contains(*k)&&t.cost>1).max_by_key(|(_,t)|t.cost).map(|(k,_)|k.clone());let Some(old)=removable else{return;};if let Some(v)=self.terms.remove(&old){self.resident=self.resident.saturating_sub(old.len().saturating_mul(2).saturating_add(v.code.to_string().len()));}
 }
 self.resident=self.resident.saturating_add(extent);self.terms.insert(k,t);
 }
 fn ranked_refs(&self)->Vec<&Scoped>{let mut a=self.terms.values().collect::<Vec<_>>();a.sort_by_cached_key(|t|(t.cost,!t.local,!productive(&t.values),t.code.to_string()));a}
 fn ranked(&self)->Vec<Scoped>{self.ranked_refs().into_iter().cloned().collect()}
}
struct Meter<'a>{left:usize,c:&'a AtomicBool}
impl Meter<'_>{fn take(&mut self,n:usize)->Result<bool,String>{if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: higher-order original source synthesis".into());}if self.left<n{return Ok(false);}self.left-=n;Ok(true)}}
fn unary(op:&str,v:&Value)->Option<Value>{match op{
 "length"=>Some(json!(match v{Value::Array(a)=>a.len(),Value::Object(o)=>o.len(),Value::String(s)=>s.chars().count(),_=>return None})),
 "not"=>Some(json!(!v.as_bool()?)),"singleton"=>Some(json!([v])),_=>None}}
fn binary(op:&str,a:&Value,b:&Value)->Option<Value>{
 match op{
 "add"|"sub"|"mul"|"rem"|"div"=>{let(a,b)=(a.as_i64()?,b.as_i64()?);Some(json!(match op{"add"=>a.checked_add(b)?,"sub"=>a.checked_sub(b)?,"mul"=>a.checked_mul(b)?,"rem"=>a.checked_rem(b)?,_=>a.checked_div(b)?}))},
 "eq"=>Some(json!(a==b)),"ne"=>Some(json!(a!=b)),"lt"=>Some(json!(a.as_i64()?<b.as_i64()?)),"le"=>Some(json!(a.as_i64()?<=b.as_i64()?)),
 "and"=>Some(json!(a.as_bool()?&&b.as_bool()?)),"or"=>Some(json!(a.as_bool()?||b.as_bool()?)),
 "concat"=>if let(Some(s),Some(t))=(a.as_str(),b.as_str()){Some(json!(format!("{s}{t}")))}else{Some(json!(a.as_array()?.iter().chain(b.as_array()?).collect::<Vec<_>>()))},
 "at"=>if let Some(i)=b.as_u64(){a.as_array()?.get(usize::try_from(i).ok()?).cloned()}else{a.as_object()?.get(b.as_str()?).cloned()},
 "in"=>Some(json!(b.as_array()?.contains(a))),
 _=>None
 }
}
fn code_binary(op:&str,a:&Scoped,b:&Scoped)->Value{match op{
 "add"|"sub"|"mul"|"rem"|"div"=>json!({"op":"integer","operator":op,"args":[a.code,b.code]}),
 "eq"|"ne"|"lt"|"le"|"in"=>json!({"op":"compare","operator":op,"args":[a.code,b.code]}),
 "and"|"or"=>json!({"op":op,"items":[a.code,b.code]}),
 "concat"=>json!({"op":"concat","args":[a.code,b.code]}),
 "at"=>json!({"op":"at","value":a.code,"key":b.code}),
 _=>Value::Null}}
fn ops(a:&Scoped,b:&Scoped)->Vec<&'static str>{
 let(x,y)=(kind(&a.values),kind(&b.values));let mut out=vec![];
 if x==y&&x!="any"{out.extend(["eq","ne"]);}
 if x=="integer"&&y=="integer"{out.extend(["add","sub","mul","rem","div","lt","le"]);}
 if x=="boolean"&&y=="boolean"{out.extend(["and","or"]);}
 if x==y&&matches!(x,"array"|"string"){out.push("concat");}
 if x=="array"&&y=="integer"||x=="record"&&y=="string"{out.push("at");}
 if y=="array"{out.push("in");}out
}
fn atoms(values:&[Value],code:Value,local:bool,bank:&mut Bank){
 if values.is_empty(){return;}let mut paths=BTreeSet::new();fields(&values[0],"",&mut paths);
 for p in paths.into_iter().take(64){if values.iter().all(|v|v.pointer(&p).is_some()){
  bank.add(Scoped{code:projection(code.clone(),&p),values:values.iter().map(|v|v.pointer(&p).unwrap().clone()).collect(),cost:1+usize::from(!p.is_empty()),sources:BTreeSet::new(),local,alternatives:vec![]});
 }}
}
fn context_bank(pool:&BTreeMap<String,Term>,positions:&[(usize,usize)],items:&[Value],item:&str,index:&str,acc:Option<(&str,&[Value])>)->Bank{
 let mut bank=Bank::default();atoms(items,variable(item),true,&mut bank);
 bank.add(Scoped{code:variable(index),values:positions.iter().map(|(_,i)|json!(i)).collect(),cost:1,sources:BTreeSet::new(),local:true,alternatives:vec![]});
 if let Some((n,values))=acc{atoms(values,variable(n),true,&mut bank);}
 let mut prior=pool.values().filter(|t|t.cost<=12).collect::<Vec<_>>();prior.sort_by_key(|t|(t.cost,!productive(&t.values),t.code.to_string()));
 for t in prior.into_iter().take(32){bank.add(Scoped{code:t.code.clone(),values:positions.iter().map(|(r,_)|t.values[*r].clone()).collect(),cost:t.cost,sources:t.sources.clone(),local:false,alternatives:t.alternatives.clone()});}
 for v in [json!(0),json!(1),json!(-1),json!(true),json!(false),json!(""),json!([]),json!({})]{bank.add(Scoped{code:json!({"op":"const","value":v}),values:vec![v;items.len()],cost:1,sources:BTreeSet::new(),local:false,alternatives:vec![]});}bank
}
fn expand_bank(bank:&mut Bank,m:&mut Meter)->Result<(),String>{
 for round in 0..3{
  let mut terms=bank.ranked();terms.truncate(96);
  for a in &terms{
   if !m.take(1)?{return Ok(());}
   for op in ["not","length","singleton"]{if !m.take(a.values.len().max(1))?{return Ok(());}let Some(values)=a.values.iter().map(|v|unary(op,v)).collect::<Option<Vec<_>>>()else{continue;};
    let code=if op=="singleton"{json!({"op":"array","items":[a.code]})}else{json!({"op":op,"value":a.code})};bank.add(construct(code,values,&[a]));}
  }
  // Typed pair scheduling: only compatible productions, new compositions
  // in subsequent rounds, exact vector memoization immediately. No full
  // candidate program or VM execution per Cartesian-product tuple.
  let mut by_kind=BTreeMap::<&str,Vec<&Scoped>>::new();for t in &terms{by_kind.entry(kind(&t.values)).or_default().push(t);}
  for a in &terms{
   let ak=kind(&a.values);let mut possible=vec![];
   for (bk,rows)in &by_kind{if ak==*bk||*bk=="array"||ak=="array"&&*bk=="integer"||ak=="record"&&*bk=="string"{possible.extend(rows.iter().copied());}}
   possible.sort_by_key(|t|(t.cost,!t.local,t.code.to_string()));possible.truncate(48);
   for b in possible{if !a.local&&!b.local{continue;}if round>0&&a.cost<=1&&b.cost<=1{continue;}
    for op in ops(a,b){if matches!(op,"add"|"mul"|"eq"|"ne"|"and"|"or")&&a.code.to_string()>b.code.to_string(){continue;}
     if !m.take(a.values.len().max(1))?{return Ok(());}
     let Some(values)=a.values.iter().zip(&b.values).map(|(x,y)|binary(op,x,y)).collect::<Option<Vec<_>>>()else{continue;};
     bank.add(construct(code_binary(op,a,b),values,&[a,b]));
    }
   }
  }
  if bank.terms.len()>=512{break;}
 }Ok(())
}
fn expansion_slice(bank:&mut Bank,m:&mut Meter,allocation:usize)->Result<(),String>{let amount=m.left.min(allocation);let mut local=Meter{left:amount,c:m.c};expand_bank(bank,&mut local)?;m.left-=amount-local.left;Ok(())}
fn matches(t:&Scoped,want:&[Option<Value>])->bool{t.values.iter().zip(want).all(|(v,w)|w.as_ref().is_none_or(|x|x==v))}
fn improve(best:&mut Option<Scoped>,candidate:Scoped){if best.as_ref().is_none_or(|old|candidate.cost<old.cost){*best=Some(candidate);}else if let Some(old)=best.as_mut(){if old.cost==candidate.cost&&old.code!=candidate.code&&!old.alternatives.contains(&candidate.code)&&old.alternatives.len()<4{old.alternatives.push(candidate.code);}}}
struct Solver<'a,'m,'c>{ranked:Vec<&'a Scoped>,memo:&'m mut BTreeMap<String,Option<Scoped>>,meter:&'m mut Meter<'c>}
impl Solver<'_,'_,'_>{
 fn solve(&mut self,want:&[Option<Value>],depth:usize,branches:bool)->Result<Option<Scoped>,String>{
  if depth>8||want.iter().all(Option::is_none)||!self.meter.take(1)?{return Ok(None);}
  let key=json!([want.iter().map(|x|json!({"present":x.is_some(),"value":x})).collect::<Vec<_>>(),branches]).to_string();if let Some(v)=self.memo.get(&key){return Ok(v.clone());}
  let mut best=None;let mut cutoff=usize::MAX;
  for t in &self.ranked{if t.cost>cutoff{break;}if !self.meter.take(1)?{break;}if matches(t,want){cutoff=t.cost;improve(&mut best,(**t).clone());}}
  // Fixed output record constraints become independently solved field holes.
  // This is a general type constructor, not a task-specific source template.
  if let Some(first)=want.iter().flatten().next().and_then(Value::as_object){if want.iter().flatten().all(|v|v.as_object().is_some_and(|o|o.keys().eq(first.keys())))&&!first.is_empty()&&first.len()<=16{
    let mut fields=BTreeMap::new();let mut components=vec![];
    for k in first.keys(){let child=want.iter().map(|x|x.as_ref().map(|v|v[k].clone())).collect::<Vec<_>>();let Some(t)=self.solve(&child,depth+1,branches)?else{components.clear();break;};fields.insert(k.clone(),t.code.clone());components.push((k.clone(),t));}
    if components.len()==first.len(){let refs=components.iter().map(|(_,t)|t).collect::<Vec<_>>();let values=(0..want.len()).map(|i|json!(components.iter().map(|(k,t)|(k.clone(),t.values[i].clone())).collect::<BTreeMap<_,_>>())).collect();
      let mut candidate=construct(json!({"op":"record","fields":fields}),values,&refs);for(k,t)in &components{for alt in &t.alternatives{let mut f=fields.clone();f.insert(k.clone(),alt.clone());if candidate.alternatives.len()<4{candidate.alternatives.push(json!({"op":"record","fields":f}));}}}improve(&mut best,candidate);}
  }}
  // Inverse branch constraints: partition original observed rows by actual
  // predicate vector, then solve only the respective holes. Avoid triples
  // predicate × then × else and memoize every masked subproblem.
  if branches&&best.as_ref().is_none_or(|t|t.cost>3){
   let predicates=self.ranked.iter().filter(|t|kind(&t.values)=="boolean"&&productive(&t.values)).take(48).map(|t|(**t).clone()).collect::<Vec<_>>();
   for pred in predicates{if !self.meter.take(1)?{break;}let hi=want.iter().zip(&pred.values).map(|(v,p)|if p==true{v.clone()}else{None}).collect::<Vec<_>>();let lo=want.iter().zip(&pred.values).map(|(v,p)|if p==false{v.clone()}else{None}).collect::<Vec<_>>();
    if hi.iter().all(Option::is_none)||lo.iter().all(Option::is_none){continue;}
    let Some(a)=self.solve(&hi,depth+1,false)?else{continue;};let Some(b)=self.solve(&lo,depth+1,false)?else{continue;};
    let values=pred.values.iter().zip(a.values.iter().zip(&b.values)).map(|(p,(x,y))|if p==true{x.clone()}else{y.clone()}).collect();
    let mut t=construct(json!({"op":"if","condition":pred.code,"then":a.code,"else":b.code}),values,&[&pred,&a,&b]);
    for alt in &a.alternatives{if t.alternatives.len()<4{t.alternatives.push(json!({"op":"if","condition":pred.code,"then":alt,"else":b.code}));}}
    for alt in &b.alternatives{if t.alternatives.len()<4{t.alternatives.push(json!({"op":"if","condition":pred.code,"then":a.code,"else":alt}));}}
    improve(&mut best,t);
   }
  }
  if self.memo.len()<256{self.memo.insert(key,best.clone());}Ok(best)
 }
}
fn solve(bank:&Bank,want:&[Option<Value>],memo:&mut BTreeMap<String,Option<Scoped>>,m:&mut Meter)->Result<Option<Scoped>,String>{
 let ranked=bank.ranked_refs();let mut solver=Solver{ranked,memo,meter:m};solver.solve(want,0,true)
}
fn targets(rows:&[Value],out:&mut Vec<Vec<Value>>){out.push(rows.to_vec());if let Some(o)=rows.first().and_then(Value::as_object){for k in o.keys(){if rows.iter().all(|v|v.get(k).is_some()){targets(&rows.iter().map(|v|v[k].clone()).collect::<Vec<_>>(),out);}}}}
/// Partial exact alignment: only labels agreed by every original subsequence
/// path enter predicate and element fitting. No guessed duplicate identity.
fn align(input:&[Value],output:&[Value],m:&mut Meter)->Result<Option<Vec<(Option<bool>,Option<usize>)>>,String>{
 let n=input.len();let z=output.len();if z>n{return Ok(None);}let w=z+1;let cells=(n+1).saturating_mul(w);if cells>65536||!m.take(cells.saturating_mul(2))?{return Ok(None);}
 let mut forward=vec![false;cells];let mut back=vec![false;cells];let ix=|i:usize,j:usize|i*w+j;
 forward[0]=true;for i in 0..n{for j in 0..=z{if forward[ix(i,j)]{forward[ix(i+1,j)]=true;if j<z&&input[i]==output[j]{forward[ix(i+1,j+1)]=true;}}}}
 if !forward[ix(n,z)]{return Ok(None);}back[ix(n,z)]=true;for i in (0..n).rev(){for j in (0..=z).rev(){back[ix(i,j)]=back[ix(i+1,j)]||(j<z&&input[i]==output[j]&&back[ix(i+1,j+1)]);}}
 let mut rows=vec![];for i in 0..n{let keep=(0..z).filter(|&j|forward[ix(i,j)]&&input[i]==output[j]&&back[ix(i+1,j+1)]).collect::<Vec<_>>();let drop=(0..=z).any(|j|forward[ix(i,j)]&&back[ix(i+1,j)]);
  rows.push((if keep.is_empty(){Some(false)}else if drop{None}else{Some(true)},if !drop&&keep.len()==1{Some(keep[0])}else{None}));}Ok(Some(rows))
}
fn full_replay(t:&Term,inputs:&[Value],donors:&[Donor],b:&mut Budget,c:&AtomicBool)->Result<bool,String>{
 let mut funcs=BTreeMap::new();for id in &t.sources{for(k,v)in &donors[*id].link{funcs.insert(k.clone(),v.clone());}}let p=program(t.code.clone(),&funcs);if analysis::pure_closed(&p).is_err(){return Ok(false);}
 for(input,expected)in inputs.iter().zip(&t.values){match b.run(&p,input,c){Ok(v)if v["output"]==*expected=>{},Ok(_)=>return Ok(false),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")||e.starts_with("E_UNSUPPORTED")=>return Ok(false),Err(e)=>return Err(e)}}Ok(true)
}
fn term(code:Value,base:&Term,t:&Scoped,values:Vec<Value>,mechanism:&str,extra:Option<&Scoped>,alternatives:Vec<Value>)->Term{
 let mut sources=base.sources.union(&t.sources).copied().collect::<BTreeSet<_>>();if let Some(x)=extra{sources.extend(x.sources.iter().copied());}
 Term{code,values,cost:2+base.cost+t.cost+extra.map_or(0,|x|x.cost),sources,description:json!({"inventedIntrinsicMechanism":mechanism,"actualScopedOperandProgram":t.code,"sourceCollection":base.description,"actualConditionalConstraintProgram":extra.map(|x|&x.code),"observedConstraintsOnly":true,"independentOriginalAssessmentStillRequired":true}),ambiguous:base.ambiguous||!alternatives.is_empty(),alternatives}
}
fn retain(pool:&mut BTreeMap<String,Term>,mut t:Term,limit:usize,inputs:&[Value],donors:&[Donor],b:&mut Budget,c:&AtomicBool)->Result<(),String>{
 if !full_replay(&t,inputs,donors,b,c)?{return Ok(());}let mut alternatives=vec![];for code in &t.alternatives{let alternate=Term{code:code.clone(),alternatives:vec![],..t.clone()};if full_replay(&alternate,inputs,donors,b,c)?{alternatives.push(code.clone());}}t.alternatives=alternatives;
 let key=key(&t.values);if !pool.contains_key(&key)&&pool.len()>=limit{return Ok(());}keep(pool,t,limit)
}
fn uses_binding(v:&Value,name:&str)->bool{if v["op"]=="const"{return false;}if v["op"]=="var"&&v["name"]==name{return true;}match v{Value::Array(a)=>a.iter().any(|x|uses_binding(x,name)),Value::Object(o)=>o.values().any(|x|uses_binding(x,name)),_=>false}}
fn depends_on(v:&Value,path:&str)->bool{if v["op"]=="const"{return false;}if v["op"]=="input"{let p=v["path"].as_str().unwrap_or("");return p.is_empty()||p==path||p.strip_prefix(path).is_some_and(|x|x.starts_with('/'))||path.strip_prefix(p).is_some_and(|x|x.starts_with('/'));}match v{Value::Array(a)=>a.iter().any(|x|depends_on(x,path)),Value::Object(o)=>o.values().any(|x|depends_on(x,path)),_=>false}}
fn neutral(value:&Value)->Option<Value>{match value{Value::Null=>Some(json!({"op":"const","value":null})),Value::Bool(false)=>Some(json!({"op":"const","value":false})),Value::Number(n)if n.as_i64()==Some(0)=>Some(json!({"op":"const","value":0})),Value::String(s)if s.is_empty()=>Some(json!({"op":"const","value":""})),Value::Array(a)if a.is_empty()=>Some(json!({"op":"const","value":[]})),Value::Object(o)=>Some(json!({"op":"record","fields":o.iter().map(|(k,v)|Some((k.clone(),neutral(v)?))).collect::<Option<BTreeMap<_,_>>>()?})),_=>None}}
/// Adjacent original prefix outcomes are independent source-observed state
/// transitions, not fabricated intermediate labels. Infer a structured fold
/// body from them and require complete original whole-input native replay.
fn prefix_recurrence(pool:&mut BTreeMap<String,Term>,base:&Term,inputs:&[Value],want:&[Value],donors:&[Donor],limit:usize,b:&mut Budget,m:&mut Meter,c:&AtomicBool)->Result<(),String>{
 if base.code["op"]!="input"{return Ok(());}let Some(path)=base.code["path"].as_str().filter(|p|!p.is_empty())else{return Ok(());};
 let mut groups=BTreeMap::<String,Vec<usize>>::new();
 for (i,input)in inputs.iter().enumerate(){let mut context=input.clone();let Some(value)=context.pointer_mut(path)else{return Ok(());};*value=json!([]);groups.entry(context.to_string()).or_default().push(i);}
 let mut pairs=vec![];let mut empty=vec![];
 for rows in groups.values(){for &before in rows{let a=base.values[before].as_array().unwrap();if a.is_empty(){empty.push(before);}for &after in rows{let z=base.values[after].as_array().unwrap();if z.len()==a.len()+1&&z.starts_with(a){pairs.push((before,after,z.len()-1));}}}}
 if pairs.len()<3||empty.is_empty(){return Ok(());}
 let invariant=pool.iter().filter(|(_,t)|!depends_on(&t.code,path)).map(|(k,t)|(k.clone(),t.clone())).collect::<BTreeMap<_,_>>();
 let mut seeds=invariant.values().filter(|t|empty.iter().all(|i|t.values[*i]==want[*i])).cloned().collect::<Vec<_>>();
 if empty.iter().all(|i|want[*i]==want[empty[0]]){if let Some(code)=neutral(&want[empty[0]]){seeds.push(Term{code,values:vec![want[empty[0]].clone();inputs.len()],cost:1,sources:BTreeSet::new(),description:json!({"actualObservedNeutralState":true}),ambiguous:false,alternatives:vec![]});}}
 seeds.sort_by_key(|t|(t.cost,t.code.to_string()));seeds.truncate(4);if seeds.is_empty(){return Ok(());}
 let positions=pairs.iter().map(|(_,after,index)|(*after,*index)).collect::<Vec<_>>();let elements=pairs.iter().map(|(_,after,index)|base.values[*after][*index].clone()).collect::<Vec<_>>();let previous=pairs.iter().map(|(before,_,_)|want[*before].clone()).collect::<Vec<_>>();let expected=pairs.iter().map(|(_,after,_)|Some(want[*after].clone())).collect::<Vec<_>>();
 let item="prefix_transition_item";let index="prefix_transition_index";let accumulator="prefix_transition_state";
 let mut bank=context_bank(&invariant,&positions,&elements,item,index,Some((accumulator,&previous)));bank.prioritize(&expected.iter().flatten().cloned().collect::<Vec<_>>());let allocation=m.left/3;expansion_slice(&mut bank,m,allocation)?;
 let mut memo=BTreeMap::new();let Some(body)=solve(&bank,&expected,&mut memo,m)?else{return Ok(());};
 if !uses_binding(&body.code,accumulator)||!uses_binding(&body.code,item){return Ok(());}
 for seed in seeds{
  let make=|body:&Value|json!({"op":"fold","value":base.code,"initial":seed.code,"itemName":item,"indexName":index,"accumulatorName":accumulator,"body":body});
  let mut sources=base.sources.union(&body.sources).copied().collect::<BTreeSet<_>>();sources.extend(seed.sources.iter().copied());
  let candidate=Term{code:make(&body.code),values:want.to_vec(),cost:3+base.cost+seed.cost+body.cost,sources,description:json!({"inventedIntrinsicMechanism":"actual prefix-observation relational state recurrence","actualOriginalAdjacentPrefixTransitions":pairs,"actualDerivedTransitionProgram":body.code,"initialStateEvidence":seed.description,"sourceCollection":base.description,"noUnobservedIntermediateLabelsIntroduced":true}),ambiguous:base.ambiguous||seed.ambiguous||!body.alternatives.is_empty(),alternatives:body.alternatives.iter().take(4).map(make).collect()};
  retain(pool,candidate,limit,inputs,donors,b,c)?;
 }
 Ok(())
}
pub(super) fn expand(pool:&mut BTreeMap<String,Term>,inputs:&[Value],outputs:&[Value],donors:&[Donor],limit:usize,work:usize,b:&mut Budget,c:&AtomicBool)->Result<usize,String>{
 let mut m=Meter{left:work,c};let mut target=vec![];targets(outputs,&mut target);let mut bases=pool.values().filter(|t|t.values.iter().all(Value::is_array)).cloned().collect::<Vec<_>>();bases.sort_by_key(|t|(t.cost,t.code.to_string()));bases.truncate(8);
 for(base_no,base)in bases.iter().enumerate(){if m.left<128{break;}let item=format!("higher_item_{base_no}");let index=format!("higher_index_{base_no}");let acc=format!("higher_acc_{base_no}");
  let mut pos=vec![];let mut items=vec![];let mut offsets=vec![0];for (r,v)in base.values.iter().enumerate(){for(i,v)in v.as_array().unwrap().iter().enumerate(){pos.push((r,i));items.push(v.clone());}offsets.push(items.len());}
  if items.len()<3||items.len()>512{continue;}
  let allocation=m.left/(bases.len()-base_no).max(1);let mut local=Meter{left:allocation,c:m.c};
  let mut bank=context_bank(pool,&pos,&items,&item,&index,None);
  for want in &target{if want.iter().zip(&base.values).all(|(x,y)|x.as_array().is_some_and(|a|a.len()==y.as_array().unwrap().len())){bank.prioritize(&want.iter().flat_map(|v|v.as_array().unwrap().iter().cloned()).collect::<Vec<_>>());}}
  expansion_slice(&mut bank,&mut local,allocation/3)?;let mut memo=BTreeMap::new();
  for want in &target{if !local.take(1)?{break;}if want.iter().any(|v|!v.is_array()){continue;}
   if want.iter().zip(&base.values).all(|(x,y)|x.as_array().unwrap().len()==y.as_array().unwrap().len()){
    let flat=want.iter().flat_map(|a|a.as_array().unwrap().iter().cloned().map(Some)).collect::<Vec<_>>();
    if let Some(body)=solve(&bank,&flat,&mut memo,&mut local)?{
     if body.local{let make=|code:&Value|json!({"op":"map","value":base.code,"itemName":item,"indexName":index,"body":code});let alternatives=body.alternatives.iter().take(4).map(make).collect();let candidate=term(make(&body.code),base,&body,want.clone(),"typed lexical collection mapping",None,alternatives);retain(pool,candidate,limit,inputs,donors,b,c)?;}
    }
   }
   // Source record identity correspondence derived from observed common
   // fields, never chosen task-family join keys.
   let mut anchors=vec![(items.clone(),want.iter().map(|v|v.as_array().unwrap().clone()).collect::<Vec<_>>())];
   if let(Some(first),Some(target_first))=(items.first().and_then(Value::as_object),want.iter().flat_map(|r|r.as_array().unwrap()).next().and_then(Value::as_object)){
    for k in first.keys().filter(|k|target_first.contains_key(*k)).take(8){
     if items.iter().all(|v|v.get(k).is_some())&&want.iter().flat_map(|r|r.as_array().unwrap()).all(|v|v.get(k).is_some()){anchors.push((items.iter().map(|v|v[k].clone()).collect(),want.iter().map(|r|r.as_array().unwrap().iter().map(|v|v[k].clone()).collect()).collect()));}
    }
   }
   // Candidate projection vectors provide semantic correspondence even
   // when output values are different from every source record field.
   for t in bank.ranked_refs().into_iter().filter(|t|t.local).take(24){anchors.push((t.values.clone(),want.iter().map(|v|v.as_array().unwrap().clone()).collect()));}
   for (projection,targets)in anchors{if local.left<64{break;}let mut labels=vec![];let mut mapped=vec![];let mut valid=true;
    for r in 0..want.len(){let Some(rows)=align(&projection[offsets[r]..offsets[r+1]],&targets[r],&mut local)?else{valid=false;break;};for (label,j)in rows{labels.push(label.map(|x|json!(x)));mapped.push(j.map(|at|want[r][at].clone()));}}
    if !valid||labels.iter().all(Option::is_none)||!labels.iter().flatten().any(|v|v==false)||mapped.iter().all(Option::is_none){continue;}
    let Some(predicate)=solve(&bank,&labels,&mut memo,&mut local)?else{continue;};let Some(body)=solve(&bank,&mapped,&mut memo,&mut local)?else{continue;};
    if !predicate.local||!body.local{continue;}
    let predicted=(0..want.len()).map(|r|json!((offsets[r]..offsets[r+1]).filter(|i|predicate.values[*i]==true).map(|i|body.values[i].clone()).collect::<Vec<_>>())).collect::<Vec<_>>();
    if predicted!=*want{continue;}
    let make=|p:&Value,v:&Value|json!({"op":"fold","value":base.code,"initial":{"op":"const","value":[]},"itemName":item,"indexName":index,"accumulatorName":acc,"body":{"op":"if","condition":p,"then":{"op":"concat","args":[variable(&acc),{"op":"array","items":[v]}]},"else":variable(&acc)}});
    let alternatives=predicate.alternatives.iter().map(|x|make(x,&body.code)).chain(body.alternatives.iter().map(|x|make(&predicate.code,x))).take(4).collect();
    let candidate=term(make(&predicate.code,&body.code),base,&body,want.clone(),"constraint-aligned selective collection transduction",Some(&predicate),alternatives);retain(pool,candidate,limit,inputs,donors,b,c)?;break;
   }
   // Numeric key ordering and distinct equivalence are discovered from
   // lexical key expressions, not predeclared item field names.
   for key_term in bank.ranked_refs().into_iter().filter(|t|t.local&&kind(&t.values)=="integer").take(24){if !local.take(items.len())?{break;}
    if key_term.code.to_string().contains(&index){continue;}let mut key_code=key_term.code.clone();fn rebind(v:&mut Value,name:&str){if v["op"]=="const"{return;}if v["op"]=="var"&&v["name"]==name{v["name"]=json!("item");return;}match v{Value::Object(o)=>for x in o.values_mut(){rebind(x,name)},Value::Array(a)=>for x in a{rebind(x,name)},_=>{}}}rebind(&mut key_code,&item);
    for op in ["sort","unique"]{let mut predicted=vec![];for r in 0..want.len(){let mut ix=(offsets[r]..offsets[r+1]).collect::<Vec<_>>();ix.sort_by_key(|i|(key_term.values[*i].as_i64().unwrap(),*i));if op=="unique"{ix.dedup_by_key(|i|key_term.values[*i].as_i64().unwrap());}predicted.push(json!(ix.iter().map(|i|items[*i].clone()).collect::<Vec<_>>()));}
     if predicted==*want{let code=json!({"op":op,"order":"numeric","value":base.code,"key":key_code});let candidate=term(code,base,key_term,want.clone(),"constraint-selected scoped ordering/equivalence relation",None,vec![]);retain(pool,candidate,limit,inputs,donors,b,c)?;}
    }
   }
  }
  for want in &target{if local.left<128{break;}prefix_recurrence(pool,base,inputs,want,donors,limit,b,&mut local,c)?;}
  m.left-=allocation-local.left;
 }
 Ok(work-m.left)
}
