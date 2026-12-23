//! Kotlin source reconstruction of an evidence-derived pure program. Keep
//! exact original module/parameter ownership and reparse revised bytes before
//! independent behavior checks. No source publication or host compiler effect.
use super::*;
#[derive(Clone)]struct Rendered{ty:Ty,text:String}
impl Rendered{fn expect(self,ty:Ty)->Result<String,String>{if ty.accepts(&self.ty){Ok(self.text)}else{Err("E_TYPE: Kotlin reconstruction value type mismatch".into())}}}
fn kotlin_string(value:&str)->Result<String,String>{let mut out=String::from("\"");for c in value.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'$'=>out.push_str("\\$"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),'\x08'=>out.push_str("\\b"),c if c.is_control()=>return Err(UNSUPPORTED.into()),_=>out.push(c)}}out.push('"');Ok(out)}
struct NewRoute{qualified:String,member:bool,types:Vec<Ty>,result:Ty,function:Value}
struct Emitter<'a>{program:&'a Value,original:&'a Value,entry:&'a Value,new_routes:Option<&'a BTreeMap<String,NewRoute>>,new_records:&'a [Ty],params:BTreeMap<String,Ty>,stack:BTreeSet<String>,prefix:String,serial:u64}
fn wrapped(node:&Value)->Option<&Value>{
    if node["op"]!="let"{return None;}let bindings=node["bindings"].as_array()?;if bindings.len()!=1{return None;}
    let id=bindings[0]["name"].as_str()?;let value=&bindings[0]["value"];
    if value["op"]!="integer"||value["operator"]!="rem"{return None;}let args=value["args"].as_array()?;if args.len()!=2{return None;}
    let inner=&args[0];if wrap_int(inner.clone(),id)!=*node{return None;}Some(inner)
}
/// Invert only the exact signed Kotlin remainder lowering. Native rem is
/// Euclidean and is not generally equivalent to JVM %, so recognize the
/// two eager bindings and original truncating division structure exactly.
fn remainder_parts(node:&Value)->Option<(&Value,&Value)>{
    if node["op"]!="let"{return None;}
    let bindings=node["bindings"].as_array()?;if bindings.len()!=2{return None;}
    let a=bindings[0]["name"].as_str()?;let b=bindings[1]["name"].as_str()?;if a==b{return None;}
    let av=json!({"op":"var","name":a});let bv=json!({"op":"var","name":b});
    if node["body"]!=int("sub",av.clone(),int("mul",int("div",av,bv.clone()),bv)){return None;}
    Some((&bindings[0]["value"],&bindings[1]["value"]))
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
        if let Some(route)=self.new_routes.and_then(|routes|routes.get(name)){
            if self.program["functions"].get(name)!=Some(&route.function)||route.types.len()!=args.len()||
                !route.types.iter().zip(args).all(|(expected,provided)|expected.accepts(&provided.ty)){
                return Err("E_SCOPE: new Kotlin source dependency does not match the independently linked function".into());
            }
            let text=if route.member{
                let receiver=args.first().ok_or("E_TYPE: Kotlin new source member receiver")?;
                format!("({}).{}({})",receiver.text,route.qualified,args.iter().skip(1).map(|value|value.text.as_str()).collect::<Vec<_>>().join(", "))
            }else{format!("{}({})",route.qualified,args.iter().map(|value|value.text.as_str()).collect::<Vec<_>>().join(", "))};
            return Ok(Some(Rendered{ty:route.result.clone(),text}));
        }
        if self.original["program"]["functions"].get(name)!=self.program["functions"].get(name){return Ok(None);}
        let Some(symbol)=self.original["resolvedSymbols"].as_array().into_iter().flatten().find(|row|row["qualifiedSymbol"]==name)else{return Ok(None);};
        if symbol["path"]==self.entry["path"]&&symbol["symbol"]==self.entry["symbol"]&&symbol["parameterTypes"]==self.entry["parameterTypes"]{return Ok(None);}
        if symbol["receiverOwner"].is_string(){
            let types=symbol["resolvedValueTypes"]["parameters"].as_array().filter(|v|v.len()==args.len()).ok_or(UNSUPPORTED)?;
            if symbol["private"]==true||!types.iter().zip(args).all(|(ty,actual)|serde_json::from_value::<Ty>(ty.clone()).is_ok_and(|expected|expected.accepts(&actual.ty))){return Err("E_SCOPE: Kotlin original member receiver or access changed".into());}
            let method=nonempty(symbol,"symbol")?;if !identifier(&method){return Err(UNSUPPORTED.into());}
            let route_exists=self.original["dependencyRoutes"].as_array().into_iter().flatten().any(|r|r["fromPath"]==self.entry["path"]&&r["fromSymbol"]==self.entry["symbol"]&&r["qualifiedSymbol"]==name&&r["receiverOwner"]==symbol["receiverOwner"]);
            if !route_exists{return Err("E_SCOPE: original Kotlin member call route not established".into());}
            let ty=serde_json::from_value::<Ty>(symbol["resolvedValueTypes"]["return"].clone()).map_err(|e|e.to_string())?;
            return Ok(Some(Rendered{ty,text:format!("({}).{}({})",args[0].text,method,args.iter().skip(1).map(|v|v.text.as_str()).collect::<Vec<_>>().join(", "))}));
        }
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
        if let Some((a,b))=remainder_parts(node){let left=self.expr(a,env,depth+1)?.expect(Ty::Int)?;let right=self.expr(b,env,depth+1)?.expect(Ty::Int)?;
            return Ok(Rendered{ty:Ty::Int,text:format!("({left} % {right})")});}
        if let Some((a,b))=elvis_parts(node){let left=self.expr(a,env,depth+1)?;let right=self.expr(b,env,depth+1)?;
            let ty=if left.ty==Ty::Null{right.ty.clone()}else{left.ty.nonnull().ok_or(UNSUPPORTED)?.join(&right.ty).ok_or("E_TYPE: Kotlin reconstructed Elvis operands differ")?};
            return Ok(Rendered{ty,text:format!("({} ?: {})",left.text,right.text)});}

        match node["op"].as_str(){
            Some("input")=>self.input(node),Some("var")=>env.get(node["name"].as_str().unwrap_or("")).cloned().ok_or(UNSUPPORTED.into()),
            Some("const")=>{let v=&node["value"];if v.is_null(){Ok(Rendered{ty:Ty::Null,text:"null".into()})}else if let Some(value)=v.as_str(){Ok(Rendered{ty:Ty::String,text:kotlin_string(value)?})}else if let Some(value)=v.as_bool(){Ok(Rendered{ty:Ty::Boolean,text:value.to_string()})}else if let Some(value)=v.as_i64().and_then(|v|i32::try_from(v).ok()){Ok(Rendered{ty:Ty::Int,text:value.to_string()})}else{Err(UNSUPPORTED.into())}},
            // The Kotlin frontend lowers already-evaluated record receivers
            // and other direct values through lexical alias bindings. An
            // alias to a bound value is total and does not change eager or
            // short-circuit evaluation when substituted in an expression.
            Some("let")=>{
                let bindings=node["bindings"].as_array().ok_or(UNSUPPORTED)?;
                if bindings.iter().all(|row|matches!(row["value"]["op"].as_str(),Some("input"|"var"|"const"))){
                    let mut local=env.clone();for row in bindings{let name=nonempty(row,"name")?;let value=self.expr(&row["value"],&local,depth+1)?;local.insert(name,value);}
                    self.expr(&node["body"],&local,depth+1)
                }else{
                    // Kotlin's fully qualified lexical value block preserves
                    // single eager evaluation without moving a computation
                    // across a short-circuit branch or duplicating it.
                    if self.params.contains_key("kotlin")||env.contains_key("kotlin"){return Err("E_SCOPE: Kotlin lexical block name is shadowed by an original value".into());}
                    let mut body=String::new();let ty=self.sequence(node,env.clone(),&mut body,false,depth+1)?;
                    Ok(Rendered{ty,text:format!("kotlin.run {{ {body} }}")})
                }
            },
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
                let mut records=self.original["recordDeclarations"].as_array().into_iter().flatten().map(|row|serde_json::from_value::<Ty>(row["type"].clone()).map_err(|_|UNSUPPORTED)).collect::<Result<Vec<_>,_>>()?;
                for ty in self.new_records{if !records.contains(ty){records.push(ty.clone());}}
                for ty in records{
                    let Ty::Record{qualified,fields}=&ty else{continue;};
                    if fields.len()!=values.len()||fields.iter().any(|(name,ty)|!values.get(name).is_some_and(|v|ty.accepts(&v.ty))){continue;}
                    // Only already-bound values can be reordered without changing eager evaluation.
                    let computed=node["fields"].as_object().unwrap().values().any(|v|!matches!(v["op"].as_str(),Some("var"|"input"|"const")));
                    // A fresh data-class constructor uses named arguments in
                    // exact native record key order; computed eager fields
                    // must not be reordered to the nominal declaration order.
                    if computed&&self.new_routes.is_none(){return Err(UNSUPPORTED.into());}
                    let arguments=if computed{values.iter().map(|(name,row)|format!("{name} = {}",row.text)).collect::<Vec<_>>()}
                        else{fields.iter().map(|(name,_)|values[name].text.clone()).collect::<Vec<_>>()};
                    candidates.push(Rendered{text:format!("{qualified}({})",arguments.join(", ")),ty});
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
        if node["op"]=="let"&&wrapped(node).is_none()&&remainder_parts(node).is_none()&&elvis_parts(node).is_none(){self.bindings(node,&mut env,out,depth)?;return self.sequence_value(&node["body"],env,out,depth+1);}
        self.expr(node,&env,depth+1)
    }
    fn bindings(&mut self,node:&Value,env:&mut BTreeMap<String,Rendered>,out:&mut String,depth:usize)->Result<(),String>{
        for row in node["bindings"].as_array().ok_or(UNSUPPORTED)?{let name=nonempty(row,"name")?;let value=self.sequence_value(&row["value"],env.clone(),out,depth+1)?;let fresh=self.slot()?;if value.ty==Ty::Null{out.push_str(&format!("val {fresh} = {}; ",value.text));}else{out.push_str(&format!("val {fresh}: {} = {}; ",value.ty.name(),value.text));}env.insert(name,Rendered{ty:value.ty,text:fresh});}Ok(())
    }
    fn sequence(&mut self,node:&Value,env:BTreeMap<String,Rendered>,out:&mut String,return_required:bool,depth:usize)->Result<Ty,String>{
        let v=self.sequence_value(node,env,out,depth+1)?;if return_required{out.push_str("return ");}out.push_str(&v.text);Ok(v.ty)
    }
    fn branch(&mut self,node:&Value,env:BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{if node["op"]=="let"&&wrapped(node).is_none()&&remainder_parts(node).is_none()&&elvis_parts(node).is_none(){let mut text=String::from("{ ");let ty=self.sequence(node,env,&mut text,false,depth+1)?;text.push_str(" }");Ok(Rendered{ty,text})}else{self.expr(node,&env,depth+1)}}
}
pub(crate) fn emit(binding:&Value,source:&str,program_value:&Value,original:&Value,entry:&Value)->Result<Value,String>{
    let sha=asterion_store::persistence::hash(source.as_bytes());if binding["sourceSha256"]!=sha{return Err("E_REVISION: original Kotlin source changed before reconstruction".into());}
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: Kotlin exact body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: Kotlin exact body end")? as usize;
    let before=source.get(start..end).ok_or("E_SOURCE: Kotlin exact original body span")?;if before!=binding["originalBody"].as_str().unwrap_or(""){return Err("E_REVISION: original Kotlin body changed".into());}
    let params=binding["parameters"].as_array().ok_or(UNSUPPORTED)?.iter().map(|p|Ok((nonempty(p,"name")?,binding["resolvedValueTypes"]["parameters"].get(nonempty(p,"name")?).cloned().and_then(|ty|serde_json::from_value(ty).ok()).or_else(||p["type"].as_str().and_then(Ty::parse)).ok_or(UNSUPPORTED)?))).collect::<Result<BTreeMap<_,_>,String>>()?;
    let result=binding["resolvedValueTypes"].get("return").cloned().and_then(|ty|serde_json::from_value(ty).ok()).or_else(||binding["returnType"].as_str().and_then(Ty::parse)).ok_or(UNSUPPORTED)?;let mut prefix="__asterion_kotlin_value_".to_owned();while source.contains(&prefix){prefix.push('_');}
    let mut emitter=Emitter{program:program_value,original,entry,new_routes:None,new_records:&[],params,stack:BTreeSet::new(),prefix,serial:0};let mut root=&program_value["body"];let mut root_env=BTreeMap::new();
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
    let mut body=String::new();let ty=if binding["expressionBody"]==true&&!(root["op"]=="let"&&wrapped(root).is_none()&&remainder_parts(root).is_none()&&elvis_parts(root).is_none()){
        let value=emitter.expr(root,&root_env,0)?;body.push_str("= ");body.push_str(&value.text);value.ty
    }else{
        if binding["expressionBody"]==true&&binding["explicitReturnType"]==false{body.push_str(": ");body.push_str(&result.name());body.push(' ');}
        body.push_str("{ ");let ty=emitter.sequence(root,root_env,&mut body,true,0)?;body.push_str(" }");ty
    };if !result.accepts(&ty){return Err("E_TYPE: Kotlin reconstructed return type differs from original".into());}
    let replacement=format!("{}{}{}",&source[..start],body,&source[end..]);
    Ok(json!({"state":"source-proposed","language":"kotlin","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":sha,"afterSha256":asterion_store::persistence::hash(replacement.as_bytes()),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":body},"nativeAuthoredSource":true,"helperInsertion":null,"programDigest":digest("control.engineering.source",program_value)?,"retainedSignature":binding["signature"],"importsAdded":false,"written":false,"publicationAuthorized":false,"verificationRequired":["relink exact revised Kotlin source and original owned call routes","independent behavioral replay","original downstream source retention"],"generalKotlinEngineeringQualified":false}))
}

fn identifier(value:&str)->bool{
    !value.is_empty()&&value.chars().enumerate().all(|(i,c)|if i==0{c.is_alphabetic()||c=='_'}else{c.is_alphanumeric()||c=='_'})&&
        !matches!(value,"as"|"break"|"class"|"continue"|"do"|"else"|"false"|"for"|"fun"|"if"|"in"|"interface"|"is"|"null"|"object"|"package"|"return"|"super"|"this"|"throw"|"true"|"try"|"typealias"|"typeof"|"val"|"var"|"when"|"while")
}
fn qualified(value:&str)->bool{!value.is_empty()&&value.split('.').all(identifier)}
fn title(name:&str)->String{let mut chars=name.chars();chars.next().map(|first|first.to_uppercase().collect::<String>()+chars.as_str()).unwrap_or_default()}
fn infer_ty(values:&[&Value],package:&str,name:&str,records:&mut BTreeMap<String,Ty>)->Result<Ty,String>{
    if values.is_empty(){return Err("E_EVIDENCE: additional original behavior examples needed to infer an empty value domain".into());}
    let present=values.iter().copied().filter(|v|!v.is_null()).collect::<Vec<_>>();
    if present.is_empty(){return Ok(Ty::Null);}
    if present.len()!=values.len(){return Ok(infer_ty(&present,package,name,records)?.nullable());}
    if present.iter().all(|v|v.is_boolean()){return Ok(Ty::Boolean);}
    if present.iter().all(|v|v.is_string()){return Ok(Ty::String);}
    if present.iter().all(|v|v.as_i64().is_some_and(|n|i32::try_from(n).is_ok())){return Ok(Ty::Int);}
    if present.iter().all(|v|v.is_array()){
        let items=present.iter().flat_map(|v|v.as_array().unwrap().iter()).collect::<Vec<_>>();
        return Ok(Ty::List(Box::new(infer_ty(&items,package,&format!("{name}Item"),records)?)));
    }
    if present.iter().all(|v|v.is_object()){
        let first=present[0].as_object().unwrap();let keys=first.keys().collect::<BTreeSet<_>>();
        if present.iter().any(|v|v.as_object().unwrap().keys().collect::<BTreeSet<_>>()!=keys){
            return Err("E_EVIDENCE: differing original record fields require an explicit product data contract".into());
        }
        let mut fields=vec![];for key in first.keys(){if !identifier(key){return Err("E_EVIDENCE: original record field requires an explicit Kotlin name mapping".into());}
            let values=present.iter().map(|v|&v[key]).collect::<Vec<_>>();
            fields.push((key.clone(),infer_ty(&values,package,&format!("{name}{}",title(key)),records)?));
        }
        let qualified=if package.is_empty(){name.into()}else{format!("{package}.{name}")};
        let ty=Ty::Record{qualified:qualified.clone(),fields};
        if let Some(old)=records.insert(qualified,ty.clone()){if old!=ty{return Err("E_EVIDENCE: conflicting inferred new data contract".into());}}
        return Ok(ty);
    }
    Err("E_EVIDENCE: original examples disagree on native Kotlin value type".into())
}
/// Induce a new pure Kotlin interface and nominal data record architecture
/// from the original owner-approved FIT behavior examples. Independent
/// evaluation inputs and outputs must not enter this inference.
pub(crate) fn infer_new_declaration(path:&str,package:&str,function:&str,fit:&[Value])->Result<Value,String>{
    if !canonical(path)||!path.ends_with(".kt")||(!package.is_empty()&&!qualified(package))||!identifier(function)||fit.is_empty(){return Err("E_SOURCE: new Kotlin product component identity".into());}
    if fit.iter().any(|row|row["partition"]!="fit"||!row["input"].is_object()||row.get("output").is_none()){return Err("E_SCOPE: original fit behavior interfaces only".into());}
    let first=fit[0]["input"].as_object().unwrap();let keys=first.keys().collect::<BTreeSet<_>>();
    if fit.iter().any(|row|row["input"].as_object().unwrap().keys().collect::<BTreeSet<_>>()!=keys){return Err("E_EVIDENCE: new component input fields differ across original observations".into());}
    let mut records=BTreeMap::new();let mut parameters=vec![];let prefix=title(function);
    for key in first.keys(){if !identifier(key){return Err("E_SOURCE: new Kotlin input field requires an explicit identifier".into());}
        let values=fit.iter().map(|row|&row["input"][key]).collect::<Vec<_>>();
        let ty=infer_ty(&values,package,&format!("{prefix}{}",title(key)),&mut records)?;
        parameters.push(json!({"name":key,"type":ty.name()}));
    }
    let output=fit.iter().map(|row|&row["output"]).collect::<Vec<_>>();
    let result=infer_ty(&output,package,&format!("{prefix}Result"),&mut records)?;
    Ok(json!({"schema":"asterion.control.kotlin-new-value-declaration/1","path":path,"package":package,"name":function,
        "parameters":parameters,"returnType":result.name(),"dataClasses":records.into_values().map(|ty|json!({"type":ty})).collect::<Vec<_>>(),
        "contractBasis":"original fitting value shapes only","independentEvaluationUsedForInference":false,"publicationAuthorized":false}))
}
fn new_type(name:&str,records:&BTreeMap<String,Ty>,namespace:&str)->Result<Ty,String>{
    fn resolve(ty:Ty,records:&BTreeMap<String,Ty>,namespace:&str)->Result<Ty,String>{
        Ok(match ty{Ty::Nullable(inner)=>resolve(*inner,records,namespace)?.nullable(),Ty::List(inner)=>Ty::List(Box::new(resolve(*inner,records,namespace)?)),
            Ty::Named(name)=>{if let Some(value)=records.get(&name){value.clone()}else{let qualified=if namespace.is_empty(){name}else{format!("{namespace}.{name}")};records.get(&qualified).cloned().ok_or("E_SOURCE: new Kotlin named value contract not declared or imported")?}},other=>other})
    }
    resolve(Ty::parse_declared(name).ok_or("E_TYPE: new Kotlin value type")?,records,namespace)
}
/// Propose a single nominal contract owner when a previous component's
/// original fitting outputs actually recur as this component's fitting
/// input values, and the independently inferred complete record shapes
/// agree. Mere coincidentally equal field names are not enough.
pub(crate) fn unify_product_input_contract(declaration:&Value,parameter:&str,producer:&Value)->Result<Option<Value>,String>{
    let lookup=|d:&Value|->Result<BTreeMap<String,Ty>,String>{
        d["dataClasses"].as_array().into_iter().flatten().map(|row|{
            let ty:Ty=serde_json::from_value(row["type"].clone()).map_err(|e|e.to_string())?;
            Ok((ty.name(),ty))
        }).collect()
    };
    let consumer_types=lookup(declaration)?;let producer_types=lookup(producer)?;
    let fields=declaration["parameters"].as_array().ok_or("E_PRODUCT: consumer parameter contracts")?;
    let Some(index)=fields.iter().position(|row|row["name"]==parameter)else{return Ok(None);};
    let Some(local)=fields[index]["type"].as_str().and_then(|name|consumer_types.get(name))else{return Ok(None);};
    let Some(owner)=producer["returnType"].as_str().and_then(|name|producer_types.get(name))else{return Ok(None);};
    if !matches!(local,Ty::Record{..})||!matches!(owner,Ty::Record{..})||local.projection()!=owner.projection()||local.name()==owner.name(){return Ok(None);}
    let mut obsolete=BTreeSet::new();local.record_names(&mut obsolete);
    // Keep types still owned by any separate consumer parameter or output.
    let mut retained=BTreeSet::new();for (i,row)in fields.iter().enumerate(){if i==index{continue;}
        let name=row["type"].as_str().ok_or("E_PRODUCT: consumer input type")?;
        let ty=new_type(name,&consumer_types,declaration["package"].as_str().unwrap_or(""))
            .or_else(|_|Ty::parse_declared(name).ok_or_else(||String::from("E_PRODUCT: consumer input type")))?;ty.record_names(&mut retained);
    }
    let ty=new_type(declaration["returnType"].as_str().ok_or("E_PRODUCT: consumer output type")?,&consumer_types,declaration["package"].as_str().unwrap_or(""))?;ty.record_names(&mut retained);
    let mut proposed=declaration.clone();proposed["parameters"][index]["type"]=json!(owner.name());
    proposed["dataClasses"].as_array_mut().ok_or("E_PRODUCT: consumer nominal declarations")?.retain(|row|{
        let name=row["type"]["Record"]["qualified"].as_str().unwrap_or("");
        !obsolete.contains(name)||retained.contains(name)
    });
    Ok(Some(proposed))
}
/// Emit a genuinely NEW Kotlin declaration from a native constructed typed
/// program, not a fictional old source patch. The same source compiler
/// renders expressions and lexical bindings. Owned dependencies are actual
/// previously linked original or newly verified source declarations.
pub(crate) fn emit_new(declaration:&Value,program_value:&Value,linked_dependencies:&[Value])->Result<Value,String>{
    if declaration["schema"]!="asterion.control.kotlin-new-value-declaration/1"{return Err("E_SOURCE: new Kotlin declaration schema".into());}
    let path=nonempty(declaration,"path")?;let package=declaration["package"].as_str().ok_or("E_SOURCE: new Kotlin package")?;
    let function=nonempty(declaration,"name")?;
    if !canonical(&path)||!path.ends_with(".kt")||(!package.is_empty()&&!qualified(package))||!identifier(&function){return Err("E_SOURCE: canonical new Kotlin source identity".into());}
    let mut records=BTreeMap::<String,Ty>::new();let mut new_records=vec![];
    for row in declaration["dataClasses"].as_array().into_iter().flatten(){
        let ty:Ty=serde_json::from_value(row["type"].clone()).map_err(|e|e.to_string())?;
        let Ty::Record{qualified:record,fields}=&ty else{return Err("E_TYPE: new Kotlin data-class contract".into());};
        let local=record.rsplit('.').next().unwrap_or("");let expected=if package.is_empty(){local.to_owned()}else{format!("{package}.{local}")};
        if *record!=expected||!identifier(local)||fields.is_empty()||fields.iter().any(|(name,ty)|!identifier(name)||ty.unresolved_named())||
            records.insert(record.clone(),ty.clone()).is_some(){return Err("E_SOURCE: invalid new Kotlin data-class identity".into());}
        new_records.push(ty);
    }
    for dependency in linked_dependencies{for row in dependency["recordDeclarations"].as_array().into_iter().flatten(){
        let ty:Ty=serde_json::from_value(row["type"].clone()).map_err(|e|e.to_string())?;let Ty::Record{qualified,..}=&ty else{continue;};
        if let Some(old)=records.get(qualified){if old!=&ty{return Err("E_SOURCE: distinct owned Kotlin record identities conflict".into());}}
        else{records.insert(qualified.clone(),ty);}
    }}
    let compiler_records=records.values().cloned().collect::<Vec<_>>();
    let parameters=declaration["parameters"].as_array().ok_or("E_SOURCE: declared new Kotlin parameters")?;
    let mut params=BTreeMap::new();let mut written=vec![];
    for parameter in parameters{let name=nonempty(parameter,"name")?;let ty=new_type(parameter["type"].as_str().ok_or("E_TYPE: new declaration parameter type")?,&records,package)?;
        if !identifier(&name)||params.insert(name.clone(),ty.clone()).is_some(){return Err("E_SOURCE: duplicate or invalid new Kotlin parameter".into());}
        written.push(format!("{name}: {}",ty.name()));
    }
    let expected=new_type(declaration["returnType"].as_str().ok_or("E_TYPE: new declaration return type")?,&records,package)?;
    let mut routes=BTreeMap::new();
    for dependency in linked_dependencies{
        if dependency["state"]!="linked"||dependency["entry"]["language"]!="kotlin"||dependency["programDigest"]!=digest("control.engineering.source",&dependency["program"])?||
            dependency["ambientModuleCodeExecuted"]!=false{return Err("E_EVIDENCE: exact linked Kotlin dependency required for new source".into());}
        for symbol in dependency["resolvedSymbols"].as_array().into_iter().flatten(){
            let name=nonempty(symbol,"qualifiedSymbol")?;
            let Some(body)=dependency["program"]["functions"].get(&name)else{continue;};
            if program_value["functions"].get(&name)!=Some(body){continue;}
            let package=symbol["package"].as_str().ok_or("E_SOURCE: linked Kotlin package")?;
            let symbol_name=nonempty(symbol,"symbol")?;
            let member=symbol["receiverOwner"].is_string();
            if member&&symbol["private"]==true{continue;}
            let route=if member||package.is_empty(){symbol_name}else{format!("{package}.{symbol_name}")};
            if !qualified(&route){return Err("E_SOURCE: linked Kotlin route identity".into());}
            let types=symbol["resolvedValueTypes"]["parameters"].as_array().ok_or("E_TYPE: owned dependency parameter types")?
                .iter().map(|v|serde_json::from_value::<Ty>(v.clone()).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;
            let result:Ty=serde_json::from_value(symbol["resolvedValueTypes"]["return"].clone()).map_err(|e|e.to_string())?;
            if let Some(previous)=routes.get(&name){let previous:&NewRoute=previous;if previous.function!=*body||previous.qualified!=route||previous.member!=member{return Err("E_SOURCE: ambiguous new Kotlin dependency identity".into());}}
            else{routes.insert(name,NewRoute{qualified:route,member,types,result,function:body.clone()});}
        }
    }
    let original=Value::Null;let entry=json!({"language":"kotlin","path":path,"symbol":function,"parameterTypes":parameters.iter().map(|p|p["type"].clone()).collect::<Vec<_>>()});
    let prefix="__asterion_new_value_".to_owned();if params.keys().any(|name|name.starts_with(&prefix)){return Err("E_SOURCE: new Kotlin generated name collision".into());}
    let mut emitter=Emitter{program:program_value,original:&original,entry:&entry,new_routes:Some(&routes),new_records:&compiler_records,params,stack:BTreeSet::new(),prefix,serial:0};
    let mut body=String::from("{ ");let actual=emitter.sequence(&program_value["body"],BTreeMap::new(),&mut body,true,0)?;body.push_str(" }");
    if !expected.accepts(&actual){return Err("E_TYPE: native constructed program differs from reviewed new Kotlin return type".into());}
    let mut source=String::new();if !package.is_empty(){source.push_str(&format!("package {package}\n\n"));}
    for ty in &new_records{let Ty::Record{qualified,fields}=ty else{continue;};let name=qualified.rsplit('.').next().unwrap_or("");
        source.push_str(&format!("data class {name}({})\n\n",fields.iter().map(|(field,ty)|format!("val {field}: {}",ty.name())).collect::<Vec<_>>().join(", ")));
    }
    source.push_str(&format!("fun {function}({}): {} {body}\n",written.join(", "),expected.name()));
    Ok(json!({"schema":"asterion.control.new-source-candidate/1","state":"new-source-proposed","language":"kotlin","path":path,
        "package":package,"entry":entry,"source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),
        "nativeAuthoredSource":true,"originalSourceModified":false,"programDigest":digest("control.engineering.source",program_value)?,
        "linkedDependencyRoutes":routes.iter().map(|(name,route)|json!({"nativeSymbol":name,"qualifiedKotlinRoute":route.qualified})).collect::<Vec<_>>(),
        "publicationAuthorized":false,"verified":false}))
}
