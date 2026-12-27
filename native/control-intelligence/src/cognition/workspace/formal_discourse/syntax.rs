//! Independent source-exact mathematical syntax, with a byte span on every
//! literal, symbol and operation. Projection only changes mathematical
//! notation (e.g. superscript characters), not source meaning or variables.
use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub(super) enum Kind{Name,Number,Operator,Relation,Open,Close,Separator,Other,Infinity,Integral,Superscript}
#[derive(Clone,Debug)]pub(super) struct Token{pub kind:Kind,pub source:String,pub normalized:String,pub span:[usize;2]}
fn superscript(c:char)->Option<char>{Some(match c{'⁰'=>'0','¹'=>'1','²'=>'2','³'=>'3','⁴'=>'4','⁵'=>'5','⁶'=>'6','⁷'=>'7','⁸'=>'8','⁹'=>'9','⁻'=>'-','⁺'=>'+',_=>return None})}
pub(super) fn tokenize(text:&str)->Vec<Token>{let chars=text.char_indices().collect::<Vec<_>>();let mut at=0usize;let mut out=Vec::new();while at<chars.len(){let(a,c)=chars[at];if c.is_whitespace(){at+=1;continue;}let mut end=at+1;let mut normalized=c.to_string();let kind=match c{
 '+'|'-'|'−'|'*'|'×'|'/'|'÷'|'^'=>{normalized=match c{'−'=>"-",'×'=>"*",'÷'=>"/",_=>normalized.as_str()}.to_owned();if c=='-'&&chars.get(end).is_some_and(|(_,v)|*v=='>'){end+=1;normalized="→".into();Kind::Relation}else{Kind::Operator}},
 '='|'<'|'>'|'≤'|'≥'|'≠'|'→'=>{normalized=match c{'≤'=>"<=",'≥'=>">=",'≠'=>"!=",_=>normalized.as_str()}.to_owned();if matches!(c,'<'|'>')&&chars.get(end).is_some_and(|(_,v)|*v=='='){end+=1;normalized.push('=');}Kind::Relation},
 '!'=>if chars.get(end).is_some_and(|(_,v)|*v=='='){end+=1;normalized="!=".into();Kind::Relation}else{Kind::Other},
 '('=>Kind::Open,')'=>Kind::Close,','|';'|':'|'['|']'=>Kind::Separator,'∞'=>{normalized="infinity".into();Kind::Infinity},'∫'=>Kind::Integral,
 c if superscript(c).is_some()=>{normalized=superscript(c).unwrap().to_string();while let Some(v)=chars.get(end).and_then(|(_,v)|superscript(*v)){normalized.push(v);end+=1;}Kind::Superscript},
 c if c.is_ascii_digit()||c=='.'&&chars.get(end).is_some_and(|(_,v)|v.is_ascii_digit())=>{while chars.get(end).is_some_and(|(_,v)|v.is_ascii_digit()||*v=='.'&&chars.get(end+1).is_some_and(|(_,n)|n.is_ascii_digit())){normalized.push(chars[end].1);end+=1;}Kind::Number},
 c if c.is_alphabetic()||c=='_'=>{while chars.get(end).is_some_and(|(_,v)|(v.is_alphanumeric()||*v=='_')&&superscript(*v).is_none()){normalized.push(chars[end].1);end+=1;}Kind::Name},_=>Kind::Other};let b=chars.get(end).map_or(text.len(),|(i,_)|*i);out.push(Token{kind,source:text[a..b].to_owned(),normalized,span:[a,b]});at=end;}out}
#[derive(Clone,Debug)]pub(super) struct Formula{pub span:[usize;2],pub source:String,pub projection:String,pub ast:Value,pub variables:Vec<String>,pub operations:usize,pub relation:Option<String>,pub left:Option<Box<Formula>>,pub right:Option<Box<Formula>>}
impl Formula{pub(super) fn receipt(&self)->Value{json!({"exactOriginalByteSpan":self.span,"exactOriginalExpression":self.source,"nativeFormalProjection":self.projection,"actualSourceSyntaxTree":self.ast,"actualOriginalVariableOrder":self.variables,"actualMathematicalOperationCount":self.operations,"originalRelation":self.relation,"left":self.left.as_ref().map(|x|x.receipt()),"right":self.right.as_ref().map(|x|x.receipt())})}}
// Flat source syntax arena and iterative reduction: nested notation is
// constrained by real input/work admission, not a recursive depth or sign
// count. Each original source span survives in a typed node.
#[derive(Clone,Debug)]
enum AstKind{Number(String),Symbol(String),Binary{operator:String,original:Option<[usize;2]>,left:usize,right:usize},Unary{operator:String,original:[usize;2],operand:usize},Power{base:usize,exponent:i32,operator:[usize;2],exponent_span:[usize;2]},Group{content:usize}}
#[derive(Clone,Debug)]struct Ast{kind:AstKind,span:[usize;2],short_symbols:bool}
impl Ast{fn receipt(&self)->Value{let mut result=match &self.kind{
 AstKind::Number(n)=>json!({"kind":"exact-decimal-literal","value":n}),
 AstKind::Symbol(n)=>json!({"kind":"symbol","name":n}),
 AstKind::Binary{operator,original,left,right}=>json!({"kind":"binary-operation","operator":operator,"exactOriginalOperatorSpan":original,"implicitMultiplication":original.is_none(),"leftNode":left,"rightNode":right}),
 AstKind::Unary{operator,original,operand}=>json!({"kind":"unary-operation","operator":operator,"exactOriginalOperatorSpan":original,"operandNode":operand}),
 AstKind::Power{base,exponent,operator,exponent_span}=>json!({"kind":"integer-power","baseNode":base,"exponent":exponent,"exactOriginalOperatorSpan":operator,"exactOriginalExponentSpan":exponent_span}),
 AstKind::Group{content}=>json!({"kind":"group","contentNode":content})
 };result["span"]=json!(self.span);result}}
#[derive(Clone,Debug)]
enum Operator{Open{token:Token,signs:Vec<Token>,base:usize},Binary{token:Token,implicit:bool}}
fn priority(op:&Operator)->u8{match op{Operator::Open{..}=>0,Operator::Binary{token,..}if matches!(token.normalized.as_str(),"+"|"-")=>1,_=>2}}
fn append(arena:&mut Vec<Ast>,kind:AstKind,span:[usize;2],short_symbols:bool)->usize{let id=arena.len();arena.push(Ast{kind,span,short_symbols});id}
fn operation(op:Operator,values:&mut Vec<usize>,arena:&mut Vec<Ast>,operations:&mut usize)->Option<()>{
 let Operator::Binary{token,implicit}=op else{return None};let right=values.pop()?;let left=values.pop()?;let span=[arena[left].span[0],arena[right].span[1]];let short_symbols=arena[left].short_symbols&&arena[right].short_symbols;
 let result=append(arena,AstKind::Binary{operator:token.normalized,original:(!implicit).then_some(token.span),left,right},span,short_symbols);values.push(result);*operations=operations.checked_add(1)?;Some(())
}
fn finish(mut root:usize,signs:Vec<Token>,tokens:&[Token],at:&mut usize,arena:&mut Vec<Ast>,operations:&mut usize)->Option<usize>{
 if let Some(t)=tokens.get(*at).filter(|t|t.kind==Kind::Superscript||t.kind==Kind::Operator&&t.normalized=="^"){
  *at+=1;let(mut exp,end,espan)=if t.kind==Kind::Superscript{(t.normalized.clone(),t.span[1],t.span)}else{
   let paren=tokens.get(*at).is_some_and(|v|v.kind==Kind::Open);let start=tokens.get(*at)?.span[0];if paren{*at+=1;}
   let sign=if tokens.get(*at).is_some_and(|v|v.kind==Kind::Operator&&matches!(v.normalized.as_str(),"+"|"-")){let v=tokens[*at].normalized.clone();*at+=1;v}else{String::new()};
   let digits=tokens.get(*at)?;*at+=1;if digits.kind!=Kind::Number{return None;}
   let end=if paren{let close=tokens.get(*at)?;*at+=1;if close.kind!=Kind::Close{return None;}close.span[1]}else{digits.span[1]};(format!("{sign}{}",digits.normalized),end,[start,end])
  };let exponent=exp.parse::<i32>().ok()?;exp.clear();let span=[arena[root].span[0],end];let short=arena[root].short_symbols;
  root=append(arena,AstKind::Power{base:root,exponent,operator:t.span,exponent_span:espan},span,short);*operations=operations.checked_add(1)?;
 }
 for sign in signs.into_iter().rev(){let span=[sign.span[0],arena[root].span[1]];let short=arena[root].short_symbols;root=append(arena,AstKind::Unary{operator:sign.normalized,original:sign.span,operand:root},span,short);*operations=operations.checked_add(1)?;}
 Some(root)
}
fn projection(arena:&[Ast],root:usize)->Option<String>{
 enum Emit{Node(usize),Text(String)}let mut todo=vec![Emit::Node(root)];let mut text=String::new();
 while let Some(task)=todo.pop(){match task{Emit::Text(v)=>text.push_str(&v),Emit::Node(id)=>match &arena.get(id)?.kind{
  AstKind::Number(v)|AstKind::Symbol(v)=>text.push_str(v),
  AstKind::Binary{operator,left,right,..}=>{todo.push(Emit::Text(")".into()));todo.push(Emit::Node(*right));todo.push(Emit::Text(operator.clone()));todo.push(Emit::Node(*left));todo.push(Emit::Text("(".into()));},
  AstKind::Unary{operator,operand,..}=>{todo.push(Emit::Text(")".into()));todo.push(Emit::Node(*operand));todo.push(Emit::Text(format!("({operator}")));},
  AstKind::Power{base,exponent,..}=>{todo.push(Emit::Text(format!(")^({exponent})")));todo.push(Emit::Node(*base));todo.push(Emit::Text("(".into()));},
  AstKind::Group{content}=>{todo.push(Emit::Text(")".into()));todo.push(Emit::Node(*content));todo.push(Emit::Text("(".into()));}
 }}}Some(text)
}
fn variables(a:&[String],b:&[String])->Vec<String>{let mut out=a.to_vec();for name in b{if !out.contains(name){out.push(name.clone());}}out}
fn scalar(text:&str,tokens:&[Token])->Option<Formula>{
 if tokens.is_empty(){return None;}let mut at=0usize;let mut arena=Vec::<Ast>::new();let mut ops=Vec::<Operator>::new();let mut values=Vec::<usize>::new();let mut vars=Vec::<String>::new();let mut seen=BTreeSet::<String>::new();let mut operations=0usize;let mut expect_operand=true;
 while at<tokens.len(){
  if expect_operand{
   let mut signs=Vec::new();while tokens.get(at).is_some_and(|t|t.kind==Kind::Operator&&matches!(t.normalized.as_str(),"+"|"-")){signs.push(tokens[at].clone());at+=1;}
   let token=tokens.get(at)?.clone();at+=1;
   let id=match token.kind{
    Kind::Open=>{ops.push(Operator::Open{token,signs,base:values.len()});continue;},
    Kind::Number=>{let count=token.normalized.matches('.').count();if count>1||token.normalized.ends_with('.')||!token.normalized.chars().any(|c|c.is_ascii_digit()){return None;}append(&mut arena,AstKind::Number(token.normalized),token.span,true)},
    Kind::Name=>{if seen.insert(token.normalized.clone()){vars.push(token.normalized.clone());}let short=token.normalized.chars().count()==1;append(&mut arena,AstKind::Symbol(token.normalized),token.span,short)},_=>return None
   };
   values.push(finish(id,signs,tokens,&mut at,&mut arena,&mut operations)?);expect_operand=false;
  }else if tokens[at].kind==Kind::Close{
   let end=tokens[at].span[1];at+=1;let(open,signs,base)=loop{match ops.pop()?{Operator::Open{token,signs,base}=>break(token,signs,base),op=>operation(op,&mut values,&mut arena,&mut operations)?}};
   if values.len()!=base+1{return None;}let content=values.pop()?;let short=arena[content].short_symbols;let group=append(&mut arena,AstKind::Group{content},[open.span[0],end],short);values.push(finish(group,signs,tokens,&mut at,&mut arena,&mut operations)?);
  }else{
   let left=*values.last()?;let t=tokens[at].clone();let explicit=t.kind==Kind::Operator&&matches!(t.normalized.as_str(),"+"|"-"|"*"|"/");let implicit=matches!(t.kind,Kind::Name|Kind::Open)&&(arena[left].span[1]==t.span[0]||t.kind==Kind::Open||t.normalized.chars().count()==1&&arena[left].short_symbols);
   if !explicit&&!implicit{return None;}if explicit{at+=1;}
   let token=if explicit{t}else{Token{kind:Kind::Operator,source:String::new(),normalized:"*".into(),span:[arena[left].span[1],t.span[0]]}};
   let op=Operator::Binary{token,implicit};while ops.last().is_some_and(|top|priority(top)>=priority(&op)){operation(ops.pop()?,&mut values,&mut arena,&mut operations)?;}ops.push(op);expect_operand=true;
  }
 }
 if expect_operand{return None;}while let Some(op)=ops.pop(){operation(op,&mut values,&mut arena,&mut operations)?;}if values.len()!=1{return None;}let root=values.pop()?;let span=arena[root].span;
 let mut ast=arena[root].receipt();ast["sourceSyntaxArena"]=json!({"schema":"asterion.control.flat-formal-syntax/1","rootNode":root,"nodes":arena.iter().map(Ast::receipt).collect::<Vec<_>>()});
 Some(Formula{span,source:text.get(span[0]..span[1])?.to_owned(),projection:projection(&arena,root)?,ast,variables:vars,operations,relation:None,left:None,right:None})
}
pub(super) fn formula(text:&str,tokens:&[Token])->Option<Formula>{let relations=tokens.iter().enumerate().filter(|(_,t)|t.kind==Kind::Relation).collect::<Vec<_>>();if relations.is_empty(){if tokens.len()==1&&tokens[0].kind==Kind::Infinity{let t=&tokens[0];return Some(Formula{span:t.span,source:t.source.clone(),projection:t.normalized.clone(),ast:json!({"kind":"infinity","span":t.span}),variables:vec![],operations:0,relation:None,left:None,right:None});}if tokens.len()==2&&tokens[1].kind==Kind::Infinity&&tokens[0].kind==Kind::Operator&&matches!(tokens[0].normalized.as_str(),"+"|"-"){let span=[tokens[0].span[0],tokens[1].span[1]];return Some(Formula{span,source:text.get(span[0]..span[1])?.into(),projection:format!("{}infinity",tokens[0].normalized),ast:json!({"kind":"signed-infinity","sign":tokens[0].normalized,"span":span}),variables:vec![],operations:0,relation:None,left:None,right:None});}return scalar(text,tokens);}
 let [(i,op)]=relations.as_slice()else{return None;};let a=scalar(text,&tokens[..*i])?;let rhs=&tokens[*i+1..];let side=if op.normalized=="→"&&rhs.len()>1{rhs.last().filter(|t|t.kind==Kind::Operator&&matches!(t.normalized.as_str(),"+"|"-"))}else{None};let b=formula(text,if side.is_some(){&rhs[..rhs.len()-1]}else{rhs})?;if b.relation.is_some(){return None;}let span=[a.span[0],side.map_or(b.span[1],|t|t.span[1])];let projection=if op.normalized=="→"{format!("{}→{}{}",a.projection,b.projection,side.map_or("",|t|t.normalized.as_str()))}else{format!("({})-({})",a.projection,b.projection)};Some(Formula{span,source:text.get(span[0]..span[1])?.into(),projection,ast:json!({"kind":"relation","operator":op.normalized,"exactOriginalOperatorSpan":op.span,"left":a.ast,"right":b.ast,"actualOneSidedApproach":side.map(|t|if t.normalized=="+"{"right"}else{"left"}),"exactOriginalOneSidedApproachSpan":side.map(|t|t.span),"span":span}),variables:variables(&a.variables,&b.variables),operations:a.operations+b.operations+1,relation:Some(op.normalized.clone()),left:Some(Box::new(a)),right:Some(Box::new(b))})}
