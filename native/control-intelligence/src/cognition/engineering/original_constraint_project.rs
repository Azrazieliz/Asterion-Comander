//! Original finite assignment/optimization architecture synthesis. Typed
//! original entity sources and quantifier/relationship clauses determine
//! actual variables, constraint functions and objective. Emit direct
//! application-specific source over a general search plan, with a separate
//! native finite exhaustive reference for independently authored outcomes.
use super::{digest,nonempty,transfer_learning::Budget};
#[path="natural_assignment_acquisition.rs"] mod natural_assignment_acquisition;
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn py(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,text:String){out.push(json!({"path":path,"source":text,"sha256":hash(&text)}));}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<64&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
#[derive(Clone,Debug)]struct Entity{name:String,id:String,fields:BTreeMap<String,String>}
fn singular(s:&str)->String{super::natural_requirement_frames::singular(s)}
fn alias(s:&str,n:&str)->bool{s==n||singular(s)==singular(n)}
fn entity_id(name:&str,fields:&BTreeMap<String,String>)->Option<String>{
 let aliases=["id".to_owned(),format!("{}_id",singular(name)),format!("{name}_id")];let options=aliases.iter().filter(|x|fields.get(*x).is_some_and(|t|matches!(t.as_str(),"string"|"integer"))).cloned().collect::<BTreeSet<_>>();
 if options.len()==1{options.into_iter().next()}else{None}}
fn ty(t:&str)->Option<&'static str>{match t{"int"|"integer"=>Some("integer"),"str"|"text"|"string"=>Some("string"),"bool"|"boolean"=>Some("boolean"),_=>None}}
fn sources(q:&Value,objective:&str)->Result<Option<BTreeMap<String,Entity>>,String>{
 if let Some(doc)=q.get("reviewedDataContractDocument").filter(|d|!d.is_null()){
 let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective){return Err("E_PROVENANCE: separately reviewed original assignment input schema required".into());}
 let data:Value=serde_json::from_str(&text).map_err(|_|"E_SOURCE: original typed assignment data contract")?;if data["schema"]!="asterion.control.reviewed-data-source-contract/1"{return Ok(None);}
 let mut out=BTreeMap::new();for row in data["sources"].as_array().into_iter().flatten(){let name=nonempty(row,"name")?;if !ident(&name){return Ok(None);}let mut fields=BTreeMap::new();
 for(k,v)in row["fields"].as_object().ok_or("E_SCOPE: original typed assignment fields")?{let Some(t)=v.as_str().and_then(ty)else{return Ok(None)};if !ident(k){return Ok(None);}fields.insert(k.clone(),t.to_owned());}
 let Some(id)=entity_id(&name,&fields)else{return Ok(None)};out.insert(name.clone(),Entity{name,id,fields});}return Ok(Some(out));
 }
 // Ordinary original typed field declarations are also source evidence;
 // they avoid dependence on a pre-existing schema document or program.
 let mut out=BTreeMap::new();for raw in objective.split(['.',';','\n']){let tokens=raw.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|t|!t.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
 let Some(i)=tokens.iter().position(|t|matches!(t.as_str(),"has"|"have"|"contains"|"fields"))else{continue;};if !(1..=3).contains(&i){continue;}
 let name=tokens[i-1].clone();if !ident(&name){continue;}let mut fields=BTreeMap::new();let items=tokens[i+1..].iter().filter(|t|!matches!(t.as_str(),"a"|"an"|"the"|"and"|"field"|"fields"|"with"|"as"|"of"|"type")).collect::<Vec<_>>();
 if items.len()<2||items.len()%2!=0{continue;}for pair in items.chunks_exact(2){let (key,t)=if let Some(t)=ty(pair[0]){(pair[1],t)}else if let Some(t)=ty(pair[1]){(pair[0],t)}else{fields.clear();break;};if !ident(key)||fields.insert(key.to_string(),t.into()).is_some(){fields.clear();break;}}
 if let Some(id)=entity_id(&name,&fields){out.insert(name.clone(),Entity{name,id,fields});}}
 if out.len()>=2{Ok(Some(out))}else{Ok(None)}
}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 if q["snapshot"]["files"].as_array().is_some_and(|a|!a.is_empty())||q["targetLanguage"].as_str().is_some_and(|s|s!="python"){return false;}
 let w=words(objective);if w.iter().any(|t|matches!(t.as_str(),"android"|"ios")){return false;}
 // Platform/effect words in an explicit prohibition are restrictions, not a
 // request for a network backend. Keep actual positive/ambiguous effect
 // language excluded, including coordinated text with a preceding prohibition.
 let mut positive_external=false;for clause in objective.split(|c|matches!(c,'.'|';'|'\n'|'!')){let ts=clause.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|x|!x.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();for(i,t)in ts.iter().enumerate(){if !matches!(t.as_str(),"network"|"https"|"remote"|"upload"){continue;}let begin=i.saturating_sub(6);let prior=&ts[begin..i];let negative=prior.iter().any(|x|matches!(x.as_str(),"no"|"without"|"never"))||prior.windows(2).any(|pair|matches!(pair[0].as_str(),"do"|"must"|"should")&&pair[1]=="not");if !negative{positive_external=true;}}}if positive_external{return false;}
 w.iter().any(|t|matches!(t.as_str(),"assign"|"allocate"|"match"|"place"))&&w.iter().any(|t|matches!(t.as_str(),"each"|"every"|"all"))&&w.iter().any(|t|matches!(t.as_str(),"application"|"app"|"program"|"tool"|"software"|"system"))
}
#[derive(Clone,Debug)]struct Clause{span:(usize,usize),text:String,words:Vec<String>}
fn clauses(s:&str)->Vec<Clause>{let mut out=vec![];let mut a=0;for(z,c)in s.char_indices().chain(std::iter::once((s.len(),'\n'))){if matches!(c,'.'|';'|'\n'|'!'){
 // Do not split qualified source fields.
 if c=='.'&&s[..z].chars().next_back().is_some_and(|x|x.is_alphanumeric()||x=='_')&&s[z+1..].chars().next().is_some_and(|x|x.is_alphanumeric()||x=='_'){continue;}
 if a<z{let raw=&s[a..z];let w=raw.split(|c:char|!(c.is_alphanumeric()||matches!(c,'_'|'.'))).filter(|x|!x.is_empty()).map(str::to_lowercase).collect();out.push(Clause{span:(a,z),text:raw.into(),words:w});}a=z+c.len_utf8();}}
 out}
#[derive(Clone,Debug)]enum Rule{Pair{left:String,right:String,op:String},Capacity{left:String,right:String},Exclusive,Interval{start:String,end:String}}
#[derive(Clone,Debug)]enum Objective{Feasible,Cost{left:Option<String>,right:Option<String>,maximize:bool}}
#[derive(Clone,Debug)]struct Model{left:Entity,right:Entity,rules:Vec<(Rule,Clause)>,objective:Objective,objective_clause:Option<Clause>,assignment:Clause,unresolved:Vec<Value>,durable:bool}
fn roles(c:&Clause,es:&BTreeMap<String,Entity>)->Vec<(usize,String)>{let mut found=vec![];for(i,w)in c.words.iter().enumerate(){let v=es.keys().filter(|n|alias(w,n)).collect::<Vec<_>>();if let [n]=v.as_slice(){found.push((i,(*n).clone()));}}found}
fn fields(c:&Clause,entity:&Entity)->Vec<(usize,String)>{
 let mut out=vec![];for (i,w)in c.words.iter().enumerate(){if let Some((source,field))=w.split_once('.') {if alias(source,&entity.name)&&entity.fields.contains_key(field){out.push((i,field.into()));}}
 else if entity.fields.contains_key(w){out.push((i,w.clone()));}}
 out
}
fn field_pairs(c:&Clause,l:&Entity,r:&Entity)->Option<(String,String)>{
 let left=fields(c,l);let right=fields(c,r);let lkeys=left.iter().map(|x|&x.1).collect::<BTreeSet<_>>();let rkeys=right.iter().map(|x|&x.1).collect::<BTreeSet<_>>();if lkeys.len()!=1||rkeys.len()!=1{return None;}let a=(*lkeys.into_iter().next().unwrap()).clone();let b=(*rkeys.into_iter().next().unwrap()).clone();
 if a==b&&(!left.iter().any(|x|right.iter().all(|y|x.0!=y.0))||!right.iter().any(|x|left.iter().all(|y|x.0!=y.0))){return None;}Some((a,b))}
fn has(c:&Clause,t:&str)->bool{c.words.iter().any(|w|w==t)}
fn compare(c:&Clause)->Option<&'static str>{let t=c.text.to_lowercase();for(marker,op)in [("greater than or equal","ge"),("less than or equal","le"),("not exceed","le"),("cannot exceed","le"),("at least","ge"),("at most","le"),("not equal","ne"),("must not match","ne"),("equals","eq"),("matches","eq"),("match","eq"),("greater than","gt"),("less than","lt"),(">=","ge"),("<=","le"),("!=","ne"),("==","eq")]{if t.contains(marker){return Some(op);}}None}
fn rule(c:&Clause,l:&Entity,r:&Entity)->Option<Rule>{
 if (has(c,"overlap")||has(c,"overlapping"))&&(has(c,"no")||has(c,"never")||has(c,"not"))&&(has(c,"same")||has(c,"share")){
 let keys=fields(c,l).into_iter().map(|x|x.1).collect::<BTreeSet<_>>();let starts=l.fields.iter().filter(|(k,t)|t.as_str()=="integer"&&(k.as_str()=="start"||k.starts_with("start_")||k.ends_with("_start"))).map(|(k,_)|k).collect::<Vec<_>>();
 let ends=l.fields.iter().filter(|(k,t)|t.as_str()=="integer"&&(k.as_str()=="end"||k.starts_with("end_")||k.ends_with("_end"))).map(|(k,_)|k).collect::<Vec<_>>();
 if let([a],[z])=(starts.as_slice(),ends.as_slice()){if keys.is_empty()||keys.contains(*a)&&keys.contains(*z){return Some(Rule::Interval{start:(*a).clone(),end:(*z).clone()});}}return None;}
 if (c.text.to_lowercase().contains("at most one")||c.text.to_lowercase().contains("no two")||has(c,"distinct"))&&roles(c,&BTreeMap::from([(l.name.clone(),l.clone()),(r.name.clone(),r.clone())])).iter().map(|x|&x.1).collect::<BTreeSet<_>>().len()==2{return Some(Rule::Exclusive);}
 let(a,b)=field_pairs(c,l,r)?;let t=&l.fields[&a];let u=&r.fields[&b];let op=compare(c)?;
 if (has(c,"sum")||has(c,"total")||has(c,"combined"))&&op=="le"&&t=="integer"&&u=="integer"{return Some(Rule::Capacity{left:a,right:b});}
 if t!=u||!matches!(op,"eq"|"ne")&&(t!="integer"||u!="integer"){return None;}
 let lfirst=fields(c,l).first()?.0;let rfirst=fields(c,r).first()?.0;let op=if lfirst<rfirst{op}else{match op{"lt"=>"gt","gt"=>"lt","le"=>"ge","ge"=>"le",x=>x}};
 Some(Rule::Pair{left:a,right:b,op:op.into()})
}
fn objective_rule(c:&Clause,l:&Entity,r:&Entity)->Option<Objective>{let maximize=has(c,"maximize")||has(c,"maximise");if !maximize&&!has(c,"minimize")&&!has(c,"minimise"){return None;}
 let left=fields(c,l).into_iter().map(|x|x.1).collect::<BTreeSet<_>>();let right=fields(c,r).into_iter().map(|x|x.1).collect::<BTreeSet<_>>();
 if left.len()>1||right.len()>1||left.is_empty()&&right.is_empty(){return None;}let a=left.into_iter().next();let b=right.into_iter().next();
 if a.as_ref().is_some_and(|k|l.fields[k]!="integer")||b.as_ref().is_some_and(|k|r.fields[k]!="integer"){return None;}
 if a.is_some()&&b.is_some()&&!(has(c,"times")||has(c,"multiplied")||c.text.contains('*')){return None;}
 Some(Objective::Cost{left:a,right:b,maximize})
}
fn infer(q:&Value,objective:&str)->Result<Option<Model>,String>{
 let Some(es)=sources(q,objective)?else{return Ok(None);};let cs=clauses(objective);let mut assignments=vec![];
 for c in &cs{if !(has(c,"assign")||has(c,"allocate")||has(c,"match")||has(c,"place"))||!(has(c,"each")||has(c,"every")||has(c,"all")&&has(c,"individually")){continue;}
 let rs=roles(c,&es);if rs.len()!=2||rs[0].1==rs[1].1||!c.words[rs[0].0+1..rs[1].0].iter().any(|x|matches!(x.as_str(),"to"|"with"|"in"|"on")){continue;}if has(c,"multiple")||has(c,"several")||has(c,"unassigned")||singular(&c.words[rs[1].0])!=c.words[rs[1].0]&&!c.words[rs[0].0+1..rs[1].0].iter().any(|w|matches!(w.as_str(),"one"|"a"|"an")){continue;}
 assignments.push((es[&rs[0].1].clone(),es[&rs[1].1].clone(),c.clone()));}
 if assignments.len()!=1{return Ok(None);}let(l,r,assignment)=assignments.pop().unwrap();if l.name=="search_limit"||r.name=="search_limit"{return Ok(None);}let mut rules=vec![];let mut cost=Objective::Feasible;let mut cost_clause=None;let mut unresolved=vec![];if ["only","must","constraint","where","without"].iter().any(|x|has(&assignment,x)){unresolved.push(json!({"originalSpan":assignment.span,"exactOriginalClause":assignment.text,"reason":"additional constraint in original assignment clause needs separate evaluation"}));}
 for c in cs{if c.span==assignment.span{continue;}if has(&c,"maximize")||has(&c,"minimize")||has(&c,"minimise")||has(&c,"maximise"){if cost_clause.is_some(){return Err("E_SCOPE: multiple original optimization objectives need explicit ordering".into());}if let Some(v)=objective_rule(&c,&l,&r){cost=v;cost_clause=Some(c);continue;}unresolved.push(json!({"originalSpan":c.span,"exactOriginalClause":c.text,"reason":"original optimization meaning unresolved"}));continue;}
 if let Some(r)=rule(&c,&l,&r){rules.push((r,c));continue;}
 if has(&c,"must")||has(&c,"only")||has(&c,"never")||has(&c,"no")||has(&c,"not")||has(&c,"constraint")||has(&c,"limit")||has(&c,"capacity"){unresolved.push(json!({"originalSpan":c.span,"exactOriginalClause":c.text,"reason":"original assignment constraint meaning unresolved"}));}}
 if rules.is_empty()&&matches!(cost,Objective::Feasible){return Ok(None);}
 let w=words(objective);let durable=w.iter().any(|x|matches!(x.as_str(),"persistent"|"durable"|"restart"|"resume"))&&w.iter().any(|x|matches!(x.as_str(),"background"|"worker"|"queue"));
 Ok(Some(Model{left:l,right:r,rules,objective:cost,objective_clause:cost_clause,assignment,unresolved,durable}))
}
fn rule_value(rule:&Rule)->Value{match rule{Rule::Pair{left,right,op}=>json!({"actualOriginalConstraint":"pair-comparison","leftField":left,"rightField":right,"comparator":op}),Rule::Capacity{left,right}=>json!({"actualOriginalConstraint":"shared-resource-capacity","aggregatedLeftField":left,"rightCapacityField":right}),Rule::Exclusive=>json!({"actualOriginalConstraint":"exclusive-assignment"}),Rule::Interval{start,end}=>json!({"actualOriginalConstraint":"non-overlapping-half-open-intervals","leftStart":start,"leftEnd":end})}}
fn score_value(obj:&Objective)->Value{match obj{Objective::Feasible=>json!({"objective":"feasibility"}),Objective::Cost{left,right,maximize}=>json!({"objective":if *maximize{"maximize"}else{"minimize"},"leftField":left,"rightField":right,"actualPerAssignmentScore":if left.is_some()&&right.is_some(){"product"}else{"selected-field"}})}}
fn shape(e:&Entity)->Value{json!({"kind":"array","items":{"kind":"record","fields":e.fields.iter().map(|(k,t)|(k.clone(),if t=="integer"{json!({"kind":"integer","minimum":-100000000,"maximum":100000000})}else{json!({"kind":t})})).collect::<BTreeMap<_,_>>(),"additional":false}})}
fn input_shape(m:&Model)->Value{json!({"kind":"record","fields":{(m.left.name.clone()):shape(&m.left),(m.right.name.clone()):shape(&m.right),"search_limit":{"kind":"integer","minimum":1,"maximum":32768}},"optionalFields":["search_limit"],"additional":false})}
fn cmp_op(op:&str)->&'static str{match op{"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=",_=>"=="}}
fn constraints(m:&Model)->String{
 let mut eligibility=String::new();let mut extension=String::new();let mut domains=String::new();let id=py(&m.right.id);
 for(rule,_)in &m.rules{match rule{
 Rule::Pair{left,right,op}=>eligibility.push_str(&format!("    if not (a[{}] {} b[{}]): return False\n",py(left),cmp_op(op),py(right))),
 Rule::Capacity{left,right}=>{let l=py(left);let r=py(right);domains.push_str(&format!("    if any(v[{l}]<0 for v in left) or any(v[{r}]<0 for v in right): raise ValueError('negative original capacity or demand')\n"));eligibility.push_str(&format!("    if a[{l}] > b[{r}]: return False\n"));extension.push_str(&format!("    if a[{l}] + sum(old[{l}] for old,target in chosen if target[{id}]==b[{id}]) > b[{r}]: return False\n"));},
 Rule::Exclusive=>extension.push_str(&format!("    if any(target[{id}]==b[{id}] for old,target in chosen): return False\n")),
 Rule::Interval{start,end}=>{let a=py(start);let z=py(end);domains.push_str(&format!("    if any(v[{a}]>v[{z}] for v in left): raise ValueError('original interval start exceeds end')\n"));extension.push_str(&format!("    if any(target[{id}]==b[{id}] and old[{a}]<old[{z}] and a[{a}]<a[{z}] and old[{a}]<a[{z}] and a[{a}]<old[{z}] for old,target in chosen): return False\n"));}}}
 let (maximize,score)=match &m.objective{Objective::Feasible=>(false,"0".to_owned()),Objective::Cost{left,right,maximize}=>{let mut factors=vec![];if let Some(k)=left{factors.push(format!("a[{}]",py(k)));}if let Some(k)=right{factors.push(format!("b[{}]",py(k)));}(*maximize,factors.join(" * "))}};
 format!("maximize = {}\n\ndef check_domains(left,right):\n{domains}    return None\n\ndef eligible(a,b):\n{eligibility}    return True\n\ndef extend(chosen,a,b):\n    if not eligible(a,b): return False\n{extension}    return True\n\ndef score(a,b):\n    return {score}\n",if maximize{"True"}else{"False"})
}
fn application(m:&Model,plan:&str)->String{
 let l=py(&m.left.name);let r=py(&m.right.name);let li=py(&m.left.id);let ri=py(&m.right.id);let input=input_shape(m).to_string();let feasibility=if matches!(m.objective,Objective::Feasible){"True"}else{"False"};
 format!("import json\nfrom .types import validate\nfrom .constraints import check_domains,extend,score\nfrom .search import start,advance,validate_checkpoint\nPLAN={}\nINPUT=json.loads({})\n\ndef checked(payload):\n    validate(INPUT,payload)\n    left,right=payload[{l}],payload[{r}]\n    if len(left)>24 or len(right)>24: raise ValueError('original finite assignment resource admission exceeded')\n    if len({{a[{li}] for a in left}})!=len(left) or len({{b[{ri}] for b in right}})!=len(right): raise ValueError('duplicate original source identity')\n    check_domains(left,right)\n    return left,right\n\ndef execute_stage(stage,payload,history):\n    left,right=checked(payload)\n    if stage!=len(history) or len(history)>32: raise ValueError('invalid search history progress')\n    state=start(left,right) if not history else history[-1]\n    validate_checkpoint(left,right,state)\n    if state['expanded']<0 or state['expanded']>payload.get('search_limit',32768): raise ValueError('invalid stored resource extent')\n    state=advance(left,right,state,1024,payload.get('search_limit',32768))\n    return state,state['state']!='searching'\n\ndef final_output(payload,history):\n    left,right=checked(payload)\n    if not history or history[-1]['state']=='searching': raise ValueError('search incomplete')\n    result=history[-1]\n    validate_checkpoint(left,right,result)\n    assignments=[]\n    if result['best'] is not None:\n        pairs=[(result['order'][k],j) for k,j in enumerate(result['best'])]\n        assignments=[{{'leftId':left[i][{li}],'rightId':right[j][{ri}]}} for i,j in sorted(pairs)]\n    state='feasible' if {feasibility} and result['state']=='optimal' else result['state']\n    return {{'state':state,'assignments':assignments,'score':result['best_score'],'expanded':result['expanded'],'optimalityEstablished':result['state']=='optimal' and not {feasibility}}}\n\ndef run(payload):\n    history=[]\n    while True:\n        state,done=execute_stage(len(history),payload,history)\n        history.append(state)\n        if done: return final_output(payload,history)\n",py(plan),py(&input))
}
fn valid_public(m:&Model,input:&Value)->Result<(Vec<Value>,Vec<Value>),String>{
 if !super::source_projection::matches_value_shape(&input_shape(m),input)?{return Err("E_TYPE: original assignment input schema".into());}
 let l=input[&m.left.name].as_array().filter(|a|a.len()<=24).ok_or("E_RESOURCE: original assignment left extent")?.clone();let r=input[&m.right.name].as_array().filter(|a|a.len()<=24).ok_or("E_RESOURCE: original assignment right extent")?.clone();
 for (rows,id)in [(&l,&m.left.id),(&r,&m.right.id)]{let mut seen=BTreeSet::new();if rows.iter().any(|v|!seen.insert(v[id].to_string())){return Err("E_TYPE: duplicate original entity identity".into());}}
 for(rule,_)in &m.rules{match rule{Rule::Capacity{left,right}=>{if l.iter().any(|a|a[left].as_i64().unwrap()<0)||r.iter().any(|b|b[right].as_i64().unwrap()<0){return Err("E_TYPE: negative actual capacity or demand".into());}},Rule::Interval{start,end}=>{if l.iter().any(|a|a[start].as_i64().unwrap()>a[end].as_i64().unwrap()){return Err("E_TYPE: reversed original assignment interval".into());}},_=>{}}}
 Ok((l,r))
}
fn pair_cmp(a:&Value,b:&Value,op:&str)->bool{match op{"eq"=>a==b,"ne"=>a!=b,"lt"=>a.as_i64()<b.as_i64(),"le"=>a.as_i64()<=b.as_i64(),"gt"=>a.as_i64()>b.as_i64(),"ge"=>a.as_i64()>=b.as_i64(),_=>false}}
fn feasible_all(m:&Model,l:&[Value],r:&[Value],assignment:&[usize])->bool{
 for(rule,_)in &m.rules{match rule{
 Rule::Pair{left,right,op}=>{if assignment.iter().enumerate().any(|(i,j)|!pair_cmp(&l[i][left],&r[*j][right],op)){return false;}},
 Rule::Capacity{left,right}=>for(j,b)in r.iter().enumerate(){let sum=assignment.iter().enumerate().filter(|(_,v)|**v==j).map(|(i,_)|l[i][left].as_i64().unwrap()as i128).sum::<i128>();if sum>b[right].as_i64().unwrap()as i128{return false;}},
 Rule::Exclusive=>{if assignment.iter().copied().collect::<BTreeSet<_>>().len()!=assignment.len(){return false;}},
 Rule::Interval{start,end}=>for i in 0..assignment.len(){for j in i+1..assignment.len(){if assignment[i]==assignment[j]&&l[i][start].as_i64().unwrap()<l[i][end].as_i64().unwrap()&&l[j][start].as_i64().unwrap()<l[j][end].as_i64().unwrap()&&l[i][start].as_i64().unwrap()<l[j][end].as_i64().unwrap()&&l[j][start].as_i64().unwrap()<l[i][end].as_i64().unwrap(){return false;}}}
 }}true
}
fn score_all(m:&Model,l:&[Value],r:&[Value],assignment:&[usize])->i128{match &m.objective{Objective::Feasible=>0,Objective::Cost{left,right,..}=>assignment.iter().enumerate().map(|(i,j)|left.as_ref().map_or(1,|k|l[i][k].as_i64().unwrap()as i128)*right.as_ref().map_or(1,|k|r[*j][k].as_i64().unwrap()as i128)).sum()}}
fn native_reference(m:&Model,input:&Value,expected:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let(l,r)=valid_public(m,input)?;
 let n=l.len();let combinations=r.len().checked_pow(n as u32).unwrap_or(usize::MAX);if combinations>65536{return Ok(json!({"state":"independent-original-full-enumeration-resource-unresolved","actualFiniteAssignmentCount":combinations}));}
 let max=matches!(m.objective,Objective::Cost{maximize:true,..});let mut best=None::<i128>;let mut count=0;let mut witness=vec![];
 for ordinal in 0..combinations{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native independent finite assignment assessment".into());}b.spend(1,1)?;let mut k=ordinal;let mut row=vec![];for _ in 0..n{row.push(k%r.len());k/=r.len();}
 if !feasible_all(m,&l,&r,&row){continue;}let value=score_all(m,&l,&r,&row);if best.is_none_or(|old|if max{value>old}else{value<old}){best=Some(value);count=0;witness=row.clone();}if best==Some(value){count+=1;}}
 let state=if best.is_none(){"infeasible"}else if matches!(m.objective,Objective::Feasible){"feasible"}else{"optimal"};
 let expected_score=expected["score"].as_i64().map(|n|n as i128).or_else(||expected["score"].as_u64().map(|n|n as i128));let mut assignment_matches=true;
 if let Some(rows)=expected["assignments"].as_array(){if best.is_none(){assignment_matches=rows.is_empty();}else{
 let mut a=vec![None;l.len()];for row in rows{let i=l.iter().position(|v|v[&m.left.id]==row["leftId"]);let j=r.iter().position(|v|v[&m.right.id]==row["rightId"]);if let(Some(i),Some(j))=(i,j){if a[i].replace(j).is_some(){assignment_matches=false;}}else{assignment_matches=false;}}
 if let Some(a)=a.into_iter().collect::<Option<Vec<_>>>(){assignment_matches&=feasible_all(m,&l,&r,&a)&&Some(score_all(m,&l,&r,&a))==best;}else{assignment_matches=false;}}}
 let score_matches=expected.get("score").is_none()||expected_score==best&&expected["score"].is_null()==best.is_none();
 Ok(json!({"state":"native-original-independent-exhaustive-assignment-observed","actualNativeOptimalState":state,"actualNativeScore":best.and_then(|n|i64::try_from(n).ok()),"actualNativeScoreExactDecimal":best.map(|n|n.to_string()),"actualOptimalAssignmentCount":count,"actualCandidateAssignmentCombinationsChecked":combinations,"actualNativeOneOptimalAssignment":witness.iter().enumerate().map(|(i,j)|json!({"leftId":l[i][&m.left.id],"rightId":r[*j][&m.right.id]})).collect::<Vec<_>>(),"matched":expected["state"]==state&&score_matches&&assignment_matches,"actualGeneratedSolverExecuted":false}))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !requested(q,objective){return Ok(None);}
 let Some(m)=infer(q,objective)?else{return natural_assignment_acquisition::run(q,objective,obligations,b,c);};
 let rule_rows=m.rules.iter().map(|(r,cl)|json!({"originalSpan":cl.span,"exactOriginalClause":cl.text,"derivedConstraintMechanism":rule_value(r)})).collect::<Vec<_>>();
 let model=json!({"assignmentOriginalSpan":m.assignment.span,"exactOriginalAssignment":m.assignment.text,"actualLeftEntity":m.left.name,"actualRightEntity":m.right.name,"actualTypedOriginalInput":input_shape(&m),"actualOriginalConstraintFunctions":rule_rows,"actualDerivedScore":score_value(&m.objective),"originalScoreClause":m.objective_clause.as_ref().map(|x|json!({"span":x.span,"text":x.text})),"unresolvedOriginalConstraints":m.unresolved,"actualLocalBackgroundArchitectureSelected":m.durable,"halfOpenIntervalSemanticsArchitectureProposal":m.rules.iter().any(|(r,_)|matches!(r,Rule::Interval{..})),"actualDerivedAlgorithm":{"mechanism":"finite branch-and-bound assignment","variableOrdering":"minimum original statically eligible domain first","pruning":"incremental original constraints plus exact admissible independent score bound","resourceBound":"max 24x24, 32768 expanded nodes, 1024 per checkpoint","runtimeOptimalityRequiresCompletedSearch":true}});
 let pin=digest("control.original-constraint-architecture",&json!({"objective":objective,"model":model}))?;let mut files=vec![];
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for(path,s)in [("application/constraints.py",constraints(&m)),("application/application.py",application(&m,&pin)),("application/search.py",include_str!("original_constraint_project_search.py").into()),("application/types.py",include_str!("plain_source_task_types.py").into()),("application/__main__.py",include_str!("original_constraint_project_cli.py").into())]{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original constraint source generation".into());}super::python_syntax::module(&s,memory/8)?;add_file(&mut files,path,s);}
 if m.durable{add_file(&mut files,"application/journal.py",include_str!("plain_source_task_store.py").into());}
 add_file(&mut files,"application/__init__.py",String::new());add_file(&mut files,"pyproject.toml","[project]\nname=\"native-original-assignment\"\nversion=\"0.1.0\"\nrequires-python=\">=3.10\"\ndependencies=[]\n".into());
 add_file(&mut files,"README.md",format!("# Original constraint assignment application\n\n{objective}\n\nRun python -m application run '{{...}}' or contract for the typed input. Search explicitly reports optimal, infeasible or bounded results instead of silently claiming complete optimization after the resource limit. {}\n",if m.durable{"Use --db jobs.sqlite submit '{...}' and start an explicitly authorized local worker process; complete finite search frontiers are checkpointed after 1,024 expanded nodes."}else{""}));
 let frozen=digest("control.original-constraint-candidate",&json!({"model":pin,"files":files}))?;let mut observations=vec![];
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||doc["sourceRoot"]==q["reviewedDataContractDocument"]["sourceRoot"]&&!q["reviewedDataContractDocument"].is_null()||sha==hash(objective){return Err("E_PROVENANCE: separately authored original independent assignment outcome required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-assignment-project/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: original independently authored assignment cases")?;let mut seen=BTreeSet::new();
 for case in cases{if !seen.insert(case["input"].to_string())||case["expected"]["state"].as_str().is_none(){return Err("E_EVIDENCE: original assignment expectation missing or duplicate input".into());}
 match native_reference(&m,&case["input"],&case["expected"],b,c){Ok(actual)=>observations.push(json!({"originalCase":case,"nativeExhaustiveReference":actual})),Err(e)if e.starts_with("E_TYPE")=>observations.push(json!({"originalCase":case,"nativeValidationFailure":e,"matched":false})),Err(e)=>return Err(e)}}}
 }}
 Ok(Some(json!({"schema":"asterion.control.original-constraint-assignment-project/1","state":"native-original-constraint-architecture-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"actualInferredOriginalConstraintArchitecture":model,"actualGeneratedFiles":files,"generatedFiles":files,"targetLanguage":"python","frozenCandidateDigest":frozen,"nativeIndependentOriginalAssignmentObservations":observations,"actualSourceSyntaxParsed":true,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualGeneratedSolverExecuted":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()})))
}
