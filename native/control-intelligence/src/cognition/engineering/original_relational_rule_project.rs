//! Original declarative relationship algorithms. Natural original typed
//! relation descriptions and conditional relational facts induce a typed
//! variable/unification graph, arbitrary recursive predicate dependencies,
//! stratified negative conditions and direct semi-naive source code. No
//! application operator catalog or prewritten graph algorithm is selected.
use super::{digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn py(s:&str)->String{serde_json::to_string(s).unwrap()}
fn add_file(out:&mut Vec<Value>,path:&str,text:String){out.push(json!({"path":path,"source":text,"sha256":hash(&text)}));}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
fn ident(s:&str)->bool{!s.is_empty()&&s.len()<64&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic())&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
fn ty(s:&str)->Option<&'static str>{match s{"integer"|"int"=>Some("integer"),"string"|"text"|"str"=>Some("string"),"boolean"|"bool"=>Some("boolean"),_=>None}}
#[derive(Clone,Debug)]struct Token{raw:String,low:String,a:usize,z:usize,quoted:bool}
fn lex(s:&str,offset:usize)->Vec<Token>{
 let mut out=vec![];let mut pos=0;while pos<s.len(){let c=s[pos..].chars().next().unwrap();
 if c.is_whitespace()||matches!(c,','|':'|'('|')'){pos+=c.len_utf8();continue;}let a=pos;let quoted=matches!(c,'"'|'\'');
 if quoted{let quote=c;pos+=c.len_utf8();while pos<s.len(){let d=s[pos..].chars().next().unwrap();pos+=d.len_utf8();if d=='\\'&&pos<s.len(){pos+=s[pos..].chars().next().unwrap().len_utf8();continue;}if d==quote{break;}}}
 else if c.is_alphanumeric()||c=='_'||c=='$'||c=='-'{pos+=c.len_utf8();while pos<s.len(){let x=s[pos..].chars().next().unwrap();if !x.is_alphanumeric()&&x!='_'&&x!='$'&&x!='-'{break;}pos+=x.len_utf8();}}
 else{pos+=c.len_utf8();if matches!(c,'='|'!'|'<'|'>')&&s[pos..].starts_with('='){pos+=1;}}
 let raw=&s[a..pos];out.push(Token{raw:raw.into(),low:raw.to_lowercase(),a:offset+a,z:offset+pos,quoted});
 }out
}
#[derive(Clone,Debug)]struct Clause{span:(usize,usize),text:String,tokens:Vec<Token>}
fn clauses(s:&str)->Vec<Clause>{let mut out=vec![];let mut start=0;let mut quote=None;let mut escaped=false;
 for(end,ch)in s.char_indices().chain(std::iter::once((s.len(),'\n'))){if let Some(q)=quote{if escaped{escaped=false;}else if ch=='\\'{escaped=true;}else if ch==q{quote=None;}continue;}if matches!(ch,'"'|'\''){quote=Some(ch);continue;}
 if matches!(ch,'.'|';'|'\n'|'!')&&!(ch=='!'&&s[end+1..].starts_with('=')){if start<end{let raw=&s[start..end];let tokens=lex(raw,start);if !tokens.is_empty(){out.push(Clause{span:(start,end),text:raw.into(),tokens});}}start=end+ch.len_utf8();}}
 out
}
#[derive(Clone,Debug)]struct Relation{fields:BTreeMap<String,String>,input:bool,public:bool}
type Schema=BTreeMap<String,Relation>;
fn declaration(c:&Clause)->Option<(String,Relation)>{
 let w=&c.tokens;let marker=w.iter().position(|t|t.low=="relation")?;let mode=w[..marker].iter().find_map(|t|match t.low.as_str(){"input"|"source"|"given"=>Some(true),"derived"|"output"|"result"=>Some(false),_=>None})?;
 let name=w.get(marker+1)?.low.clone();if !ident(&name){return None;}let start=(marker+2..w.len()).find(|i|matches!(w[*i].low.as_str(),"with"|"has"|"contains"|"fields"))?;
 let fields=w[start+1..].iter().filter(|t|!matches!(t.low.as_str(),"a"|"an"|"the"|"and"|"field"|"fields"|"as"|"of"|"type")).collect::<Vec<_>>();if fields.len()<2||fields.len()%2!=0||fields.len()>16{return None;}
 let mut map=BTreeMap::new();for pair in fields.chunks_exact(2){let(key,t)=if let Some(t)=ty(&pair[0].low){(&pair[1].low,t)}else{(&pair[0].low,ty(&pair[1].low)?)};if !ident(key)||map.insert(key.clone(),t.into()).is_some(){return None;}}
 Some((name,Relation{fields:map,input:mode,public:!mode&&w[..marker].iter().any(|t|matches!(t.low.as_str(),"output"|"result"))}))
}
fn schema(q:&Value,objective:&str,cs:&[Clause])->Result<(Schema,BTreeSet<usize>),String>{
 let mut relations=BTreeMap::new();let mut used=BTreeSet::new();
 if let Some(doc)=q.get("reviewedDataContractDocument").filter(|d|!d.is_null()){let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective){return Err("E_PROVENANCE: separately reviewed original relational source data interface required".into());}
 let data:Value=serde_json::from_str(&text).map_err(|_|"E_SOURCE: original relational typed data contract")?;if data["schema"]=="asterion.control.reviewed-data-source-contract/1"{for row in data["sources"].as_array().into_iter().flatten(){let name=nonempty(row,"name")?;if !ident(&name){return Err("E_SCOPE: original relation name".into());}let fields=row["fields"].as_object().filter(|f|(1..=8).contains(&f.len())).ok_or("E_SCOPE: original relational field extent")?.iter().map(|(k,v)|Ok((k.clone(),v.as_str().and_then(ty).ok_or("E_TYPE: original finite relational field type")?.to_owned()))).collect::<Result<BTreeMap<_,_>,String>>()?;if fields.keys().any(|k|!ident(k)){return Err("E_SCOPE: original relational field name".into());}if relations.insert(name,Relation{fields,input:true,public:false}).is_some(){return Err("E_SCOPE: duplicate original reviewed relation identity".into());}}}}
 for (i,c)in cs.iter().enumerate(){if let Some((n,r))=declaration(c){if let Some(old)=relations.get(&n){if old.fields!=r.fields||old.input!=r.input||old.public!=r.public{return Err("E_SCOPE: conflicting original relation declaration".into());}}else{relations.insert(n,r);}used.insert(i);}}
 if relations.len()>16{return Err("E_RESOURCE: original relation schema extent".into());}Ok((relations,used))
}
#[derive(Clone,Debug)]enum Term{Var(String),Const(Value)}
#[derive(Clone,Debug)]struct Atom{relation:String,terms:BTreeMap<String,Term>,negative:bool}
#[derive(Clone,Debug)]struct Comparison{left:Term,right:Term,op:String}
#[derive(Clone,Debug)]struct Rule{head:Atom,body:Vec<Atom>,comparisons:Vec<Comparison>,clause:Clause}
fn term(t:&Token)->Option<Term>{
 if t.quoted{if t.raw.starts_with('"'){return serde_json::from_str::<String>(&t.raw).ok().map(|s|Term::Const(json!(s)));}return t.raw.strip_prefix('\'').and_then(|v|v.strip_suffix('\'')).map(|s|Term::Const(json!(s)));}
 if let Ok(n)=t.raw.parse::<i64>(){return Some(Term::Const(json!(n)));}if matches!(t.low.as_str(),"true"|"false"){return Some(Term::Const(json!(t.low=="true")));}
 let raw=t.raw.strip_prefix('$').unwrap_or(&t.raw);if ident(raw)&&(t.raw.starts_with('$')||raw.chars().next().is_some_and(char::is_uppercase)){return Some(Term::Var(raw.into()));}None
}
fn atoms(tokens:&[Token],schema:&Schema,head:bool)->Option<(Vec<Atom>,Vec<Comparison>)>{
 let markers=tokens.iter().enumerate().filter(|(_,t)|!t.quoted&&schema.contains_key(&t.low)).map(|(i,_)|i).collect::<Vec<_>>();if markers.is_empty(){return None;}
 let mut output=vec![];let mut comparisons=vec![];
 for (n,i)in markers.iter().enumerate(){let name=tokens[*i].low.clone();let row=&schema[&name];if head&&row.input{return None;}let negative=if *i>0{matches!(tokens[*i-1].low.as_str(),"not"|"no"|"without")}else{false};if head&&negative{return None;}
 let mut z=markers.get(n+1).copied().unwrap_or(tokens.len());if z<tokens.len()&&z>*i+1&&matches!(tokens[z-1].low.as_str(),"no"|"not"|"without"){z-=1;}
 let mut k=*i+1;let mut terms=BTreeMap::new();
 while k<z{if matches!(tokens[k].low.as_str(),"with"|"has"|"where"|"having"|"field"|"fields"|"and"|"the"|"a"|"an"|"exists"|"holds"|"is"|"a"|"same"){k+=1;continue;}
 if !row.fields.contains_key(&tokens[k].low){
 // Comparisons after the final atom use actual already bound variables;
 // no implicit comparison or untyped relation field can be introduced.
 if !head&&n+1==markers.len(){let a=term(&tokens[k])?;let mut j=k+1;if tokens.get(j).is_some_and(|t|t.low=="is"){j+=1;}
 let options:[(&[&str],&str);12]=[(&["at","least"],"ge"),(&["at","most"],"le"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["not","equal","to"],"ne"),(&["equal","to"],"eq"),(&["=="],"eq"),(&["!="],"ne"),(&[">="],"ge"),(&["<="],"le"),(&[">"],"gt"),(&["<"],"lt")];
 let (op,len)=options.iter().find_map(|(p,op)|p.iter().enumerate().all(|(offset,t)|tokens.get(j+offset).is_some_and(|x|x.low==*t)).then_some(((*op).to_owned(),p.len())))?;
 let b=term(tokens.get(j+len)?)?;comparisons.push(Comparison{left:a,right:b,op});k=j+len+1;continue;}return None;}
 let key=tokens[k].low.clone();k+=1;while k<z&&matches!(tokens[k].low.as_str(),"is"|"equals"|"as"|"same"|"value"|"="){k+=1;}
 let value=term(tokens.get(k)?)?;if k>=z||terms.insert(key,value).is_some(){return None;}k+=1;}
 if terms.is_empty()||head&&terms.len()!=row.fields.len()||negative&&terms.len()!=row.fields.len(){return None;}output.push(Atom{relation:name,terms,negative});
 }
 Some((output,comparisons))
}
fn type_term(t:&Term,want:&str,env:&mut BTreeMap<String,String>,may_bind:bool)->bool{match t{Term::Const(v)=>match want{"integer"=>v.as_i64().is_some(),"string"=>v.is_string(),"boolean"=>v.is_boolean(),_=>false},Term::Var(n)=>if let Some(old)=env.get(n){old==want}else if may_bind{env.insert(n.clone(),want.into());true}else{false}}}
fn term_type(t:&Term,env:&BTreeMap<String,String>)->Option<String>{match t{Term::Var(n)=>env.get(n).cloned(),Term::Const(v)=>Some((if v.is_string(){"string"}else if v.is_boolean(){"boolean"}else if v.as_i64().is_some(){"integer"}else{return None}).into())}}
fn parse_rule(c:&Clause,schema:&Schema)->Option<Rule>{
 let w=&c.tokens;let conditional=w.iter().position(|t|matches!(t.low.as_str(),"if"|"when"|"whenever"|"given"));let then=w.iter().position(|t|matches!(t.low.as_str(),"then"|"derive"|"infer"|"conclude"|"implies"|"produces"|"establishes"));
 let (body,head)=if let Some(at)=conditional.filter(|x|*x==0){let end=then?;if end<=at+1{return None;}(&w[at+1..end],&w[end+1..])}
 else if let Some(at)=conditional{if at==0{return None;}(&w[at+1..],&w[..at])}else{let at=then?;(&w[..at],&w[at+1..])};
 let (body,comparisons)=atoms(body,schema,false)?;let (head,head_comparisons)=atoms(head,schema,true)?;if head.len()!=1||!head_comparisons.is_empty()||body.iter().all(|a|a.negative)||body.len()>8{return None;}
 let mut env=BTreeMap::new();
 for a in body.iter().filter(|a|!a.negative){for(k,t)in &a.terms{if !type_term(t,&schema[&a.relation].fields[k],&mut env,true){return None;}}}
 for a in body.iter().filter(|a|a.negative).chain(head.iter()){for(k,t)in &a.terms{if !type_term(t,&schema[&a.relation].fields[k],&mut env,false){return None;}}}
 for cmp in &comparisons{let a=term_type(&cmp.left,&env)?;let z=term_type(&cmp.right,&env)?;if a!=z||!matches!(cmp.op.as_str(),"eq"|"ne")&&a!="integer"{return None;}}
 Some(Rule{head:head.into_iter().next().unwrap(),body,comparisons,clause:c.clone()})
}
fn strata(schema:&Schema,rules:&[Rule])->Result<BTreeMap<String,usize>,String>{
 let mut levels=schema.iter().filter(|(_,r)|!r.input).map(|(n,_)|(n.clone(),0usize)).collect::<BTreeMap<_,_>>();
 for _ in 0..=levels.len(){let mut changed=false;for r in rules{let mut lowest=0;for a in &r.body{if let Some(n)=levels.get(&a.relation){lowest=lowest.max(n+usize::from(a.negative));}}
 if levels[&r.head.relation]<lowest{levels.insert(r.head.relation.clone(),lowest);changed=true;}}
 if !changed{return Ok(levels);}}
 Err("E_SCOPE: original relation recursion through negation has no valid stratification".into())
}
fn term_row(t:&Term)->Value{match t{Term::Var(n)=>json!({"actualOriginalVariable":n}),Term::Const(v)=>json!({"actualOriginalLiteral":v})}}
fn atom_row(a:&Atom)->Value{json!({"relation":a.relation,"originalNamedFieldBindings":a.terms.iter().map(|(k,t)|(k,term_row(t))).collect::<BTreeMap<_,_>>(),"negativeCondition":a.negative})}
fn rule_row(r:&Rule)->Value{json!({"exactOriginalRuleSpan":r.clause.span,"exactOriginalRule":r.clause.text,"derivedHead":atom_row(&r.head),"derivedConditions":r.body.iter().map(atom_row).collect::<Vec<_>>(),"derivedComparisons":r.comparisons.iter().map(|c|json!({"left":term_row(&c.left),"right":term_row(&c.right),"operator":c.op})).collect::<Vec<_>>()})}
fn literal(v:&Value)->String{if let Some(b)=v.as_bool(){if b{"True".into()}else{"False".into()}}else if let Some(n)=v.as_i64(){n.to_string()}else{py(v.as_str().unwrap_or(""))}}
fn target_expr(t:&Term,env:&BTreeMap<String,String>)->Result<String,String>{Ok(match t{Term::Const(v)=>literal(v),Term::Var(n)=>env.get(n).ok_or("E_INTEGRITY: original rule variable binding not established")?.clone()})}
fn tuple(items:Vec<String>)->String{if items.len()==1{format!("({},)",items[0])}else{format!("({})",items.join(", "))}}
fn compare_op(op:&str)->&'static str{match op{"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=",_=>"=="}}
fn emit_rule(r:&Rule,i:usize,schema:&Schema,levels:&BTreeMap<String,usize>)->Result<(String,Vec<usize>),String>{
 let mut out=format!("def rule_{i}(facts,delta,pivot,work):\n");let mut env=BTreeMap::<String,String>::new();let mut parents=vec![];let mut pivots=vec![];let positive=r.body.iter().filter(|a|!a.negative).collect::<Vec<_>>();let level=levels[&r.head.relation];let mut d=1;
 for (n,a)in positive.iter().enumerate(){let row=format!("row_{n}");let rel=py(&a.relation);let indent="    ".repeat(d);
 if levels.get(&a.relation)==Some(&level){pivots.push(n);out.push_str(&format!("{indent}for {row} in (delta[{rel}] if pivot=={n} else facts[{rel}]):\n"));}
 else{out.push_str(&format!("{indent}for {row} in facts[{rel}]:\n"));}
 d+=1;let indent="    ".repeat(d);out.push_str(&format!("{indent}work.tick()\n"));
 for (j,key)in schema[&a.relation].fields.keys().enumerate(){let Some(term)=a.terms.get(key)else{continue;};let expr=format!("{row}[{j}]");match term{Term::Const(v)=>out.push_str(&format!("{indent}if {expr} != {}: continue\n",literal(v))),Term::Var(n)=>if let Some(v)=env.get(n){out.push_str(&format!("{indent}if {expr} != {v}: continue\n"));}else{let v=format!("v_{}",env.len());out.push_str(&format!("{indent}{v} = {expr}\n"));env.insert(n.clone(),v);}}}
 parents.push(format!("({rel}, {row})"));}
 let indent="    ".repeat(d);
 for a in r.body.iter().filter(|a|a.negative){let args=schema[&a.relation].fields.keys().map(|k|target_expr(&a.terms[k],&env)).collect::<Result<Vec<_>,_>>()?;out.push_str(&format!("{indent}if {} in facts[{}]: continue\n",tuple(args),py(&a.relation)));}
 for cmp in &r.comparisons{let a=target_expr(&cmp.left,&env)?;let z=target_expr(&cmp.right,&env)?;out.push_str(&format!("{indent}if not ({a} {} {z}): continue\n",compare_op(&cmp.op)));}
 let head=schema[&r.head.relation].fields.keys().map(|k|target_expr(&r.head.terms[k],&env)).collect::<Result<Vec<_>,_>>()?;
 out.push_str(&format!("{indent}yield {}, [{}]\n",tuple(head),parents.join(", ")));Ok((out,pivots))
}
fn exposed(schema:&Schema)->Vec<String>{let explicit=schema.values().any(|r|r.public);schema.iter().filter(|(_,r)|!r.input&&(!explicit||r.public)).map(|(n,_)|n.clone()).collect()}
fn input_shape(schema:&Schema)->Value{json!({"kind":"record","fields":schema.iter().filter(|(_,r)|r.input).map(|(name,r)|(name.clone(),json!({"kind":"array","items":{"kind":"record","fields":r.fields.iter().map(|(n,t)|(n.clone(),json!({"kind":t}))).collect::<BTreeMap<_,_>>(),"additional":false}}))).collect::<BTreeMap<_,_>>(),"additional":false})}
fn render(q:&Value,objective:&str,schema:&Schema,rules:&[Rule],levels:&BTreeMap<String,usize>,durable:bool,explain:bool,plan:&str,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut files=vec![];let mut imports=String::new();let mut layer_rules=BTreeMap::<usize,Vec<String>>::new();let mut layer_relations=BTreeMap::<usize,Vec<String>>::new();
 for(name,level)in levels{layer_relations.entry(*level).or_default().push(name.clone());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for(i,r)in rules.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original relational source generation".into());}let(source,pivots)=emit_rule(r,i,schema,levels)?;
 super::python_syntax::module(&source,memory/8)?;add_file(&mut files,&format!("application/rule_{i}.py"),source);
 imports.push_str(&format!("from .rule_{i} import rule_{i}\n"));layer_rules.entry(levels[&r.head.relation]).or_default().push(format!("(\"rule_{i}\",{},rule_{i},{})",py(&r.head.relation),json!(pivots)));}
 let n=levels.values().copied().max().unwrap_or(0)+1;
 let schema_value=json!(schema.iter().map(|(n,r)|(n.clone(),r.fields.clone())).collect::<BTreeMap<_,_>>());let inputs=schema.iter().filter(|(_,r)|r.input).map(|(n,_)|n.clone()).collect::<Vec<_>>();
 let strata=json!((0..n).map(|i|layer_relations.get(&i).cloned().unwrap_or_default()).collect::<Vec<_>>());
 let rule_rows=(0..n).map(|i|format!("    [{}],",layer_rules.get(&i).cloned().unwrap_or_default().join(", "))).collect::<Vec<_>>().join("\n");
 let rules_source=format!("import json\n{imports}\nSCHEMA=json.loads({})\nINPUT_RELATIONS=json.loads({})\nOUTPUT_RELATIONS=json.loads({})\nSTRATA=json.loads({})\nRULES=[\n{rule_rows}\n]\n",py(&schema_value.to_string()),py(&json!(inputs).to_string()),py(&json!(exposed(schema)).to_string()),py(&strata.to_string()));
 super::python_syntax::module(&rules_source,memory/8)?;add_file(&mut files,"application/rules.py",rules_source);
 let runtime=include_str!("original_relational_rule_runtime.py").to_owned();super::python_syntax::module(&runtime,memory/8)?;add_file(&mut files,"application/runtime.py",runtime);
 let input=input_shape(schema).to_string();
 let app=format!("import json\nfrom .types import validate\nfrom .runtime import checkpoint,output\nPLAN={}\nINPUT=json.loads({})\nEXPLAIN={}\n\ndef execute_stage(stage,payload,history):\n    validate(INPUT,payload)\n    if len(history)!=stage or stage>97: raise ValueError('invalid persisted original derivation progress')\n    state=checkpoint(payload,history[-1] if history else None)\n    return state,state['state']!='running'\n\ndef final_output(payload,history):\n    if not history or history[-1]['state']=='running': raise ValueError('original fixed point incomplete')\n    return output(history[-1],EXPLAIN)\n\ndef run(payload):\n    history=[]\n    while True:\n        state,done=execute_stage(len(history),payload,history)\n        history.append(state)\n        if done: return final_output(payload,history)\n",py(plan),py(&input),if explain{"True"}else{"False"});
 super::python_syntax::module(&app,memory/8)?;add_file(&mut files,"application/application.py",app);
 add_file(&mut files,"application/types.py",include_str!("plain_source_task_types.py").into());
 if durable{add_file(&mut files,"application/journal.py",include_str!("plain_source_task_store.py").into());}
 let cli=if durable{include_str!("original_constraint_project_cli.py").replace("Original finite assignment application","Original recursive relationship application")}else{"import argparse,json\nfrom .application import run,INPUT,PLAN\np=argparse.ArgumentParser(description=\"Original recursive relationship application\")\np.add_argument(\"input\",nargs=\"?\")\np.add_argument(\"--contract\",action=\"store_true\")\na=p.parse_args()\ntry:\n    result={\"plan\":PLAN,\"input\":INPUT} if a.contract else run(json.loads(a.input))\nexcept (ValueError,TypeError) as exc: p.exit(2,str(exc)+\"\\n\")\nprint(json.dumps(result,allow_nan=False))\n".into()};super::python_syntax::module(&cli,memory/8)?;add_file(&mut files,"application/__main__.py",cli);
 add_file(&mut files,"application/__init__.py",String::new());add_file(&mut files,"pyproject.toml","[project]\nname=\"native-original-relational-project\"\nversion=\"0.1.0\"\nrequires-python=\">=3.10\"\ndependencies=[]\n".into());
 add_file(&mut files,"README.md",format!("# Original relational application\n\n{objective}\n\nUse python -m application run '{{...}}' or contract to inspect typed inputs. Each original rule is compiled into an ordinary Python source module with direct typed joins, comparisons and recursive delta selection. Results are relation sets; incomplete resource-bounded evaluation is marked explicitly. {}\n",if durable{"Local authorized workers can resume from durable complete-round fixed-point checkpoints."}else{""}));
 Ok(files)
}
type Facts=BTreeMap<String,BTreeSet<String>>;
fn rows(facts:&Facts,name:&str)->Result<Vec<Vec<Value>>,String>{facts[name].iter().map(|v|serde_json::from_str(v).map_err(|_|"E_INTEGRITY: native original relation stored fact".into())).collect()}
fn term_value(t:&Term,env:&BTreeMap<String,Value>)->Option<Value>{match t{Term::Const(v)=>Some(v.clone()),Term::Var(n)=>env.get(n).cloned()}}
fn unify(a:&Atom,row:&[Value],schema:&Schema,env:&BTreeMap<String,Value>)->Option<BTreeMap<String,Value>>{
 let mut next=env.clone();for(i,k)in schema[&a.relation].fields.keys().enumerate(){let Some(t)=a.terms.get(k)else{continue;};let value=row.get(i)?;
 match t{Term::Const(v)=>{if v!=value{return None;}},Term::Var(n)=>if let Some(old)=next.get(n){if old!=value{return None;}}else{next.insert(n.clone(),value.clone());}}}
 Some(next)
}
fn compare(a:&Value,b:&Value,op:&str)->bool{match op{"eq"=>a==b,"ne"=>a!=b,"lt"=>a.as_i64()<b.as_i64(),"le"=>a.as_i64()<=b.as_i64(),"gt"=>a.as_i64()>b.as_i64(),"ge"=>a.as_i64()>=b.as_i64(),_=>false}}
fn fire(r:&Rule,schema:&Schema,facts:&Facts,work:&mut usize,b:&mut Budget,c:&AtomicBool)->Result<Option<BTreeSet<String>>,String>{
 let mut envs=vec![BTreeMap::new()];for atom in r.body.iter().filter(|a|!a.negative){let mut next=vec![];let source=rows(facts,&atom.relation)?;
 for env in &envs{for row in &source{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native independent relation evaluation".into());}if *work>=131072{return Ok(None);}*work+=1;b.spend(1,1)?;if let Some(next_env)=unify(atom,row,schema,env){next.push(next_env);if next.len()>8192{return Ok(None);}}}}
 envs=next;}
 let mut output=BTreeSet::new();for env in envs{
 if !r.comparisons.iter().all(|cmp|term_value(&cmp.left,&env).zip(term_value(&cmp.right,&env)).is_some_and(|(a,z)|compare(&a,&z,&cmp.op))){continue;}
 let mut excluded=false;for atom in r.body.iter().filter(|a|a.negative){let row=schema[&atom.relation].fields.keys().map(|k|term_value(&atom.terms[k],&env).ok_or("E_INTEGRITY: original negative source binding")).collect::<Result<Vec<_>,_>>()?;if facts[&atom.relation].contains(&json!(row).to_string()){excluded=true;break;}}
 if excluded{continue;}let row=schema[&r.head.relation].fields.keys().map(|k|term_value(&r.head.terms[k],&env).ok_or("E_INTEGRITY: original source head binding")).collect::<Result<Vec<_>,_>>()?;output.insert(json!(row).to_string());}
 Ok(Some(output))
}
fn native_reference(schema:&Schema,rules:&[Rule],levels:&BTreeMap<String,usize>,input:&Value,expected:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if !super::source_projection::matches_value_shape(&input_shape(schema),input)?{return Ok(json!({"state":"native-original-input-schema-rejected","matched":false}));}
 let mut facts=Facts::new();for(name,r)in schema{let mut set=BTreeSet::new();if r.input{for row in input[name].as_array().into_iter().flatten(){let values=r.fields.keys().map(|k|row[k].clone()).collect::<Vec<_>>();set.insert(json!(values).to_string());}}facts.insert(name.clone(),set);}
 if facts.values().map(BTreeSet::len).sum::<usize>()>4096{return Ok(json!({"state":"native-original-input-fact-extent-unresolved"}));}
 let mut work=0;let mut rounds=0;let last=levels.values().copied().max().unwrap_or(0);
 for level in 0..=last{loop{if rounds>=96{return Ok(json!({"state":"native-original-naive-fixed-point-round-bound","actualRounds":rounds}));}rounds+=1;
 let mut next=Facts::new();for rule in rules.iter().filter(|r|levels[&r.head.relation]==level){let Some(new)=fire(rule,schema,&facts,&mut work,b,c)?else{return Ok(json!({"state":"native-original-exhaustive-join-work-bound","actualJoinWork":work}));};next.entry(rule.head.relation.clone()).or_default().extend(new);}
 let mut changed=false;for(name,rows)in next{let set=facts.get_mut(&name).unwrap();let before=set.len();set.extend(rows);changed|=set.len()!=before;}
 if facts.values().map(BTreeSet::len).sum::<usize>()>4096{return Ok(json!({"state":"native-original-derived-fact-bound"}));}if !changed{break;}}}
 let names=exposed(schema);let comparison=expected.get("relations").unwrap_or(expected);let mut actual=BTreeMap::new();let mut matched=expected.get("state").is_none_or(|v|v=="complete")&&comparison.as_object().is_some_and(|v|v.keys().cloned().collect::<BTreeSet<_>>()==names.iter().cloned().collect());
 for name in &names{let vals=rows(&facts,name)?.into_iter().map(|row|json!(schema[name].fields.keys().cloned().zip(row).collect::<BTreeMap<_,_>>())).collect::<Vec<_>>();let got=vals.iter().map(Value::to_string).collect::<BTreeSet<_>>();let want=comparison[name].as_array().map(|v|v.iter().map(Value::to_string).collect::<BTreeSet<_>>());matched&=want.as_ref()==Some(&got)&&comparison[name].as_array().is_some_and(|v|v.len()==got.len());actual.insert(name.clone(),vals);}
 Ok(json!({"state":"native-original-independent-naive-fixed-point-observed","actualRelations":actual,"actualCompleteFiniteFixedPointEstablished":true,"actualRounds":rounds,"actualJoinWork":work,"matched":matched,"actualGeneratedSemiNaiveRuntimeExecuted":false}))
}
pub(super) fn requested(q:&Value,objective:&str)->bool{
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty())||q["targetLanguage"].as_str().is_some_and(|x|x!="python"){return false;}
 let terms=words(objective);if terms.iter().any(|x|matches!(x.as_str(),"android"|"ios"|"network"|"https"|"remote"|"upload")){return false;}
 terms.contains("relation")&&terms.iter().any(|x|matches!(x.as_str(),"derive"|"infer"|"conclude"|"then"|"whenever"|"implies"))&&terms.iter().any(|x|matches!(x.as_str(),"application"|"app"|"program"|"tool"|"software"|"system"))
}
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !requested(q,objective){return Ok(None);}
 let cs=clauses(objective);let(schema,used)=schema(q,objective,&cs)?;
 if schema.len()<2||!schema.values().any(|r|r.input)||schema.values().all(|r|r.input){return Ok(None);}
 let mut rules=vec![];let mut unresolved=vec![];
 for(i,clause)in cs.iter().enumerate(){if used.contains(&i){continue;}if let Some(r)=parse_rule(clause,&schema){rules.push(r);}else if clause.tokens.iter().any(|t|matches!(t.low.as_str(),"if"|"when"|"whenever"|"then"|"derive"|"infer"|"conclude"|"implies"|"must"|"never"|"unless")){unresolved.push(json!({"originalSpan":clause.span,"exactOriginalClause":clause.text,"reason":"original rule semantics not uniquely resolved"}));}}
 if rules.is_empty()||rules.len()>48{return Ok(None);}
 let levels=match strata(&schema,&rules){Ok(v)=>v,Err(e)=>return Ok(Some(json!({"schema":"asterion.control.original-relational-rule-project/1","originalObjective":objective,"originalObligationContract":obligations,"state":"native-original-relational-recursion-unresolved","unresolvedOriginalArchitecture":e,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})))};
 let missing=schema.iter().filter(|(name,r)|!r.input&&!rules.iter().any(|rule|rule.head.relation==**name)).map(|(n,_)|n.clone()).collect::<Vec<_>>();
 let words=words(objective);let durable=words.iter().any(|x|matches!(x.as_str(),"persistent"|"durable"|"restart"|"resume"))&&words.iter().any(|x|matches!(x.as_str(),"background"|"queue"|"worker"));let explain=words.iter().any(|x|matches!(x.as_str(),"explain"|"provenance"|"trace"|"justification"));
 let architecture=json!({"actualOriginalTypedRelations":schema.iter().map(|(n,r)|(n,json!({"fields":r.fields,"originalInput":r.input,"explicitOriginalPublicOutput":r.public}))).collect::<BTreeMap<_,_>>(),"actualOriginalDerivedRules":rules.iter().map(rule_row).collect::<Vec<_>>(),"actualRecursionStrata":levels,"actualPublicOutputRelations":exposed(&schema),"actualOriginalRelationsWithoutDerivation":missing,"unresolvedOriginalClauses":unresolved,"algorithmDerived":"finite stratified semi-naive fixed point with named typed unification, direct source rule functions, delta pivots, explicit negative premises and finite resource bounds","actualLocalDurableBackgroundSelected":durable,"actualOriginalExplanationSelected":explain});
 let plan=digest("control.original-relational-rule-architecture",&json!({"objective":objective,"actualArchitecture":architecture}))?;
 let files=render(q,objective,&schema,&rules,&levels,durable,explain,&plan,c)?;let frozen=digest("control.original-relational-rule-project",&json!({"actualArchitecture":plan,"files":files}))?;
 let mut observations=vec![];
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||!q["reviewedDataContractDocument"].is_null()&&doc["sourceRoot"]==q["reviewedDataContractDocument"]["sourceRoot"]||sha==hash(objective){return Err("E_PROVENANCE: separately authored original independent relation outcomes required".into());}
 if let Ok(data)=serde_json::from_str::<Value>(&text){if data["schema"]=="asterion.control.independent-relational-rule-project/1"&&data["originalObjective"]==objective{
 let cases=data["cases"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: original independently authored relation cases")?;let mut seen=BTreeSet::new();for case in cases{if !seen.insert(case["input"].to_string())||case.get("expected").is_none(){return Err("E_EVIDENCE: original expected relation output or independent input uniqueness missing".into());}
 observations.push(json!({"originalCase":case,"nativeIndependentReference":native_reference(&schema,&rules,&levels,&case["input"],&case["expected"],b,c)?}));}
 }}}
 Ok(Some(json!({"schema":"asterion.control.original-relational-rule-project/1","state":"native-original-relational-rule-project-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"actualDerivedOriginalRelationalArchitecture":architecture,"targetLanguage":"python","generatedFiles":files,"frozenCandidateDigest":frozen,"nativeIndependentOriginalRelationObservations":observations,"actualGeneratedRuntimeExecuted":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()})))
}
