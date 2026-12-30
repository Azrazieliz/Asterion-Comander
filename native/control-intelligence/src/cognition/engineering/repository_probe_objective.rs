//! Derive explicit conditional behavioral contracts from original natural
//! objectives and exact typed source fields. Expected observations are
//! derived separately from the original implementation, never fitted to it.
use super::{digest,source_projection};
use serde_json::{json,Value};use std::collections::BTreeSet;
#[path="repository_structured_result_contracts.rs"]mod structured_result;
#[path="repository_owned_callable_requirement.rs"]mod owned_callable;
#[path="original_requirement_relational_witness.rs"]mod relational_witness;
/// Original typed conditions supply the semantics, not candidate predictions.
pub(super) fn construct_condition_witness<F>(shape:&Value,conditions:&[Value],negate:Option<usize>,seed:u64,base:Value,make:F,b:&mut super::transfer_learning::Budget,c:&std::sync::atomic::AtomicBool)->Result<Option<Value>,String>where F:Fn(&Value,u64)->Option<Value>{relational_witness::construct(shape,conditions,negate,seed,base,make,b,c)}
#[derive(Clone,Debug)]
struct Token{word:String,start:usize,end:usize,quoted:Option<String>,structured_literal:Option<Value>}
fn tokens(text:&str)->Vec<Token>{
 let mut out=vec![];let mut iter=text.char_indices().peekable();
 let word_char=|c:char|c.is_alphanumeric()||matches!(c,'_'|'.'|'-'|'$');
 while let Some((i,c))=iter.next(){
  // Explicit JSON examples are one typed objective atom. Parse exact
  // balanced original literal bytes, including nested objects/arrays and
  // escaped string content, rather than flattening them into unrelated
  // words or inventing object fields from the user prose.
  if matches!(c,'{'|'['){
   let mut stack=vec![if c=='{'{'}'}else{']'}];let mut end=i+c.len_utf8();let mut quoted=false;let mut escaped=false;let mut valid=true;
   while let Some((j,x))=iter.next(){end=j+x.len_utf8();
    if quoted{if escaped{escaped=false;}else if x=='\\'{escaped=true;}else if x=='"'{quoted=false;}continue;}
    match x{'"'=>quoted=true,'{' => stack.push('}'),'['=>stack.push(']'),'}'|']'=>{if stack.pop()!=Some(x){valid=false;break;}if stack.is_empty(){break;}},_=>{}}
   }
   let structured_literal=if valid&&stack.is_empty()&&!quoted{serde_json::from_str::<Value>(&text[i..end]).ok().filter(|v|v.is_object()||v.is_array())}else{None};
   out.push(Token{word:if structured_literal.is_some(){"$structured-literal".into()}else{"$unqualified-structured-literal".into()},start:i,end,quoted:None,structured_literal});continue;
  }
  if c=='"'||c=='\''&&!text[..i].chars().next_back().is_some_and(char::is_alphanumeric){
   let mut end=i+c.len_utf8();let mut escaped=false;let mut closed=false;
   while let Some((j,x))=iter.next(){end=j+x.len_utf8();if escaped{escaped=false;continue;}if x=='\\'{escaped=true;continue;}if x==c{closed=true;break;}}
   let value=if closed&&c=='"'{serde_json::from_str::<String>(&text[i..end]).ok()}else if closed{Some(text[i+1..end-1].replace("\\'","'").replace("\\\\","\\"))}else{None};
   out.push(Token{word:"$quoted-literal".into(),start:i,end,quoted:value,structured_literal:None});continue;
  }
  if !word_char(c){continue;}
  let mut end=i+c.len_utf8();
  while let Some(&(j,x))=iter.peek(){if !word_char(x){break;}iter.next();end=j+x.len_utf8();}
  end=text[i..end].trim_end_matches('.').len()+i;
  if end>i{out.push(Token{word:text[i..end].to_lowercase(),start:i,end,quoted:None,structured_literal:None});}
 }
 out
}
/// Parse an actual original typed relation, preserving symbolic operators
/// and explicit grouping omitted by the ordinary documentary lexer. Unknown
/// punctuation remains unresolved instead of changing the owner's equation.
pub(super) fn typed_natural_constraint(text:&str,projection:&Value)->Option<Value>{
 let raw=tokens(text);let mut words=vec![];let mut prior=0;
 let append=|gap:&str,start:usize,out:&mut Vec<Token>|->Option<()>{let mut pos=0;while pos<gap.len(){let ch=gap[pos..].chars().next()?;if ch.is_whitespace(){pos+=ch.len_utf8();continue;}if ch=='.'&&start+gap.len()==text.len()&&gap[pos+1..].trim().is_empty(){return Some(());}let rest=&gap[pos..];let op=[">=","<=","==","!=","+","-","*","/","=",">","<",",","(",")"].into_iter().find(|mark|rest.starts_with(*mark))?;let terms:&[&str]=match op{"+"=>&["plus"],"-"=>&["minus"],"*"=>&["times"],"/"=>&["divided","by"],"="|"=="=>&["equals"],"!="=>&["is","not","equal","to"],">"=>&["is","greater","than"],">="=>&["is","greater","than","or","equal","to"],"<"=>&["is","less","than"],"<="=>&["is","less","than","or","equal","to"],","=>&["and"],"("=>&["("],")"=>&[")"],_=>return None};let a=start+pos;for term in terms{out.push(Token{word:(*term).into(),start:a,end:a+op.len(),quoted:None,structured_literal:None});}pos+=op.len();}Some(())};
 for mut token in raw{append(text.get(prior..token.start)?,prior,&mut words)?;prior=token.end;if token.word=="-"{token.word="minus".into();}words.push(token);}append(text.get(prior..)?,prior,&mut words)?;if words.is_empty(){return None;}structured_result::scoped_constraint(&words,projection).or_else(||if structured_result::requires_scoped_contract(&words){None}else{structured_result::predicate(&words,projection,&Value::Null,0)})
}
fn literal(t:&Token)->Option<Value>{if let Some(value)=&t.structured_literal{return Some(value.clone());}if let Some(value)=&t.quoted{return Some(json!(value));}match t.word.as_str(){"true"=>Some(json!(true)),"false"=>Some(json!(false)),"null"=>Some(Value::Null),"zero"=>Some(json!(0)),"one"=>Some(json!(1)),_=>t.word.parse::<i64>().ok().map(|n|json!(n))}}
fn paths(shape:&Value,prefix:&mut Vec<String>,out:&mut Vec<(Vec<String>,Value)>){
 if shape["kind"]=="record"{if let Some(fields)=shape["fields"].as_object(){for(name,ty)in fields{prefix.push(name.clone());if ty["kind"]=="record"&&source_projection::record_field_optional(shape,name){out.push((prefix.clone(),ty.clone()));}paths(ty,prefix,out);prefix.pop();}}}
 else{out.push((prefix.clone(),shape.clone()));}
}
fn match_field(words:&[Token],start:usize,end:usize,projection:&Value)->Option<(Vec<String>,Value)>{
 let raw=words[start..end].iter().map(|t|t.word.as_str()).collect::<Vec<_>>().join(" ");
 let input=words[start..end].iter().filter(|t|!matches!(t.word.as_str(),"the"|"a"|"an"|"field"|"parameter")).map(|t|t.word.as_str()).collect::<Vec<_>>().join(" ");
 if raw.is_empty(){return None;}
 let mut candidates=vec![];paths(&projection["shape"],&mut vec![],&mut candidates);
 let mut best=vec![];for(path,shape)in candidates{
  let full=path.join(".").to_lowercase();let spaced=path.join(" ").to_lowercase();let tail=path.last()?.to_lowercase();
  let score=if raw==full||raw==spaced{4}else if raw==tail{3}else if !input.is_empty()&&(input==full||input==spaced){2}else if !input.is_empty()&&input==tail{1}else{0};
  if score>0{best.push((score,path,shape));}
 }
 let max=best.iter().map(|v|v.0).max()?;let mut selected=best.into_iter().filter(|v|v.0==max);
 let (_,path,shape)=selected.next()?;if selected.next().is_some(){None}else{Some((path,shape))}
}
fn at_path<'a>(input:&'a Value,path:&Value)->Option<&'a Value>{
 let mut value=input;for key in path.as_array()?{value=value.get(key.as_str()?)?;}Some(value)
}
pub(super) fn condition(actual:&Value,operator:&str,wanted:&Value)->bool{
 match operator{"present"=>true,"absent"=>false,"eq"=>actual==wanted,"ne"=>actual!=wanted,"gt"|"ge"|"lt"|"le"=>{
  let Some((a,b))=actual.as_i64().zip(wanted.as_i64())else{return false;};
  match operator{"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>false}
 },_=>false}
}
pub(super) fn condition_with_source_policy(row:&Value,actual:&Value,wanted:&Value)->bool{
 if row["numericPolicy"]!="finite-ecmascript-number"{return condition(actual,row["operator"].as_str().unwrap_or(""),wanted);}
 let Some((a,b))=actual.as_f64().zip(wanted.as_f64()).filter(|(a,b)|a.is_finite()&&b.is_finite())else{return false;};
 match row["operator"].as_str().unwrap_or(""){"eq"=>a==b,"ne"=>a!=b,"gt"=>a>b,"ge"=>a>=b,"lt"=>a<b,"le"=>a<=b,_=>false}
}
fn source_path_optional(projection:&Value,path:&[String])->bool{
 let mut shape=&projection["shape"];for (i,key) in path.iter().enumerate(){
  if i+1==path.len(){return source_projection::record_field_optional(shape,key);}
  let Some(child)=shape["fields"].get(key.as_str())else{return false;};shape=child;
 }false
}
fn parse_condition(words:&[Token],a:usize,b:usize,projection:&Value)->Option<Value>{
 // Presence is independent of value identity: a present JSON null is not
 // an absent dictionary key. Only an observed optional source lookup can
 // authorize an absent-field witness, not a guessed missing formal.
 if b>=a+3&&words[b-2].word=="is"&&matches!(words[b-1].word.as_str(),"absent"|"missing"|"present"){
  let (path,_)=match_field(words,a,b-2,projection)?;
  let operator=if words[b-1].word=="present"{"present"}else{"absent"};
  if operator=="absent"&&!source_path_optional(projection,&path){return None;}
  return Some(json!({"path":path,"operator":operator,"sourceSpan":[words[a].start,words[b-1].end],"explicitFieldPresenceCondition":true}));
 }
 let options:[(&[&str],&str);12]=[(&["is","not","equal","to"],"ne"),(&["is","not"],"ne"),(&["is","equal","to"],"eq"),(&["equals"],"eq"),(&["is","greater","than"],"gt"),(&["is","less","than"],"lt"),(&["is","at","least"],"ge"),(&["is","at","most"],"le"),(&["greater","than"],"gt"),(&["less","than"],"lt"),(&["is"],"eq"),(&["equals","to"],"eq")];
 let mut found=vec![];
 for i in a+1..b{for (op,kind)in options{
  let rhs=i+op.len();
  if rhs>=b||!op.iter().zip(&words[i..rhs]).all(|(p,t)|*p==t.word){continue;}
  let Some((path,shape))=match_field(words,a,i,projection)else{continue;};
  let finite_ecmascript=projection["sourceLanguage"]=="typescript"&&shape["kind"]=="number";let c_fixed_unsigned=matches!(projection["sourceLanguage"].as_str(),Some("c"|"cpp"))&&shape["kind"]=="unsignedInteger"&&shape["maximum"].as_u64().is_some_and(|n|n<=u32::MAX as u64);
  let literal_value=if rhs+1==b{literal(&words[rhs]).or_else(||if finite_ecmascript{words[rhs].word.parse::<f64>().ok().filter(|n|n.is_finite()).map(|n|json!(n))}else{None})}else{None};
  let mut result=json!({"path":path,"operator":kind,"sourceSpan":[words[a].start,words[b-1].end]});
  if finite_ecmascript{result["numericPolicy"]=json!("finite-ecmascript-number");}
  if let Some(value)=literal_value{
   if !source_projection::matches_value_shape(&shape,&value).ok()?{continue;}
   if !matches!(kind,"eq"|"ne")&&!finite_ecmascript&&!c_fixed_unsigned&&(shape["kind"]!="integer"||!value.is_i64()){continue;}
   result["value"]=value;
  }else{
   let Some((right_path,right_shape))=match_field(words,rhs,b,projection)else{continue;};
   if shape!=right_shape||(!finite_ecmascript&&!c_fixed_unsigned&&!matches!(shape["kind"].as_str(),Some("string"|"boolean"|"integer"))){continue;}
   if !matches!(kind,"eq"|"ne")&&!finite_ecmascript&&!c_fixed_unsigned&&shape["kind"]!="integer"{continue;}
   result["valueExpression"]=json!({"op":"input-field","path":right_path,"shape":right_shape,"sourceSpan":[words[rhs].start,words[b-1].end]});
  }
  found.push(result);
 }}
 if found.len()==1{found.pop()}else{None}
}
pub(super) fn clause_spans(objective:&str)->Vec<(usize,usize)>{
 let mut spans=vec![];let mut start=0;let mut quote=None;let mut escaped=false;let mut brackets=0usize;
 for(i,c)in objective.char_indices(){
  let end=i+c.len_utf8();
  if let Some(q)=quote{if escaped{escaped=false;continue;}if c=='\\'{escaped=true;continue;}if c==q{quote=None;}continue;}
  if c=='"'||c=='\''&&!objective[..i].chars().next_back().is_some_and(char::is_alphanumeric){quote=Some(c);continue;}
  if matches!(c,'{'|'['){brackets=brackets.saturating_add(1);continue;}if matches!(c,'}'|']'){brackets=brackets.saturating_sub(1);continue;}
  if brackets==0&&(matches!(c,';'|'\n')||c=='.'&&objective[end..].chars().next().is_none_or(char::is_whitespace)){
   if start<i{spans.push((start,i));}start=end;
  }
 }
 if start<objective.len(){spans.push((start,objective.len()));}
 spans
}
pub(super) fn derive(objective:&str,entry:&Value,projection:&Value)->Result<Vec<Value>,String>{
 let symbol=entry["symbol"].as_str().ok_or("E_SOURCE: original probe entry symbol")?.to_lowercase();let mut result=vec![];let mut ids=BTreeSet::new();
 for(a,b)in clause_spans(objective){for rule in derive_one(&objective[a..b],a,&symbol,entry,projection,objective)?{
  if ids.insert(rule["id"].as_str().unwrap().to_owned()){result.push(rule);}
 }}Ok(result)
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum LogicalScope{Positive,Necessary,Equivalent,Unless}
struct SourceScope{condition_start:usize,condition_end:usize,expected_start:usize,expected_end:usize,native_role:Option<Value>,logical_scope:LogicalScope,source_exception:Option<Value>,reference_behavior:bool}
/// Exceptional requirements are admitted only for explicit read-only source
/// diagnosis. A bare arbitrary native failure is not a match for a deliberate
/// source-declared reject/raise, and repair fitting is not silently changed.
// Computational action requirements belong to the original project graph,
// not to an existing callable. Their original imperative predicates can
// express the same value algebra without rewriting the owner's sentence to
// an artificial function declaration or introducing example outputs.
fn project_value_verb(verb:&str)->bool{matches!(verb,"return"|"returns"|"produce"|"produces"|"output"|"outputs"|"calculate"|"compute"|"derive"|"determine"|"find"|"count"|"sum"|"average"|"filter"|"select"|"map"|"sort"|"reduce"|"scan"|"accumulate")}
fn project_action_at(w:&[Token])->Option<usize>{let at=w.iter().position(|t|!matches!(t.word.as_str(),"then"|"next"|"finally"|"subsequently"|"also"|"please"))?;project_value_verb(&w.get(at)?.word).then_some(at)}
fn project_condition_action(w:&[Token],source:&str)->Option<(usize,usize)>{
 if !w.first().is_some_and(|t|matches!(t.word.as_str(),"if"|"when"|"unless")){return None;}let mut matches=vec![];for i in 2..w.len(){if !project_value_verb(&w[i].word){continue;}if w[i-1].word=="then"{matches.push((i-1,i));}else if source.get(w[i-1].end..w[i].start).is_some_and(|gap|gap.contains(',')){matches.push((i,i));}}if matches.len()==1{matches.pop()}else{None}
}
fn project_action_alias(w:&[Token],at:usize,end:usize)->Option<(String,usize)>{
 if !matches!(w.get(at)?.word.as_str(),"calculate"|"compute"|"derive"|"determine"|"find"|"produce"|"output"){return None;}
 let start=at+1+if w.get(at+1).is_some_and(|t|matches!(t.word.as_str(),"the"|"a"|"an")){1}else{0};let marks=(start+1..end).filter(|i|w[*i].word=="as"||w[*i].word=="by"&&w.get(*i+1).is_some_and(|t|matches!(t.word.as_str(),"sum"|"summing"|"count"|"counting"|"average"|"averaging"|"filter"|"filtering"|"select"|"selecting"|"map"|"mapping"))).collect::<Vec<_>>();let [mark]=marks.as_slice()else{return None;};let label=&w[start..*mark];if label.is_empty()||label.iter().any(|t|t.quoted.is_some()||t.structured_literal.is_some()||!t.word.chars().all(|c|c.is_alphanumeric()||c=='_')){return None;}let label=label.iter().map(|t|t.word.as_str()).collect::<Vec<_>>().join("_");if label.chars().next()?.is_numeric()||*mark+1>=end{return None;}Some((label,*mark+1))
}
pub(super) fn project_intrinsic_output_aliases(text:&str)->BTreeSet<String>{let mut labels=BTreeSet::new();for(a,z)in clause_spans(text){let clause=&text[a..z];let w=tokens(clause);let action=project_action_at(&w).map(|at|(at,outer_condition(&w,clause,at+1).unwrap_or(w.len()))).or_else(||project_condition_action(&w,clause).map(|(_,at)|(at,w.len())));let Some((at,end))=action else{continue;};if let Some((label,_))=project_action_alias(&w,at,end){labels.insert(label);}}labels}
fn expected_scope(w:&[Token],at:usize,end:usize,entry:&Value,original:&str)->Option<(usize,Option<Value>,bool)>{
 let verb=w.get(at)?.word.as_str();
 if entry["originalProjectActionRequirement"]==true&&project_value_verb(verb){let start=if let Some((_,start))=project_action_alias(w,at,end){start}else if matches!(verb,"count"|"sum"|"average"|"filter"|"select"|"map"|"sort"|"reduce"|"scan"|"accumulate"){at}else{at+1};if start<end{return Some((start,None,false));}}
 if matches!(verb,"return"|"returns")&&at+1<end{return Some((at+1,None,false));}
 // A source-relative requirement specifies an exact neighboring original
 // input relation, not a guessed literal expected output. This can preserve
 // unrelated guards the original objective never enumerated.
 if w.get(at..at+5).is_some_and(|v|v.iter().map(|t|t.word.as_str()).eq(["behave","the","same","as","when"]))&&at+5<end{return Some((at+5,None,true));}
 if entry["diagnosticExceptionalContracts"]!=true{return None;}
 if matches!(verb,"reject"|"rejects")&&at+1==end{return Some((end,Some(json!({"kind":"source-declared-exception"})),false));}
 if matches!(verb,"raise"|"raises")&&at+1<end{
  let constructor=&w[at+1].word;let spelling=original.get(w[at+1].start..w[at+1].end)?;let mut expected=json!({"kind":"source-declared-exception","constructor":constructor,"constructorSourceSpelling":spelling});
  if at+2!=end{if at+4==end&&w[at+2].word=="status"{expected["status"]=literal(&w[at+3]).filter(Value::is_i64)?;}else if at+4==end&&w[at+2].word=="message"{expected["message"]=literal(&w[at+3]).filter(Value::is_string)?;}else if at+5==end&&w[at+2].word=="with"&&w[at+3].word=="message"{expected["message"]=literal(&w[at+4]).filter(Value::is_string)?;}else{return None;}}
  return Some((end,Some(expected),false));
 }None
}
fn inferred_role(role:&[Token],entry:&Value)->Option<Value>{
 let tokens=entry["discoveredSourceRoleTokens"].as_array()?;
 let words=role.iter().map(|t|t.word.as_str()).filter(|t|!matches!(*t,"the"|"a"|"an"|"function"|"method"|"result"|"decision")).collect::<BTreeSet<_>>();
 let overlap=words.iter().filter(|w|tokens.iter().any(|source|source.as_str()==Some(**w))).count();
 if words.is_empty()||overlap==0{return None;}
 Some(json!({"sourceRoleTokens":tokens,"objectiveRoleTokens":words,"matchedTokens":overlap,"roleTokenCount":words.len(),"confirmedMeaningEstablished":false}))
}
fn outer_condition(w:&[Token],original:&str,at:usize)->Option<usize>{
 if !structured_result::recurrence_source_phrase(w){return w.iter().enumerate().skip(at).find(|(_,t)|matches!(t.word.as_str(),"if"|"when"|"unless")).map(|(i,_)|i);}
 let mut nesting=0usize;let mut previous=w.first()?.start;
 for (i,t) in w.iter().enumerate(){for ch in original.get(previous..t.start)?.chars(){if ch=='('{nesting=nesting.checked_add(1)?;}else if ch==')'{nesting=nesting.checked_sub(1)?;}}if i>=at&&nesting==0&&matches!(t.word.as_str(),"if"|"when"|"unless"){return Some(i);}previous=t.end;}
 None
}
fn source_scope(w:&[Token],symbol:&str,entry:&Value,original:&str)->Option<SourceScope>{
 // A spelling inside a condition or descriptive role phrase is not
 // automatically an explicit entry selector. Only its role-boundary
 // occurrence immediately preceding the modal/result verb qualifies.
 let direct=w.iter().enumerate().find_map(|(i,t)|{
  (t.word==symbol&&w.get(i+1).is_some_and(|next|matches!(next.word.as_str(),"must"|"should"|"shall"|"return"|"returns"|"reject"|"rejects"|"raise"|"raises"|"behave"))).then_some(i)
 });
 let doc_direct=if entry["originalProjectActionRequirement"]==true{project_action_at(w)}else if entry["originalDocumentationOwnerBound"]==true&&w.first().is_some_and(|t|matches!(t.word.as_str(),"return"|"returns")||entry["diagnosticExceptionalContracts"]==true&&matches!(t.word.as_str(),"raise"|"raises"|"reject"|"rejects")){Some(0usize)}else{None};
 let Some(condition_word)=outer_condition(w,original,0)else{
  let (at,native_role)=if let Some(at)=doc_direct{(at,None)}else if let Some(at)=direct{
   if at!=0&&!w[..at].iter().all(|t|matches!(t.word.as_str(),"the"|"function"|"method")){return None;}
   (at+1,None)
  }else{
   let j=w.iter().position(|t|matches!(t.word.as_str(),"must"|"should"|"shall"))?;
   (j,Some(inferred_role(&w[..j],entry)?))
  };
  let mut j=at;if w.get(j).is_some_and(|t|matches!(t.word.as_str(),"must"|"should"|"shall")){j+=1;}
  let (expected_start,source_exception,reference_behavior)=expected_scope(w,j,w.len(),entry,original)?;
  if reference_behavior{return None;}
  return Some(SourceScope{condition_start:w.len(),condition_end:w.len(),expected_start,expected_end:w.len(),native_role,logical_scope:LogicalScope::Positive,source_exception,reference_behavior});
 };
 let mut native_role=None;
 let project_preceding=if entry["originalProjectActionRequirement"]==true&&condition_word==0{project_condition_action(w,original)}else{None};
 let (mut condition_start,condition_end,mut result_end,at)=if let Some((end,at))=project_preceding{(1,end,w.len(),at)}else if let Some(at)=doc_direct{if condition_word>at{(condition_word+1,w.len(),condition_word,at)}else{return None;}}else if let Some(at)=direct{
  if condition_word==0&&at>=3{(1,if w.get(at-1).is_some_and(|t|t.word=="then"){at-1}else{at},w.len(),at+1)}
  else if condition_word>at&&(at==0||w[..at].iter().all(|t|matches!(t.word.as_str(),"the"|"function"|"method"))){(condition_word+1,w.len(),condition_word,at+1)}
  else{return None;}
 }else{
  // Entry-role candidates come from original indexed source declarations
  // and paths, never from a rewritten user function-level instruction.
  let Some(j)=w.iter().position(|t|matches!(t.word.as_str(),"must"|"should"|"shall"))else{return None;};
  let (cs,ce,re,role)=if condition_word==0{
   let separator=w[..j].iter().position(|t|t.word=="then").map(|i|(i,i+1)).or_else(||{
    let span=original.get(w[condition_word].end..w[j].start)?;let comma=w[condition_word].end+span.rfind(',')?;
    let role_start=w[..j].iter().position(|t|t.start>comma)?;
    Some((role_start,role_start))
   });
   let Some((end,start))=separator else{return None;};
   (1,end,w.len(),&w[start..j])
  }else if condition_word>j{(condition_word+1,w.len(),condition_word,&w[..j])}else{return None;};
  native_role=Some(inferred_role(role,entry)?);
  (cs,ce,re,j)
 };
 let mut logical_scope=if w[condition_word].word=="unless"{LogicalScope::Unless}else{LogicalScope::Positive};
 if condition_word>at{
  if condition_word>0&&w[condition_word-1].word=="only"&&matches!(w[condition_word].word.as_str(),"if"|"when"){
   logical_scope=LogicalScope::Necessary;result_end=result_end.checked_sub(1)?;
  }else if condition_word>0&&w[condition_word-1].word=="exactly"&&w[condition_word].word=="when"{
   logical_scope=LogicalScope::Equivalent;result_end=result_end.checked_sub(1)?;
  }else if w[condition_word].word=="if"&&w.get(condition_word+1..condition_word+4).is_some_and(|ts|ts.iter().map(|t|t.word.as_str()).eq(["and","only","if"])){
   logical_scope=LogicalScope::Equivalent;condition_start=condition_word+4;
  }
 }
 let mut j=at;if w.get(j).is_some_and(|t|matches!(t.word.as_str(),"must"|"should"|"shall")){j+=1;}
 let (expected_start,source_exception,reference_behavior)=expected_scope(w,j,result_end,entry,original)?;
 if condition_start>=condition_end||(source_exception.is_some()||reference_behavior)&&logical_scope!=LogicalScope::Positive{return None;}
 Some(SourceScope{condition_start,condition_end,expected_start,expected_end:result_end,native_role,logical_scope,source_exception,reference_behavior})
}
pub(super) fn role_score(role:&Value)->(u64,u64){
 if role.is_null(){(1_000_001,0)}else{let matched=role["matchedTokens"].as_u64().unwrap_or(0);let total=role["roleTokenCount"].as_u64().unwrap_or(1).max(1);(matched.saturating_mul(1_000_000)/total,matched)}
}
/// An exact lexical upper bound for this source role, before a typed
/// condition can refine or reject it. It cannot create a contract.
pub(super) fn role_upper_bounds(objective:&str,entry:&Value)->Result<Vec<Value>,String>{
 let symbol=entry["symbol"].as_str().ok_or("E_SOURCE: original probe entry symbol")?.to_lowercase();let mut out=vec![];
 for(a,b)in clause_spans(objective){
  let mut w=tokens(&objective[a..b]);for t in &mut w{t.start+=a;t.end+=a;}
  if let Some(scope)=source_scope(&w,&symbol,entry,objective){
   let span=json!([w[0].start,w.last().unwrap().end]);let score=role_score(&scope.native_role.unwrap_or(Value::Null));
   out.push(json!({"sourceSpan":span,"score":[score.0,score.1]}));
  }
 }Ok(out)
}
fn output_atom(w:&[Token],mut start:usize,end:usize,projection:&Value)->Option<Value>{
 if start>=end{return None;}
 let span=json!([w[start].start,w[end-1].end]);
 if start+1==end{if let Some(value)=literal(&w[start]){return Some(json!({"op":"literal","value":value,"shape":{"kind":super::analysis::scalar_type(&value)},"sourceSpan":span}));}}
 for prefix in [&["the","value","of"][..],&["the","same","value","as"][..],&["value","of"][..]]{
  if w.get(start..start+prefix.len()).is_some_and(|ts|ts.iter().map(|t|t.word.as_str()).eq(prefix.iter().copied())){start+=prefix.len();break;}
 }
 let (path,shape)=match_field(w,start,end,projection)?;
 Some(json!({"op":"input-field","path":path,"shape":shape,"sourceSpan":span}))
}
fn output_expression(w:&[Token],start:usize,end:usize,projection:&Value,result_shape:&Value,entry:&Value,original:&str)->Option<Value>{
 if start>=end{return None;}if let Some(value)=owned_callable::derive(&w[start..end],projection,entry,result_shape,original){return Some(value);}if let Some(value)=structured_result::derive(&w[start..end],projection,result_shape,entry,original){return Some(value);}
 let mut parts=vec![];let mut begin=start;let mut i=start;
 while i+1<end{
  if w[i].word=="followed"&&w[i+1].word=="by"{
   let part=output_atom(w,begin,i,projection)?;if part["shape"]["kind"]!="string"{return None;}
   parts.push(part);begin=i+2;i+=2;
  }else{i+=1;}
 }
 if parts.is_empty(){return output_atom(w,start,end,projection);}
 let last=output_atom(w,begin,end,projection)?;if last["shape"]["kind"]!="string"{return None;}parts.push(last);
 Some(json!({"op":"concat","parts":parts,"shape":{"kind":"string"},"sourceSpan":[w[start].start,w[end-1].end]}))
}
/// Shared physical Python source procedure for an original recurrence. The
/// procedure is emitted locally only if the actual derived contract needs
/// it. No import, external state, candidate query or domain engine is used.
pub(super) fn recurrence_source_helper(rules:&[Value],fresh:&str)->String{
 fn contains(v:&Value)->bool{if v["op"]=="scoped-recurrence-result"{return true;}if v["op"]=="literal"{return false;}match v{Value::Object(o)=>o.values().any(contains),Value::Array(a)=>a.iter().any(contains),_=>false}}
 if !rules.iter().any(|r|contains(&r["contract"]["expectedOutputExpression"])){return String::new();}
 format!("def {fresh}_recurrence(step, initial, collection, reverse, history, include_initial):\n    state = initial\n    trace = [state] if history and include_initial else []\n    rows = reversed(collection) if reverse else collection\n    for item in rows:\n        state = step(state, item)\n        if history:\n            trace.append(state)\n    return trace if history else state\n")
}
fn reference_transform(w:&[Token],start:usize,end:usize,projection:&Value)->Option<Value>{
 // Match only exact typed arithmetic displacement of a named input field
 // from another named original field. Preserve every other input byte.
 // "available is one more than required" is an explicit relation, not a
 // manually authored output or hidden business-specific template.
 for i in start+1..end{
  if w[i].word!="is"||i+4>=end{continue;}
  let (target,ty)=match_field(w,start,i,projection)?;if ty["kind"]!="integer"{return None;}
  let amount=literal(&w[i+1])?.as_i64()?;if amount<=0{return None;}
  let direction=match w[i+2].word.as_str(){"more"|"greater"=>1i64,"less"=>-1i64,_=>return None};
  if w[i+3].word!="than"{return None;}
  let (base,base_ty)=match_field(w,i+4,end,projection)?;if base_ty["kind"]!="integer"||base==target{return None;}
  let delta=amount.checked_mul(direction)?;
  return Some(json!({"op":"integer-input-displacement","targetPath":target,"basePath":base,"delta":delta,"allOtherInputFieldsPreserved":true,"referenceIsOriginalSourceObservation":true,"originalReferenceSourceSpan":[w[start].start,w[end-1].end]}));
 }None
}
pub(super) fn reference_input(rule:&Value,input:&Value)->Option<Value>{
 let transform=rule["contract"].get("expectedReferenceObservation")?;
 if transform["op"]!="integer-input-displacement"{return None;}
 let base=at_path(input,&transform["basePath"])?.as_i64()?;
 let value=base.checked_add(transform["delta"].as_i64()?)?;
 let path=transform["targetPath"].as_array()?;let mut result=input.clone();let mut node=&mut result;
 for key in path{node=node.get_mut(key.as_str()?)?;}*node=json!(value);Some(result)
}
fn derive_one(clause:&str,offset:usize,symbol:&str,entry:&Value,projection:&Value,original:&str)->Result<Vec<Value>,String>{
 let mut w=tokens(clause);for t in &mut w{t.start+=offset;t.end+=offset;}
 let Some(SourceScope{condition_start,condition_end,expected_start,expected_end,native_role,logical_scope,source_exception,reference_behavior})=source_scope(&w,symbol,entry,original)else{return Ok(vec![]);};
 let reference=if reference_behavior{let Some(r)=reference_transform(&w,expected_start,expected_end,projection)else{return Ok(vec![]);};Some(r)}else{None};
 let literal_result=if source_exception.is_none()&&reference.is_none()&&expected_end==expected_start+1{literal(&w[expected_start])}else{None};
 let relation=if source_exception.is_none()&&reference.is_none()&&literal_result.is_none(){
  let Some(expression)=output_expression(&w,expected_start,expected_end,projection,&entry["originalReturnShape"],entry,original)else{return Ok(vec![]);};Some(expression)
 }else{None};
 let expected=literal_result.unwrap_or(Value::Null);
 if condition_start==condition_end&&condition_end!=w.len(){return Ok(vec![]);}
 let mut conditions=vec![];let mut begin=condition_start;
 for i in condition_start..condition_end{if w[i].word=="and"{let Some(c)=parse_condition(&w,begin,i,projection)else{return Ok(vec![]);};conditions.push(c);begin=i+1;}}
 if begin<condition_end{let Some(c)=parse_condition(&w,begin,condition_end,projection)else{return Ok(vec![]);};conditions.push(c);}
 // The reference displacement is a distinct source input, not a
 // tautological self-comparison. Require a target equality guard on the
 // same exact typed paths; unrelated constraints remain unconstrained.
 if let Some(r)=&reference{if !conditions.iter().any(|c|c["operator"]=="eq"&&c["path"]==r["targetPath"]&&c["valueExpression"]["path"]==r["basePath"]){return Ok(vec![]);}}
 let a=w[0].start;let b=w.last().unwrap().end;let source=original.get(a..b).ok_or("E_SOURCE: conditional objective span")?;
 let root=asterion_store::persistence::hash(original.as_bytes());
 let mut forms=vec![];
 // The source contract language represents conjunctions. De Morgan's
 // complement is represented by separate one-condition contracts: an
 // independently observed input matching any complement must obey that
 // consequence. Necessary conditions are never confused with sufficient
 // conditions, and an unspecified alternative string is not invented.
 let positive=|| (conditions.clone(),expected.clone(),"explicit original objective consequent");
 if logical_scope==LogicalScope::Positive||logical_scope==LogicalScope::Equivalent{forms.push(positive());}
 let contrary=match logical_scope{
  LogicalScope::Necessary|LogicalScope::Equivalent=>expected.as_bool().map(|b|json!(!b)),
  LogicalScope::Unless=>Some(expected.clone()),
  LogicalScope::Positive=>None
 };
 if let Some(value)=contrary{
  for condition in &conditions{
   let mut negated=condition.clone();
   let op=match condition["operator"].as_str(){Some("eq")=>"ne",Some("ne")=>"eq",Some("gt")=>"le",Some("ge")=>"lt",Some("lt")=>"ge",Some("le")=>"gt",Some("absent")=>"present",Some("present")=>"absent",_=>return Err("E_INVARIANT: original typed condition has no exact logical complement".into())};
   negated["operator"]=json!(op);negated["derivedLogicalPolarity"]=json!(true);
   forms.push((vec![negated],value.clone(),"logical consequence of original condition scope"));
  }
 }
 let mut rules=vec![];let mut stored_entry=entry.clone();if let Some(o)=stored_entry.as_object_mut(){o.remove("originalCallableCatalog");}
 for (conditions,expected,origin) in forms{
  let mut body=json!({"sourceObjectiveSha256":root,"sourceSpan":[a,b],"originalRequirement":source,"entry":stored_entry,"conditions":conditions,"expectedOutput":expected,"expectedOutputOrigin":origin,"independentlyAuthoredTestCases":false});
  if let Some(expression)=&relation{body.as_object_mut().unwrap().remove("expectedOutput");body["expectedOutputExpression"]=expression.clone();body["expectedOutputOrigin"]=json!(if expression["op"]=="concat"{"explicit original typed output composition"}else if matches!(expression["op"].as_str(),Some("scoped-collection-result"|"scoped-recurrence-result"|"conditional-result"|"collection-result"|"numeric-result"|"comparison"|"logic-not"|"logic-and"|"logic-or"|"record-result"|"ordering-result"|"owned-call-result")){"explicit original typed structured or arithmetic output computation"}else{"explicit original input field relation"});}
  if let Some(exception)=&source_exception{body.as_object_mut().unwrap().remove("expectedOutput");body["expectedSourceException"]=exception.clone();body["expectedOutputOrigin"]=json!("explicit original source-declared exceptional outcome requirement");}
  if let Some(reference)=&reference{body.as_object_mut().unwrap().remove("expectedOutput");body["expectedReferenceObservation"]=reference.clone();body["expectedOutputOrigin"]=json!("explicit original source-relative behavioral requirement; output established only by paired exact original computation");}
  if let Some(role)=&native_role{body["inferredSourceRole"]=role.clone();}
  if logical_scope!=LogicalScope::Positive{
   body["logicalScope"]=json!(match logical_scope{LogicalScope::Necessary=>"necessary-not-sufficient",LogicalScope::Equivalent=>"biconditional",LogicalScope::Unless=>"unless-negated-condition",LogicalScope::Positive=>"sufficient"});
   body["oppositeOutputDerivable"]=json!(logical_scope==LogicalScope::Unless||expected.is_boolean());
   body["objectiveConditionsComposedNatively"]=json!(true);
  }
  rules.push(json!({"id":digest("control.source.probe.objective.contract",&body)?,"contract":body}));
 }
 Ok(rules)
}
pub(super) fn expected_matches_shape(rule:&Value,shape:&Value)->bool{
 let body=&rule["contract"];
 if body.get("expectedSourceException").is_some(){return body["entry"]["diagnosticExceptionalContracts"]==true;}
 if body.get("expectedReferenceObservation").is_some(){return true;}
 if let Some(expression)=body.get("expectedOutputExpression"){
  (matches!(expression["op"].as_str(),Some("input-field"|"concat"|"literal"))&&(expression["shape"]==*shape||shape["kind"]=="any"))||structured_result::output_shape(expression,shape)||(expression["op"]=="owned-call-result"&&(expression["shape"]==*shape||shape["kind"]=="any"))
 }else{source_projection::matches_value_shape(shape,&body["expectedOutput"]).unwrap_or(false)}
}
fn evaluate_output(expression:&Value,input:&Value)->Option<Value>{
 match expression["op"].as_str()?{
  "input-field"=>at_path(input,&expression["path"]).cloned(),
  "literal"=>expression.get("value").cloned(),
  "concat"=>{
   let mut output=String::new();for part in expression["parts"].as_array()?{
    let value=evaluate_output(part,input)?;let text=value.as_str()?;output.try_reserve(text.len()).ok()?;output.push_str(text);
   }
   Some(json!(output))
  },
  _=>structured_result::evaluate(expression,input)
 }
}
pub(super) fn expected_for_input(rule:&Value,input:&Value)->Option<Value>{
 let body=&rule["contract"];
 if let Some(expression)=body.get("expectedOutputExpression"){
  evaluate_output(expression,input)
 }else{body.get("expectedOutput").cloned()}
}
fn contains_owned_call(expression:&Value)->bool{if expression["op"]=="owned-call-result"{return true;}match expression{Value::Object(o)=>o.iter().filter(|(k,_)|!matches!(k.as_str(),"shape"|"sourceSpan"|"target")).any(|(_,v)|contains_owned_call(v)),Value::Array(a)=>a.iter().any(contains_owned_call),_=>false}}
pub(super) fn expected_for_input_contextual<F>(rule:&Value,input:&Value,resolve:F)->Result<Option<Value>,String>where F:FnMut(&Value,&Value)->Result<Option<Value>,String>{if let Some(expression)=rule["contract"].get("expectedOutputExpression"){if contains_owned_call(expression){return structured_result::evaluate_contextual(expression,input,resolve);}}Ok(expected_for_input(rule,input))}
pub(super) fn structured_witnesses(rule:&Value,input:&Value)->Vec<Value>{let Some(expression)=rule["contract"].get("expectedOutputExpression")else{return vec![];};structured_result::contrastive_witnesses(expression,input)}
pub(super) fn condition_covers(row:&Value,input:&Value)->bool{
 let actual=at_path(input,&row["path"]);
 if row["operator"]=="absent"{return actual.is_none();}
 if row["operator"]=="present"{return actual.is_some();}
 let Some(actual)=actual else{return false;};
 let wanted=if let Some(expression)=row.get("valueExpression"){if expression["op"]!="input-field"{return false;}at_path(input,&expression["path"])}else{row.get("value")};
 wanted.is_some_and(|value|condition_with_source_policy(row,actual,value))
}
pub(super) fn covers(rule:&Value,input:&Value)->bool{
 rule["contract"]["conditions"].as_array().is_some_and(|conditions|conditions.iter().all(|p|condition_covers(p,input)))
}
pub(super) fn source_declared_exception(probe:&Value)->Option<Value>{
 if probe["state"]!="observed-noncompletion"{return None;}
 let detail=probe["blocker"]["detail"].as_str()?;let code=detail.strip_prefix("E_PREDICATE: PYTHON_DECLARED_RAISE:")?;
 let descriptor:Value=serde_json::from_str(code).ok()?;
 if descriptor["sourceDeclaredExceptionalExit"]!=true||descriptor["ambientConstructorExecuted"]!=false{return None;}Some(descriptor)
}
pub(super) fn declared_exception_matches(expected:&Value,actual:&Value)->bool{if actual["sourceDeclaredExceptionalExit"]!=true||actual["ambientConstructorExecuted"]!=false{return false;}let constructor=expected["constructor"].as_str().is_none_or(|name|actual["constructor"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(name))||actual["actualOriginalSourceExceptionIdentity"]["symbol"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(name)));let status=expected["status"].as_i64().is_none_or(|value|actual["arguments"][0].as_i64().or_else(||actual["keywords"]["status_code"].as_i64())==Some(value));let message=expected["message"].as_str().is_none_or(|value|actual["arguments"][0].as_str()==Some(value)||actual["keywords"]["message"].as_str()==Some(value));constructor&&status&&message}
pub(super) fn assess(rules:&[Value],probe:&Value)->Vec<Value>{
 let mut observed=vec![];
 for rule in rules{
  if covers(rule,&probe["input"]){
   if let Some(expected)=rule["contract"].get("expectedSourceException"){
    let actual=source_declared_exception(probe);let matched=actual.as_ref().is_some_and(|a|declared_exception_matches(expected,a));
    observed.push(json!({"contractId":rule["id"],"expectedSourceException":expected,"observedSourceException":actual,"nativeOutcomeState":probe["state"],"matched":matched,"sourceRequirementDerived":true,"independentRuntimeExceptionIdentityEstablished":false}));continue;
   }
   let Some(expected)=expected_for_input(rule,&probe["input"])else{continue;};
   let matched=probe["state"]=="observed-completion"&&probe["output"]==expected;
   observed.push(json!({"contractId":rule["id"],"expected":expected,"observed":probe["output"],"matched":matched,"sourceRequirementDerived":true,"inputDependentExpectedValue":rule["contract"].get("expectedOutputExpression").is_some()}));
  }
 }
 observed
}

#[cfg(test)]mod logical_scope_tests{
 use super::*;
 fn projection()->Value{json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"a":{"kind":"boolean"},"b":{"kind":"boolean"}},"additional":false}})}
 fn entry()->Value{json!({"symbol":"gate","discoveredSourceRoleTokens":["signal","boundary"]})}
 #[test]fn iff_derives_complement_but_only_if_does_not_invent_sufficiency(){
  let p=projection();let e=entry();
  let iff=derive("The signal boundary must return true if and only if a is true and b is true.",&e,&p).unwrap();assert_eq!(iff.len(),3);
  assert_eq!(iff.iter().filter(|r|r["contract"]["expectedOutput"]==true).count(),1);
  let only=derive("The signal boundary must return true only if a is true and b is true.",&e,&p).unwrap();assert_eq!(only.len(),2);
  assert!(only.iter().all(|r|r["contract"]["expectedOutput"]==false));
  assert!(only.iter().all(|r|!covers(r,&json!({"a":true,"b":true}))));
  let unless=derive("The signal boundary must return false unless a is true and b is true.",&e,&p).unwrap();assert_eq!(unless.len(),2);
  assert!(unless.iter().any(|r|covers(r,&json!({"a":false,"b":true})))&&unless.iter().all(|r|!covers(r,&json!({"a":true,"b":true}))));
 }
}

#[cfg(test)]mod dataflow_scope_tests{
 use super::*;
 #[test]fn conditional_and_unconditional_result_fields_bind_to_current_input_not_fixed_labels(){
  let shape=json!({"kind":"string"});let p=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"requested":shape,"fallback":shape,"enabled":{"kind":"boolean"}},"additional":false}});
  let e=json!({"symbol":"resolve","discoveredSourceRoleTokens":["workspace","destination"]});
  let rules=derive("The workspace destination must return requested when enabled is true. The workspace destination must return fallback when enabled is false.",&e,&p).unwrap();
  assert_eq!(rules.len(),2);assert!(rules.iter().all(|r|expected_matches_shape(r,&shape)));
  for (enabled,wanted)in [(true,"first"),(false,"second")]{
   let row=json!({"input":{"requested":"first","fallback":"second","enabled":enabled},"output":wanted,"state":"observed-completion"});
   let values=assess(&rules,&row);assert_eq!(values.len(),1);assert_eq!(values[0]["expected"],wanted);assert_eq!(values[0]["matched"],true);
  }
  let single=derive("The workspace destination must return the value of requested.",&e,&p).unwrap();assert_eq!(single.len(),1);
  assert_eq!(single[0]["contract"]["conditions"],json!([]));
  let row=json!({"input":{"requested":"new","fallback":"old","enabled":false},"output":"old","state":"observed-completion"});
  let values=assess(&single,&row);assert_eq!(values[0]["expected"],"new");assert_eq!(values[0]["matched"],false);
  assert!(derive("The workspace destination must return requested when",&e,&p).unwrap().is_empty());
 }
}

#[cfg(test)]mod output_composition_tests{
 use super::*;
 #[test]fn original_quoted_literals_and_typed_data_fields_compose_expected_values(){
  let p=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"prefix":{"kind":"string"},"content":{"kind":"string"}},"additional":false}});
  let e=json!({"symbol":"render","discoveredSourceRoleTokens":["document","caption"]});
  let r=derive("The document caption must return prefix followed by \": \" followed by content.",&e,&p).unwrap();assert_eq!(r.len(),1);
  let exp=&r[0]["contract"]["expectedOutputExpression"];assert_eq!(exp["op"],"concat");assert_eq!(exp["parts"].as_array().unwrap().len(),3);
  assert_eq!(evaluate_output(exp,&json!({"prefix":"a","content":"b"})),Some(json!("a: b")));
  assert!(expected_matches_shape(&r[0],&json!({"kind":"string"})));
  assert!(derive("The document caption must return prefix followed by nonexistent.",&e,&p).unwrap().is_empty());
 }
}

#[cfg(test)]mod relational_condition_tests{
 use super::*;
 #[test]fn declared_conditions_compare_exact_named_source_fields(){
  let shape=json!({"kind":"string"});let p=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"base":shape,"local":shape,"remote":shape},"additional":false}});
  let e=json!({"symbol":"resolve","discoveredSourceRoleTokens":["version","merge"]});
  let rules=derive("The version merge must return remote when local is equal to base and remote is not equal to base.",&e,&p).unwrap();assert_eq!(rules.len(),1);
  let yes=json!({"base":"a","local":"a","remote":"b"});let no=json!({"base":"a","local":"b","remote":"b"});assert!(covers(&rules[0],&yes));assert!(!covers(&rules[0],&no));
  assert_eq!(assess(&rules,&json!({"input":yes,"output":"b","state":"observed-completion"}))[0]["matched"],true);
 }
}
