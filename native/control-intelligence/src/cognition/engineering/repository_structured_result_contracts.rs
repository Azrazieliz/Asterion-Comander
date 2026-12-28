//! Independent expected-result semantics acquired from original natural prose
//! and exact source projections. Typed, compositional, language-independent
//! requirements: no inferred output from executing the possibly defective body.
use super::{Token,literal,paths,output_atom,at_path,condition};
use serde_json::{json,Value};
#[path="repository_structured_result_witness.rs"]mod witness;
fn words(s:&str)->Vec<String>{
 let mut out=vec![];let mut part=String::new();let mut lower=false;
 for c in s.chars(){if !c.is_alphanumeric(){if !part.is_empty(){out.push(std::mem::take(&mut part));}lower=false;continue;}if c.is_uppercase()&&lower&&!part.is_empty(){out.push(std::mem::take(&mut part));}lower=c.is_lowercase()||c.is_numeric();part.extend(c.to_lowercase());}if !part.is_empty(){out.push(part);}out
}
fn singular(s:&str)->String{if let Some(x)=s.strip_suffix("ies"){format!("{x}y")}else if s.len()>3&&!s.ends_with("ss"){s.strip_suffix('s').unwrap_or(s).into()}else{s.into()}}
fn trim(mut w:&[Token])->&[Token]{while w.first().is_some_and(|t|matches!(t.word.as_str(),"the"|"a"|"an")){w=&w[1..];}w}
fn phrase(w:&[Token],p:&[&str])->bool{w.get(..p.len()).is_some_and(|ts|ts.iter().map(|t|t.word.as_str()).eq(p.iter().copied()))}
fn span(w:&[Token])->Value{json!([w.first().map_or(0,|t|t.start),w.last().map_or(0,|t|t.end)])}
fn binding(w:&[Token],shape:&Value)->Option<(Vec<String>,Value)>{
 let w=trim(w);if w.is_empty(){return None;}
 let raw=w.iter().map(|t|t.word.as_str()).collect::<Vec<_>>().join(" ");
 let wanted=words(&raw).iter().map(|s|singular(s)).collect::<Vec<_>>();let mut candidates=vec![];
 paths(shape,&mut vec![],&mut candidates);
 // `paths` only lists terminal values; explicit whole-record binding is
 // meaningful too, as are record-valued array elements.
 fn records(s:&Value,p:&mut Vec<String>,out:&mut Vec<(Vec<String>,Value)>){if s["kind"]=="record"{if !p.is_empty()&&!out.iter().any(|(x,_)|x.as_slice()==p.as_slice()){out.push((p.clone(),s.clone()));}for(k,v)in s["fields"].as_object().into_iter().flatten(){p.push(k.clone());records(v,p,out);p.pop();}}}
 records(shape,&mut vec![],&mut candidates);
 let mut matches=vec![];
 for(p,s)in candidates{if p.is_empty(){continue;}let full=p.join(".");let tail=p.last()?;let norm=|s:&str|words(s).iter().map(|x|singular(x)).collect::<Vec<_>>();let score=if raw==full.to_lowercase(){4}else if raw==tail.to_lowercase(){3}else if wanted==norm(&full){2}else if wanted==norm(tail){1}else{0};if score>0{matches.push((score,p,s));}}
 let max=matches.iter().map(|x|x.0).max()?;let mut best=matches.into_iter().filter(|x|x.0==max);let(_,p,s)=best.next()?;if best.next().is_some(){None}else{Some((p,s))}
}
fn numeric(s:&Value)->bool{matches!(s["kind"].as_str(),Some("integer"|"unsignedInteger"|"number"))}
fn integer(s:&Value)->bool{s["kind"]=="integer"||s["kind"]=="unsignedInteger"}
fn scalar(s:&Value)->bool{numeric(s)||matches!(s["kind"].as_str(),Some("boolean"|"string"|"null"))}
fn result_type(a:&Value,b:&Value,op:&str)->Option<Value>{if !numeric(a)||!numeric(b){return None;}if integer(a)&&integer(b)&&op!="divide"{Some(json!({"kind":"integer"}))}else{Some(json!({"kind":"number"}))}}
fn field(w:&[Token],projection:&Value,row:Option<&Value>)->Option<Value>{
 if w.len()==1{if let Some(v)=literal(&w[0]).or_else(||w[0].word.parse::<f64>().ok().filter(|v|v.is_finite()).map(|v|json!(v))){let kind=super::super::analysis::scalar_type(&v);return Some(json!({"op":"literal","value":v,"shape":{"kind":kind},"sourceSpan":span(w)}));}}
 let explicitly_input=phrase(w,&["input"])||phrase(w,&["parameter"])||phrase(w,&["argument"]);let w=if explicitly_input{&w[1..]}else{w};
 let a=binding(w,&projection["shape"]);let b=if explicitly_input{None}else{row.and_then(|s|binding(w,s))};
 match(a,b){(Some((p,s)),None)=>Some(json!({"op":"input-field","path":p,"shape":s,"sourceSpan":span(w)})),(None,Some((p,s)))=>Some(json!({"op":"row-field","path":p,"shape":s,"sourceSpan":span(w)})),(None,None)if row.is_none()=>output_atom(w,0,w.len(),projection),_=>None}
}
fn op(w:&[Token],at:usize,ops:&[(&[&str],&str)])->Option<(usize,String)>{ops.iter().find(|(p,_)|phrase(&w[at..],p)).map(|(p,k)|(at+p.len(),(*k).into()))}
fn predicate_operand(w:&[Token],projection:&Value,row:&Value,depth:usize)->Option<Value>{if let Some(value)=field(w,projection,Some(row)){return Some(value);}let value=expression(w,projection,depth+1)?;matches!(value["op"].as_str(),Some("collection-result"|"numeric-result")).then_some(value)}
fn predicate(w:&[Token],projection:&Value,row:&Value,depth:usize)->Option<Value>{
 if depth>20||w.is_empty(){return None;}let w=trim(w);
 if phrase(w,&["not"]){return Some(json!({"op":"logic-not","value":predicate(&w[1..],projection,row,depth+1)?,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}
 for (word,kind) in [("or","logic-or"),("and","logic-and")]{for i in (1..w.len()).rev(){if w[i].word==word&&i+1<w.len(){if let(Some(a),Some(b))=(predicate(&w[..i],projection,row,depth+1),predicate(&w[i+1..],projection,row,depth+1)){return Some(json!({"op":kind,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}}}
 let relations:&[(&[&str],&str)]=&[(&["is","not","equal","to"],"ne"),(&["is","greater","than","or","equal","to"],"ge"),(&["is","less","than","or","equal","to"],"le"),(&["is","at","least"],"ge"),(&["is","at","most"],"le"),(&["is","greater","than"],"gt"),(&["is","less","than"],"lt"),(&["is","equal","to"],"eq"),(&["equal","to"],"eq"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["exceeds"],"gt"),(&["is","above"],"gt"),(&["is","below"],"lt"),(&["at","least"],"ge"),(&["at","most"],"le"),(&["equals"],"eq"),(&["is","not"],"ne"),(&["is"],"eq")];
 let mut candidates=vec![];
 for i in 1..w.len(){if let Some((z,k))=op(w,i,relations){if z>=w.len(){continue;}let(Some(a),Some(b))=(predicate_operand(&w[..i],projection,row,depth+1),predicate_operand(&w[z..],projection,row,depth+1))else{continue;};let sa=&a["shape"];let sb=&b["shape"];if (!matches!(k.as_str(),"eq"|"ne")&&!(numeric(sa)&&numeric(sb)))||(!scalar(sa)||!scalar(sb))||(!(numeric(sa)&&numeric(sb))&&sa["kind"]!=sb["kind"]){continue;}candidates.push(json!({"op":"comparison","operator":k,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}
 if candidates.len()==1{return candidates.pop();}if !candidates.is_empty(){return None;}
 let p=predicate_operand(w,projection,row,depth+1)?;(p["shape"]["kind"]=="boolean").then_some(p)
}
fn collection_phrase(w:&[Token],projection:&Value,depth:usize)->Vec<(Value,Option<Value>)>{let mut out=vec![];if let Some(src)=field(w,projection,None){if src["shape"]["kind"]=="array"{out.push((src,None));}}if depth>20{return out;}
 // An ordinary modifier may denote an actual typed element property,
 // not a distinct collection name. Only an independently bound Boolean
 // property is admitted; ambiguous alternate collections remain unresolved.
 for i in 1..w.len(){if let Some(src)=field(&w[i..],projection,None){if src["shape"]["kind"]!="array"{continue;}if let Some(p)=predicate(&w[..i],projection,&src["shape"]["items"],depth+1){out.push((src,Some(p)));}}}out}
fn aggregate(w:&[Token],projection:&Value,depth:usize)->Option<Value>{
 let prefixes:&[(&[&str],&str)]=&[(&["number","of"],"count"),(&["count","of"],"count"),(&["length","of"],"length"),(&["size","of"],"length"),(&["sum","of"],"sum"),(&["total","of"],"sum"),(&["minimum","of"],"min"),(&["maximum","of"],"max"),(&["average","of"],"mean"),(&["mean","of"],"mean"),(&["elements","of"],"select"),(&["items","of"],"select"),(&["values","of"],"select"),(&["any","of"],"any"),(&["every","one","of"],"all"),(&["all","of"],"all"),(&["each","of"],"select")];
 let (start,kind)=op(w,0,prefixes)?;let rest=trim(&w[start..]);if rest.is_empty(){return None;}
 let mut candidates=vec![];
 for cut in 1..=rest.len(){if cut<rest.len()&&!matches!(rest[cut].word.as_str(),"where"|"whose"|"with"|"satisfying"|"matching"){continue;}
  // Direct collection reference or projected element field over a named
  // source collection. The split must uniquely bind both declared roles.
  let mut sources=collection_phrase(&rest[..cut],projection,depth+1).into_iter().map(|(src,filter)|(src,None,filter)).collect::<Vec<_>>();
  for i in 1..cut{if !matches!(rest[i].word.as_str(),"of"|"in"|"from"|"across"){continue;}for(src,filter)in collection_phrase(&rest[i+1..cut],projection,depth+1){if let Some((path,shape))=binding(&rest[..i],&src["shape"]["items"]){sources.push((src,Some(json!({"op":"row-field","path":path,"shape":shape})),filter));}}}
  for(src,project,implicit)in sources{let item=&src["shape"]["items"];let trailing=if cut<rest.len(){let Some(f)=predicate(&rest[cut+1..],projection,item,depth+1)else{continue;};Some(f)}else{None};let filter=match(implicit,trailing){(Some(a),Some(b))=>Some(json!({"op":"logic-and","left":a,"right":b,"shape":{"kind":"boolean"}})),(a,None)|(None,a)=>a};
   let value_ty=project.as_ref().map(|p|&p["shape"]).unwrap_or(item);
   let shape=match kind.as_str(){"count"|"length"=>{if project.is_some()||kind=="length"&&filter.is_some(){continue;}json!({"kind":"integer"})},"any"|"all"=>{if project.is_some()||filter.is_none(){continue;}json!({"kind":"boolean"})},"sum"|"min"|"max"=>{if !numeric(value_ty){continue;}if integer(value_ty){json!({"kind":"integer"})}else{json!({"kind":"number"})}},"mean"=>{if !numeric(value_ty){continue;}json!({"kind":"number"})},"select"=>json!({"kind":"array","items":value_ty}),_=>continue};
   candidates.push(json!({"op":"collection-result","operator":kind,"collection":src,"projection":project,"predicate":filter,"shape":shape,"sourceSpan":span(w)}));
  }
 }
 candidates.sort_by_key(|v|v.to_string());candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn expression(w:&[Token],projection:&Value,depth:usize)->Option<Value>{
 if depth>20||w.is_empty(){return None;}let w=trim(w);if w.is_empty(){return None;}
 // Word-form precedence and left association are preserved; an unsupported
 // ambiguous phrase is not silently shortened or fitted to observed values.
 for ops in [&[(&["plus"][..],"add"),(&["minus"][..],"subtract")][..],&[(&["multiplied","by"][..],"multiply"),(&["times"][..],"multiply"),(&["divided","by"][..],"divide")][..]]{
  for i in (1..w.len()).rev(){if let Some((z,k))=op(w,i,ops){let(Some(a),Some(b))=(expression(&w[..i],projection,depth+1),expression(&w[z..],projection,depth+1))else{continue;};let shape=result_type(&a["shape"],&b["shape"],&k)?;return Some(json!({"op":"numeric-result","operator":k,"left":a,"right":b,"shape":shape,"sourceSpan":span(w)}));}}
 }
 if let Some(a)=aggregate(w,projection,depth){return Some(a);}
 field(w,projection,None)
}
pub(super) fn derive(w:&[Token],projection:&Value)->Option<Value>{
 let w=trim(w);if phrase(w,&["whether"]){let result=predicate(&w[1..],projection,&Value::Null,0)?;return (result["shape"]["kind"]=="boolean").then_some(result);}
 let result=expression(w,projection,0)?;matches!(result["op"].as_str(),Some("collection-result"|"numeric-result")).then_some(result)
}
fn same_shape(from:&Value,to:&Value)->bool{if to["kind"]=="any"{return true;}if from["kind"]==to["kind"]{if from["kind"]=="array"{return same_shape(&from["items"],&to["items"]);}if from["kind"]=="record"{return from==to;}return true;}to["kind"]=="number"&&numeric(from)||integer(from)&&integer(to)}
pub(super) fn output_shape(expression:&Value,shape:&Value)->bool{matches!(expression["op"].as_str(),Some("collection-result"|"numeric-result"|"comparison"|"logic-not"|"logic-and"|"logic-or"))&&same_shape(&expression["shape"],shape)}
fn exact_integer(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn integer_value(v:i128)->Option<Value>{i64::try_from(v).ok().map(|n|json!(n)).or_else(||u64::try_from(v).ok().map(|n|json!(n)))}
fn numeric_eval(op:&str,a:&Value,b:&Value)->Option<Value>{
 if let(Some(a),Some(b))=(exact_integer(a),exact_integer(b)){if op!="divide"{return integer_value(match op{"add"=>a.checked_add(b)?,"subtract"=>a.checked_sub(b)?,"multiply"=>a.checked_mul(b)?,_=>return None});}}
 let(a,b)=(a.as_f64()?,b.as_f64()?);let v=match op{"add"=>a+b,"subtract"=>a-b,"multiply"=>a*b,"divide"if b!=0.0=>a/b,_=>return None};v.is_finite().then(||json!(v))
}
fn eval(e:&Value,input:&Value,row:Option<&Value>,depth:usize)->Option<Value>{if depth>32{return None;}match e["op"].as_str()?{
 "literal"=>e.get("value").cloned(),"input-field"=>at_path(input,&e["path"]).cloned(),"row-field"=>at_path(row?,&e["path"]).cloned(),
 "numeric-result"=>numeric_eval(e["operator"].as_str()?,&eval(&e["left"],input,row,depth+1)?,&eval(&e["right"],input,row,depth+1)?),
 "logic-not"=>Some(json!(!eval(&e["value"],input,row,depth+1)?.as_bool()?)),"logic-and"=>{let a=eval(&e["left"],input,row,depth+1)?.as_bool()?;Some(json!(a&&eval(&e["right"],input,row,depth+1)?.as_bool()?))},"logic-or"=>{let a=eval(&e["left"],input,row,depth+1)?.as_bool()?;Some(json!(a||eval(&e["right"],input,row,depth+1)?.as_bool()?))},
 "comparison"=>{let a=eval(&e["left"],input,row,depth+1)?;let b=eval(&e["right"],input,row,depth+1)?;let k=e["operator"].as_str()?;if let(Some(a),Some(b))=(exact_integer(&a),exact_integer(&b)){return Some(json!(match k{"eq"=>a==b,"ne"=>a!=b,"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>return None}));}if a.is_number()&&b.is_number(){let(a,b)=(a.as_f64()?,b.as_f64()?);return Some(json!(match k{"eq"=>a==b,"ne"=>a!=b,"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>return None}));}Some(json!(condition(&a,k,&b)))},
 "collection-result"=>{let all=eval(&e["collection"],input,row,depth+1)?;let mut values=vec![];let rows=all.as_array()?;let kind=e["operator"].as_str()?;
  for r in rows{let matches=e["predicate"].is_null()||eval(&e["predicate"],input,Some(r),depth+1)?.as_bool()?;if matches{if kind=="any"{return Some(json!(true));}values.push(if e["projection"].is_null(){r.clone()}else{eval(&e["projection"],input,Some(r),depth+1)?});}else if kind=="all"{return Some(json!(false));}}
  if kind=="any"{return Some(json!(false));}if kind=="all"{return Some(json!(true));}if kind=="count"||kind=="length"{return Some(json!(i64::try_from(values.len()).ok()?));}if kind=="select"{return Some(json!(values));}
  if kind=="min"||kind=="max"{let mut items=values.into_iter();let mut selected=items.next()?;for v in items{let ordering=if let(Some(a),Some(b))=(exact_integer(&v),exact_integer(&selected)){a.cmp(&b)}else{v.as_f64()?.partial_cmp(&selected.as_f64()?)?};if kind=="min"&&ordering.is_lt()||kind=="max"&&ordering.is_gt(){selected=v;}}return Some(selected);}
  if kind=="mean"&&values.is_empty(){return None;}let mut total=json!(0);for v in &values{total=numeric_eval("add",&total,v)?;}if kind=="sum"{Some(total)}else if kind=="mean"{numeric_eval("divide",&total,&json!(values.len()))}else{None}
 },_=>None}}
pub(super) fn evaluate(e:&Value,input:&Value)->Option<Value>{eval(e,input,None,0)}

pub(super) fn contrastive_witnesses(expression:&Value,input:&Value)->Vec<Value>{witness::acquire(expression,input)}
