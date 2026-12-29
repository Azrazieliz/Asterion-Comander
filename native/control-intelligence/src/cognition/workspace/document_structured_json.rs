//! Original JSON structural scanning with exact scalar byte spans.
//! Iterative container stack; JSON numbers are never converted to machine floats.
use super::{Cell,Table,R,check,sha,norm};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

type Row=BTreeMap<String,(Cell,Cell)>;
enum Node{Scalar(Cell),Record(Row),Other}
enum Phase{First,Next,Value,After}
enum Frame{
 Object{start:usize,phase:Phase,keys:BTreeSet<String>,row:Option<Row>,pending:Option<Cell>},
 Array{start:usize,phase:Phase,index:usize,records:Option<Vec<Row>>},
}
struct Scanner<'a>{source:&'a str,at:usize,stack:Vec<Frame>,tables:Vec<Table>,memory:u64,retained:u64,root:&'a str,pin:&'a str,scope:&'a Value,c:&'a AtomicBool}
enum Failure{Syntax,Resource(String)}
type Scan<T>=Result<T,Failure>;
impl From<String> for Failure{fn from(v:String)->Self{Self::Resource(v)}}
impl<'a> Scanner<'a>{
 fn bytes(&self)->&[u8]{self.source.as_bytes()}
 fn peek(&self)->Option<u8>{self.bytes().get(self.at).copied()}
 fn skip(&mut self){while matches!(self.peek(),Some(b' '|b'\t'|b'\r'|b'\n')){self.at+=1;}}
 fn require(&mut self,b:u8)->Scan<()>{if self.peek()!=Some(b){return Err(Failure::Syntax);}self.at+=1;Ok(())}
 fn reserve(&mut self,n:u64)->Scan<()>{self.retained=self.retained.saturating_add(n);if self.retained>self.memory{return Err(Failure::Resource("E_RESOURCE: original JSON structural span inventory".into()));}Ok(())}
 fn scalar_cell(&mut self,start:usize,value:String)->Scan<Cell>{let raw=self.source.get(start..self.at).ok_or(Failure::Syntax)?.to_owned();self.reserve(96u64.saturating_add((raw.len()+value.len())as u64*2))?;Ok(Cell{value,span:[start,self.at],raw})}
 fn string(&mut self)->Scan<Cell>{let start=self.at;if self.peek()!=Some(b'"'){return Err(Failure::Syntax);}let mut it=serde_json::Deserializer::from_str(&self.source[start..]).into_iter::<String>();let Some(Ok(value))=it.next()else{return Err(Failure::Syntax);};self.at=start+it.byte_offset();self.scalar_cell(start,value)}
 fn number(&mut self)->Scan<Cell>{
  let start=self.at;if self.peek()==Some(b'-'){self.at+=1;}
  match self.peek(){Some(b'0')=>self.at+=1,Some(b'1'..=b'9')=>{self.at+=1;while matches!(self.peek(),Some(b'0'..=b'9')){self.at+=1;}},_=>return Err(Failure::Syntax)}
  if self.peek()==Some(b'.'){self.at+=1;let p=self.at;while matches!(self.peek(),Some(b'0'..=b'9')){self.at+=1;}if self.at==p{return Err(Failure::Syntax);}}
  if matches!(self.peek(),Some(b'e'|b'E')){self.at+=1;if matches!(self.peek(),Some(b'+'|b'-')){self.at+=1;}let p=self.at;while matches!(self.peek(),Some(b'0'..=b'9')){self.at+=1;}if self.at==p{return Err(Failure::Syntax);}}
  let exact=self.source[start..self.at].to_owned();self.scalar_cell(start,exact)
 }
 fn literal(&mut self,literal:&str,value:&str)->Scan<Cell>{let start=self.at;if !self.source[start..].starts_with(literal){return Err(Failure::Syntax);}self.at+=literal.len();self.scalar_cell(start,value.into())}
 fn begin(&mut self)->Scan<Option<Node>>{
  check(self.c)?;self.skip();let start=self.at;
  Ok(match self.peek(){
   Some(b'{')=>{self.at+=1;self.reserve(256)?;self.stack.push(Frame::Object{start,phase:Phase::First,keys:BTreeSet::new(),row:Some(BTreeMap::new()),pending:None});None}
   Some(b'[')=>{self.at+=1;self.reserve(256)?;self.stack.push(Frame::Array{start,phase:Phase::First,index:0,records:Some(Vec::new())});None}
   Some(b'"')=>Some(Node::Scalar(self.string()?)),
   Some(b'-'|b'0'..=b'9')=>Some(Node::Scalar(self.number()?)),
   Some(b't')=>Some(Node::Scalar(self.literal("true","true")?)),
   Some(b'f')=>Some(Node::Scalar(self.literal("false","false")?)),
   Some(b'n')=>Some(Node::Scalar(self.literal("null","")?)),
   _=>return Err(Failure::Syntax)
  })
 }
 fn attach(&mut self,node:Node)->Scan<bool>{match self.stack.last_mut(){
  None=>Ok(true),
  Some(Frame::Object{phase,row,pending,..})=>{if !matches!(phase,Phase::Value){return Err(Failure::Syntax);}let Some(key)=pending.take()else{return Err(Failure::Syntax);};match node{Node::Scalar(value)=>{if let Some(row)=row.as_mut(){row.insert(key.value.clone(),(key,value));}},_=>*row=None};*phase=Phase::After;Ok(false)}
  Some(Frame::Array{phase,index,records,..})=>{if !matches!(phase,Phase::First|Phase::Next){return Err(Failure::Syntax);}match node{Node::Record(row)=>{if let Some(records)=records.as_mut(){records.push(row);}},_=>*records=None};*index=index.saturating_add(1);*phase=Phase::After;Ok(false)}
 }}
 fn path_size(&self)->u64{self.stack.iter().map(|f|match f{Frame::Object{pending:Some(key),..}=>128u64.saturating_add((key.raw.len()+key.value.len())as u64*2),_=>128}).fold(0,saturating_add)}
 fn path(&self)->Vec<Value>{self.stack.iter().filter_map(|f|match f{Frame::Object{pending:Some(key),..}=>Some(json!({"containerMemberKey":key.witness()})),Frame::Array{index,..}=>Some(json!({"containerElementOrdinal":index})),_=>None}).collect()}
 fn close(&mut self)->Scan<Node>{match self.stack.pop().ok_or(Failure::Syntax)?{
  Frame::Object{row,..}=>Ok(row.map_or(Node::Other,Node::Record)),
  Frame::Array{start,records,..}=>{if let Some(records)=records.filter(|r|r.len()>=2){
   if let Some((headers,rows))=table_rows(records){let extent=self.path_size().saturating_add(256);self.reserve(extent)?;let path=self.path();let container=json!({"actualOriginalContainerByteSpan":[start,self.at],"actualOriginalContainerSha256":sha(&self.source[start..self.at]),"actualOriginalContainerPath":path,"actualSourceContainerPathUsesExactMemberKeyOrArrayOrdinal":true});self.tables.push(Table{root:self.root.into(),pin:self.pin.into(),scope:self.scope.clone(),format:"json-scalar-record-array",headers,rows,container:Some(container)});}
  }Ok(Node::Other)}
 }}
 fn run(&mut self)->Scan<()> {
  let mut complete=false;
  while !complete{
   check(self.c)?;self.skip();
   let Some(top)=self.stack.last()else{if let Some(value)=self.begin()?{complete=self.attach(value)?;}continue;};
   enum Step{Key,Value,Close(u8),Comma}
   let step=match top{
    Frame::Object{phase,..}=>match phase{Phase::First if self.peek()==Some(b'}')=>Step::Close(b'}'),Phase::First|Phase::Next=>Step::Key,Phase::Value=>Step::Value,Phase::After=>match self.peek(){Some(b'}')=>Step::Close(b'}'),Some(b',')=>Step::Comma,_=>return Err(Failure::Syntax)}},
    Frame::Array{phase,..}=>match phase{Phase::First if self.peek()==Some(b']')=>Step::Close(b']'),Phase::First|Phase::Next=>Step::Value,Phase::After=>match self.peek(){Some(b']')=>Step::Close(b']'),Some(b',')=>Step::Comma,_=>return Err(Failure::Syntax)},Phase::Value=>return Err(Failure::Syntax)}
   };
   match step{
    Step::Key=>{let key=self.string()?;self.skip();self.require(b':')?;let Some(Frame::Object{phase,keys,pending,..})=self.stack.last_mut()else{return Err(Failure::Syntax);};if !keys.insert(key.value.clone()){return Err(Failure::Syntax);}*pending=Some(key);*phase=Phase::Value;}
    Step::Value=>if let Some(value)=self.begin()?{complete=self.attach(value)?;},
    Step::Close(end)=>{self.require(end)?;let node=self.close()?;complete=self.attach(node)?;},
    Step::Comma=>{self.require(b',')?;match self.stack.last_mut(){Some(Frame::Object{phase,..}|Frame::Array{phase,..})=>*phase=Phase::Next,None=>return Err(Failure::Syntax)}}
   }
  }
  self.skip();if self.at!=self.source.len(){return Err(Failure::Syntax);}Ok(())
 }
}
fn saturating_add(a:u64,b:u64)->u64{a.saturating_add(b)}
fn table_rows(records:Vec<Row>)->Option<(Vec<Cell>,Vec<Vec<Cell>>)>{
 let first=records.first()?;if first.len()<2||records.iter().any(|r|r.keys().ne(first.keys())){return None;}
 if first.keys().map(|k|norm(k)).collect::<BTreeSet<_>>().len()!=first.len(){return None;}
 let unique=first.keys().filter(|k|records.iter().all(|r|{let v=&r[*k].1;!v.value.is_empty()})&&records.iter().map(|r|r[*k].1.value.clone()).collect::<BTreeSet<_>>().len()==records.len()).cloned().collect::<Vec<_>>();
 let named=unique.iter().filter(|k|matches!(norm(k).as_str(),"id"|"name"|"label"|"title"|"identifier"|"row"|"item")).collect::<Vec<_>>();
 let textual=unique.iter().filter(|k|records.iter().all(|r|r[*k].1.raw.starts_with('"'))).collect::<Vec<_>>();
 let identity=if named.len()==1{named[0].as_str()}else if named.is_empty()&&textual.len()==1{textual[0].as_str()}else{return None;};
 let keys=std::iter::once(identity.to_owned()).chain(first.keys().filter(|k|k.as_str()!=identity).cloned()).collect::<Vec<_>>();
 let headers=keys.iter().map(|k|first[k].0.clone()).collect();
 let rows=records.into_iter().map(|mut row|keys.iter().map(|k|row.remove(k).unwrap().1).collect()).collect();
 Some((headers,rows))
}
pub(super) fn records(source:&str,root:&str,pin:&str,scope:&Value,memory:u64,c:&AtomicBool)->R<Vec<Table>>{
 let mut s=Scanner{source,at:0,stack:vec![],tables:vec![],memory,retained:0,root,pin,scope,c};
 match s.run(){Ok(())=>{s.tables.sort_by_key(|t|t.container.as_ref().and_then(|v|v["actualOriginalContainerByteSpan"][0].as_u64()).unwrap_or(0));Ok(s.tables)},Err(Failure::Syntax)=>Ok(vec![]),Err(Failure::Resource(e))=>Err(e)}
}

