//! Small bounded XML structural reader for conventional Office XML parts.
//! No DTD, external entities, XInclude or filesystem interpretation.
use std::collections::BTreeMap;
#[derive(Clone,Debug)]
pub(super) struct Node{pub name:String,pub attrs:BTreeMap<String,String>,pub parent:Option<usize>,pub children:Vec<usize>,pub text:String,pub start:usize,pub open_end:usize,pub close_start:usize,pub end:usize,pub self_closing:bool}
pub(super) struct Tree{pub nodes:Vec<Node>,pub root:usize}
pub(super) fn local(name:&str)->&str{name.rsplit(':').next().unwrap_or(name)}
fn fail()->String{"E_ENCODING: unsupported or malformed conventional Office XML".into()}
fn decode(raw:&str)->Result<String,String>{
 let mut out=String::new();let mut tail=raw;
 while let Some(i)=tail.find('&'){out.push_str(&tail[..i]);let end=tail[i+1..].find(';').ok_or_else(fail)?+i+1;let name=&tail[i+1..end];let ch=match name{"amp"=>'&',"lt"=>'<',"gt"=>'>',"quot"=>'"',"apos"=>'\'',_=>{
 let val=if let Some(hex)=name.strip_prefix("#x"){u32::from_str_radix(hex,16).map_err(|_|fail())?}else if let Some(dec)=name.strip_prefix('#'){dec.parse::<u32>().map_err(|_|fail())?}else{return Err(fail());};char::from_u32(val).ok_or_else(fail)?}};
 if !matches!(ch,'\t'|'\r'|'\n')&&(ch<' '||ch=='\u{fffe}'||ch=='\u{ffff}'){return Err(fail());}out.push(ch);tail=&tail[end+1..];
 }out.push_str(tail);Ok(out)
}
pub(super) fn escape(s:&str)->Result<String,String>{
 if s.chars().any(|c|!matches!(c,'\t'|'\r'|'\n')&&(c<' '||c=='\u{fffe}'||c=='\u{ffff}')){return Err(fail());}
 Ok(s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;"))
}
fn tag_end(source:&str,start:usize)->Result<usize,String>{let mut quote=None;for(i,b)in source.as_bytes()[start..].iter().enumerate(){if let Some(q)=quote{if *b==q{quote=None;}}else if *b==b'\''||*b==b'"'{quote=Some(*b);}else if *b==b'>'{return Ok(start+i+1);}else if *b==b'<'{return Err(fail());}}Err(fail())}
fn name(value:&str)->bool{!value.is_empty()&&value.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b':'|b'.'))}
fn open(raw:&str)->Result<(String,BTreeMap<String,String>,bool),String>{
 let raw=raw.trim();let closed=raw.ends_with('/');let raw=if closed{raw[..raw.len()-1].trim_end()}else{raw};let split=raw.find(char::is_whitespace).unwrap_or(raw.len());let tag=&raw[..split];if !name(tag){return Err(fail());}let mut attrs=BTreeMap::new();let mut rest=&raw[split..];
 while !rest.trim().is_empty(){rest=rest.trim_start();let equals=rest.find('=').ok_or_else(fail)?;let key=rest[..equals].trim_end();if !name(key){return Err(fail());}let value=rest[equals+1..].trim_start();let quote=value.as_bytes().first().copied().filter(|b|matches!(*b,b'\''|b'"')).ok_or_else(fail)?;let end=value.as_bytes()[1..].iter().position(|b|*b==quote).ok_or_else(fail)?+1;
 if attrs.insert(key.into(),decode(&value[1..end])?).is_some(){return Err(fail());}rest=&value[end+1..];}
 Ok((tag.into(),attrs,closed))
}
impl Tree{
 pub fn parse(source:&str)->Result<Tree,String>{
 let mut nodes:Vec<Node>=vec![];let mut stack:Vec<usize>=vec![];let mut root=None;let mut i=0;
 while i<source.len(){let Some(rel)=source[i..].find('<')else{let text=decode(&source[i..])?;if let Some(n)=stack.last(){nodes[*n].text.push_str(&text);}else if !text.trim().is_empty(){return Err(fail());}break;};let start=i+rel;let text=decode(&source[i..start])?;if let Some(n)=stack.last(){nodes[*n].text.push_str(&text);}else if !text.trim().is_empty()&&text!="\u{feff}"{return Err(fail());}
  if source[start..].starts_with("<?"){let end=source[start+2..].find("?>").ok_or_else(fail)?+start+4;i=end;continue;}
  if source[start..].starts_with("<!--"){let end=source[start+4..].find("-->").ok_or_else(fail)?+start+7;i=end;continue;}
  if source[start..].starts_with("<![CDATA["){let end=source[start+9..].find("]]>").ok_or_else(fail)?+start+9;let n=*stack.last().ok_or_else(fail)?;nodes[n].text.push_str(&source[start+9..end]);i=end+3;continue;}
  if source[start..].starts_with("<!"){return Err("E_ENCODING: DTD and external entity declarations are not evaluated".into());}
  let end=tag_end(source,start+1)?;let tag=&source[start+1..end-1];
  if let Some(close)=tag.strip_prefix('/'){let index=stack.pop().ok_or_else(fail)?;if nodes[index].name!=close.trim(){return Err(fail());}nodes[index].close_start=start;nodes[index].end=end;}
  else{let(tag,attrs,closed)=open(tag)?;if nodes.len()>=500_000||stack.len()>=64{return Err("E_RESOURCE: conventional XML structure extent".into());}let parent=stack.last().copied();let index=nodes.len();
  if let Some(p)=parent{nodes[p].children.push(index);}else if root.replace(index).is_some(){return Err(fail());}
  nodes.push(Node{name:tag,attrs,parent,children:vec![],text:String::new(),start,open_end:end,close_start:end,end,self_closing:closed});if !closed{stack.push(index);}}
  i=end;
 }
 if !stack.is_empty(){return Err(fail());}Ok(Tree{nodes,root:root.ok_or_else(fail)?})
 }
 pub fn desc(&self,start:usize,which:&str)->Vec<usize>{let mut out=vec![];let mut stack=self.nodes[start].children.iter().rev().copied().collect::<Vec<_>>();while let Some(n)=stack.pop(){if local(&self.nodes[n].name)==which{out.push(n);}stack.extend(self.nodes[n].children.iter().rev().copied());}out}
 pub fn first(&self,start:usize,which:&str)->Option<usize>{self.desc(start,which).into_iter().next()}
 pub fn child(&self,start:usize,which:&str)->Option<usize>{self.nodes[start].children.iter().copied().find(|i|local(&self.nodes[*i].name)==which)}
 pub fn attr(&self,index:usize,key:&str)->Option<&str>{self.nodes[index].attrs.get(key).map(String::as_str)}
 pub fn namespace(&self,index:usize)->Option<&str>{let prefix=self.nodes[index].name.split_once(':').map(|(p,_)|p);let key=prefix.map(|p|format!("xmlns:{p}")).unwrap_or("xmlns".into());let mut at=Some(index);while let Some(i)=at{if let Some(v)=self.attr(i,&key){return Some(v);}at=self.nodes[i].parent;}None}
}
