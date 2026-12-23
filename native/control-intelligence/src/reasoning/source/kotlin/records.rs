//! Exact immutable Kotlin data-class source ownership. Only constructors
//! whose original declaration proves immutable value fields and no body,
//! defaults, delegation or init effects enter this native value lane.
use super::*;

#[derive(Clone)]
pub(super) struct Definition{
    pub qualified:String,pub path:String,pub sha:String,pub symbol:String,
    pub ns:Namespace,pub fields:Vec<(String,Ty)>,
}
#[derive(Default)]
pub(super) struct Catalog{by_name:BTreeMap<String,Vec<Definition>>}
fn from_type(value:&Value)->Option<Ty>{
    if value["kind"]!="named"||value["typeParameter"]==true{return None;}
    let written=value["writtenName"].as_str()?;
    let args=value["arguments"].as_array()?;
    let ty=if written=="List"||written=="kotlin.collections.List"{
        if args.len()!=1||args[0]["variance"]!="invariant"{return None;}
        Ty::List(Box::new(from_type(&args[0]["type"])?))
    }else{
        if !args.is_empty(){return None;}
        Ty::parse_declared(written)?
    };
    Some(if value["nullable"]==true{ty.nullable()}else{ty})
}
pub(super) fn definitions(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,ns:&Namespace,path:&str,sha:&str,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let mut result=vec![];
    for header in type_graph::class_headers(source,t,p,ns,path,cancel)?{
        check(cancel)?;let meta=&header.metadata;let symbol=&header.symbol;
        if p.iter().any(|(&open,&close)|word(t,open)=="{"&&open<symbol.start&&symbol.end<close){continue;}
        if t[symbol.start..symbol.index].iter().any(|tok|matches!(tok.word.as_str(),"private"|"protected"|"internal"|"expect"|"actual"|"annotation")){continue;}
        if t.get(symbol.index+1..symbol.end).unwrap_or(&[]).iter().take_while(|tok|tok.word!="(").any(|tok|matches!(tok.word.as_str(),"private"|"protected"|"internal"|"@")){continue;}
        if meta["classKind"]!="data"||meta["constructorSyntaxComplete"]!=true||meta["supertypeSyntaxComplete"]!=true||
            meta["typeParameters"].as_array().is_none_or(|rows|!rows.is_empty())||
            meta["supertypes"].as_array().is_none_or(|rows|!rows.is_empty()){continue;}
        // Permit an original data class body containing only explicitly
        // declared ordinary methods. No property initializer, init block,
        // accessor, nested type, delegation or constructor side effect can
        // enter this value lane. Reached method bodies are lowered separately.
        let mut members=vec![];let mut body_admitted=true;
        if let Some(open)=symbol.body{
            let Some(&close)=p.get(&open)else{continue;};let mut at=open+1;
            while at<close{
                check(cancel)?;if word(t,at)==";"{at+=1;continue;}
                let mut fun=at;while matches!(word(t,fun),"public"|"private"|"internal"){fun+=1;}
                if word(t,fun)!="fun"{body_admitted=false;break;}
                let Some((decl,next))=signature(t,p,fun,true)else{body_admitted=false;break;};
                if next<=at||next>close||!decl.sig.as_ref().is_some_and(|sig|sig.admitted){body_admitted=false;break;}
                members.push(json!({"funToken":fun,"name":decl.name,"nameStartByte":t[decl.index].byte}));
                at=next;
            }
        }
        if !body_admitted{continue;}
        if !annotations(t,p,symbol.start,ns).is_empty(){continue;}
        let Some(parameters)=meta["primaryConstructorParameters"].as_array().filter(|v|!v.is_empty())else{continue;};
        let mut fields=vec![];let mut seen=BTreeSet::new();let mut valid=true;
        for row in parameters{
            let Some(name)=row["name"].as_str()else{valid=false;break;};
            let Some(ty)=from_type(&row["type"])else{valid=false;break;};
            if row["constructorProperty"]!="val"||row["defaultDeclared"]!=false||row["varargDeclared"]!=false||!seen.insert(name){valid=false;break;}
            fields.push(json!({"name":name,"type":ty.name()}));
        }
        if !valid{continue;}
        let qualified=if ns.package.is_empty(){symbol.name.clone()}else{format!("{}.{}",ns.package,symbol.name)};
        let imports=ns.imports.iter().map(|(target,alias,wildcard)|json!({"target":target,"alias":alias,"wildcard":wildcard})).collect::<Vec<_>>();
        result.push(json!({"qualifiedName":qualified,"symbol":symbol.id,"sourceName":symbol.name,"path":path,"sourceSha256":sha,"package":ns.package,
            "imports":imports,"fields":fields,"memberFunctions":members,"constructorStartByte":t[symbol.start].byte,"constructorEndByte":t[symbol.end].end,"immutableValueConstructor":true,"compilerBindingEstablished":false}));
    }
    Ok(result)
}
impl Catalog{
    pub fn from_definitions(rows:impl Iterator<Item=Value>)->Result<Self,String>{
        let mut result=Self::default();for row in rows{
            if row["immutableValueConstructor"]!=true||row["compilerBindingEstablished"]!=false{continue;}
            let qualified=nonempty(&row,"qualifiedName")?;let path=nonempty(&row,"path")?;let sha=nonempty(&row,"sourceSha256")?;let symbol=nonempty(&row,"sourceName")?;
            let package=row["package"].as_str().ok_or("E_SOURCE: record package")?.to_owned();
            if qualified!=(if package.is_empty(){symbol.clone()}else{format!("{package}.{symbol}")})||!canonical(&path)||sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_EVIDENCE: original record declaration identity".into());}
            let imports=row["imports"].as_array().ok_or("E_SOURCE: record imports")?.iter().map(|v|Ok((nonempty(v,"target")?,v["alias"].as_str().map(str::to_owned),v["wildcard"]==true))).collect::<Result<Vec<_>,String>>()?;
            let mut seen=BTreeSet::new();
            let fields=row["fields"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: record fields")?.iter().map(|v|{
                let name=nonempty(v,"name")?;if !seen.insert(name.clone()){return Err("E_SOURCE: repeated record field".into());}
                let ty=Ty::parse_declared(&nonempty(v,"type")?).ok_or(UNSUPPORTED)?;Ok((name,ty))
            }).collect::<Result<Vec<_>,String>>()?;
            result.by_name.entry(qualified.clone()).or_default().push(Definition{qualified,path,sha,symbol,ns:Namespace{package,imports},fields});
        }Ok(result)
    }
    pub fn definition(&self,qualified:&str)->Option<&Definition>{let rows=self.by_name.get(qualified)?;(rows.len()==1).then(||&rows[0])}
    pub fn select(&self,ns:&Namespace,written:&str)->Result<Option<&Definition>,String>{
        let mut names=BTreeSet::new();if written.contains('.') {names.insert(written.to_owned());}
        let first=written.split('.').next().unwrap_or("");let suffix=written.strip_prefix(first).unwrap_or("");
        let mut explicit=false;for(path,alias,wildcard)in &ns.imports{if !wildcard&&alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))==first{names.insert(format!("{path}{suffix}"));explicit=true;}}
        if !explicit{names.insert(if ns.package.is_empty(){written.into()}else{format!("{}.{written}",ns.package)});for(path,_,wildcard)in &ns.imports{if *wildcard{names.insert(format!("{path}.{written}"));}}}
        let mut found=vec![];for name in names{if let Some(rows)=self.by_name.get(&name){found.extend(rows);}}
        if found.len()>1{return Err("E_SCOPE: ambiguous original Kotlin data class constructor".into());}
        Ok(found.into_iter().next())
    }
    pub fn resolve(&self,ns:&Namespace,ty:&Ty)->Result<Ty,String>{self.resolve_inner(ns,ty,&mut BTreeSet::new(),0)}
    fn resolve_inner(&self,ns:&Namespace,ty:&Ty,active:&mut BTreeSet<String>,depth:usize)->Result<Ty,String>{
        if depth>=256{return Err("E_RESOURCE: Kotlin record type resolution stack admission".into());}
        match ty{
            Ty::Named(written)=>{let def=self.select(ns,written)?.ok_or("E_UNSUPPORTED: named Kotlin type has no exact admitted data-class value definition")?;
                if !active.insert(def.qualified.clone()){return Err("E_UNSUPPORTED: recursive Kotlin record type requires recursive input schema".into());}
                let fields=def.fields.iter().map(|(name,ty)|Ok((name.clone(),self.resolve_inner(&def.ns,ty,active,depth+1)?))).collect::<Result<Vec<_>,String>>()?;
                active.remove(&def.qualified);Ok(Ty::Record{qualified:def.qualified.clone(),fields})},
            Ty::Nullable(inner)=>Ok(self.resolve_inner(ns,inner,active,depth+1)?.nullable()),
            Ty::List(inner)=>Ok(Ty::List(Box::new(self.resolve_inner(ns,inner,active,depth+1)?))),
            Ty::Record{..}=>Ok(ty.clone()),other=>Ok(other.clone())
        }
    }
    pub fn type_for(&self,def:&Definition)->Result<Ty,String>{self.resolve(&def.ns,&Ty::Named(def.qualified.clone()))}
}
