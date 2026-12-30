//! Lexical relational computation over original typed source roles. Explicit
//! source binders introduce independent identities: arbitrary nested and
//! correlated collection relationships can refer to an outer or inner value
//! without rewriting either as an unrelated anonymous row.
use super::*;
#[path="repository_scoped_recurrence.rs"]mod recurrence;
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone)]struct Bound{id:String,alias:String,shape:Value}
fn clean(w:&[Token])->&[Token]{trim(w)}
fn projection_with_scope(projection:&Value,env:&[Bound])->Option<Value>{
 let mut p=projection.clone();let fields=p["shape"]["fields"].as_object_mut()?;for b in env{if fields.insert(b.alias.clone(),b.shape.clone()).is_some(){return None;}}Some(p)
}
fn rebind(v:&mut Value,env:&[Bound]){
 if v["op"]=="literal"{return;}
 if v["op"]=="input-field"{if let Some(b)=v["path"][0].as_str().and_then(|n|env.iter().rev().find(|r|r.alias==n)){
  if let Some(path)=v["path"].as_array_mut(){path.remove(0);}v["op"]=json!("bound-field");v["bindingId"]=json!(b.id);return;
 }}
 match v{Value::Object(o)=>for(k,x)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"|"target"){rebind(x,env);}},Value::Array(a)=>for x in a{rebind(x,env)},_=>{}}
}
fn explicit_binders(w:&[Token])->usize{
 // Count only an explicit lexical binder, not a generic occurrence of
 // "in". These identities distinguish ordinary nested scope from a
 // single legacy unqualified row projection.
 let mut count=0;for i in 1..w.len(){if w[i].word!="in"||word_alias(&w[i-1..i]).is_none(){continue;}let prefix=&w[..i-1];let direct=prefix.last().is_some_and(|t|matches!(t.word.as_str(),"any"|"all"|"every"|"each"|"count"|"map"|"select"));let of=prefix.len()>=2&&prefix[prefix.len()-1].word=="of"&&matches!(prefix[prefix.len()-2].word.as_str(),"count"|"number"|"items"|"values");if direct||of{count+=1;}}
 count
}
fn has_binder(w:&[Token])->bool{explicit_binders(w)>0}
pub(super) fn recurrence_source_phrase(w:&[Token])->bool{w.iter().enumerate().any(|(i,_)|recurrence::is_recurrence(&w[i..]))}
pub(super) fn requires_scoped(w:&[Token])->bool{explicit_binders(w)>1||recurrence::is_recurrence(w)}
fn has_scoped(v:&Value)->bool{if matches!(v["op"].as_str(),Some("scoped-collection-result"|"scoped-recurrence-result")){return true;}if v["op"]=="literal"{return false;}match v{Value::Object(o)=>o.values().any(has_scoped),Value::Array(a)=>a.iter().any(has_scoped),_=>false}}
fn word_alias(w:&[Token])->Option<&str>{let w=clean(w);if w.len()!=1{return None;}let n=&w[0].word;if n.chars().next().is_some_and(|c|c=='_'||c.is_alphabetic())&&n.chars().all(|c|c=='_'||c.is_alphanumeric())&&!matches!(n.as_str(),"input"|"parameter"|"argument"|"the"|"each"|"every"|"all"|"any"|"in"|"where"){Some(n)}else{None}}
fn stable_id(alias:&str,t:&Token)->String{let pin=asterion_store::persistence::hash(format!("{}:{}:{alias}",t.start,t.end).as_bytes());format!("scope_{}",&pin[..20])}
fn exact_field(w:&[Token],projection:&Value,env:&[Bound])->Option<Value>{
 let w=clean(w);if w.is_empty(){return None;}
 // An explicit lexical reference to a bound scalar or whole row is valid
 // even when a structurally similar public field exists.
 if let Some(b)=env.iter().rev().find(|r|w.len()==1&&w[0].word==r.alias){
  return Some(json!({"op":"bound-field","bindingId":b.id,"path":[],"shape":b.shape,"sourceSpan":span(w)}));
 }
 let p=projection_with_scope(projection,env)?;let mut expr=field(w,&p,None)?;rebind(&mut expr,env);Some(expr)
}
fn top_indices(w:&[Token],matches:impl Fn(usize)->bool)->Option<Vec<usize>>{let levels=group_levels(w)?;Some((0..w.len()).filter(|i|levels[*i]==0&&matches(*i)).collect())}
fn aggregate_shape(kind:&str,projected:Option<&Value>)->Option<Value>{Some(match kind{
 "count"=>json!({"kind":"integer"}),"any"|"all"=>json!({"kind":"boolean"}),
 "select"=>{let value=projected?;json!({"kind":"array","items":value["shape"]})},
 "mean"=>{let value=projected?;if !numeric(&value["shape"]){return None;}json!({"kind":"number"})},
 "sum"|"min"|"max"=>{let value=projected?;let s=&value["shape"];if !numeric(s){return None;}if integer(s){json!({"kind":"integer"})}else{json!({"kind":"number"})}},_=>return None})}
fn prefix_kind(w:&[Token])->Option<(usize,&'static str)>{
 let entries:&[(&[&str],&str)]=&[(&["sum","of"],"sum"),(&["total","of"],"sum"),(&["average","of"],"mean"),(&["mean","of"],"mean"),(&["minimum","of"],"min"),(&["maximum","of"],"max"),(&["number","of"],"count"),(&["count","of"],"count"),(&["list","of"],"select"),(&["array","of"],"select"),(&["sequence","of"],"select"),(&["values","of"],"select"),(&["count"],"count"),(&["sum"],"sum"),(&["summing"],"sum"),(&["average"],"mean"),(&["any"],"any"),(&["all"],"all"),(&["every"],"all"),(&["select"],"select"),(&["map"],"select")];
 entries.iter().find(|(p,_)|phrase(w,p)).map(|(p,k)|(p.len(),*k))
}
fn binder_at(w:&[Token],i:usize)->bool{phrase(&w[i..],&["for","each"])||phrase(&w[i..],&["for","every"])}
fn clean_end(w:&[Token])->&[Token]{let mut end=w.len();while end>0&&w[end-1].word==","{end-=1;}&w[..end]}
fn parse_binders(w:&[Token],projection:&Value,env:&[Bound],depth:usize,kind:&str)->Option<(Vec<Value>,Vec<Bound>,Option<Value>)>{
 let marks=top_indices(w,|i|binder_at(w,i))?;if marks.first()!=Some(&0){return None;}
 let mut lexical=env.to_vec();let mut bindings=vec![];let mut terminal=None;
 for(i,&a)in marks.iter().enumerate(){let z=marks.get(i+1).copied().unwrap_or(w.len());let seg=clean_end(&w[a+2..z]);
  let split=top_indices(seg,|k|seg[k].word=="in")?.into_iter().next()?;
  let alias=word_alias(&seg[..split])?;if lexical.iter().any(|r|r.alias==alias)||projection["shape"]["fields"].get(alias).is_some(){return None;}
  let mut candidates=vec![];
  let mut ends=top_indices(seg,|k|k>split&&matches!(seg[k].word.as_str(),"where"|"satisfying"|"satisfies"|"satisfy"))?;ends.push(seg.len());
  for cut in ends{
   if cut<=split+1{continue;}let Some(collection)=parse(&seg[split+1..cut],projection,&lexical,None,depth+1,false)else{continue;};
   if collection["shape"]["kind"]!="array"{continue;}let bound=Bound{id:stable_id(alias,&seg[0]),alias:alias.into(),shape:collection["shape"]["items"].clone()};
   let mut scoped=lexical.clone();scoped.push(bound.clone());
   let (filter,condition)=if cut==seg.len(){(Value::Null,None)}else{
    let Some(value)=parse(&seg[cut+1..],projection,&scoped,None,depth+1,true)else{continue;};
    if matches!(kind,"any"|"all")&&i+1==marks.len(){(Value::Null,Some(value))}else{(value,None)}
   };
   candidates.push((json!({"bindingId":bound.id,"originalAlias":alias,"actualOriginalBinderSpan":span(seg),"collection":collection,"predicate":filter,"actualScopedItemShape":bound.shape}),bound,condition));
  }
  candidates.sort_by_key(|r|r.0.to_string());candidates.dedup_by(|a,b|a.0==b.0&&a.2==b.2);
  if candidates.len()!=1{return None;}let (binding,b,condition)=candidates.pop()?;lexical.push(b);bindings.push(binding);if let Some(condition)=condition{if terminal.replace(condition).is_some(){return None;}}
 }
 Some((bindings,lexical,terminal))
}
fn scoped_collection(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize)->Option<Value>{
 let (start,kind)=prefix_kind(w)?;let rest=clean(&w[start..]);let rest=if w[0].word=="map"&&rest.first().is_some_and(|t|matches!(t.word.as_str(),"each"|"every")){&rest[1..]}else{rest};if rest.is_empty(){return None;}
 // Several explicit nested source binders express a Cartesian or
 // correlated iteration; collection expressions may use earlier aliases.
 // A shorter alias-in-collection form is normalized only into this same
 // lexical representation, not a separately programmed domain operation.
 let mut forms=vec![];
 let marks=top_indices(rest,|i|binder_at(rest,i))?;
 if let Some(&first)=marks.first(){forms.push((rest[..first].to_vec(),rest[first..].to_vec()));}
 else if matches!(kind,"count"|"any"|"all"|"select")||matches!(w[0].word.as_str(),"map"){
  let mut binders=vec![Token{word:"for".into(),start:rest[0].start,end:rest[0].start,quoted:None,structured_literal:None},Token{word:"each".into(),start:rest[0].start,end:rest[0].start,quoted:None,structured_literal:None}];
  let at=top_indices(rest,|i|rest[i].word=="to")?;
  if kind=="select"&&at.len()==1{let i=at[0];binders.extend_from_slice(&rest[..i]);forms.push((rest[i+1..].to_vec(),binders));}
  else{binders.extend_from_slice(rest);forms.push((vec![],binders));}
 }
 let mut candidates=vec![];for(value_words,binders)in forms{
  let Some((bindings,lexical,terminal))=parse_binders(&binders,projection,env,depth+1,kind)else{continue;};
  let value_words=clean_end(clean(&value_words));let projected=if matches!(kind,"count"|"any"|"all"){if !value_words.is_empty(){continue;}None}
  else if value_words.is_empty()&&kind=="select"{let Some(b)=lexical.last()else{continue;};Some(json!({"op":"bound-field","bindingId":b.id,"path":[],"shape":b.shape}))}
  else{let shape=if kind=="select"{expected.and_then(|s|s.get("items"))}else{None};let Some(v)=parse(value_words,projection,&lexical,shape,depth+1,false)else{continue;};Some(v)};
  if matches!(kind,"any"|"all")!=terminal.is_some(){continue;}
  let Some(shape)=aggregate_shape(kind,projected.as_ref())else{continue;};if expected.is_some_and(|s|!same_shape(&shape,s)){continue;}
  candidates.push(json!({"op":"scoped-collection-result","operator":kind,"bindings":bindings,"projection":projected,"terminalPredicate":terminal,"shape":shape,"sourceSpan":span(w),"actualBoundLexicalIdentityPreserved":true}));
 }
 candidates.sort_by_key(Value::to_string);candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn parse_record(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize)->Option<Value>{
 let p=projection_with_scope(projection,env)?;
 if let Some(shape)=expected.filter(|v|v["kind"]=="record"){
  // Preserve the existing typed named-record parser for the exact shape
  // when its component expressions have no nested scoped constructs.
  if let Some(mut found)=record_expression(w,&p,shape,None,None,"",depth+1){rebind(&mut found,env);return Some(found);}
 }
 let prefixes=[&["record","with"][..],&["record","containing"][..],&["object","with"][..],&["object","containing"][..]];
 let prefix=prefixes.iter().find(|p|phrase(w,p))?;let rest=&w[prefix.len()..];
 fn one(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize)->Option<(String,Value)>{
  let ops:&[(&[&str],&str)]=&[(&["is","equal","to"],"set"),(&["equal","to"],"set"),(&["set","to"],"set"),(&["equals"],"set"),(&["is"],"set")];
  let mut alternatives=vec![];for i in top_indices(w,|i|i>0)?{let Some((z,_))=op(w,i,ops)else{continue;};if z>=w.len(){continue;}
   let label=clean(&w[..i]);let name=if let Some(shape)=expected{let Some((p,_))=binding(label,shape)else{continue;};if p.len()!=1{continue;}p[0].clone()}
   else{let names=label.iter().map(|t|t.word.as_str()).filter(|s|*s!="field").collect::<Vec<_>>();if names.is_empty()||!names.iter().all(|n|n.chars().all(|c|c=='_'||c.is_alphanumeric())){continue;}names.join("_")};
   let wanted=expected.and_then(|shape|shape["fields"].get(&name));let Some(value)=parse(&w[z..],projection,env,wanted,depth+1,false)else{continue;};alternatives.push((name,value));
  }alternatives.sort_by_key(|(n,v)|(n.clone(),v.to_string()));alternatives.dedup();(alternatives.len()==1).then(||alternatives.remove(0))
 }
 // Original comma/conjunction positions are candidate record separators.
 // Search all complete field decompositions; nested scopes can own their
 // internal conjunction, so no greedy split is accepted as fact.
 fn collect(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize,remaining:&mut usize)->Vec<BTreeMap<String,Value>>{
  if *remaining==0||depth>32||w.is_empty(){return vec![];}*remaining-=1;let mut out=vec![];if let Some((n,v))=one(w,projection,env,expected,depth+1){out.push(BTreeMap::from([(n,v)]));}
  for i in top_indices(w,|i|i>0&&matches!(w[i].word.as_str(),"and"|",")).unwrap_or_default(){if i+1>=w.len(){continue;}let Some((n,v))=one(&w[..i],projection,env,expected,depth+1)else{continue;};for mut tail in collect(&w[i+1..],projection,env,expected,depth+1,remaining){if tail.contains_key(&n){continue;}tail.insert(n.clone(),v.clone());out.push(tail);}}
  out
 }
 let mut steps=rest.len().saturating_mul(rest.len()).max(1);let mut fields=collect(rest,projection,env,expected,depth+1,&mut steps);
 if let Some(shape)=expected{let declared=shape["fields"].as_object()?;fields.retain(|f|declared.len()==f.len()&&declared.keys().all(|k|f.contains_key(k)));}
 fields.sort_by_key(|r|json!(r).to_string());fields.dedup();if fields.len()!=1{return None;}let fields=fields.pop()?;let shape=expected.cloned().unwrap_or_else(||json!({"kind":"record","fields":fields.iter().map(|(n,x)|(n.clone(),x["shape"].clone())).collect::<BTreeMap<_,_>>(),"additional":false}));
 Some(json!({"op":"record-result","fields":fields,"shape":shape,"sourceSpan":span(w)}))
}
// A source-named field replacement denotes an immutable state update.
// Derive the entire record successor from its exact declared field roles;
// preserve every unrelated value, including intermediate record identity.
fn update_record(w:&[Token],projection:&Value,env:&[Bound],depth:usize)->Option<Value>{
 fn replace(base:&Value,shape:&Value,path:&[String],value:&Value)->Option<Value>{if path.is_empty(){return Some(value.clone());}if shape["kind"]!="record"||shape["additional"]==true||shape["optionalFields"].as_array().is_some_and(|x|!x.is_empty()){return None;}let mut members=BTreeMap::new();for(name,ty)in shape["fields"].as_object()?{if super::super::source_projection::record_field_optional(shape,name){return None;}let mut child=base.clone();child["path"].as_array_mut()?.push(json!(name));child["shape"]=ty.clone();let result=if name==&path[0]{replace(&child,ty,&path[1..],value)?}else{child};members.insert(name.clone(),result);}Some(json!({"op":"record-result","fields":members,"shape":shape}))}
 let mut candidates=vec![];for at in top_indices(w,|i|i>0&&w[i].word=="with")?{let Some(base)=exact_field(&w[..at],projection,env)else{continue;};if base["shape"]["kind"]!="record"||!matches!(base["op"].as_str(),Some("input-field"|"bound-field")){continue;}for mark in top_indices(w,|i|i>at+1&&phrase(&w[i..],&["set","to"]))?{let Some((path,ty))=binding(&w[at+1..mark],&base["shape"])else{continue;};if mark+2>=w.len(){continue;}let Some(value)=parse(&w[mark+2..],projection,env,Some(&ty),depth+1,false)else{continue;};let Some(mut successor)=replace(&base,&base["shape"],&path,&value)else{continue;};successor["sourceSpan"]=span(w);candidates.push(successor);}}
 candidates.sort_by_key(Value::to_string);candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn sequence_composition(w:&[Token],projection:&Value,env:&[Bound],depth:usize)->Option<Value>{let mut candidates=vec![];
 // A typed sequence builder does not need a developer-supplied operator
 // for every collection algorithm. The source chooses what is appended.
 if phrase(w,&["append"]){for at in top_indices(w,|i|i>1&&w[i].word=="to")?{let Some(base)=parse(&w[at+1..],projection,env,None,depth+1,false)else{continue;};if base["shape"]["kind"]!="array"{continue;}let item_shape=base["shape"]["items"].clone();let Some(value)=parse(&w[1..at],projection,env,Some(&item_shape),depth+1,false)else{continue;};let shape=json!({"kind":"array","items":item_shape});candidates.push(json!({"op":"concat","parts":[base,{"op":"array-result","items":[value],"shape":shape}],"shape":shape,"sourceSpan":span(w)}));}}
 for at in top_indices(w,|i|i>0&&phrase(&w[i..],&["followed","by"]))?{if at+2>=w.len(){continue;}let(Some(a),Some(z))=(parse(&w[..at],projection,env,None,depth+1,false),parse(&w[at+2..],projection,env,None,depth+1,false))else{continue;};let shape=if a["shape"]["kind"]=="string"&&z["shape"]["kind"]=="string"{json!({"kind":"string"})}else if a["shape"]["kind"]=="array"&&z["shape"]["kind"]=="array"&&same_shape(&a["shape"]["items"],&z["shape"]["items"]){json!({"kind":"array","items":a["shape"]["items"]})}else{continue;};candidates.push(json!({"op":"concat","parts":[a,z],"shape":shape,"sourceSpan":span(w)}));}
 candidates.sort_by_key(Value::to_string);candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn parse(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize,boolean:bool)->Option<Value>{
 if depth>64{return None;}let w=clean(w);if w.is_empty(){return None;}if let Some(inner)=grouped_inner(w){return parse(inner,projection,env,expected,depth+1,boolean);}
 let accept=|mut value:Value|{if value["op"]=="literal"{if let Some(shape)=expected{if super::super::source_projection::matches_value_shape(shape,&value["value"]).ok()==Some(true){value["shape"]=shape.clone();}}}if boolean&&value["shape"]["kind"]!="boolean"||expected.is_some_and(|s|!same_shape(&value["shape"],s)){None}else{Some(value)}};
 if let Some(v)=recurrence::derive(w,projection,env,expected,depth){if let Some(v)=accept(v){return Some(v);}}
 if recurrence::is_recurrence(w){return None;}
 if let Some(v)=scoped_collection(w,projection,env,expected,depth){if let Some(v)=accept(v){return Some(v);}}
 if phrase(w,&["if"]){let mut branches=vec![];for then in top_indices(w,|i|i>1&&w[i].word=="then")?{for otherwise in top_indices(w,|i|i>then+1&&matches!(w[i].word.as_str(),"else"|"otherwise"))?{if otherwise+1>=w.len(){continue;}let(Some(predicate),Some(yes),Some(no))=(parse(&w[1..then],projection,env,None,depth+1,true),parse(&w[then+1..otherwise],projection,env,expected,depth+1,boolean),parse(&w[otherwise+1..],projection,env,expected,depth+1,boolean))else{continue;};if !same_shape(&yes["shape"],&no["shape"])||!same_shape(&no["shape"],&yes["shape"]){continue;}let shape=yes["shape"].clone();branches.push(json!({"op":"conditional-result","predicate":predicate,"then":yes,"else":no,"shape":shape,"sourceSpan":span(w)}));}}branches.sort_by_key(Value::to_string);branches.dedup();return if branches.len()==1{accept(branches.pop()?)}else{None};}
 if let Some(v)=update_record(w,projection,env,depth){if let Some(v)=accept(v){return Some(v);}}
 if let Some(v)=sequence_composition(w,projection,env,depth){if let Some(v)=accept(v){return Some(v);}}
 if let Some(v)=parse_record(w,projection,env,expected,depth){if let Some(v)=accept(v){return Some(v);}}
 let p=projection_with_scope(projection,env)?;
 // The existing source value algebra remains the foundation for all
 // ordinary expressions. It can bind outer aliases through the exact
 // synthetic lexical scope, subsequently restoring their actual identity.
 let ordinary=if boolean{predicate(w,&p,&Value::Null,depth.min(12))}else{expression_in(w,&p,None,depth.min(12))};
 if let Some(mut v)=ordinary{rebind(&mut v,env);if let Some(v)=accept(v){return Some(v);}}
 if let Some(v)=exact_field(w,projection,env){if let Some(v)=accept(v){return Some(v);}}
 if phrase(w,&["whether"]){return parse(&w[1..],projection,env,expected,depth+1,true);}
 if phrase(w,&["not"]){let v=parse(&w[1..],projection,env,None,depth+1,true)?;return accept(json!({"op":"logic-not","value":v,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}
 for (word,kind)in [("or","logic-or"),("and","logic-and")]{for i in top_indices(w,|i|i>0&&w[i].word==word)?.into_iter().rev(){if i+1>=w.len(){continue;}if let(Some(a),Some(b))=(parse(&w[..i],projection,env,None,depth+1,true),parse(&w[i+1..],projection,env,None,depth+1,true)){return accept(json!({"op":kind,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}}
 let relations:&[(&[&str],&str)]=&[(&["is","not","equal","to"],"ne"),(&["is","greater","than","or","equal","to"],"ge"),(&["is","less","than","or","equal","to"],"le"),(&["is","at","least"],"ge"),(&["is","at","most"],"le"),(&["is","greater","than"],"gt"),(&["is","less","than"],"lt"),(&["is","equal","to"],"eq"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["at","least"],"ge"),(&["at","most"],"le"),(&["equals"],"eq"),(&["equal","to"],"eq"),(&["is","not"],"ne"),(&["is"],"eq")];
 let mut comparisons=vec![];for i in top_indices(w,|i|i>0)?{if let Some((z,k))=op(w,i,relations){if z>=w.len(){continue;}let(Some(a),Some(b))=(parse(&w[..i],projection,env,None,depth+1,false),parse(&w[z..],projection,env,None,depth+1,false))else{continue;};
  let sa=&a["shape"];let sb=&b["shape"];let equality=matches!(k.as_str(),"eq"|"ne");if !(numeric(sa)&&numeric(sb)||equality&&same_shape(sa,sb)&&same_shape(sb,sa)){continue;}comparisons.push(json!({"op":"comparison","operator":k,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}
 if comparisons.len()==1{return accept(comparisons.pop()?);}if !comparisons.is_empty(){return None;}
 if boolean{return None;}
 for ops in [&[(&["plus"][..],"add"),(&["minus"][..],"subtract")][..],&[(&["multiplied","by"][..],"multiply"),(&["times"][..],"multiply"),(&["divided","by"][..],"divide")][..]]{for i in top_indices(w,|i|i>0)?.into_iter().rev(){if let Some((z,k))=op(w,i,ops){let(Some(a),Some(b))=(parse(&w[..i],projection,env,None,depth+1,false),parse(&w[z..],projection,env,None,depth+1,false))else{continue;};let shape=result_type(&a["shape"],&b["shape"],&k)?;return accept(json!({"op":"numeric-result","operator":k,"left":a,"right":b,"shape":shape,"sourceSpan":span(w)}));}}}None
}
fn punctuation(w:&[Token],source:&str)->Option<Vec<Token>>{
 let mut out=vec![];let first=w.first()?.start;let last=w.last()?.end;let mut left=first;
 while let Some(c)=source.get(..left)?.chars().next_back(){if c.is_whitespace()||c=='(' {left=left.checked_sub(c.len_utf8())?;}else{break;}}
 for(i,c)in source.get(left..first)?.char_indices(){if c=='('{out.push(Token{word:"(".into(),start:left+i,end:left+i+1,quoted:None,structured_literal:None});}}
 for(i,t)in w.iter().enumerate(){if i>0{
  let start=w[i-1].end;let end=t.start;if start>end{return None;}let gap=source.get(start..end)?;
  let mut j=0;while j<gap.len(){let c=gap[j..].chars().next()?;if c.is_whitespace(){j+=c.len_utf8();continue;}let rest=&gap[j..];let mark=[">=","<=","==","!=","+","-","*","/","=",">","<",",","(",")"].into_iter().find(|p|rest.starts_with(*p))?;
   let terms:&[&str]=match mark{"+"=>&["plus"],"-"=>&["minus"],"*"=>&["times"],"/"=>&["divided","by"],"="|"=="=>&["equals"],"!="=>&["is","not","equal","to"],">"=>&["is","greater","than"],">="=>&["is","greater","than","or","equal","to"],"<"=>&["is","less","than"],"<="=>&["is","less","than","or","equal","to"],","=>&[","],"("=>&["("],")"=>&[")"],_=>return None};
   for word in terms{out.push(Token{word:(*word).into(),start:start+j,end:start+j+mark.len(),quoted:None,structured_literal:None});}j+=mark.len();}

 }out.push(t.clone());}
 let mut right=last;while let Some(c)=source.get(right..)?.chars().next(){if c.is_whitespace()||c==')'{if c==')'{out.push(Token{word:")".into(),start:right,end:right+1,quoted:None,structured_literal:None});}right=right.checked_add(c.len_utf8())?;}else{break;}}
 Some(out)
}
pub(super) fn derive(w:&[Token],projection:&Value,shape:&Value,source:&str)->Option<Value>{
 if !has_binder(w)&&!recurrence::is_recurrence(w){return None;}let w=punctuation(w,source)?;let found=parse(&w,projection,&[],(shape["kind"]!="any").then_some(shape),0,false)?;has_scoped(&found).then_some(found)
}
pub(super) fn constraint(w:&[Token],projection:&Value)->Option<Value>{if !has_binder(w)&&!recurrence::is_recurrence(w){return None;}let found=parse(w,projection,&[],None,0,true)?;has_scoped(&found).then_some(found)}

/// Source-only contrastive witness design for correlated lexical scopes.
/// Mutate only exact original typed argument fields selected through the
/// binder's actual source projection. No candidate output is consulted.
pub(super) fn contrasts(expression:&Value,input:&Value)->Vec<Value>{
 type Path=Vec<String>;
 fn path(v:&Value)->Option<Path>{v["path"].as_array()?.iter().map(|x|x.as_str().map(str::to_owned)).collect()}
 fn read<'a>(input:&'a Value,path:&[String])->Option<&'a Value>{let mut current=input;for k in path{current=if current.is_array(){current.get(k.parse::<usize>().ok()?)?}else{current.get(k)?};}Some(current)}
 fn set(input:&mut Value,path:&[String],value:Value)->Option<()>{let mut current=input;for k in path{current=if current.is_array(){current.get_mut(k.parse::<usize>().ok()?)?}else{current.get_mut(k)?};}*current=value;Some(())}
 fn location(v:&Value,bound:&BTreeMap<String,Path>)->Option<Path>{let mut path=path(v)?;if v["op"]=="input-field"{Some(path)}else if v["op"]=="bound-field"{let mut prefix=bound.get(v["bindingId"].as_str()?)?.clone();prefix.append(&mut path);Some(prefix)}else{None}}
 fn comparisons<'a>(v:&'a Value,out:&mut Vec<&'a Value>){if v["op"]=="literal"{return;}if v["op"]=="comparison"{out.push(v);}match v{Value::Object(o)=>for(k,v)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"){comparisons(v,out)}},Value::Array(a)=>for v in a{comparisons(v,out)},_=>{}}}
 fn scopes<'a>(v:&'a Value,out:&mut Vec<&'a Value>){if v["op"]=="literal"{return;}if matches!(v["op"].as_str(),Some("scoped-collection-result"|"scoped-recurrence-result")){out.push(v);}match v{Value::Object(o)=>for(k,v)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"){scopes(v,out)}},Value::Array(a)=>for v in a{scopes(v,out)},_=>{}}}
 let mut all=vec![];scopes(expression,&mut all);let mut output=vec![];let mut seen=BTreeSet::from([input.to_string()]);
 let mut emit=|v:Value|{if seen.insert(v.to_string()){output.push(v);}};
 for scope in all{
  if scope["op"]=="scoped-recurrence-result"{
   if let Some(path)=location(&scope["collection"],&BTreeMap::new()){
    if let Some(rows)=read(input,&path).and_then(Value::as_array){
     let mut options=vec![vec![]];if !rows.is_empty(){let mut reversed=rows.clone();reversed.reverse();options.push(reversed);let mut rotated=rows.clone();rotated.rotate_left(1);options.push(rotated);options.push(vec![rows[0].clone()]);options.push(vec![rows[rows.len()-1].clone()]);let mut duplicate=rows.clone();duplicate.push(rows[0].clone());options.push(duplicate);}
     for sequence in options{let mut fresh=input.clone();if set(&mut fresh,&path,json!(sequence)).is_some(){emit(fresh);}}
    }
   }
   if let Some(path)=location(&scope["initial"],&BTreeMap::new()){
    if let Some(seed)=read(input,&path){let mut options=vec![];if let Some(n)=exact_integer(seed){for step in [-1,1]{if let Some(v)=n.checked_add(step).and_then(integer_value){options.push(v);}}}else if let Some(b)=seed.as_bool(){options.push(json!(!b));}else if let Some(s)=seed.as_str(){options.push(json!(format!("{s}_different")));}
     for value in options{if super::super::source_projection::matches_value_shape(&scope["stateShape"],&value).ok()!=Some(true){continue;}let mut fresh=input.clone();if set(&mut fresh,&path,value).is_some(){emit(fresh);}}
    }
   }continue;
  }
  let Some(bindings)=scope["bindings"].as_array()else{continue;};
  for last in [false,true]{
   let mut bound=BTreeMap::<String,Path>::new();let mut complete=true;
   for binder in bindings{let(Some(id),Some(collection))=(binder["bindingId"].as_str(),location(&binder["collection"],&bound))else{complete=false;break;};
    let Some(rows)=read(input,&collection).and_then(Value::as_array).filter(|r|!r.is_empty())else{complete=false;break;};let index=if last{rows.len()-1}else{0};let mut row=collection.clone();row.push(index.to_string());bound.insert(id.into(),row);
    // Cardinality contrast reuses only an already observed original
    // input member; exact row shape is checked by the caller.
    if rows.len()==1{let mut fresh=input.clone();let mut expanded=rows.clone();expanded.push(rows[0].clone());if set(&mut fresh,&collection,json!(expanded)).is_some(){emit(fresh);}}
    if rows.len()>1{let mut fresh=input.clone();if set(&mut fresh,&collection,json!([rows[index]])).is_some(){emit(fresh);}}
   }
   if !complete{continue;}
   let mut relations=vec![];comparisons(scope,&mut relations);
   for rel in relations{let left=&rel["left"];let right=&rel["right"];
    if left["op"]!="bound-field"&&right["op"]!="bound-field"{continue;}
    for (a,z)in [(left,right),(right,left)]{let Some(target)=location(a,&bound)else{continue;};let base=if z["op"]=="literal"{z.get("value").cloned()}else{location(z,&bound).and_then(|path|read(input,&path).cloned())};let Some(base)=base else{continue;};
     let mut choices=vec![base.clone()];if let Some(n)=exact_integer(&base){for step in [-1,1]{if let Some(v)=n.checked_add(step).and_then(integer_value){choices.push(v);}}}else if let Some(s)=base.as_str(){choices.push(json!(format!("{s}_distinct")));}else if let Some(b)=base.as_bool(){choices.push(json!(!b));}
     for value in choices{if !super::super::source_projection::matches_value_shape(&a["shape"],&value).unwrap_or(false){continue;}let mut fresh=input.clone();if set(&mut fresh,&target,value).is_some(){emit(fresh);}}
    }
   }
  }
 }output
}
