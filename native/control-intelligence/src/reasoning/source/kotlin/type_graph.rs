//! Exact declared Kotlin type expressions and named source declarations.
//! These are compiler-independent source observations; inferred types,
//! overload dispatch and generated Compose/Android behavior stay unresolved.
use super::*;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone)]
pub(super) struct Header{pub symbol:super::super::Symbol,pub metadata:Value}
fn raw(source:&str,t:&[Token],start:usize,end:usize)->Option<String>{if start>=end{return None;}Some(source.get(t.get(start)?.byte..t.get(end-1)?.end)?.to_owned())}
fn angle_end(t:&[Token],start:usize,end:usize)->Option<usize>{if word(t,start)!="<"{return None;}let mut n=1usize;for i in start+1..end{match word(t,i){"<"=>n+=1,">"=>{n-=1;if n==0{return Some(i);}},_=>{}}}None}
fn type_parameters(t:&[Token],start:usize,end:usize)->BTreeSet<String>{
    let mut names=BTreeSet::new();let mut at=start+1;while at<end{
        while matches!(word(t,at),"in"|"out"|"reified"){at+=1;}
        if let Some(token)=t.get(at).and_then(name){names.insert(token);}
        while at<end&&word(t,at)!=","{if word(t,at)=="<"{if let Some(close)=angle_end(t,at,end){at=close+1;continue;}}at+=1;}
        at+=1;
    }names
}
struct Types<'a>{source:&'a str,t:&'a[Token],ns:&'a Namespace,params:&'a BTreeSet<String>,at:usize,end:usize}
impl Types<'_>{
    fn take(&mut self,w:&str)->bool{if self.at<self.end&&word(self.t,self.at)==w{self.at+=1;true}else{false}}
    fn type_expr(&mut self,depth:usize)->Option<Value>{
        if depth>=256||self.at>=self.end{return None;}let start=self.at;
        let suspend=self.take("suspend");
        let mut value=if self.take("("){
            let mut args=vec![];if !self.take(")"){loop{
                let parameter_name=if self.at+1<self.end&&self.t[self.at].identifier&&word(self.t,self.at+1)==":"{let name=self.t[self.at].word.clone();self.at+=2;Some(name)}else{None};
                let item=self.type_expr(depth+1)?;args.push(json!({"name":parameter_name,"type":item}));
                if self.take(")"){break;}if !self.take(","){return None;}
            }}
            if self.take("-"){if !self.take(">"){return None;}let result=self.type_expr(depth+1)?;json!({"kind":"function","parameters":args,"returnType":result,"suspend":suspend})}
            else if args.len()==1&&!suspend&&args[0]["name"].is_null(){args.remove(0)["type"].clone()}else{return None;}
        }else{
            if suspend{return None;}let first=self.t.get(self.at).and_then(name)?;self.at+=1;let mut written=first;
            while self.at+1<self.end&&word(self.t,self.at)=="."&&self.t[self.at+1].identifier{written.push('.');written.push_str(&self.t[self.at+1].word);self.at+=2;}
            let mut arguments=vec![];if self.take("<"){loop{
                if self.take("*"){arguments.push(json!({"variance":"star"}));}
                else{let variance=if self.take("in"){"in"}else if self.take("out"){"out"}else{"invariant"};arguments.push(json!({"variance":variance,"type":self.type_expr(depth+1)?}));}
                if self.take(">"){break;}if !self.take(","){return None;}
            }}
            let parameter=self.params.contains(&written);let(qualified,resolution)=if parameter{(None,"declared-type-parameter")}else{declared_name(self.ns,&written)};
            json!({"kind":"named","writtenName":written,"qualifiedName":qualified,"resolution":resolution,"typeParameter":parameter,"arguments":arguments})
        };
        // A declared receiver function type, e.g. Scope.(T) -> Unit.
        if self.at+1<self.end&&word(self.t,self.at)=="."&&word(self.t,self.at+1)=="("{
            self.at+=1;let mut function=self.type_expr(depth+1)?;if function["kind"]!="function"{return None;}function["receiver"]=value;value=function;
        }
        let nullable=self.take("?");value["nullable"]=json!(nullable||value["nullable"]==true);
        value["sourceSpelling"]=json!(raw(self.source,self.t,start,self.at)?);value["startByte"]=json!(self.t[start].byte);value["endByte"]=json!(self.t[self.at-1].end);
        value["compilerBindingEstablished"]=json!(false);Some(value)
    }
}
fn declared_type(source:&str,t:&[Token],ns:&Namespace,params:&BTreeSet<String>,at:usize,end:usize)->Option<(Value,usize)>{
    let mut parser=Types{source,t,ns,params,at,end};let value=parser.type_expr(0)?;Some((value,parser.at))
}
fn parameter_rows(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,ns:&Namespace,types:&BTreeSet<String>,open:usize,close:usize)->(Vec<Value>,bool){
    let mut rows=vec![];let mut at=open+1;
    while at<close{let start=at;let mut property=None;let mut vararg=false;
        while at<close{match word(t,at){
            "vararg"=>{vararg=true;at+=1;},
            "val"|"var"=>{property=Some(word(t,at).to_owned());at+=1;},
            "crossinline"|"noinline"|"private"|"public"|"protected"|"internal"|"override"=>at+=1,
            "@"=>{at+=1;while at<close&&t[at].identifier{at+=1;if word(t,at)=="."{at+=1;}else{break;}}
                if word(t,at)=="("{if let Some(end)=p.get(&at){at=end+1;}}}
            _=>break}}
        let Some(parameter)=t.get(at).and_then(name)else{break;};at+=1;if word(t,at)!=":"{break;}at+=1;
        let Some((ty,next))=declared_type(source,t,ns,types,at,close)else{break;};at=next;let default=word(t,at)=="=";
        if default{at+=1;while at<close&&word(t,at)!=","{if matches!(word(t,at),"("|"["|"{"){if let Some(end)=p.get(&at){at=end+1;continue;}}at+=1;}}
        rows.push(json!({"name":parameter,"type":ty,"constructorProperty":property,"varargDeclared":vararg,"defaultDeclared":default,"startByte":t[start].byte,"endByte":t[at.saturating_sub(1)].end,"compilerBindingEstablished":false}));
        if at==close{break;}if word(t,at)!=","{break;}at+=1;
    }let complete=at==close;(rows,complete)
}
fn prefix(t:&[Token],mut at:usize)->usize{while at>0&&matches!(word(t,at-1),"public"|"private"|"internal"|"protected"|"override"|"abstract"|"open"|"final"|"suspend"|"inline"|"data"|"sealed"|"operator"|"infix"|"tailrec"|"actual"|"expect"){at-=1;}at}
pub(super) fn function_headers(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,ns:&Namespace,path:&str,cancel:&AtomicBool)->Result<Vec<Header>,String>{
    let mut rows=vec![];
    for (i,token) in t.iter().enumerate(){check(cancel)?;if token.word!="fun"{continue;}
        let mut at=i+1;let mut parameters=BTreeSet::new();if word(t,at)=="<"{let Some(end)=angle_end(t,at,t.len())else{continue;};parameters=type_parameters(t,at,end);at=end+1;}
        let receiver_start=at;let mut found=None;
        while at<t.len()&&!matches!(word(t,at),"{"|"}"|";"|"="){
            if word(t,at)=="<"{let Some(close)=angle_end(t,at,t.len())else{break;};at=close+1;continue;}
            if word(t,at)=="("{let Some(close)=p.get(&at).copied()else{break;};
                if at>receiver_start&&t[at-1].identifier{found=Some((at-1,at,close));break;}
                at=close+1;continue;
            }
            if at>receiver_start&&t[at].line>t[at-1].line&&matches!(word(t,at),"fun"|"val"|"var"|"class"|"interface"|"object"){break;}at+=1;
        }
        let Some((name_idx,open,close))=found else{continue;};
        let receiver=if name_idx>receiver_start&&word(t,name_idx-1)=="."{declared_type(source,t,ns,&parameters,receiver_start,name_idx-1).filter(|(_,end)|*end==name_idx-1).map(|(ty,_)|ty)}else{None};
        if name_idx>receiver_start&&receiver.is_none(){continue;}
        let(params,complete)=parameter_rows(source,t,p,ns,&parameters,open,close);let mut cursor=close+1;let mut result=Value::Null;
        if word(t,cursor)==":"{if let Some((ty,end))=declared_type(source,t,ns,&parameters,cursor+1,t.len()){result=ty;cursor=end;}}
        let mut body=None;let mut end=cursor.saturating_sub(1).max(close);
        if word(t,cursor)=="where"{while cursor<t.len()&&!matches!(word(t,cursor),"{"|"="|";"|"}"){if cursor>0&&t[cursor].line>t[cursor-1].line&&matches!(word(t,cursor),"fun"|"val"|"var"|"class"|"interface"){break;}cursor+=1;}}
        if word(t,cursor)=="{"{body=Some(cursor);end=*p.get(&cursor).unwrap_or(&cursor);}
        else if word(t,cursor)=="="{body=Some(cursor+1);end=next_decl(t,cursor+1,p).saturating_sub(1).max(cursor);}
        let start=prefix(t,i);
        let symbol=symbol(&t[name_idx],"function",name_idx,start,end,body,path);
        rows.push(Header{symbol,metadata:json!({"parameters":params,"receiverType":receiver,"returnType":result,"typeParameters":parameters,"parameterSyntaxComplete":complete,"returnTypeDeclared":!result.is_null(),"compilerBindingEstablished":false})});
    }Ok(rows)
}
pub(super) fn bind_inherited_type_parameters(value:&mut Value,parameters:&BTreeSet<String>){
    if value["kind"]=="named"&&value["writtenName"].as_str().is_some_and(|name|parameters.contains(name)){
        value["qualifiedName"]=Value::Null;value["typeParameter"]=json!(true);value["resolution"]=json!("declared-type-parameter");
    }
    if let Some(fields)=value.as_object_mut(){for child in fields.values_mut(){bind_inherited_type_parameters(child,parameters);}}
    else if let Some(items)=value.as_array_mut(){for child in items{bind_inherited_type_parameters(child,parameters);}}
}
pub(super) fn type_references(metadata:&Value,role:&str,owner:&str,path:&str,line:usize,out:&mut Vec<Value>){
    if let Some(obj)=metadata.as_object(){
        if metadata["kind"]=="named"&&metadata["typeParameter"]!=true&&metadata["writtenName"].is_string(){
            out.push(json!({"path":path,"line":line,"owner":owner,"role":role,"writtenName":metadata["writtenName"],"qualifiedName":metadata["qualifiedName"],"nullable":metadata["nullable"],"startByte":metadata["startByte"],"endByte":metadata["endByte"],"compilerBindingEstablished":false}));
        }
        for(key,value)in obj{if matches!(key.as_str(),"type"|"arguments"|"parameters"|"primaryConstructorParameters"|"supertypes"|"aliasedType"|"returnType"|"receiver"|"receiverType"){let next=if key=="type"&&metadata.get("name").and_then(Value::as_str).is_some(){format!("{role}.{}",metadata["name"].as_str().unwrap())}else{format!("{role}.{key}")};type_references(value,&next,owner,path,line,out);}}
    }else if let Some(rows)=metadata.as_array(){for row in rows{type_references(row,role,owner,path,line,out);}}
}


pub(super) fn class_headers(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,ns:&Namespace,path:&str,cancel:&AtomicBool)->Result<Vec<Header>,String>{
    let mut rows=vec![];
    for(i,token)in t.iter().enumerate(){check(cancel)?;if !matches!(token.word.as_str(),"class"|"interface"|"object"){continue;}
        let Some(_)=t.get(i+1).and_then(name)else{continue;};let name_idx=i+1;let mut at=i+2;let mut parameters=BTreeSet::new();
        if word(t,at)=="<"{let Some(close)=angle_end(t,at,t.len())else{continue;};parameters=type_parameters(t,at,close);at=close+1;}
        while matches!(word(t,at),"private"|"protected"|"internal"|"public"|"constructor"){at+=1;}
        let mut ctor=vec![];let mut ctor_complete=true;
        if word(t,at)=="("{let Some(close)=p.get(&at).copied()else{continue;};(ctor,ctor_complete)=parameter_rows(source,t,p,ns,&parameters,at,close);at=close+1;}
        let mut supers=vec![];let mut super_complete=true;
        if word(t,at)==":"{at+=1;loop{
            let Some((ty,next))=declared_type(source,t,ns,&parameters,at,t.len())else{super_complete=false;break;};supers.push(ty);at=next;
            if word(t,at)=="("{let Some(close)=p.get(&at)else{super_complete=false;break;};at=close+1;}
            if word(t,at)==","{at+=1;continue;}
            if word(t,at)=="by"{super_complete=false;}break;
        }}
        if word(t,at)=="where"{while at<t.len()&&!matches!(word(t,at),"{"|";"|"}"){if at>0&&t[at].line>t[at-1].line&&matches!(word(t,at),"fun"|"val"|"var"|"class"|"interface"|"object"){break;}at+=1;}}
        let body=if word(t,at)=="{"{Some(at)}else{None};let end=body.and_then(|open|p.get(&open).copied()).unwrap_or(at.saturating_sub(1).max(name_idx));
        let kind=match token.word.as_str(){"class"=>"class","interface"=>"interface",_=>"object"};
        let class_kind=if i>0&&word(t,i-1)=="enum"{"enum"}else if i>0&&word(t,i-1)=="data"{"data"}else{kind};
        let declaration=symbol(&t[name_idx],kind,name_idx,prefix(t,i),end,body,path);
        rows.push(Header{symbol:declaration,metadata:json!({"classKind":class_kind,"typeParameters":parameters,"primaryConstructorParameters":ctor,"constructorSyntaxComplete":ctor_complete,"supertypes":supers,"supertypeSyntaxComplete":super_complete,"compilerBindingEstablished":false})});
    }Ok(rows)
}
pub(super) fn property_headers(source:&str,t:&[Token],ns:&Namespace,path:&str,cancel:&AtomicBool)->Result<Vec<Header>,String>{
    let mut result=vec![];
    for(i,token)in t.iter().enumerate(){check(cancel)?;if !matches!(token.word.as_str(),"val"|"var"|"typealias"){continue;}let Some(_)=t.get(i+1).and_then(name)else{continue;};
        if token.word=="typealias"{
            let mut at=i+2;let mut parameters=BTreeSet::new();if word(t,at)=="<"{let Some(close)=angle_end(t,at,t.len())else{continue;};parameters=type_parameters(t,at,close);at=close+1;}
            if word(t,at)!="="{continue;}let Some((ty,end))=declared_type(source,t,ns,&parameters,at+1,t.len())else{continue;};
            result.push(Header{symbol:symbol(&t[i+1],"typealias",i+1,prefix(t,i),end.saturating_sub(1),None,path),metadata:json!({"aliasedType":ty,"typeParameters":parameters,"compilerBindingEstablished":false})});continue;
        }
        let explicit=word(t,i+2)==":";let ty=if explicit{declared_type(source,t,ns,&BTreeSet::new(),i+3,t.len())}else{None};
        let end=ty.as_ref().map_or(i+1,|(_,end)|end.saturating_sub(1));
        let property=symbol(&t[i+1],"property",i+1,prefix(t,i),end,None,path);
        result.push(Header{symbol:property,metadata:json!({"type":ty.map(|(ty,_)|ty),"typeDeclared":explicit,"mutable":token.word=="var","compilerBindingEstablished":false})});
    }Ok(result)
}
