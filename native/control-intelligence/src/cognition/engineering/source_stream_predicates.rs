//! Closed typed interpretation of original Rust byte/ASCII character folds.
//! Distinguish byte versus character predicates; the latter are lowered only
//! where their non-ASCII truth and index dependence admit UTF-8 lifting.
use std::collections::BTreeMap;
use syn::{Expr,Pat,BinOp,Member,UnOp,parse::{Parse,ParseStream}};
pub(super) type Mask=([bool;256],[bool;256]);
#[derive(Clone,Debug)]pub(super) enum Form{Lit(bool),Len(Op,usize),Found(usize,bool),Not(Box<Form>),And(Box<Form>,Box<Form>),Or(Box<Form>,Box<Form>)}
#[derive(Clone,Copy,Debug)]pub(super) enum Op{Eq,Ne,Lt,Le,Gt,Ge}
impl Op{pub fn test(self,a:usize,b:usize)->bool{match self{Self::Eq=>a==b,Self::Ne=>a!=b,Self::Lt=>a<b,Self::Le=>a<=b,Self::Gt=>a>b,Self::Ge=>a>=b}}pub fn src(self)->&'static str{match self{Self::Eq=>"==",Self::Ne=>"!=",Self::Lt=>"<",Self::Le=>"<=",Self::Gt=>">",Self::Ge=>">="}}}
fn op(o:&BinOp)->Option<Op>{Some(match o{BinOp::Eq(_)=>Op::Eq,BinOp::Ne(_)=>Op::Ne,BinOp::Lt(_)=>Op::Lt,BinOp::Le(_)=>Op::Le,BinOp::Gt(_)=>Op::Gt,BinOp::Ge(_)=>Op::Ge,_=>return None})}
fn un(e:&Expr)->&Expr{match e{Expr::Paren(p)=>un(&p.expr),Expr::Group(p)=>un(&p.expr),_=>e}}
fn path(e:&Expr)->Option<String>{if let Expr::Path(p)=un(e){if p.qself.is_none(){return Some(p.path.get_ident()?.to_string());}}None}
fn name(p:&Pat)->Option<String>{if let Pat::Ident(i)=p{if i.mutability.is_none()&&i.by_ref.is_none()&&i.subpat.is_none(){return Some(i.ident.to_string());}}None}
fn int(e:&Expr)->Option<usize>{if let Expr::Lit(x)=un(e){if let syn::Lit::Int(i)=&x.lit{if matches!(i.suffix(),""|"usize"|"u8"){return i.base10_parse().ok();}}}None}
fn literal_byte(l:&syn::Lit,chars:bool)->Option<u8>{match l{syn::Lit::Char(i)if chars&&i.value().is_ascii()=>Some(i.value()as u8),syn::Lit::Byte(i)if !chars=>Some(i.value()),syn::Lit::Int(n)if !chars&&matches!(n.suffix(),""|"u8")=>n.base10_parse().ok(),_=>None}}
fn symbol(e:&Expr,chars:bool)->Option<u8>{if let Expr::Lit(x)=un(e){literal_byte(&x.lit,chars)}else{None}}
fn single(b:&syn::Block)->Option<&Expr>{match &b.stmts[..]{[syn::Stmt::Expr(e,None)]=>Some(e),_=>None}}
fn meth<'a>(e:&'a Expr,n:&str)->Option<&'a Expr>{if let Expr::MethodCall(m)=un(e){if m.method==n&&m.args.is_empty()&&m.turbofish.is_none(){return Some(&m.receiver);}}None}
fn ascii(n:&str,b:u8)->Option<bool>{Some(match n{"is_ascii_alphanumeric"=>b.is_ascii_alphanumeric(),"is_ascii_alphabetic"=>b.is_ascii_alphabetic(),"is_ascii_digit"=>b.is_ascii_digit(),"is_ascii_lowercase"=>b.is_ascii_lowercase(),"is_ascii_uppercase"=>b.is_ascii_uppercase(),"is_ascii_whitespace"=>b.is_ascii_whitespace(),"is_ascii_punctuation"=>b.is_ascii_punctuation(),"is_ascii_control"=>b.is_ascii_control(),"is_ascii_graphic"=>b.is_ascii_graphic(),"is_ascii_hexdigit"=>b.is_ascii_hexdigit(),"is_ascii"=>b.is_ascii(),_=>return None})}
struct MatchArgs{e:Expr,p:Pat}impl Parse for MatchArgs{fn parse(i:ParseStream)->syn::Result<Self>{let e=i.parse()?;let _:syn::Token![,]=i.parse()?;let p=Pat::parse_multi_with_leading_vert(i)?;if i.peek(syn::Token![,]){let _:syn::Token![,]=i.parse()?;}if !i.is_empty(){return Err(i.error("no shadowed or guarded range matcher"));}Ok(Self{e,p})}}
fn pat(p:&Pat,c:u8,chars:bool)->Option<bool>{match p{Pat::Lit(l)=>literal_byte(&l.lit,chars).map(|v|v==c),Pat::Or(o)=>{let mut hit=false;for p in &o.cases{hit|=pat(p,c,chars)?;}Some(hit)},Pat::Range(r)=>{let lo=symbol(r.start.as_deref()?,chars)?;let hi=symbol(r.end.as_deref()?,chars)?;Some(c>=lo&&match r.limits{syn::RangeLimits::Closed(_)=>c<=hi,_=>c<hi})},_=>None}}
struct Bind<'a>{val:&'a str,idx:Option<&'a str>,chars:bool,allow_matches:bool}
fn scalar(e:&Expr,env:&Bind,b:u8,position:usize)->Option<usize>{if let Some(n)=path(e){if n==env.val{return Some(b.into());}if env.idx==Some(&n){return Some(position);}return None;}symbol(e,env.chars).map(usize::from).or_else(||int(e))}
fn classify(e:&Expr,env:&Bind,b:u8,position:usize)->Option<bool>{match un(e){
 Expr::Lit(k)=>if let syn::Lit::Bool(v)=&k.lit{Some(v.value)}else{None},
 Expr::Block(k)=>classify(single(&k.block)?,env,b,position),
 Expr::Unary(v)if matches!(v.op,UnOp::Not(_))=>Some(!classify(&v.expr,env,b,position)?),
 Expr::If(v)=>{let c=classify(&v.cond,env,b,position)?;let a=classify(single(&v.then_branch)?,env,b,position)?;let d=classify(&v.else_branch.as_ref()?.1,env,b,position)?;Some(if c{a}else{d})},
 Expr::Binary(x)=>{if matches!(x.op,BinOp::And(_)|BinOp::Or(_)){let a=classify(&x.left,env,b,position)?;let d=classify(&x.right,env,b,position)?;return Some(if matches!(x.op,BinOp::And(_)){a&&d}else{a||d});}
   let index=|e:&Expr|path(e).is_some_and(|n|env.idx==Some(n.as_str()));if index(&x.left)||index(&x.right){let o=if index(&x.left){&x.right}else{&x.left};if int(o)!=Some(0){return None;}}
   Some(op(&x.op)?.test(scalar(&x.left,env,b,position)?,scalar(&x.right,env,b,position)?))},
 Expr::MethodCall(m)if m.turbofish.is_none()=>{if m.args.is_empty()&&path(&m.receiver).as_deref()==Some(env.val){return ascii(&m.method.to_string(),b);}
  if m.method=="contains"&&m.args.len()==1{let Expr::Reference(arg)=un(m.args.first()?) else{return None};if path(&arg.expr).as_deref()!=Some(env.val){return None;}let Expr::Range(r)=un(&m.receiver)else{return None};let lo=symbol(r.start.as_deref()?,env.chars)?;let hi=symbol(r.end.as_deref()?,env.chars)?;return Some(b>=lo&&match r.limits{syn::RangeLimits::Closed(_)=>b<=hi,_=>b<hi});}None},
 Expr::Macro(m)if env.allow_matches&&(m.mac.path.is_ident("matches")||m.mac.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>()==["core","matches"]||m.mac.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>()==["std","matches"])=>{let v=syn::parse2::<MatchArgs>(m.mac.tokens.clone()).ok()?;if path(&v.e).as_deref()!=Some(env.val){return None;}pat(&v.p,b,env.chars)},_=>None}}
pub(super) struct Source<'a>{pub arg:&'a str,pub masks:Vec<Mask>,pub allow_matches:bool,pub passes:usize}
impl Source<'_>{fn found(&mut self,mask:Mask,unsafe_empty:bool)->Form{let i=self.masks.iter().position(|v|v==&mask).unwrap_or_else(||{self.masks.push(mask);self.masks.len()-1});Form::Found(i,unsafe_empty)}
 fn sequence(&self,e:&Expr)->Option<bool>{for (method,chars) in [("bytes",false),("chars",true)]{if let Some(owner)=meth(e,method){if path(owner).as_deref()==Some(self.arg){return Some(chars);}}}None}
 pub fn expr(&mut self,e:&Expr,env:&BTreeMap<String,Form>)->Option<Form>{if let Some(p)=path(e){return env.get(&p).cloned();}match un(e){
  Expr::Lit(k)=>if let syn::Lit::Bool(b)=&k.lit{Some(Form::Lit(b.value))}else{None},Expr::Block(k)=>self.block(&k.block,env),
  Expr::Unary(k)if matches!(k.op,UnOp::Not(_))=>Some(Form::Not(Box::new(self.expr(&k.expr,env)?))),
  Expr::Binary(k)=>{if matches!(k.op,BinOp::And(_)|BinOp::Or(_)){let a=Box::new(self.expr(&k.left,env)?);let b=Box::new(self.expr(&k.right,env)?);return Some(if matches!(k.op,BinOp::And(_)){Form::And(a,b)}else{Form::Or(a,b)});}
   if path(meth(&k.left,"len")?).as_deref()!=Some(self.arg){return None;}Some(Form::Len(op(&k.op)?,int(&k.right)?))},
  Expr::MethodCall(m)if m.turbofish.is_none()=>{if m.args.is_empty()&&m.method=="is_empty"&&path(&m.receiver).as_deref()==Some(self.arg){return Some(Form::Len(Op::Eq,0));}
   if m.args.is_empty(){if let Expr::Index(v)=un(&m.receiver){if int(&v.index)!=Some(0)||path(meth(&v.expr,"as_bytes")?).as_deref()!=Some(self.arg){return None;}let mut f=[false;256];for b in 0..256{f[b]=ascii(&m.method.to_string(),b as u8)?;}return Some(self.found((f,[false;256]),true));}return None;}
   if m.args.len()!=1{return None;}let Expr::Closure(c)=un(m.args.first()?)else{return None};if c.inputs.len()!=1||c.asyncness.is_some()||c.capture.is_some()||c.movability.is_some(){return None;}
   let method=m.method.to_string();let(first,all) = match method.as_str(){"all"=>(false,true),"any"=>(false,false),"is_some_and"=>(true,false),_=>return None};let mut recv=m.receiver.as_ref();if first{recv=meth(recv,"next")?;}let indexed=meth(recv,"enumerate");if let Some(inner)=indexed{recv=inner;}let chars=self.sequence(recv)?;let (n,ix)=if indexed.is_some(){let Pat::Tuple(t)=c.inputs.first()?else{return None;};if t.elems.len()!=2{return None;}(name(&t.elems[1])?,Some(name(&t.elems[0])?))}else{(name(c.inputs.first()?)?,None)};
   let env=Bind{val:&n,idx:ix.as_deref(),chars,allow_matches:self.allow_matches};let(mut x,mut y)=([false;256],[false;256]);for j in 0..256{let a=classify(&c.body,&env,j as u8,0)?;let b=classify(&c.body,&env,j as u8,1)?;if chars&&j>=128&&(a||b){return None;}x[j]=if all{!a}else{a};y[j]=!first&&if all{!b}else{b};}self.passes+=1;let hit=self.found((x,y),false);Some(if all{Form::Not(Box::new(hit))}else{hit})},_=>None}}
 pub fn block(&mut self,b:&syn::Block,ctx:&BTreeMap<String,Form>)->Option<Form>{let mut env=ctx.clone();for(i,s)in b.stmts.iter().enumerate(){match s{syn::Stmt::Local(l)=>{let k=name(&l.pat)?;if k==self.arg||env.contains_key(&k){return None;}let init=l.init.as_ref()?;if init.diverge.is_some(){return None;}let f=self.expr(&init.expr,&env)?;f.empty()?;env.insert(k,f);},syn::Stmt::Expr(e,None)if i+1==b.stmts.len()=>return self.expr(e,&env),_=>return None}}None}
}
impl Form{pub fn empty(&self)->Option<bool>{Some(match self{Self::Lit(b)=>*b,Self::Len(o,n)=>o.test(0,*n),Self::Found(_,true)=>return None,Self::Found(_,false)=>false,Self::Not(a)=>!a.empty()?,Self::And(a,b)=>a.empty()?&&b.empty()?,Self::Or(a,b)=>a.empty()?||b.empty()?})}
 pub fn bounds(&self,names:&[usize],arg:&str,upper:bool)->String{match self{Self::Lit(v)=>v.to_string(),Self::Len(o,n)=>format!("({arg}.len() {} {n}usize)",o.src()),Self::Found(i,_)=>{let b=if upper{"(__seen | __remaining)"}else{"__seen"};format!("(({b} & {}u64) != 0)",1u64<<names[*i])},Self::Not(a)=>format!("(!{})",a.bounds(names,arg,!upper)),Self::And(a,b)=>format!("({} && {})",a.bounds(names,arg,upper),b.bounds(names,arg,upper)),Self::Or(a,b)=>format!("({} || {})",a.bounds(names,arg,upper),b.bounds(names,arg,upper))}}
 pub fn enough(&self,names:&[usize],arg:&str)->String{format!("({} == {})",self.bounds(names,arg,false),self.bounds(names,arg,true))}
 pub fn emit(&self,names:&[usize],arg:&str,found:&str)->String{match self{Self::Lit(x)=>x.to_string(),Self::Len(o,n)=>format!("({arg}.len() {} {n}usize)",o.src()),Self::Found(i,_)=>format!("(({found} & {}u64) != 0)",1u64<<names[*i]),Self::Not(a)=>format!("(!{})",a.emit(names,arg,found)),Self::And(a,b)=>format!("({} && {})",a.emit(names,arg,found),b.emit(names,arg,found)),Self::Or(a,b)=>format!("({} || {})",a.emit(names,arg,found),b.emit(names,arg,found))}}
}
