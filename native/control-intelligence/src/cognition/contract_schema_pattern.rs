//! Original declared regular-language constraints. Compile an admitted
//! regular subset into a Thompson graph; matching does not use backtracking,
//! execute source code, or silently reinterpret unsupported ECMAScript
//! constructs. Unsupported or resource-deferred patterns are unresolved.
use std::collections::BTreeSet;
#[derive(Clone)]enum Member{Literal(char),Range(char,char),Digit,Word,Space,NotDigit,NotWord,NotSpace,Dot}
fn space(c:char)->bool{matches!(c,'\u{0009}'..='\u{000d}'|'\u{0020}'|'\u{00a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')}
fn member(m:&Member,c:char)->bool{match m{Member::Literal(x)=>*x==c,Member::Range(a,b)=>*a<=c&&c<=*b,Member::Digit=>c.is_ascii_digit(),Member::Word=>c.is_ascii_alphanumeric()||c=='_',Member::Space=>space(c),Member::NotDigit=>!c.is_ascii_digit(),Member::NotWord=>!(c.is_ascii_alphanumeric()||c=='_'),Member::NotSpace=>!space(c),Member::Dot=>!matches!(c,'\n'|'\r'|'\u{2028}'|'\u{2029}')}}
#[derive(Clone)]struct Class{members:Vec<Member>,negative:bool}
impl Class{fn matches(&self,c:char)->bool{self.members.iter().any(|m|member(m,c))!=self.negative}}
enum Expr{Empty,Class(Class),Start,End,Seq(Vec<Expr>),Alt(Vec<Expr>),Repeat(Box<Expr>,usize,Option<usize>)}
struct Parser<'a>{chars:Vec<char>,i:usize,work:&'a mut u64}
impl Parser<'_>{
 fn take(&mut self)->Option<char>{if *self.work==0{return None;}*self.work-=1;let c=*self.chars.get(self.i)?;self.i+=1;Some(c)}
 fn peek(&self)->Option<char>{self.chars.get(self.i).copied()}
 fn escape(&mut self)->Option<Member>{Some(match self.take()?{'d'=>Member::Digit,'D'=>Member::NotDigit,'w'=>Member::Word,'W'=>Member::NotWord,'s'=>Member::Space,'S'=>Member::NotSpace,'n'=>Member::Literal('\n'),'r'=>Member::Literal('\r'),'t'=>Member::Literal('\t'),'f'=>Member::Literal('\u{000c}'),'v'=>Member::Literal('\u{000b}'),'x'|'u'=>{let n=if self.chars[self.i-1]=='x'{2}else{4};let mut code=0;for _ in 0..n{code=code*16+self.take()?.to_digit(16)?;}Member::Literal(char::from_u32(code)?)},x if !x.is_ascii_alphanumeric()=>Member::Literal(x),_=>return None})}
 fn class_member(&mut self)->Option<Member>{if self.peek()==Some('\\'){self.take()?;self.escape()}else{Some(Member::Literal(self.take()?))}}
 fn class(&mut self)->Option<Class>{let neg=self.peek()==Some('^');if neg{self.take()?;}let mut members=vec![];while self.peek()!=Some(']'){let a=self.class_member()?;if self.peek()==Some('-')&&self.chars.get(self.i+1).is_some_and(|c|*c!=']'){self.take()?;let b=self.class_member()?;let(Member::Literal(lo),Member::Literal(hi))=(a,b)else{return None;};if hi<lo{return None;}members.push(Member::Range(lo,hi));}else{members.push(a);}}self.take()?;Some(Class{members,negative:neg})}
 fn number(&mut self)->Option<usize>{let mut n=0usize;let mut any=false;while self.peek().is_some_and(|c|c.is_ascii_digit()){n=n.checked_mul(10)?.checked_add(self.take()?.to_digit(10)?as usize)?;any=true;}any.then_some(n)}
 fn atom(&mut self,depth:usize)->Option<Expr>{
  // A finite parser stack reservation; actual expressions exceeding the
  // admitted native stack are deferred rather than reported nonmatching.
  if depth>96{return None;}
  let mut e=match self.take()?{'('=>{if self.peek()==Some('?'){self.take()?;if self.take()? != ':'{return None;}}let e=self.alt(depth+1)?;if self.take()? != ')'{return None;}e},'['=>Expr::Class(self.class()?),'.'=>Expr::Class(Class{members:vec![Member::Dot],negative:false}),'^'=>Expr::Start,'$'=>Expr::End,'\\'=>Expr::Class(Class{members:vec![self.escape()?],negative:false}),')'|'|'|'*'|'+'|'?'|'{'|'}'=>return None,x=>Expr::Class(Class{members:vec![Member::Literal(x)],negative:false})};
  let rep=match self.peek(){Some('*')=>{self.take()?;Some((0,None))},Some('+')=>{self.take()?;Some((1,None))},Some('?')=>{self.take()?;Some((0,Some(1)))},Some('{')=>{self.take()?;let min=self.number()?;let max=if self.peek()==Some(','){self.take()?;if self.peek()==Some('}'){None}else{Some(self.number()?)}}else{Some(min)};if self.take()? != '}'||max.is_some_and(|n|n<min){return None;}Some((min,max))},_=>None};
  if let Some((min,max))=rep{if matches!(e,Expr::Start|Expr::End){return None;}e=Expr::Repeat(Box::new(e),min,max);if self.peek()==Some('?'){self.take()?;}}Some(e)
 }
 fn seq(&mut self,depth:usize)->Option<Expr>{let mut rows=vec![];while self.peek().is_some_and(|c|c!=')'&&c!='|'){rows.push(self.atom(depth)?);}Some(match rows.len(){0=>Expr::Empty,1=>rows.remove(0),_=>Expr::Seq(rows)})}
 fn alt(&mut self,depth:usize)->Option<Expr>{let mut rows=vec![self.seq(depth)?];while self.peek()==Some('|'){self.take()?;rows.push(self.seq(depth)?);}Some(if rows.len()==1{rows.remove(0)}else{Expr::Alt(rows)})}
}
enum Edge{Epsilon(usize),Start(usize),End(usize),Consume(Class,usize)}
struct Graph{edges:Vec<Vec<Edge>>}
impl Graph{
 fn node(&mut self,work:&mut u64)->Option<usize>{if *work<8{return None;}*work-=8;let id=self.edges.len();self.edges.push(vec![]);Some(id)}
 fn add(&mut self,from:usize,to:Edge,work:&mut u64)->Option<()>{if *work==0{return None;}*work-=1;self.edges[from].push(to);Some(())}
 fn build(&mut self,e:&Expr,a:usize,b:usize,work:&mut u64)->Option<()>{match e{
  Expr::Empty=>self.add(a,Edge::Epsilon(b),work),Expr::Start=>self.add(a,Edge::Start(b),work),Expr::End=>self.add(a,Edge::End(b),work),Expr::Class(cl)=>self.add(a,Edge::Consume(cl.clone(),b),work),
  Expr::Seq(rows)=>{let mut start=a;for(i,row)in rows.iter().enumerate(){let end=if i+1==rows.len(){b}else{self.node(work)?};self.build(row,start,end,work)?;start=end;}Some(())},
  Expr::Alt(rows)=>{for row in rows{let start=self.node(work)?;let end=self.node(work)?;self.add(a,Edge::Epsilon(start),work)?;self.build(row,start,end,work)?;self.add(end,Edge::Epsilon(b),work)?;}Some(())},
  Expr::Repeat(row,min,max)=>{let mut start=a;for _ in 0..*min{let end=self.node(work)?;self.build(row,start,end,work)?;start=end;}
   match max{Some(max)=>{for _ in *min..*max{self.add(start,Edge::Epsilon(b),work)?;let end=self.node(work)?;self.build(row,start,end,work)?;start=end;}self.add(start,Edge::Epsilon(b),work)},
    None=>{self.add(start,Edge::Epsilon(b),work)?;let end=self.node(work)?;self.build(row,start,end,work)?;self.add(end,Edge::Epsilon(start),work)}}}
 }}
 fn closure(&self,roots:BTreeSet<usize>,position:usize,len:usize,work:&mut u64)->Option<BTreeSet<usize>>{let mut out=roots;let mut pending=out.iter().copied().collect::<Vec<_>>();while let Some(i)=pending.pop(){for e in &self.edges[i]{if *work==0{return None;}*work-=1;let next=match e{Edge::Epsilon(j)=>Some(*j),Edge::Start(j)if position==0=>Some(*j),Edge::End(j)if position==len=>Some(*j),_=>None};if let Some(j)=next{if out.insert(j){pending.push(j);}}}}Some(out)}
}
pub(super) fn matches(pattern:&str,text:&str,work:&mut u64)->Option<bool>{
 // JSON service schemas use ECMAScript pattern semantics. Supplementary
 // UTF-16 code-unit behavior cannot be inferred from this scalar matcher.
 if pattern.chars().chain(text.chars()).any(|c|c as u32>0xffff){return None;}
 let chars=pattern.chars().collect::<Vec<_>>();if chars.len()as u64>*work{return None;}
 let mut parser=Parser{chars,i:0,work};let tree=parser.alt(0)?;if parser.i!=parser.chars.len(){return None;}
 let work=parser.work;let mut graph=Graph{edges:vec![vec![],vec![]]};graph.build(&tree,0,1,work)?;
 let input=text.chars().collect::<Vec<_>>();let mut active=BTreeSet::new();
 for i in 0..=input.len(){active.insert(0);active=graph.closure(active,i,input.len(),work)?;if active.contains(&1){return Some(true);}if i==input.len(){break;}let mut next=BTreeSet::new();for a in active{for edge in &graph.edges[a]{if *work==0{return None;}*work-=1;if let Edge::Consume(cl,j)=edge{if cl.matches(input[i]){next.insert(*j);}}}}active=next;}
 Some(false)
}
