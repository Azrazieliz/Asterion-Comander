//! Kotlin source reconstruction of an evidence-derived pure program. Keep
//! exact original module/parameter ownership and reparse revised bytes before
//! independent behavior checks. No source publication or host compiler effect.
use super::*;
#[derive(Clone)]struct Rendered{ty:Ty,text:String}
impl Rendered{fn expect(self,ty:Ty)->Result<String,String>{if ty.accepts(&self.ty){Ok(self.text)}else{Err("E_TYPE: Kotlin reconstruction value type mismatch".into())}}}
fn kotlin_string(value:&str)->Result<String,String>{let mut out=String::from("\"");for c in value.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'$'=>out.push_str("\\$"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),'\x08'=>out.push_str("\\b"),c if c.is_control()=>return Err(UNSUPPORTED.into()),_=>out.push(c)}}out.push('"');Ok(out)}
struct Emitter<'a>{program:&'a Value,original:&'a Value,entry:&'a Value,params:BTreeMap<String,Ty>,stack:BTreeSet<String>,prefix:String,serial:u64}
fn wrapped(node:&Value)->Option<&Value>{
    if node["op"]!="let"{return None;}let bindings=node["bindings"].as_array()?;if bindings.len()!=1{return None;}
    let id=bindings[0]["name"].as_str()?;let value=&bindings[0]["value"];
    if value["op"]!="integer"||value["operator"]!="rem"{return None;}let args=value["args"].as_array()?;if args.len()!=2{return None;}
    let inner=&args[0];if wrap_int(inner.clone(),id)!=*node{return None;}Some(inner)
}
fn elvis_parts(node:&Value)->Option<(&Value,&Value)>{
    if node["op"]!="let"{return None;}let bindings=node["bindings"].as_array()?;if bindings.len()!=1{return None;}
    let id=bindings[0]["name"].as_str()?;let body=&node["body"];let var=json!({"op":"var","name":id});
    if body["op"]!="if"||body["else"]!=var||body["condition"]!=json!({"op":"compare","operator":"in","args":[var,{"op":"array","items":[constant(Value::Null)]}]}){return None;}
    Some((&bindings[0]["value"],&body["then"]))
}
impl Emitter<'_>{
    fn slot(&mut self)->Result<String,String>{self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Kotlin reconstructed lexical name")?;Ok(format!("{}{}",self.prefix,self.serial))}
    fn input(&self,node:&Value)->Result<Rendered,String>{let path=nonempty(node,"path")?;let name=path.strip_prefix('/').filter(|v|!v.contains('/')).ok_or(UNSUPPORTED)?;
        let ty=self.params.get(name).cloned().ok_or("E_SCOPE: Kotlin original parameter binding changed")?;Ok(Rendered{ty,text:name.into()})}
    fn source_helper(&self,name:&str,args:&[Rendered])->Result<Option<Rendered>,String>{
        if self.original["program"]["functions"].get(name)!=self.program["functions"].get(name){return Ok(None);}
        let Some(symbol)=self.original["resolvedSymbols"].as_array().into_iter().flatten().find(|row|row["qualifiedSymbol"]==name)else{return Ok(None);};
        if symbol["path"]==self.entry["path"]&&symbol["symbol"]==self.entry["symbol"]&&symbol["parameterTypes"]==self.entry["parameterTypes"]{return Ok(None);}
        let types=symbol["parameterTypes"].as_array().filter(|v|v.len()==args.len()).ok_or(UNSUPPORTED)?;
        if !args.iter().zip(types).enumerate().all(|(index,(value,ty))|symbol["resolvedValueTypes"]["parameters"].get(index).cloned().and_then(|ty|serde_json::from_value::<Ty>(ty).ok()).or_else(||ty.as_str().and_then(Ty::parse)).is_some_and(|ty|ty.accepts(&value.ty))){return Err("E_SCOPE: original Kotlin helper input type changed".into());}
        let routes=self.original["dependencyRoutes"].as_array().into_iter().flatten().filter(|r|r["fromPath"]==self.entry["path"]&&r["fromSymbol"]==self.entry["symbol"]&&r["qualifiedSymbol"]==name).filter_map(|r|r["originalCall"].as_str()).collect::<BTreeSet<_>>();
        if routes.len()!=1{return Err("E_SCOPE: Kotlin source-owned helper has no unique original call route in this function".into());}
        let route=*routes.first().unwrap();if !route.split('.').all(|name|!name.is_empty()&&name.chars().enumerate().all(|(i,c)|if i==0{c.is_alphabetic()||c=='_'}else{c.is_alphanumeric()||c=='_'})){return Err(UNSUPPORTED.into());}
        let ty=symbol["resolvedValueTypes"].get("return").cloned().and_then(|ty|serde_json::from_value(ty).ok()).or_else(||symbol["returnType"].as_str().and_then(Ty::parse)).ok_or(UNSUPPORTED)?;
        Ok(Some(Rendered{ty,text:format!("{route}({})",args.iter().map(|v|v.text.as_str()).collect::<Vec<_>>().join(", "))}))
    }
    fn inline_call(&mut self,node:&Value,env:&BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{
        let name=nonempty(node,"name")?;let args=node["args"].as_array().ok_or(UNSUPPORTED)?;let mut values=vec![];for value in args{values.push(self.expr(value,env,depth+1)?);}
        if let Some(helper)=self.source_helper(&name,&values)?{return Ok(helper);}
        // Inlining an already bound literal/input/local is total. Decline
        // arbitrary eager operand evaluation changes or recursion.
        if args.iter().any(|v|!matches!(v["op"].as_str(),Some("input"|"var"|"const"))){return Err(UNSUPPORTED.into());}
        let function=self.program["functions"].get(&name).cloned().ok_or(UNSUPPORTED)?;let params=function["parameters"].as_array().filter(|p|p.len()==values.len()).ok_or(UNSUPPORTED)?;
        if !self.stack.insert(name.clone()){return Err("E_UNSUPPORTED: recursive Kotlin candidate reconstruction".into());}
        let local=params.iter().zip(values).map(|(p,v)|Ok((p.as_str().ok_or(UNSUPPORTED)?.to_owned(),v))).collect::<Result<BTreeMap<_,_>,String>>()?;
        let result=self.expr(&function["body"],&local,depth+1);self.stack.remove(&name);result
    }
    fn integer(&mut self,node:&Value,env:&BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{
        let op=match node["operator"].as_str(){Some("add")=>"+",Some("sub")=>"-",Some("mul")=>"*",Some("div")=>"/",_=>return Err(UNSUPPORTED.into())};
        let args=node["args"].as_array().filter(|args|args.len()==2).ok_or(UNSUPPORTED)?;let left=self.expr(&args[0],env,depth+1)?.expect(Ty::Int)?;let right=self.expr(&args[1],env,depth+1)?.expect(Ty::Int)?;
        Ok(Rendered{ty:Ty::Int,text:format!("({left} {op} {right})")})
    }
    fn expr(&mut self,node:&Value,env:&BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{
        if depth>=256{return Err("E_RESOURCE: Kotlin source reconstruction stack admission".into());}
        if let Some(inner)=wrapped(node){return self.integer(inner,env,depth+1);}
        if let Some((a,b))=elvis_parts(node){let left=self.expr(a,env,depth+1)?;let right=self.expr(b,env,depth+1)?;
            let ty=if left.ty==Ty::Null{right.ty.clone()}else{left.ty.nonnull().ok_or(UNSUPPORTED)?.join(&right.ty).ok_or("E_TYPE: Kotlin reconstructed Elvis operands differ")?};
            return Ok(Rendered{ty,text:format!("({} ?: {})",left.text,right.text)});}

        match node["op"].as_str(){
            Some("input")=>self.input(node),Some("var")=>env.get(node["name"].as_str().unwrap_or("")).cloned().ok_or(UNSUPPORTED.into()),
            Some("const")=>{let v=&node["value"];if v.is_null(){Ok(Rendered{ty:Ty::Null,text:"null".into()})}else if let Some(value)=v.as_str(){Ok(Rendered{ty:Ty::String,text:kotlin_string(value)?})}else if let Some(value)=v.as_bool(){Ok(Rendered{ty:Ty::Boolean,text:value.to_string()})}else if let Some(value)=v.as_i64().and_then(|v|i32::try_from(v).ok()){Ok(Rendered{ty:Ty::Int,text:value.to_string()})}else{Err(UNSUPPORTED.into())}},
            Some("if")=>{let guard=self.expr(&node["condition"],env,depth+1)?.expect(Ty::Boolean)?;let mut yes_env=env.clone();let mut no_env=env.clone();
                if let Some((name,positive_null))=null_guard(&node["condition"]){for (branch,truth) in [(&mut yes_env,true),(&mut no_env,false)]{if let Some(value)=branch.get_mut(name){if value.ty.nullable()==value.ty&&value.ty!=Ty::Null{value.ty=if truth==positive_null{Ty::Null}else{value.ty.nonnull().unwrap()};}}}}
                let yes=self.branch(&node["then"],yes_env,depth+1)?;let no=self.branch(&node["else"],no_env,depth+1)?;let ty=yes.ty.join(&no.ty).ok_or(UNSUPPORTED)?;Ok(Rendered{ty,text:format!("(if ({guard}) {} else {})",yes.text,no.text)})},
            Some("not")=>{let v=self.expr(&node["value"],env,depth+1)?.expect(Ty::Boolean)?;Ok(Rendered{ty:Ty::Boolean,text:format!("(!{v})")})},
            Some("and"|"or")=>{let op=if node["op"]=="and"{" && "}else{" || "};let values=node["items"].as_array().filter(|items|!items.is_empty()).ok_or(UNSUPPORTED)?;let mut written=vec![];for value in values{written.push(self.expr(value,env,depth+1)?.expect(Ty::Boolean)?);}Ok(Rendered{ty:Ty::Boolean,text:format!("({})",written.join(op))})},
            Some("concat")=>{let args=node["args"].as_array().filter(|args|!args.is_empty()).ok_or(UNSUPPORTED)?;let mut written=vec![];for value in args{written.push(self.expr(value,env,depth+1)?.expect(Ty::String)?);}Ok(Rendered{ty:Ty::String,text:format!("({})",written.join(" + "))})},
            Some("compare")=>{let args=node["args"].as_array().filter(|a|a.len()==2).ok_or(UNSUPPORTED)?;let left=self.expr(&args[0],env,depth+1)?;
                if node["operator"]=="in"&&!(args[1]["op"]=="array"&&args[1]["items"].as_array().is_some_and(|items|items.len()==1)){
                    let list=self.expr(&args[1],env,depth+1)?;let Ty::List(item)=list.ty else{return Err(UNSUPPORTED.into());};
                    let needle=left.expect(*item)?;return Ok(Rendered{ty:Ty::Boolean,text:format!("({}).contains({needle})",list.text)});
                }
                let (op,right)=match node["operator"].as_str(){
                Some("in") if args[1]["op"]=="array"&&args[1]["items"].as_array().is_some_and(|items|items.len()==1)=>("==",&args[1]["items"][0]),
                Some("eq")=>("==",&args[1]),Some("ne")=>("!=",&args[1]),Some("lt")=>("<",&args[1]),Some("le")=>("<=",&args[1]),Some("gt")=>(">",&args[1]),Some("ge")=>(">=",&args[1]),_=>return Err(UNSUPPORTED.into())};
                let right=self.expr(right,env,depth+1)?;if matches!(op,"<"|"<="|">"|">=")&&(left.ty!=Ty::Int||right.ty!=Ty::Int){return Err(UNSUPPORTED.into());}let ty=left.ty.join(&right.ty).ok_or(UNSUPPORTED)?;Ok(Rendered{ty:Ty::Boolean,text:format!("({} {op} {})",left.expect(ty.clone())?,right.expect(ty)?)})},
            Some("get")=>{
                let value=self.expr(&node["value"],env,depth+1)?;
                let Ty::Record{fields,..}=&value.ty else{return Err(UNSUPPORTED.into());};
                let field=node["path"].as_str().and_then(|path|path.strip_prefix('/')).filter(|field|!field.contains('/')).ok_or(UNSUPPORTED)?;
                if node.get("default").is_some(){return Err(UNSUPPORTED.into());}
                let ty=fields.iter().find(|(name,_)|name==field).map(|(_,ty)|ty.clone()).ok_or(UNSUPPORTED)?;
                Ok(Rendered{ty,text:format!("({}).{field}",value.text)})
            },
            Some("record")=>{
                let fields=node["fields"].as_object().ok_or(UNSUPPORTED)?;
                let mut values=BTreeMap::new();for(name,child)in fields{values.insert(name.clone(),self.expr(child,env,depth+1)?);}
                let mut candidates=vec![];
                for row in self.original["recordDeclarations"].as_array().into_iter().flatten(){
                    let ty:Ty=serde_json::from_value(row["type"].clone()).map_err(|_|UNSUPPORTED)?;
                    let Ty::Record{qualified,fields}=&ty else{continue;};
                    if fields.len()!=values.len()||fields.iter().any(|(name,ty)|!values.get(name).is_some_and(|v|ty.accepts(&v.ty))){continue;}
                    // Only already-bound values can be reordered without changing eager evaluation.
                    if node["fields"].as_object().unwrap().values().any(|v|!matches!(v["op"].as_str(),Some("var"|"input"|"const"))){return Err(UNSUPPORTED.into());}
                    candidates.push(Rendered{text:format!("{qualified}({})",fields.iter().map(|(name,_)|values[name].text.as_str()).collect::<Vec<_>>().join(", ")),ty});
                }
                if candidates.len()!=1{return Err("E_SCOPE: Kotlin original record constructor requires exact unique value type".into());}Ok(candidates.remove(0))
            },
            Some("array")=>{let items=node["items"].as_array().filter(|v|!v.is_empty()).ok_or(UNSUPPORTED)?;let mut values=vec![];let mut item=None;
                for child in items{let value=self.expr(child,env,depth+1)?;item=Some(if let Some(old)=item{Ty::join(&old,&value.ty).ok_or(UNSUPPORTED)?}else{value.ty.clone()});values.push(value.text);}
                Ok(Rendered{ty:Ty::List(Box::new(item.ok_or(UNSUPPORTED)?)),text:format!("listOf({})",values.join(", "))})},
            Some("length")=>{let value=self.expr(&node["value"],env,depth+1)?;if !matches!(value.ty,Ty::List(_)){return Err(UNSUPPORTED.into());}Ok(Rendered{ty:Ty::Int,text:format!("({}).size",value.text)})},
            Some("at")=>{let value=self.expr(&node["value"],env,depth+1)?;let Ty::List(item)=value.ty else{return Err(UNSUPPORTED.into());};let index=self.expr(&node["key"],env,depth+1)?.expect(Ty::Int)?;Ok(Rendered{ty:*item,text:format!("({})[{index}]",value.text)})},
            Some("map"|"filter")=>{let value=self.expr(&node["value"],env,depth+1)?;let Ty::List(item)=value.ty else{return Err(UNSUPPORTED.into());};
                let item_name=node["itemName"].as_str().unwrap_or("item").to_owned();if node.get("indexName").is_some(){return Err(UNSUPPORTED.into());}
                let name=self.slot()?;let mut local=env.clone();local.insert(item_name,Rendered{ty:(*item).clone(),text:name.clone()});
                let mut body=String::new();let body_ty=self.sequence(&node["body"],local,&mut body,false,depth+1)?;let op=node["op"].as_str().unwrap();
                let result=if op=="filter"{if body_ty!=Ty::Boolean{return Err(UNSUPPORTED.into());}Ty::List(item)}else{Ty::List(Box::new(body_ty))};
                Ok(Rendered{ty:result,text:format!("({}).{op} {{ {name} -> {body} }}",value.text)})},
            Some("call")=>self.inline_call(node,env,depth+1),_=>Err(UNSUPPORTED.into()),
        }
    }
    fn sequence_value(&mut self,node:&Value,mut env:BTreeMap<String,Rendered>,out:&mut String,depth:usize)->Result<Rendered,String>{
        if depth>=256{return Err("E_RESOURCE: Kotlin reconstruction lexical stack admission".into());}
        if node["op"]=="let"&&wrapped(node).is_none()&&elvis_parts(node).is_none(){self.bindings(node,&mut env,out,depth)?;return self.sequence_value(&node["body"],env,out,depth+1);}
        self.expr(node,&env,depth+1)
    }
    fn bindings(&mut self,node:&Value,env:&mut BTreeMap<String,Rendered>,out:&mut String,depth:usize)->Result<(),String>{
        for row in node["bindings"].as_array().ok_or(UNSUPPORTED)?{let name=nonempty(row,"name")?;let value=self.sequence_value(&row["value"],env.clone(),out,depth+1)?;let fresh=self.slot()?;if value.ty==Ty::Null{out.push_str(&format!("val {fresh} = {}; ",value.text));}else{out.push_str(&format!("val {fresh}: {} = {}; ",value.ty.name(),value.text));}env.insert(name,Rendered{ty:value.ty,text:fresh});}Ok(())
    }
    fn sequence(&mut self,node:&Value,env:BTreeMap<String,Rendered>,out:&mut String,return_required:bool,depth:usize)->Result<Ty,String>{
        let v=self.sequence_value(node,env,out,depth+1)?;if return_required{out.push_str("return ");}out.push_str(&v.text);Ok(v.ty)
    }
    fn branch(&mut self,node:&Value,env:BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{if node["op"]=="let"&&wrapped(node).is_none()&&elvis_parts(node).is_none(){let mut text=String::from("{ ");let ty=self.sequence(node,env,&mut text,false,depth+1)?;text.push_str(" }");Ok(Rendered{ty,text})}else{self.expr(node,&env,depth+1)}}
}
pub(crate) fn emit(binding:&Value,source:&str,program_value:&Value,original:&Value,entry:&Value)->Result<Value,String>{
    let sha=asterion_store::persistence::hash(source.as_bytes());if binding["sourceSha256"]!=sha{return Err("E_REVISION: original Kotlin source changed before reconstruction".into());}
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: Kotlin exact body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: Kotlin exact body end")? as usize;
    let before=source.get(start..end).ok_or("E_SOURCE: Kotlin exact original body span")?;if before!=binding["originalBody"].as_str().unwrap_or(""){return Err("E_REVISION: original Kotlin body changed".into());}
    let params=binding["parameters"].as_array().ok_or(UNSUPPORTED)?.iter().map(|p|Ok((nonempty(p,"name")?,binding["resolvedValueTypes"]["parameters"].get(nonempty(p,"name")?).cloned().and_then(|ty|serde_json::from_value(ty).ok()).or_else(||p["type"].as_str().and_then(Ty::parse)).ok_or(UNSUPPORTED)?))).collect::<Result<BTreeMap<_,_>,String>>()?;
    let result=binding["resolvedValueTypes"].get("return").cloned().and_then(|ty|serde_json::from_value(ty).ok()).or_else(||binding["returnType"].as_str().and_then(Ty::parse)).ok_or(UNSUPPORTED)?;let mut prefix="__asterion_kotlin_value_".to_owned();while source.contains(&prefix){prefix.push('_');}
    let mut emitter=Emitter{program:program_value,original,entry,params,stack:BTreeSet::new(),prefix,serial:0};let mut root=&program_value["body"];let mut root_env=BTreeMap::new();
    // A linked original entry is represented by an owned function wrapper.
    // Reconstruct its exact body under the original named input bindings
    // rather than treating statement-valued source as an arbitrary inline call.
    if root["op"]=="call"{
        let selected=original["resolvedSymbols"].as_array().into_iter().flatten().find(|row|row["path"]==entry["path"]&&row["symbol"]==entry["symbol"]&&row["parameterTypes"]==entry["parameterTypes"]);
        if selected.is_some_and(|row|row["qualifiedSymbol"]==root["name"]){
            let function=program_value["functions"].get(root["name"].as_str().ok_or(UNSUPPORTED)?).ok_or(UNSUPPORTED)?;
            let bound=binding["parameters"].as_array().ok_or(UNSUPPORTED)?;let declared=function["parameters"].as_array().filter(|v|v.len()==bound.len()).ok_or(UNSUPPORTED)?;
            let args=root["args"].as_array().filter(|v|v.len()==bound.len()).ok_or(UNSUPPORTED)?;
            for((parameter,original),arg)in declared.iter().zip(bound).zip(args){
                let name=nonempty(original,"name")?;
                if parameter!=&json!(name)||arg!=&json!({"op":"input","path":format!("/{name}")}){return Err("E_SCOPE: original Kotlin entry input binding changed".into());}
                root_env.insert(name.clone(),Rendered{ty:emitter.params.get(&name).cloned().ok_or(UNSUPPORTED)?,text:name});
            }
            root=&function["body"];
        }
    }
    let mut body=String::new();let ty=if binding["expressionBody"]==true&&!(root["op"]=="let"&&wrapped(root).is_none()&&elvis_parts(root).is_none()){
        let value=emitter.expr(root,&root_env,0)?;body.push_str("= ");body.push_str(&value.text);value.ty
    }else{
        if binding["expressionBody"]==true&&binding["explicitReturnType"]==false{body.push_str(": ");body.push_str(&result.name());body.push(' ');}
        body.push_str("{ ");let ty=emitter.sequence(root,root_env,&mut body,true,0)?;body.push_str(" }");ty
    };if !result.accepts(&ty){return Err("E_TYPE: Kotlin reconstructed return type differs from original".into());}
    let replacement=format!("{}{}{}",&source[..start],body,&source[end..]);
    Ok(json!({"state":"source-proposed","language":"kotlin","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":sha,"afterSha256":asterion_store::persistence::hash(replacement.as_bytes()),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":body},"nativeAuthoredSource":true,"helperInsertion":null,"programDigest":digest("control.engineering.source",program_value)?,"retainedSignature":binding["signature"],"importsAdded":false,"written":false,"publicationAuthorized":false,"verificationRequired":["relink exact revised Kotlin source and original owned call routes","independent behavioral replay","original downstream source retention"],"generalKotlinEngineeringQualified":false}))
}
