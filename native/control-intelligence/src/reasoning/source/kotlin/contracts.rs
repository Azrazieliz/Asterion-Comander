//! Kotlin original source assertions: exact package/import binding and
//! typed literals from admitted test declarations. They are expected values,
//! never reports of executed tests or independent qualification.
use super::*;

fn path(t:&[Token],at:&mut usize,end:usize)->Option<String>{if *at>=end{return None;}let mut id=name(t.get(*at)?)?;*at+=1;
    while *at<end&&word(t,*at)=="."{*at+=1;id.push('.');id.push_str(&name(t.get(*at)?)?);*at+=1;}Some(id)}
fn imported(ns:&Namespace,surface:&str,known:&[&str])->bool{
    if surface.contains('.') {return known.contains(&surface);}
    let mut candidates=BTreeSet::new();for(target,alias,wildcard)in &ns.imports{
        if *wildcard{let qualified=format!("{target}.{surface}");if known.contains(&qualified.as_str()){candidates.insert(qualified);}}
        else if alias.as_deref().unwrap_or_else(||target.rsplit('.').next().unwrap_or(""))==surface{candidates.insert(target.clone());}
    }candidates.len()==1&&candidates.first().is_some_and(|s|known.contains(&s.as_str()))
}
fn literal(t:&[Token],source:&str,at:&mut usize,end:usize,allow_list:bool)->Option<(Value,Ty)>{literal_at(t,source,at,end,allow_list,0)}
fn literal_at(t:&[Token],source:&str,at:&mut usize,end:usize,allow_list:bool,depth:usize)->Option<(Value,Ty)>{
    if *at>=end||depth>=256{return None;}
    if allow_list&&matches!(word(t,*at),"listOf"|"emptyList"){
        let empty=word(t,*at)=="emptyList";*at+=1;
        let explicit=if word(t,*at)=="<"{*at+=1;let ty=type_tokens(t,at)?;if word(t,*at)!=">"{return None;}*at+=1;Some(ty)}else{None};
        if word(t,*at)!="("{return None;}*at+=1;let mut values=vec![];let mut inferred:Option<Ty>=None;
        while *at<end&&word(t,*at)!=")"{if empty{return None;}let(value,kind)=literal_at(t,source,at,end,allow_list,depth+1)?;
            if explicit.as_ref().is_some_and(|ty|!ty.accepts(&kind)){return None;}
            inferred=Some(if let Some(previous)=inferred{previous.join(&kind)?}else{kind});values.push(value);
            if word(t,*at)==","{*at+=1;}else if word(t,*at)!=")"{return None;}
        }
        if word(t,*at)!=")"{return None;}*at+=1;return Some((json!(values),Ty::List(Box::new(explicit.or(inferred)?))));
    }if word(t,*at)=="null"{*at+=1;return Some((Value::Null,Ty::Null));}if word(t,*at)=="true"||word(t,*at)=="false"{let v=word(t,*at)=="true";*at+=1;return Some((json!(v),Ty::Boolean));}
    if word(t,*at)=="<literal>"{let token=t.get(*at)?;*at+=1;let raw=source.get(token.byte..token.end)?;
        let triple=raw.starts_with("\"\"\"");if !raw.starts_with('"')||!raw.ends_with('"'){return None;}let width=if triple{3}else{1};let body=raw.get(width..raw.len().checked_sub(width)?)?;let mut output=String::new();let mut chars=body.chars();
        while let Some(c)=chars.next(){if !triple&&c=='\\'{output.push(match chars.next()?{'n'=>'\n','r'=>'\r','t'=>'\t','b'=>'\x08','"'=>'"','\''=>'\'','\\'=>'\\','$'=>'$',_=>return None});}
            else if c=='$'{return None;}else{output.push(c);}}return Some((json!(output),Ty::String));}
    let negative=word(t,*at)=="-";if negative{*at+=1;}let start=*at;
    while *at<end&&word(t,*at).len()==1&&word(t,*at).as_bytes()[0].is_ascii_digit()&&(*at==start||t[*at-1].end==t[*at].byte){*at+=1;}
    if start==*at{return None;}let value=source.get(t[start].byte..t[*at-1].end)?.parse::<i64>().ok()?;Some((json!(i32::try_from(if negative{-value}else{value}).ok()?),Ty::Int))
}
fn test_annotation(t:&[Token],d:&Decl,ns:&Namespace)->bool{
    if d.start==0{return false;}let mut start=d.start;while start>0&&t[start-1].identifier{start-=1;if start>=1&&word(t,start-1)=="."{start-=1;continue;}break;}
    if start==0||word(t,start-1)!="@"{return false;}let mut at=start;let Some(annotation)=path(t,&mut at,d.start)else{return false;};
    at==d.start&&imported(ns,&annotation,&["kotlin.test.Test","org.junit.Test","org.junit.jupiter.api.Test"])
}
fn bind_args(args:&[(Option<String>,Value,Ty)],row:&Value)->Option<Value>{
    let params=row["parameters"].as_array()?;if args.len()!=params.len(){return None;}let mut bound=serde_json::Map::new();let mut positional=0;let mut named=false;
    for (name,value,ty) in args{let parameter=if let Some(name)=name{named=true;params.iter().find(|p|p["name"]==*name)?}else{if named{return None;}let p=params.get(positional)?;positional+=1;p};
        if !parameter["type"].as_str().and_then(Ty::parse).is_some_and(|parameter|parameter.accepts(ty))||bound.insert(parameter["name"].as_str()?.to_owned(),value.clone()).is_some(){return None;}}
    Some(Value::Object(bound))
}
fn bind_call(ns:&Namespace,test_path:&str,target:&str,args:&[(Option<String>,Value,Ty)],catalog:&[Value])->Option<(Value,Value)> {
    let mut targets=BTreeSet::new();let mut explicit=false;
    if target.contains('.') {targets.insert(target.to_owned());}else{
        for(path,alias,wildcard)in &ns.imports{if !wildcard&&alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))==target{targets.insert(path.clone());explicit=true;}}
        targets.insert(if ns.package.is_empty(){target.into()}else{format!("{}.{target}",ns.package)});
        if !explicit{for(path,_,wildcard)in &ns.imports{if *wildcard{targets.insert(format!("{path}.{target}"));}}}
    }
    let mut matched=None;for row in catalog{if !row["qualified"].as_str().is_some_and(|v|targets.contains(v)){continue;}
        if row["private"]==true&&row["path"]!=test_path{continue;}if row["admitted"]!=true{return None;}
        if let Some(input)=bind_args(args,row){if matched.is_some(){return None;}matched=Some((row.clone(),input));}}
    matched
}
pub(crate) fn scan(source:&str,source_path:&str,entry:&Value,binding:&Value,catalog:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    if (source.len()as u64).saturating_mul(64)>memory{return Err("E_RESOURCE: Kotlin test source syntax admission".into());}
    let t=tokens(source,"kotlin",cancel)?;let pairs=pairs(&t)?;let ns=namespace(&t)?;let decls=declarations(&t,&pairs);let rows=catalog.as_array().ok_or("E_PROVENANCE: exact original Kotlin declaration catalog required")?;
    if decls.iter().any(|d|d.name=="assertEquals")||t.iter().enumerate().any(|(i,token)|matches!(token.word.as_str(),"class"|"object"|"typealias")&&word(&t,i+1)=="Test"){return Ok(vec![]);}
    let sha=asterion_store::persistence::hash(source.as_bytes());let mut result=vec![];
    let list_qualified=if ns.package.is_empty(){"listOf".to_owned()}else{format!("{}.listOf",ns.package)};let empty_qualified=if ns.package.is_empty(){"emptyList".to_owned()}else{format!("{}.emptyList",ns.package)};
    let allow_list=!decls.iter().any(|d|matches!(d.name.as_str(),"listOf"|"emptyList"))&&ns.imports.iter().all(|(path,alias,wildcard)|{
        if *wildcard{return matches!(path.as_str(),"kotlin.collections"|"kotlin"|"kotlin.test"|"org.junit");}
        let local=alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""));!matches!(local,"listOf"|"emptyList")||matches!(path.as_str(),"kotlin.collections.listOf"|"kotlin.collections.emptyList")
    })&& !rows.iter().any(|row|row["qualified"].as_str().is_some_and(|qualified|qualified==list_qualified||qualified==empty_qualified));
    for d in &decls{check(cancel)?;let Some(sig)=&d.sig else{continue;};if !sig.block||word(&t,d.index+1)!="("||word(&t,d.index+2)!=")"||!test_annotation(&t,d,&ns){continue;}
        let mut at=sig.body;let end=sig.end;let mut staged=vec![];let mut supported=true;
        while at<end{check(cancel)?;let start=at;
            let Some(assertion)=path(&t,&mut at,end)else{supported=false;break;};
            if !imported(&ns,&assertion,&["kotlin.test.assertEquals","org.junit.Assert.assertEquals","org.junit.jupiter.api.Assertions.assertEquals"])||word(&t,at)!="("{supported=false;break;}at+=1;
            let Some((expected,expected_ty))=literal(&t,source,&mut at,end,allow_list)else{supported=false;break;};if word(&t,at)!=","{supported=false;break;}at+=1;
            let Some(target)=path(&t,&mut at,end)else{supported=false;break;};if word(&t,at)!="("{supported=false;break;}at+=1;let mut args=vec![];
            while at<end&&word(&t,at)!=")"{
                let named=if t.get(at).is_some_and(|v|v.identifier)&&word(&t,at+1)=="="{let Some(label)=t.get(at).and_then(name)else{supported=false;break;};at+=2;Some(label)}else{None};
                let Some((value,ty))=literal(&t,source,&mut at,end,allow_list)else{supported=false;break;};args.push((named,value,ty));
                if word(&t,at)==","{at+=1;}else if word(&t,at)!=")"{supported=false;break;}
            }
            if !supported||word(&t,at)!=")"||word(&t,at+1)!=")"{supported=false;break;}at+=2;let stop=t[at-1].end;
            if word(&t,at)==";"{at+=1;}else if at<end&&t[at].line==t[at-1].line{supported=false;break;}
            let Some((selected,input))=bind_call(&ns,source_path,&target,&args,rows)else{supported=false;break;};
            if selected["path"]!=entry["path"]||selected["symbol"]!=entry["symbol"]||selected["parameterTypes"]!=entry["parameterTypes"]{continue;}
            if selected["sourceSha256"]!=binding["sourceSha256"]||!binding["returnType"].as_str().and_then(Ty::parse).is_some_and(|ty|ty.accepts(&expected_ty)){supported=false;break;}
            let begin=t[start].byte;let original=source.get(begin..stop).ok_or("E_SOURCE: Kotlin assertion outside exact original bytes")?;
            let id=digest("control.engineering.original-assertion",&json!({"path":source_path,"sourceSha256":sha,"startByte":begin,"endByte":stop,"entry":entry,"input":input,"output":expected}))?;
            staged.push(json!({"id":id,"sourceRoot":format!("sha256:{sha}"),"sourcePath":source_path,"sourceSha256":sha,"assertionSha256":asterion_store::persistence::hash(original.as_bytes()),"startByte":begin,"endByte":stop,"sourceFunction":d.name,"entry":entry,"input":input,"output":expected,"authority":"exact original Kotlin direct assertEquals expected-value syntax and source-owned call binding; no test execution","runtimeBindingEstablished":false,"observedPass":false,"publicationAuthorized":false}));
        }
        if supported{result.extend(staged);}
    }Ok(result)
}
