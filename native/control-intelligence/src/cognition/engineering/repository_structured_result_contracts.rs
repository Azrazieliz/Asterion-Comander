//! Independent expected-result semantics acquired from original natural prose
//! and exact source projections. Typed, compositional, language-independent
//! requirements: no inferred output from executing the possibly defective body.
use super::{Token,literal,paths,output_atom,at_path,condition};
use serde_json::{json,Value};
#[path="repository_structured_result_witness.rs"]mod witness;
#[path="repository_scoped_relational_comprehension.rs"]mod scoped;
pub(super) fn scoped_constraint(w:&[Token],projection:&Value)->Option<Value>{scoped::constraint(w,projection)}
pub(super) fn recurrence_source_phrase(w:&[Token])->bool{scoped::recurrence_source_phrase(w)}
pub(super) fn requires_scoped_contract(w:&[Token])->bool{scoped::requires_scoped(w)}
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
 if w.len()==1{if let Some((prefix,tail))=w[0].word.split_once('.'){
  let is_row=row.and_then(|r|r["$originalRowAliases"].as_array()).is_some_and(|aliases|aliases.iter().any(|a|a.as_str()==Some(prefix)));let is_input=matches!(prefix,"input"|"parameter"|"argument");if is_row||is_input{let mut token=w[0].clone();token.word=tail.into();token.start=token.start.saturating_add(prefix.len()+1);let (path,shape)=binding(&[token],if is_row{row?}else{&projection["shape"]})?;return Some(json!({"op":if is_row{"row-field"}else{"input-field"},"path":path,"shape":shape,"sourceSpan":span(w)}));}
 }}
 let explicitly_input=phrase(w,&["input"])||phrase(w,&["parameter"])||phrase(w,&["argument"]);let w=if explicitly_input{&w[1..]}else{w};let row_alias=if explicitly_input{false}else{row.is_some()&&w.first().is_some_and(|t|(matches!(t.word.as_str(),"row"|"element"|"item")&&w.get(1).is_some_and(|x|x.word=="field"))||row.and_then(|r|r["$originalRowAliases"].as_array()).is_some_and(|aliases|aliases.iter().any(|a|a.as_str()==Some(t.word.as_str()))))};let w=if row_alias{&w[1..]}else{w};let w=if row_alias&&phrase(w,&["field"]){&w[1..]}else{w};
 if row_alias&&w.is_empty(){let mut shape=row?.clone();if let Some(o)=shape.as_object_mut(){o.remove("$originalRowAliases");}return Some(json!({"op":"row-field","path":[],"shape":shape}));}
 let a=if row_alias{None}else{binding(w,&projection["shape"])};let b=if explicitly_input{None}else{row.and_then(|s|binding(w,s))};
 match(a,b){(Some((p,s)),None)=>Some(json!({"op":"input-field","path":p,"shape":s,"sourceSpan":span(w)})),(None,Some((p,s)))=>Some(json!({"op":"row-field","path":p,"shape":s,"sourceSpan":span(w)})),(None,None)if row.is_none()=>output_atom(w,0,w.len(),projection),_=>None}
}
fn op(w:&[Token],at:usize,ops:&[(&[&str],&str)])->Option<(usize,String)>{ops.iter().find(|(p,_)|phrase(&w[at..],p)).map(|(p,k)|(at+p.len(),(*k).into()))}
// Parentheses carry a real original grouping, never a cosmetic delimiter.
// Track exact top-level operator positions to prevent a branch/aggregation
// operand's own connectives from being mistaken for outer relation splits.
fn group_levels(w:&[Token])->Option<Vec<usize>>{let mut depth=0usize;let mut out=vec![];for t in w{if t.quoted.is_none()&&t.structured_literal.is_none()&&t.word==")"{depth=depth.checked_sub(1)?;}out.push(depth);if t.quoted.is_none()&&t.structured_literal.is_none()&&t.word=="("{depth=depth.checked_add(1)?;}}(depth==0).then_some(out)}
fn grouped_inner(w:&[Token])->Option<&[Token]>{let levels=group_levels(w)?;if w.len()>=3&&w.first()?.word=="("&&w.last()?.word==")"&&levels[1..levels.len()-1].iter().all(|n|*n>0){Some(&w[1..w.len()-1])}else{None}}
fn predicate_operand(w:&[Token],projection:&Value,row:&Value,depth:usize)->Option<Value>{if depth>20{return None;}if let Some(inner)=grouped_inner(trim(w)){if let Some(value)=expression_in(inner,projection,Some(row),depth+1){return Some(value);}return predicate(inner,projection,row,depth+1);}if let Some(value)=field(w,projection,Some(row)){return Some(value);}let value=expression_in(w,projection,Some(row),depth+1)?;matches!(value["op"].as_str(),Some("collection-result"|"numeric-result")).then_some(value)}
pub(super) fn predicate(w:&[Token],projection:&Value,row:&Value,depth:usize)->Option<Value>{
 if depth>20||w.is_empty(){return None;}let w=trim(w);let levels=group_levels(w)?;if let Some(inner)=grouped_inner(w){return predicate(inner,projection,row,depth+1);}
 if phrase(w,&["not"]){return Some(json!({"op":"logic-not","value":predicate(&w[1..],projection,row,depth+1)?,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}
 for (word,kind) in [("or","logic-or"),("and","logic-and")]{for i in (1..w.len()).rev(){if levels[i]==0&&w[i].word==word&&i+1<w.len(){if let(Some(a),Some(b))=(predicate(&w[..i],projection,row,depth+1),predicate(&w[i+1..],projection,row,depth+1)){return Some(json!({"op":kind,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}}}
 let relations:&[(&[&str],&str)]=&[(&["is","not","equal","to"],"ne"),(&["is","greater","than","or","equal","to"],"ge"),(&["is","less","than","or","equal","to"],"le"),(&["is","at","least"],"ge"),(&["is","at","most"],"le"),(&["is","greater","than"],"gt"),(&["is","less","than"],"lt"),(&["is","equal","to"],"eq"),(&["equal","to"],"eq"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["exceeds"],"gt"),(&["is","above"],"gt"),(&["is","below"],"lt"),(&["at","least"],"ge"),(&["at","most"],"le"),(&["must","be","equal","to"],"eq"),(&["must","equal"],"eq"),(&["must","be","greater","than"],"gt"),(&["must","be","less","than"],"lt"),(&["equals"],"eq"),(&["is","not"],"ne"),(&["is"],"eq")];
 let mut candidates=vec![];
 for i in 1..w.len(){if levels[i]!=0{continue;}if let Some((z,k))=op(w,i,relations){if z>=w.len(){continue;}let(Some(a),Some(b))=(predicate_operand(&w[..i],projection,row,depth+1),predicate_operand(&w[z..],projection,row,depth+1))else{continue;};let sa=&a["shape"];let sb=&b["shape"];let equality=matches!(k.as_str(),"eq"|"ne");let structural=equality&&matches!(sa["kind"].as_str(),Some("array"|"record"))&&same_shape(sa,sb)&&same_shape(sb,sa);if !structural&&((!equality&&!(numeric(sa)&&numeric(sb)))||(!scalar(sa)||!scalar(sb))||(!(numeric(sa)&&numeric(sb))&&sa["kind"]!=sb["kind"])){continue;}candidates.push(json!({"op":"comparison","operator":k,"left":a,"right":b,"shape":{"kind":"boolean"},"sourceSpan":span(w)}));}}
 if candidates.len()==1{return candidates.pop();}if !candidates.is_empty(){return None;}
 let p=predicate_operand(w,projection,row,depth+1)?;(p["shape"]["kind"]=="boolean").then_some(p)
}
fn collection_phrase(w:&[Token],projection:&Value,row:Option<&Value>,depth:usize)->Vec<(Value,Option<Value>)>{let mut out=vec![];if let Some(src)=field(w,projection,row){if src["shape"]["kind"]=="array"{out.push((src,None));}}if depth>20{return out;}
 // An ordinary modifier may denote an actual typed element property,
 // not a distinct collection name. Only an independently bound Boolean
 // property is admitted; ambiguous alternate collections remain unresolved.
 for i in 1..w.len(){if let Some(src)=field(&w[i..],projection,row){if src["shape"]["kind"]!="array"{continue;}if let Some(p)=predicate(&w[..i],projection,&src["shape"]["items"],depth+1){out.push((src,Some(p)));}}}out}
fn aggregate(w:&[Token],projection:&Value,row:Option<&Value>,depth:usize)->Option<Value>{
 let prefixes:&[(&[&str],&str)]=&[(&["number","of"],"count"),(&["count","of"],"count"),(&["length","of"],"length"),(&["size","of"],"length"),(&["sum","of"],"sum"),(&["total","of"],"sum"),(&["minimum","of"],"min"),(&["maximum","of"],"max"),(&["average","of"],"mean"),(&["mean","of"],"mean"),(&["elements","of"],"select"),(&["items","of"],"select"),(&["values","of"],"select"),(&["any","of"],"any"),(&["every","one","of"],"all"),(&["all","of"],"all"),(&["each","of"],"select"),(&["count"],"count"),(&["counting"],"count"),(&["sum"],"sum"),(&["summing"],"sum"),(&["average"],"mean"),(&["averaging"],"mean"),(&["filter"],"select"),(&["filtering"],"select"),(&["select"],"select"),(&["selecting"],"select")];
 let (start,kind)=op(w,0,prefixes)?;let rest=trim(&w[start..]);if rest.is_empty(){return None;}
 let mut candidates=vec![];
 for cut in 1..=rest.len(){if cut<rest.len()&&!matches!(rest[cut].word.as_str(),"where"|"whose"|"with"|"satisfying"|"matching"){continue;}
  // Direct collection reference or projected element field over a named
  // source collection. The split must uniquely bind both declared roles.
  let mut sources=collection_phrase(&rest[..cut],projection,row,depth+1).into_iter().map(|(src,filter)|(src,None,filter)).collect::<Vec<_>>();
  for i in 1..cut{if !matches!(rest[i].word.as_str(),"of"|"in"|"from"|"across"){continue;}for(src,filter)in collection_phrase(&rest[i+1..cut],projection,row,depth+1){if let Some((path,shape))=binding(&rest[..i],&src["shape"]["items"]){sources.push((src,Some(json!({"op":"row-field","path":path,"shape":shape})),filter));}}}
  for(src,project,implicit)in sources{let item=&src["shape"]["items"];let trailing=if cut<rest.len(){let Some(f)=predicate(&rest[cut+1..],projection,item,depth+1)else{continue;};Some(f)}else{None};let filter=match(implicit,trailing){(Some(a),Some(b))=>Some(json!({"op":"logic-and","left":a,"right":b,"shape":{"kind":"boolean"}})),(a,None)|(None,a)=>a};
   let value_ty=project.as_ref().map(|p|&p["shape"]).unwrap_or(item);
   let shape=match kind.as_str(){"count"|"length"=>{if project.is_some()||kind=="length"&&filter.is_some(){continue;}json!({"kind":"integer"})},"any"|"all"=>{if project.is_some()||filter.is_none(){continue;}json!({"kind":"boolean"})},"sum"|"min"|"max"=>{if !numeric(value_ty){continue;}if integer(value_ty){json!({"kind":"integer"})}else{json!({"kind":"number"})}},"mean"=>{if !numeric(value_ty){continue;}json!({"kind":"number"})},"select"=>json!({"kind":"array","items":value_ty}),_=>continue};
   candidates.push(json!({"op":"collection-result","operator":kind,"collection":src,"projection":project,"predicate":filter,"shape":shape,"sourceSpan":span(w)}));
  }
 }
 candidates.sort_by_key(|v|v.to_string());candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn expression_in(w:&[Token],projection:&Value,row:Option<&Value>,depth:usize)->Option<Value>{
 if depth>20||w.is_empty(){return None;}let w=trim(w);if w.is_empty(){return None;}let levels=group_levels(w)?;if let Some(inner)=grouped_inner(w){return expression_in(inner,projection,row,depth+1);}
 // Word-form precedence and left association are preserved; an unsupported
 // ambiguous phrase is not silently shortened or fitted to observed values.
 for ops in [&[(&["plus"][..],"add"),(&["minus"][..],"subtract")][..],&[(&["multiplied","by"][..],"multiply"),(&["times"][..],"multiply"),(&["divided","by"][..],"divide")][..]]{
  for i in (1..w.len()).rev(){if levels[i]!=0{continue;}if let Some((z,k))=op(w,i,ops){let(Some(a),Some(b))=(expression_in(&w[..i],projection,row,depth+1),expression_in(&w[z..],projection,row,depth+1))else{continue;};let shape=result_type(&a["shape"],&b["shape"],&k)?;return Some(json!({"op":"numeric-result","operator":k,"left":a,"right":b,"shape":shape,"sourceSpan":span(w)}));}}
 }
 if let Some(a)=aggregate(w,projection,row,depth){return Some(a);}
 field(w,projection,row)
}
fn expression(w:&[Token],projection:&Value,depth:usize)->Option<Value>{expression_in(w,projection,None,depth)}
pub(super) fn value_for_shape(w:&[Token],projection:&Value,result_shape:&Value,row:Option<&Value>,current:Option<&Value>,source:&str,depth:usize)->Option<Value>{if depth>20{return None;}let w=trim(w);if w.is_empty(){return None;}if let Some(current)=current{if let Some(call)=super::owned_callable::derive_nested(w,projection,current,result_shape,row,source,depth+1){return Some(call);}}if result_shape["kind"]=="record"{if let Some(v)=record_expression(w,projection,result_shape,row,current,source,depth+1){return Some(v);}}
 let mut value=if phrase(w,&["whether"]){predicate(&w[1..],projection,row.unwrap_or(&Value::Null),depth+1)?}else{let mut concat=vec![];let mut first=0usize;let mut i=0usize;while i+1<w.len(){if phrase(&w[i..],&["followed","by"]){let v=expression_in(&w[first..i],projection,row,depth+1)?;if v["shape"]["kind"]!="string"{return None;}concat.push(v);first=i+2;i+=2;}else{i+=1;}}if concat.is_empty(){expression_in(w,projection,row,depth+1)?}else{let tail=expression_in(&w[first..],projection,row,depth+1)?;if tail["shape"]["kind"]!="string"{return None;}concat.push(tail);json!({"op":"concat","parts":concat,"shape":{"kind":"string"},"sourceSpan":span(w)})}};
 if value["op"]=="literal"&&super::super::source_projection::matches_value_shape(result_shape,&value["value"]).ok()?{value["shape"]=result_shape.clone();return Some(value);}same_shape(&value["shape"],result_shape).then_some(value)
}
fn field_assignment(w:&[Token],projection:&Value,shape:&Value,row:Option<&Value>,current:Option<&Value>,source:&str,depth:usize)->Option<(String,Value)>{let w=trim(w);let w=if phrase(w,&["field"]){&w[1..]}else{w};let ops:&[(&[&str],&str)]=&[(&["is","equal","to"],"set"),(&["equal","to"],"set"),(&["set","to"],"set"),(&["equals"],"set"),(&["is"],"set")];let mut candidates=vec![];
 for i in 1..w.len(){let Some((z,_))=op(w,i,ops)else{continue;};let Some((path,field_shape))=binding(&w[..i],shape)else{continue;};if path.len()!=1{continue;}if let Some(value)=value_for_shape(&w[z..],projection,&field_shape,row,current,source,depth+1){candidates.push((path[0].clone(),value));}}
 (candidates.len()==1).then(||candidates.remove(0))
}
fn record_fields(w:&[Token],projection:&Value,shape:&Value,row:Option<&Value>,current:Option<&Value>,source:&str,depth:usize,remaining:&mut usize)->Vec<serde_json::Map<String,Value>>{if depth>20||w.is_empty()||*remaining==0{return vec![];}*remaining-=1;let mut out=vec![];if let Some((name,v))=field_assignment(w,projection,shape,row,current,source,depth+1){out.push(serde_json::Map::from_iter([(name,v)]));}
 for i in 1..w.len(){let next=if w[i].word=="and"{i+1}else if source.get(w[i-1].end..w[i].start).is_some_and(|gap|gap.contains(',')){i}else{continue;};if next>=w.len(){continue;}let Some((name,v))=field_assignment(&w[..i],projection,shape,row,current,source,depth+1)else{continue;};for mut z in record_fields(&w[next..],projection,shape,row,current,source,depth+1,remaining){if z.contains_key(&name){continue;}z.insert(name.clone(),v.clone());out.push(z);}}
 out
}
pub(super) fn named_argument_bindings(w:&[Token],projection:&Value,shape:&Value,row:Option<&Value>,current:&Value,source:&str,depth:usize)->Option<serde_json::Map<String,Value>>{if shape["kind"]!="record"{return None;}let declared=shape["fields"].as_object()?;let mut remaining=w.len().saturating_mul(w.len()).max(1);let mut candidates=record_fields(w,projection,shape,row,Some(current),source,depth+1,&mut remaining);candidates.retain(|v|v.len()==declared.len()&&declared.keys().all(|k|v.contains_key(k)));candidates.sort_by_key(|v|json!(v).to_string());candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))}
fn record_expression(w:&[Token],projection:&Value,result_shape:&Value,row:Option<&Value>,current:Option<&Value>,source:&str,depth:usize)->Option<Value>{if depth>20||result_shape["kind"]!="record"{return None;}let w=trim(w);let prefixes=[&["record","with"][..],&["record","containing"][..],&["records","with"][..],&["records","containing"][..],&["object","with"][..],&["objects","with"][..],&["object","containing"][..],&["result","with"][..]];let prefix=prefixes.iter().find(|p|phrase(w,p))?;let mut remaining=w.len().saturating_mul(w.len()).max(1);let mut candidates=record_fields(&w[prefix.len()..],projection,result_shape,row,current,source,depth+1,&mut remaining);let declared=result_shape["fields"].as_object()?;candidates.retain(|v|declared.keys().all(|k|v.contains_key(k)||super::super::source_projection::record_field_optional(result_shape,k)));candidates.sort_by_key(|v|json!(v).to_string());candidates.dedup();if candidates.len()!=1{return None;}Some(json!({"op":"record-result","fields":candidates.remove(0),"shape":result_shape,"sourceSpan":span(w)}))}
fn mapping_sources(w:&[Token],projection:&Value,depth:usize)->Vec<(Value,Option<Value>,Vec<String>)>{let w=trim(w);let mut out=vec![];for cut in 1..=w.len(){if cut<w.len()&&!matches!(w[cut].word.as_str(),"where"|"whose"|"with"|"satisfying"|"matching"){continue;}let mut collections=collection_phrase(&w[..cut],projection,None,depth+1).into_iter().map(|(src,p)|(src,p,vec![])).collect::<Vec<_>>();
  for i in 1..cut{if w[i].word!="in"||i+1>=cut{continue;}let alias=trim(&w[..i]);if alias.len()!=1||!alias[0].word.chars().all(|c|c.is_alphanumeric()||c=='_'){continue;}for(src,p)in collection_phrase(&w[i+1..cut],projection,None,depth+1){collections.push((src,p,vec![alias[0].word.clone()]));}}
  for(src,implicit,aliases)in collections{let mut shape=src["shape"]["items"].clone();if let Some(o)=shape.as_object_mut(){o.insert("$originalRowAliases".into(),json!(aliases));}let trailing=if cut<w.len(){let Some(p)=predicate(&w[cut+1..],projection,&shape,depth+1)else{continue;};Some(p)}else{None};let filter=match(implicit,trailing){(Some(a),Some(b))=>Some(json!({"op":"logic-and","left":a,"right":b,"shape":{"kind":"boolean"}})),(a,None)|(None,a)=>a};out.push((src,filter,aliases));}}
 out
}
fn mapped_collection(w:&[Token],projection:&Value,result_shape:&Value,current:&Value,source:&str,depth:usize)->Option<Value>{if depth>20||result_shape["kind"]!="array"{return None;}let w=trim(w);let mut candidates=vec![];let mut pairs=vec![];
 // A result-oriented clause binds its generated projection to the exact
 // original source collection and current element, not an arbitrary
 // matching interface or historical generated example family.
 for i in 1..w.len(){if phrase(&w[i..],&["for","each"])||phrase(&w[i..],&["for","every"]){if i+2<w.len(){let result=trim(&w[..i]);let result=if phrase(result,&["list","of"])||phrase(result,&["array","of"])||phrase(result,&["sequence","of"]){&result[2..]}else{result};pairs.push((result,&w[i+2..]));}}}
 if phrase(w,&["map","each"])||phrase(w,&["mapping","each"]){for i in 3..w.len(){if w[i].word=="to"&&i+1<w.len(){pairs.push((&w[i+1..],&w[2..i]));}}}
 for(project,collection)in pairs{for(src,filter,aliases)in mapping_sources(collection,projection,depth+1){if result_shape.get("length").is_some()&&(filter.is_some()||result_shape["length"]!=src["shape"]["length"]){continue;}let mut item=src["shape"]["items"].clone();if let Some(o)=item.as_object_mut(){o.insert("$originalRowAliases".into(),json!(aliases));}let Some(value)=value_for_shape(project,projection,&result_shape["items"],Some(&item),Some(current),source,depth+1)else{continue;};candidates.push(json!({"op":"collection-result","operator":"select","collection":src,"projection":value,"predicate":filter,"shape":result_shape,"sourceSpan":span(w),"actualOriginalMappedElementRoles":aliases}));}}
 candidates.sort_by_key(|v|v.to_string());candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
fn order_key(w:&[Token],item:&Value)->Option<(Value,bool)>{let w=trim(w);if w.is_empty(){return None;}let mut end=w.len();let descending=if end>=2&&phrase(&w[end-2..],&["highest","first"]){end-=2;true}else if end>=2&&phrase(&w[end-2..],&["lowest","first"]){end-=2;false}else if matches!(w[end-1].word.as_str(),"ascending"|"descending"){end-=1;w[end].word=="descending"}else{return None;};let field=trim(&w[..end]);let(path,shape)=if field.len()==1&&matches!(field[0].word.as_str(),"value"|"values"|"element"|"elements")&&numeric(item){(vec![],item.clone())}else{binding(field,item)?};if !numeric(&shape){return None;}Some((json!({"op":"row-field","path":path,"shape":shape,"sourceSpan":span(field)}),descending))}
fn order_keys(w:&[Token],item:&Value)->Option<Vec<Value>>{let mut start=0;let mut keys=vec![];let mut i=0;while i+1<w.len(){if phrase(&w[i..],&["then","by"]){let(key,descending)=order_key(&w[start..i],item)?;keys.push(json!({"expression":key,"descending":descending}));start=i+2;i+=2;}else{i+=1;}}let(key,descending)=order_key(&w[start..],item)?;keys.push(json!({"expression":key,"descending":descending}));Some(keys)}
fn ordering_expression(w:&[Token],projection:&Value,result_shape:&Value)->Option<Value>{if result_shape["kind"]!="array"{return None;}let w=trim(w);let mut candidates=vec![];for i in 1..w.len(){let marker=if phrase(&w[i..],&["sorted","by"])||phrase(&w[i..],&["ordered","by"]){2}else if w.first().is_some_and(|t|matches!(t.word.as_str(),"top"|"bottom"|"sort"))&&w[i].word=="by"{1}else{continue;};if i+marker>=w.len(){continue;}
  let mut sources=vec![];let start=if w.first().is_some_and(|t|t.word=="sort"){1}else{0};let prefix=trim(&w[start..i]);if let Some(src)=field(prefix,projection,None){if src["shape"]["kind"]=="array"{sources.push((src,None,None));}}
  if prefix.first().is_some_and(|t|matches!(t.word.as_str(),"top"|"bottom"|"first")){for split in 2..prefix.len(){let Some(limit)=expression(&prefix[1..split],projection,1)else{continue;};if !integer(&limit["shape"]){continue;}let rest=if prefix[split].word=="of"{&prefix[split+1..]}else{&prefix[split..]};if let Some(src)=field(rest,projection,None){if src["shape"]["kind"]=="array"{let direction=match prefix[0].word.as_str(){"top"=>Some(true),"bottom"=>Some(false),_=>None};sources.push((src,Some(limit),direction));}}}}
  let mut key_words=&w[i+marker..];let mut stable=false;for suffix in [&["preserving","original","order","for","equal","keys"][..],&["keeping","original","order","for","equal","keys"][..],&["with","stable","ties"][..],&["stably"][..]]{if key_words.len()>=suffix.len()&&phrase(&key_words[key_words.len()-suffix.len()..],suffix){key_words=&key_words[..key_words.len()-suffix.len()];stable=true;break;}}
  for(src,limit,implicit)in sources{if !same_shape(&src["shape"]["items"],&result_shape["items"]){continue;}let keys=if let Some(keys)=order_keys(key_words,&src["shape"]["items"]){keys}else if let Some(descending)=implicit{let Some((path,shape))=binding(key_words,&src["shape"]["items"])else{continue;};if !numeric(&shape){continue;}vec![json!({"expression":{"op":"row-field","path":path,"shape":shape},"descending":descending})]}else{continue;};if implicit.is_some_and(|direction|keys.first().is_none_or(|key|key["descending"].as_bool()!=Some(direction))){continue;}if result_shape.get("length").is_some()&&(limit.is_some()||result_shape["length"]!=src["shape"]["length"]){continue;}candidates.push(json!({"op":"ordering-result","collection":src,"keys":keys,"limit":limit,"stableTieOrderExplicit":stable,"shape":result_shape,"sourceSpan":span(w)}));}
 }
 candidates.sort_by_key(|v|v.to_string());candidates.dedup();(candidates.len()==1).then(||candidates.remove(0))
}
pub(super) fn derive(w:&[Token],projection:&Value,result_shape:&Value,current:&Value,source:&str)->Option<Value>{
 let w=trim(w);if let Some(found)=scoped::derive(w,projection,result_shape,source){return Some(found);}if scoped::requires_scoped(w){return None;}if let Some(record)=record_expression(w,projection,result_shape,None,Some(current),source,0){return Some(record);}if let Some(mapped)=mapped_collection(w,projection,result_shape,current,source,0){return Some(mapped);}if let Some(ordered)=ordering_expression(w,projection,result_shape){return Some(ordered);}if phrase(w,&["whether"]){let result=predicate(&w[1..],projection,&Value::Null,0)?;return (result["shape"]["kind"]=="boolean").then_some(result);}
 let result=expression(w,projection,0)?;matches!(result["op"].as_str(),Some("collection-result"|"numeric-result")).then_some(result)
}
fn same_shape(from:&Value,to:&Value)->bool{if to["kind"]=="any"{return true;}if from["kind"]==to["kind"]{if from["kind"]=="array"{return same_shape(&from["items"],&to["items"]);}if from["kind"]=="record"{return from==to;}return true;}to["kind"]=="number"&&numeric(from)||integer(from)&&integer(to)}
pub(super) fn output_shape(expression:&Value,shape:&Value)->bool{matches!(expression["op"].as_str(),Some("scoped-collection-result"|"scoped-recurrence-result"|"conditional-result"|"collection-result"|"numeric-result"|"comparison"|"logic-not"|"logic-and"|"logic-or"|"record-result"|"ordering-result"))&&same_shape(&expression["shape"],shape)}
fn exact_integer(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn integer_value(v:i128)->Option<Value>{i64::try_from(v).ok().map(|n|json!(n)).or_else(||u64::try_from(v).ok().map(|n|json!(n)))}
fn numeric_eval(op:&str,a:&Value,b:&Value)->Option<Value>{
 if let(Some(a),Some(b))=(exact_integer(a),exact_integer(b)){if op!="divide"{return integer_value(match op{"add"=>a.checked_add(b)?,"subtract"=>a.checked_sub(b)?,"multiply"=>a.checked_mul(b)?,_=>return None});}}
 let(a,b)=(a.as_f64()?,b.as_f64()?);let v=match op{"add"=>a+b,"subtract"=>a-b,"multiply"=>a*b,"divide" if b!=0.0=>a/b,_=>return None};v.is_finite().then(||json!(v))
}
fn numeric_order(a:&Value,b:&Value)->Option<std::cmp::Ordering>{if let(Some(a),Some(b))=(exact_integer(a),exact_integer(b)){Some(a.cmp(&b))}else{a.as_f64()?.partial_cmp(&b.as_f64()?)}}
struct EvalContext<'a>{resolver:Option<&'a mut dyn FnMut(&Value,&Value)->Result<Option<Value>,String>>,error:Option<String>,bound:std::collections::BTreeMap<String,Value>}
impl EvalContext<'_>{fn invoke(&mut self,target:&Value,args:&Value)->Option<Value>{if self.error.is_some(){return None;}match self.resolver.as_mut()?(target,args){Ok(v)=>v,Err(e)=>{self.error=Some(e);None}}}}
fn ordered(e:&Value,input:&Value,row:Option<&Value>,depth:usize,ctx:&mut EvalContext<'_>)->Option<Value>{let collection=eval_ctx(&e["collection"],input,row,depth+1,ctx)?;let keys=e["keys"].as_array()?;let mut indexed=vec![];for row in collection.as_array()?{let values=keys.iter().map(|k|eval_ctx(&k["expression"],input,Some(row),depth+1,ctx)).collect::<Option<Vec<_>>>()?;if values.iter().any(|v|!v.is_number()){return None;}indexed.push((row.clone(),values));}
 let compare=|a:&(Value,Vec<Value>),b:&(Value,Vec<Value>)|a.1.iter().zip(&b.1).zip(keys).find_map(|((a,b),k)|{let o=numeric_order(a,b)?;if o.is_eq(){None}else{Some(if k["descending"]==true{o.reverse()}else{o})}}).unwrap_or(std::cmp::Ordering::Equal);indexed.sort_by(|a,b|compare(a,b));
 let limit=if e["limit"].is_null(){indexed.len()}else{usize::try_from(exact_integer(&eval_ctx(&e["limit"],input,row,depth+1,ctx)?)?).ok()?.min(indexed.len())};
 // An unstated tie order is not an output target. Identical elements are
 // indistinguishable; different tied records are admitted only when
 // original stable order is explicit or no selected element is affected.
 if e["stableTieOrderExplicit"]!=true{for i in 1..indexed.len(){if i-1<limit&&compare(&indexed[i-1],&indexed[i]).is_eq()&&indexed[i-1].0!=indexed[i].0{return None;}}}
 Some(json!(indexed.into_iter().take(limit).map(|(v,_)|v).collect::<Vec<_>>()))}
// Independent source-semantics evaluation walks original lexical scopes,
// preserving explicit outer identities and quantifier short-circuit behavior.
// It is not the native candidate program or a reconstructed result label.
fn scoped_eval(e:&Value,input:&Value,row:Option<&Value>,depth:usize,ctx:&mut EvalContext<'_>)->Option<Value>{
 struct Acc{count:i64,value:Value,selected:Option<Value>,items:Vec<Value>}
 fn visit(e:&Value,bindings:&[Value],at:usize,input:&Value,row:Option<&Value>,depth:usize,ctx:&mut EvalContext<'_>,acc:&mut Acc)->Option<bool>{
  if depth>128{return None;}let kind=e["operator"].as_str()?;
  if at==bindings.len(){
   if matches!(kind,"any"|"all"){let predicate=eval_ctx(&e["terminalPredicate"],input,row,depth+1,ctx)?.as_bool()?;acc.value=json!(predicate);return Some(kind=="any"&&predicate||kind=="all"&&!predicate);}
   if kind=="count"{acc.count=acc.count.checked_add(1)?;return Some(false);}
   let value=eval_ctx(&e["projection"],input,row,depth+1,ctx)?;match kind{
    "select"=>acc.items.push(value),
    "sum"|"mean"=>{acc.value=numeric_eval("add",&acc.value,&value)?;acc.count=acc.count.checked_add(1)?;},
    "min"|"max"=>{let replace=if let Some(old)=acc.selected.as_ref(){let order=numeric_order(&value,old)?;if kind=="min"{order.is_lt()}else{order.is_gt()}}else{true};if replace{acc.selected=Some(value);}},
    _=>return None,
   }return Some(false);
  }
  let binding=&bindings[at];let id=binding["bindingId"].as_str()?.to_owned();
  let collection=eval_ctx(&binding["collection"],input,row,depth+1,ctx)?;
  for value in collection.as_array()?{
   if ctx.bound.contains_key(&id){return None;}ctx.bound.insert(id.clone(),value.clone());
   let result=(||{if !binding["predicate"].is_null()&&!eval_ctx(&binding["predicate"],input,row,depth+1,ctx)?.as_bool()?{return Some(false);}visit(e,bindings,at+1,input,row,depth+1,ctx,acc)})();
   ctx.bound.remove(&id);if result?{return Some(true);}
  }Some(false)
 }
 let bindings=e["bindings"].as_array()?;if bindings.is_empty(){return None;}let kind=e["operator"].as_str()?;let mut acc=Acc{count:0,value:if kind=="all"{json!(true)}else if kind=="any"{json!(false)}else{json!(0)},selected:None,items:vec![]};
 visit(e,bindings,0,input,row,depth,ctx,&mut acc)?;
 Some(match kind{"count"=>json!(acc.count),"any"|"all"|"sum"=>acc.value,"select"=>json!(acc.items),"min"|"max"=>acc.selected?,"mean" if acc.count>0=>numeric_eval("divide",&acc.value,&json!(acc.count))?,_=>return None})
}
// Independently interpret the original state recurrence in source order.
// A history carries each actual transition value, including initial only
// if the original objective explicitly requests it.
fn recurrence_eval(e:&Value,input:&Value,row:Option<&Value>,depth:usize,ctx:&mut EvalContext<'_>)->Option<Value>{
 let state_id=e["stateBindingId"].as_str()?.to_owned();let item_id=e["itemBindingId"].as_str()?.to_owned();if state_id==item_id||ctx.bound.contains_key(&state_id)||ctx.bound.contains_key(&item_id){return None;}
 let mut state=eval_ctx(&e["initial"],input,row,depth+1,ctx)?;
 let shape=&e["stateShape"];let valid=|v:&Value|super::super::source_projection::matches_value_shape(shape,v).ok()==Some(true);if !valid(&state){return None;}
 let collection=eval_ctx(&e["collection"],input,row,depth+1,ctx)?;let items=collection.as_array()?;let history=e["resultMode"]=="history";if !history&&e["resultMode"]!="final"{return None;}
 let mut states=Vec::new();if history&&e["includeInitial"]==true{states.push(state.clone());}
 for n in 0..items.len(){let index=if e["reverse"]==true{items.len()-1-n}else{n};ctx.bound.insert(state_id.clone(),state.clone());ctx.bound.insert(item_id.clone(),items[index].clone());let next=eval_ctx(&e["step"],input,row,depth+1,ctx);ctx.bound.remove(&state_id);ctx.bound.remove(&item_id);state=next?;if !valid(&state){return None;}if history{states.push(state.clone());}}
 Some(if history{json!(states)}else{state})
}
fn eval_ctx(e:&Value,input:&Value,row:Option<&Value>,depth:usize,ctx:&mut EvalContext<'_>)->Option<Value>{if depth>128{return None;}match e["op"].as_str()?{
 "owned-call-result"=>{let mut args=serde_json::Map::new();for(name,expression)in e["arguments"].as_object()?{args.insert(name.clone(),eval_ctx(expression,input,row,depth+1,ctx)?);}let args=Value::Object(args);let t=&e["target"];match super::super::source_projection::matches(&t["inputProjection"],&args){Ok(true)=>{},Ok(false)=>return None,Err(e)=>{ctx.error=Some(e);return None;}}let actual=ctx.invoke(t,&args)?;match super::super::source_projection::matches_value_shape(&t["returnProjection"]["shape"],&actual){Ok(true)=>Some(actual),Ok(false)=>None,Err(e)=>{ctx.error=Some(e);None}}},
 "scoped-collection-result"=>scoped_eval(e,input,row,depth,ctx),
 "scoped-recurrence-result"=>recurrence_eval(e,input,row,depth,ctx),
 "conditional-result"=>{let selected=if eval_ctx(&e["predicate"],input,row,depth+1,ctx)?.as_bool()?{"then"}else{"else"};eval_ctx(&e[selected],input,row,depth+1,ctx)},
 "bound-field"=>at_path(ctx.bound.get(e["bindingId"].as_str()?)?,&e["path"]).cloned(),
 "ordering-result"=>ordered(e,input,row,depth,ctx),
 "record-result"=>Some(Value::Object(e["fields"].as_object()?.iter().map(|(k,v)|Some((k.clone(),eval_ctx(v,input,row,depth+1,ctx)?))).collect::<Option<serde_json::Map<String,Value>>>()?)),
 "literal"=>e.get("value").cloned(),"input-field"=>at_path(input,&e["path"]).cloned(),"row-field"=>at_path(row?,&e["path"]).cloned(),
 "array-result"=>Some(json!(e["items"].as_array()?.iter().map(|x|eval_ctx(x,input,row,depth+1,ctx)).collect::<Option<Vec<_>>>()?)),
 "concat"=>{if e["shape"]["kind"]=="array"{let mut out=vec![];for v in e["parts"].as_array()?{let piece=eval_ctx(v,input,row,depth+1,ctx)?;out.extend(piece.as_array()?.iter().cloned());}Some(json!(out))}else{let mut out=String::new();for v in e["parts"].as_array()?{let piece=eval_ctx(v,input,row,depth+1,ctx)?;out.push_str(piece.as_str()?);}Some(json!(out))}},
 "numeric-result"=>numeric_eval(e["operator"].as_str()?,&eval_ctx(&e["left"],input,row,depth+1,ctx)?,&eval_ctx(&e["right"],input,row,depth+1,ctx)?),
 "logic-not"=>Some(json!(!eval_ctx(&e["value"],input,row,depth+1,ctx)?.as_bool()?)),"logic-and"=>{let a=eval_ctx(&e["left"],input,row,depth+1,ctx)?.as_bool()?;Some(json!(a&&eval_ctx(&e["right"],input,row,depth+1,ctx)?.as_bool()?))},"logic-or"=>{let a=eval_ctx(&e["left"],input,row,depth+1,ctx)?.as_bool()?;Some(json!(a||eval_ctx(&e["right"],input,row,depth+1,ctx)?.as_bool()?))},
 "comparison"=>{let a=eval_ctx(&e["left"],input,row,depth+1,ctx)?;let b=eval_ctx(&e["right"],input,row,depth+1,ctx)?;let k=e["operator"].as_str()?;if let(Some(a),Some(b))=(exact_integer(&a),exact_integer(&b)){return Some(json!(match k{"eq"=>a==b,"ne"=>a!=b,"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>return None}));}if a.is_number()&&b.is_number(){let(a,b)=(a.as_f64()?,b.as_f64()?);return Some(json!(match k{"eq"=>a==b,"ne"=>a!=b,"lt"=>a<b,"le"=>a<=b,"gt"=>a>b,"ge"=>a>=b,_=>return None}));}Some(json!(condition(&a,k,&b)))},
 "collection-result"=>{let all=eval_ctx(&e["collection"],input,row,depth+1,ctx)?;let mut values=vec![];let rows=all.as_array()?;let kind=e["operator"].as_str()?;
  for r in rows{let matches=e["predicate"].is_null()||eval_ctx(&e["predicate"],input,Some(r),depth+1,ctx)?.as_bool()?;if matches{if kind=="any"{return Some(json!(true));}values.push(if e["projection"].is_null(){r.clone()}else{eval_ctx(&e["projection"],input,Some(r),depth+1,ctx)?});}else if kind=="all"{return Some(json!(false));}}
  if kind=="any"{return Some(json!(false));}if kind=="all"{return Some(json!(true));}if kind=="count"||kind=="length"{return Some(json!(i64::try_from(values.len()).ok()?));}if kind=="select"{return Some(json!(values));}
  if kind=="min"||kind=="max"{let mut items=values.into_iter();let mut selected=items.next()?;for v in items{let ordering=if let(Some(a),Some(b))=(exact_integer(&v),exact_integer(&selected)){a.cmp(&b)}else{v.as_f64()?.partial_cmp(&selected.as_f64()?)?};if kind=="min"&&ordering.is_lt()||kind=="max"&&ordering.is_gt(){selected=v;}}return Some(selected);}
  if kind=="mean"&&values.is_empty(){return None;}let mut total=json!(0);for v in &values{total=numeric_eval("add",&total,v)?;}if kind=="sum"{Some(total)}else if kind=="mean"{numeric_eval("divide",&total,&json!(values.len()))}else{None}
 },_=>None}}
fn eval(e:&Value,input:&Value,row:Option<&Value>,depth:usize)->Option<Value>{let mut ctx=EvalContext{resolver:None,error:None,bound:Default::default()};eval_ctx(e,input,row,depth,&mut ctx)}
pub(super) fn evaluate(e:&Value,input:&Value)->Option<Value>{eval(e,input,None,0)}
pub(super) fn evaluate_contextual<F>(e:&Value,input:&Value,mut resolve:F)->Result<Option<Value>,String>where F:FnMut(&Value,&Value)->Result<Option<Value>,String>{let mut ctx=EvalContext{resolver:Some(&mut resolve),error:None,bound:Default::default()};let result=eval_ctx(e,input,None,0,&mut ctx);if let Some(error)=ctx.error{Err(error)}else{Ok(result)}}

pub(super) fn contrastive_witnesses(expression:&Value,input:&Value)->Vec<Value>{let mut values=witness::acquire(expression,input);let mut seen=values.iter().map(Value::to_string).collect::<std::collections::BTreeSet<_>>();for v in scoped::contrasts(expression,input){if seen.insert(v.to_string()){values.push(v);}}values}
