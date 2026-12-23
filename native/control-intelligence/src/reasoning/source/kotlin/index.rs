//! Kotlin source-scope index: exact declarations, imports, lexical ownership,
//! and candidate links to Kotlin/Java units. Candidates are not JVM overload
//! resolution or application runtime behavior.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Default)]struct Scope{package:String,imports:Vec<(String,Option<String>,bool)>}
pub(crate) struct Index{scopes:BTreeMap<String,Scope>,by_qualified:BTreeMap<String,Vec<Value>>,owners:BTreeMap<String,String>}
impl Index{
    pub(crate) fn new<'a>(files:impl Iterator<Item=&'a Value>)->Self{
        let mut result=Self{scopes:BTreeMap::new(),by_qualified:BTreeMap::new(),owners:BTreeMap::new()};
        for file in files{
            let path=file["path"].as_str().unwrap_or("");let language=file["language"].as_str().unwrap_or("");
            if language=="java"{
                let ns=&file["javaNamespace"];
                for ty in ns["types"].as_array().into_iter().flatten(){if let Some(name)=ty["name"].as_str(){result.by_qualified.entry(name.into()).or_default().push(json!({"path":path,"symbol":ty["symbol"],"sourceName":ty["simpleName"],"qualifiedName":name,"kind":"java-type"}));}}
                for method in file["symbols"].as_array().into_iter().flatten(){if let(Some(owner),Some(name))=(method["javaOwner"].as_str(),method["name"].as_str()){
                    result.by_qualified.entry(format!("{owner}.{name}")).or_default().push(json!({"path":path,"symbol":method["id"],"sourceName":name,"kind":"java-method","owner":owner}));}}
                continue;
            }
            if language!="kotlin"{continue;}let ns=&file["kotlinNamespace"];
            let package=ns["package"].as_str().unwrap_or("").to_owned();let imports=ns["imports"].as_array().into_iter().flatten().filter_map(|row|Some((row["target"].as_str()?.to_owned(),row["alias"].as_str().map(str::to_owned),row["wildcard"]==true))).collect::<Vec<_>>();
            let mut types=BTreeMap::new();let rows=file["symbols"].as_array().into_iter().flatten().collect::<Vec<_>>();
            // Top-level type ownership precedes member lookup; nested types
            // inherit a path only from an already observed lexical parent.
            let mut pending=rows.iter().copied().filter(|row|matches!(row["kind"].as_str(),Some("class"|"object"|"interface"|"enum"|"typealias"))).collect::<Vec<_>>();
            loop{let before=pending.len();pending.retain(|row|{
                let(Some(id),Some(name))=(row["id"].as_str(),row["name"].as_str())else{return false;};let qualified=if let Some(parent)=row["parent"].as_str(){let Some(owner)=types.get(parent)else{return true;};format!("{owner}.{name}")}
                    else if package.is_empty(){name.into()}else{format!("{package}.{name}")};
                types.insert(id.to_owned(),qualified.clone());result.by_qualified.entry(qualified.clone()).or_default().push(json!({"path":path,"symbol":id,"sourceName":name,"kind":"kotlin-type","qualifiedName":qualified}));false
            });if pending.len()==before{break;}}
            for row in rows{if row["kind"]!="function"{continue;}let(Some(name),Some(id))=(row["name"].as_str(),row["id"].as_str())else{continue;};
                let owner=row["parent"].as_str().and_then(|id|types.get(id));if let Some(owner)=owner{result.owners.insert(id.into(),owner.clone());}
                let qualified=if let Some(owner)=owner{format!("{owner}.{name}")}else if row["kotlinTopLevel"]==true{if package.is_empty(){name.to_owned()}else{format!("{package}.{name}")}}else{continue;};
                result.by_qualified.entry(qualified.clone()).or_default().push(json!({"path":path,"symbol":id,"sourceName":name,"kind":"kotlin-function","qualifiedName":qualified,"owner":owner}));
            }
            result.scopes.insert(path.into(),Scope{package,imports});
        }result
    }
    pub(crate) fn import_paths(&self,row:&Value)->BTreeSet<String>{let mut paths=BTreeSet::new();let target=row["target"].as_str().unwrap_or("");if row["wildcard"]==true{
        let prefix=format!("{target}.");for(_,values)in self.by_qualified.range(prefix.clone()..).take_while(|(key,_)|key.starts_with(&prefix)){for row in values{if let Some(path)=row["path"].as_str(){paths.insert(path.into());}}}
    }else if let Some(values)=self.by_qualified.get(target){for row in values{if let Some(path)=row["path"].as_str(){paths.insert(path.into());}}}paths}
    pub(crate) fn type_scope(&self,path:&str,row:&Value)->Value{
        let Some(scope)=self.scopes.get(path)else{return Value::Null;};let written=row["writtenName"].as_str().unwrap_or("");let mut names=BTreeSet::new();
        if let Some(qualified)=row["qualifiedName"].as_str(){names.insert(qualified.to_owned());}
        else{
            let first=written.split('.').next().unwrap_or("");let suffix=written.strip_prefix(first).unwrap_or("");
            let mut explicit=false;for(import,alias,wildcard)in &scope.imports{if !wildcard&&alias.as_deref().unwrap_or_else(||import.rsplit('.').next().unwrap_or(""))==first{names.insert(format!("{import}{suffix}"));explicit=true;}}
            if !explicit{names.insert(if scope.package.is_empty(){written.into()}else{format!("{}.{written}",scope.package)});if written.contains('.') {names.insert(written.into());}
                for(import,_,wildcard)in &scope.imports{if *wildcard{names.insert(format!("{import}.{written}"));}}}
        }
        let mut candidates=BTreeMap::new();for name in &names{for candidate in self.by_qualified.get(name).into_iter().flatten(){if !matches!(candidate["kind"].as_str(),Some("kotlin-type"|"java-type")){continue;}
            candidates.insert((candidate["path"].as_str().unwrap_or(""),candidate["symbol"].as_str().unwrap_or("")),candidate.clone());}}
        let rows=candidates.into_values().collect::<Vec<_>>();json!({"state":if rows.is_empty(){"unresolved"}else if rows.len()==1{"lexical-source-candidate"}else{"ambiguous"},"candidateSymbols":rows,"runtimeBindingEstablished":false})
    }
    pub(crate) fn call_scope(&self,path:&str,row:&Value)->Value{
        let Some(scope)=self.scopes.get(path)else{return Value::Null;};let target=row["target"].as_str().unwrap_or("");let mut qualified=BTreeSet::new();
        let qualify=|name:&str,out:&mut BTreeSet<String>|{let first=name.split('.').next().unwrap_or("");let suffix=name.strip_prefix(first).unwrap_or("");let mut explicit=false;
            for(import,alias,wildcard)in &scope.imports{if !wildcard&&alias.as_deref().unwrap_or_else(||import.rsplit('.').next().unwrap_or(""))==first{out.insert(format!("{import}{suffix}"));explicit=true;}}
            if !scope.package.is_empty(){out.insert(format!("{}.{name}",scope.package));}else{out.insert(name.to_owned());}
            if name.contains('.') {out.insert(name.to_owned());}
            if !explicit{for(import,_,wildcard)in &scope.imports{if *wildcard{out.insert(format!("{import}.{name}"));}}}
        };
        if let Some(receiver)=row["qualifier"].as_str(){qualify(&format!("{receiver}.{target}"),&mut qualified);}else{qualify(target,&mut qualified);
            if let Some(owner)=row["caller"].as_str().and_then(|caller|self.owners.get(caller)){qualified.insert(format!("{owner}.{target}"));}}
        let mut candidates=BTreeMap::new();for name in &qualified{for candidate in self.by_qualified.get(name).into_iter().flatten(){if matches!(candidate["kind"].as_str(),Some("kotlin-function"|"java-method")){candidates.insert((candidate["path"].as_str().unwrap_or(""),candidate["symbol"].as_str().unwrap_or("")),candidate.clone());}}}
        let rows=candidates.into_values().collect::<Vec<_>>();json!({"state":if rows.is_empty(){"unresolved"}else if rows.len()==1{"lexical-candidate"}else{"ambiguous"},"candidateSymbols":rows,"scopeBasis":"exact Kotlin package/import and lexical declaration ownership; Java source type candidates","runtimeBindingEstablished":false})
    }
}
