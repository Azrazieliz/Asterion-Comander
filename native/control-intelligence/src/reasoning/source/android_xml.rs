//! Non-executing XML source structure for Android declarations and resources.
//! Namespace ownership is explicit. No external entities, DTD, manifest merger,
//! Gradle execution or runtime permissions are inferred by this parser.
use super::*;
use crate::cognition::engineering::resident_bytes;
const ANDROID:&str="http://schemas.android.com/apk/res/android";
const XML:&str="http://www.w3.org/XML/1998/namespace";
#[derive(Clone)]
struct Scope{qname:String,namespaces:BTreeMap<String,String>,local:String,uri:String,id:String}
struct Scanner<'a>{source:&'a str,at:usize,lines:Vec<usize>,cancel:&'a AtomicBool}
impl Scanner<'_>{
    fn tail(&self)->&str{&self.source[self.at..]}
    fn take(&mut self,s:&str)->bool{if self.tail().starts_with(s){self.at+=s.len();true}else{false}}
    fn require(&mut self,s:&str)->Result<(),String>{if self.take(s){Ok(())}else{Err(format!("E_SOURCE: XML expected {s} at byte {}",self.at))}}
    fn ws(&mut self){while self.tail().starts_with(|c:char|c.is_whitespace()){self.at+=self.tail().chars().next().unwrap().len_utf8();}}
    fn name(&mut self)->Result<String,String>{
        let start=self.at;while let Some(c)=self.tail().chars().next(){if c.is_alphabetic()||c=='_'||c==':'||(self.at>start&&(c.is_alphanumeric()||matches!(c,'-'|'.'))){self.at+=c.len_utf8();}else{break;}}
        let value=&self.source[start..self.at];if value.is_empty()||value.split(':').count()>2||value.split(':').any(str::is_empty){return Err("E_SOURCE: XML qualified name".into());}Ok(value.into())
    }
    fn quoted(&mut self)->Result<String,String>{
        let delimiter=self.tail().chars().next().filter(|c|matches!(c,'\''|'"')).ok_or("E_SOURCE: quoted XML attribute")?;self.at+=1;
        let end=self.tail().find(delimiter).ok_or("E_SOURCE: unterminated XML attribute")?;let raw=&self.tail()[..end];
        if raw.contains('<'){return Err("E_SOURCE: raw XML attribute markup".into());}
        let value=decode(raw)?;self.at+=end+1;Ok(value)
    }
    fn skip(&mut self,end:&str)->Result<(),String>{let len=self.tail().find(end).ok_or("E_SOURCE: unclosed XML declaration")?;self.at+=len+end.len();Ok(())}
    fn line(&self,at:usize)->usize{self.lines.partition_point(|&line|line<at)+1}
}
fn decode(raw:&str)->Result<String,String>{
    let mut output=String::new();let mut tail=raw;
    while let Some(at)=tail.find('&'){
        output.push_str(&tail[..at]);tail=&tail[at+1..];let end=tail.find(';').ok_or("E_SOURCE: unterminated XML entity")?;
        let key=&tail[..end];let ch=match key{"lt"=>'<',"gt"=>'>',"amp"=>'&',"quot"=>'"',"apos"=>'\'',
            _=>{let number=if let Some(value)=key.strip_prefix("#x"){u32::from_str_radix(value,16).ok()}else{key.strip_prefix('#').and_then(|v|v.parse().ok())};
                number.and_then(char::from_u32).filter(|c|matches!(c,'\n'|'\r'|'\t')||*c>=' ').ok_or("E_SOURCE: external or unsupported XML entity")?}};
        output.push(ch);tail=&tail[end+1..];
    }output.push_str(tail);Ok(output)
}
fn split<'a>(name:&'a str,ns:&BTreeMap<String,String>,attribute:bool)->Result<(String,&'a str),String>{
    if let Some((prefix,local))=name.split_once(':'){let uri=ns.get(prefix).ok_or("E_SOURCE: unbound XML namespace")?;Ok((uri.clone(),local))}
    else{Ok((if attribute{String::new()}else{ns.get("").cloned().unwrap_or_default()},name))}
}
fn resource(value:&str)->Option<(&str,&str)>{
    let raw=value.strip_prefix('@')?;let raw=raw.strip_prefix('+').unwrap_or(raw);let (kind,name)=raw.split_once('/')?;
    if kind.is_empty()||name.is_empty()||name.contains('/')||kind.contains(char::is_whitespace)||name.contains(char::is_whitespace){return None;}Some((kind,name))
}
pub(super) fn analyze(source:&str,path:&str,revision:Option<&Value>,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
    if (source.len()as u64).saturating_mul(64)>memory{return Err("E_RESOURCE: Android XML source memory".into());}
    let mut scan=Scanner{source,at:0,lines:source.match_indices('\n').map(|(i,_)|i).collect(),cancel};
    if scan.take("\u{feff}"){}
    let mut stack:Vec<Scope>=vec![];let mut root=None;let mut package=None;
    let mut declarations=vec![];let mut references=vec![];let mut elements=0usize;let mut retained=0u64;let mut scope_bytes=0u64;
    while !scan.tail().is_empty(){
        cancelled(scan.cancel)?;
        if !scan.tail().starts_with('<'){
            let len=scan.tail().find('<').unwrap_or(scan.tail().len());let raw=&scan.tail()[..len];
            if stack.is_empty()&&!raw.trim().is_empty(){return Err("E_SOURCE: XML text outside root".into());}
            let _=decode(raw)?;scan.at+=len;continue;
        }
        let start=scan.at;scan.require("<")?;
        if scan.take("!--"){scan.skip("-->")?;continue;}
        if scan.take("?"){scan.skip("?>")?;continue;}
        if scan.take("![CDATA["){if stack.is_empty(){return Err("E_SOURCE: XML CDATA outside root".into());}scan.skip("]]>")?;continue;}
        if scan.tail().starts_with('!'){return Err("E_SOURCE: XML DTD and external declarations are not admitted".into());}
        if scan.take("/"){
            let name=scan.name()?;scan.ws();scan.require(">")?;
            let scope=stack.pop().ok_or("E_SOURCE: XML element nesting")?;if scope.qname!=name{return Err("E_SOURCE: XML element nesting".into());}scope_bytes=scope_bytes.saturating_sub(resident_bytes(&json!(scope.namespaces))?.saturating_mul(4));continue;
        }
        let qname=scan.name()?;let mut attributes=BTreeMap::new();let self_closed;
        loop{
            let before_ws=scan.at;scan.ws();if scan.take("/>"){self_closed=true;break;}if scan.take(">"){self_closed=false;break;}if scan.at==before_ws{return Err("E_SOURCE: XML attributes require whitespace".into());}
            let key=scan.name()?;scan.ws();scan.require("=")?;scan.ws();let value=scan.quoted()?;
            if attributes.insert(key,value).is_some(){return Err("E_SOURCE: duplicate XML attribute".into());}
        }
        let d_start=declarations.len();let r_start=references.len();if let Some(parent)=stack.last(){let bytes=resident_bytes(&json!(parent.namespaces))?.saturating_mul(4);if retained.saturating_add(scope_bytes).saturating_add(bytes)>memory{return Err("E_RESOURCE: nested XML namespace admission".into());}}let mut ns=stack.last().map(|s|s.namespaces.clone()).unwrap_or_else(||BTreeMap::from([("xml".into(),XML.into())]));
        for(key,value)in &attributes{
            if key=="xmlns"{ns.insert(String::new(),value.clone());}
            else if let Some(prefix)=key.strip_prefix("xmlns:"){if prefix=="xml"&&value!=XML||prefix=="xmlns"||value.is_empty(){return Err("E_SOURCE: invalid XML namespace".into());}ns.insert(prefix.into(),value.clone());}
        }
        let(uri,local)=split(&qname,&ns,false)?;let local=local.to_owned();let mut attrs=BTreeMap::new();
        for(key,value)in attributes{if key=="xmlns"||key.starts_with("xmlns:"){continue;}let(a_uri,a_local)=split(&key,&ns,true)?;
            if attrs.insert((a_uri,a_local.to_owned()),value).is_some(){return Err("E_SOURCE: duplicate expanded XML attribute".into());}}
        let get=|uri:&str,name:&str|attrs.get(&(uri.to_owned(),name.to_owned())).map(String::as_str);
        let id=format!("xml:{path}:{start}:{local}");let line=scan.line(start);let parent=stack.last().map(|s|s.id.clone());
        if stack.is_empty(){if root.is_some(){return Err("E_SOURCE: more than one XML root".into());}root=Some(local.clone());if local=="manifest"&&uri.is_empty(){package=get("","package").map(str::to_owned);}}
        elements+=1;
        if root.as_deref()==Some("manifest")&&uri.is_empty(){
            let parent_kind=stack.last().map(|s|s.local.as_str());
            let owner=matches!(local.as_str(),"application"|"instrumentation")&&parent_kind==Some("manifest")
                ||matches!(local.as_str(),"activity"|"activity-alias"|"service"|"receiver"|"provider")&&parent_kind==Some("application");
            if owner{
                declarations.push(json!({"kind":"android-component","element":local,"id":id,"parent":parent,"path":path,"line":line,"byteStart":start,"byteEnd":scan.at,
                    "className":get(ANDROID,"name"),"exportedDeclared":get(ANDROID,"exported"),"permissionDeclared":get(ANDROID,"permission"),"runtimeBindingEstablished":false}));
                for attr in if local=="activity-alias"{vec!["targetActivity"]}else{vec!["name"]}{
                    if let Some(written)=get(ANDROID,attr){references.push(json!({"kind":"android-component-class","owner":id,"path":path,"line":line,"target":written,"attribute":attr,"manifestPackage":package,"runtimeBindingEstablished":false}));}
                }
            }else if matches!(local.as_str(),"uses-permission"|"uses-permission-sdk-23"|"permission"|"uses-feature")&&parent_kind==Some("manifest"){
                declarations.push(json!({"kind":"android-declaration","element":local,"id":id,"path":path,"line":line,"name":get(ANDROID,"name"),"runtimeGrantObserved":false}));
            }else if local=="intent-filter"&&matches!(parent_kind,Some("activity"|"activity-alias"|"service"|"receiver"|"provider")){
                declarations.push(json!({"kind":"android-intent-filter","id":id,"parent":parent,"path":path,"line":line,"dispatchObserved":false}));
            }else if matches!(local.as_str(),"action"|"category")&&parent_kind==Some("intent-filter"){
                declarations.push(json!({"kind":"android-intent-declaration","element":local,"id":id,"parent":parent,"path":path,"line":line,"name":get(ANDROID,"name"),"dispatchObserved":false}));
            }
        }
        if root.as_deref()==Some("resources")&&stack.last().is_some_and(|s|s.local=="resources"&&s.uri.is_empty()){
            if let Some(name)=get("","name"){let kind=if local=="item"{get("","type").unwrap_or("item")}else{&local};declarations.push(json!({"kind":"android-resource","resourceType":kind,"name":name,"id":id,"path":path,"line":line,"runtimeResolved":false}));}
        }
        for((a_uri,a_name),value)in &attrs{if let Some((kind,name))=resource(value){if value.starts_with("@+"){declarations.push(json!({"kind":"android-resource","resourceType":kind,"name":name,"id":id,"path":path,"line":line,"runtimeResolved":false}));}references.push(json!({"kind":"android-resource-reference","owner":id,"path":path,"line":line,"attribute":a_name,"attributeNamespace":a_uri,"resourceType":kind,"target":name,"runtimeResolved":false}));}}
        if !self_closed{scope_bytes=scope_bytes.saturating_add(resident_bytes(&json!(ns))?.saturating_mul(4));stack.push(Scope{qname,namespaces:ns,local,uri,id});}
        for row in declarations[d_start..].iter().chain(&references[r_start..]){retained=retained.saturating_add(resident_bytes(row)?.saturating_mul(4));}
        if retained.saturating_add(scope_bytes).saturating_add(source.len()as u64)>memory{return Err("E_RESOURCE: retained Android XML structure".into());}
    }
    if !stack.is_empty()||root.is_none(){return Err("E_SOURCE: incomplete XML document".into());}
    Ok(json!({"path":path,"language":"xml","source_sha256":asterion_store::persistence::hash(source.as_bytes()),"revision_claim":revision,"lines":source.lines().count(),"symbols":[],"parser":"native namespace-aware inert XML structure","lexicalOnly":false,"semanticQualification":false,"androidXml":{"root":root,"manifestPackage":package,"elements":elements,"declarations":declarations,"references":references,"manifestMergeObserved":false,"runtimeBindingEstablished":false}}))
}

/// Original source candidates for declared Android component and resource
/// references. No manifest merger, resource selection or dispatch is executed.
#[derive(Default)]
pub(crate) struct Index{
    classes:BTreeMap<String,Vec<Value>>,
    resources:BTreeMap<(String,String),Vec<Value>>,
    namespaces:BTreeMap<String,BTreeSet<String>>,
}
impl Index{
    pub(crate) fn new(units:&[Value])->Self{
        let mut result=Self::default();
        for unit in units{
            let path=unit["path"].as_str().unwrap_or("");let file=&unit["file"];
            let package=file["kotlinNamespace"]["package"].as_str();
            if let Some(package)=package{
                for row in file["symbols"].as_array().into_iter().flatten().filter(|row|row["kind"]=="class"&&row["parent"].is_null()&&row["kotlinDeclarationEvidence"]=="exact-source-declaration"){
                    if let Some(name)=row["name"].as_str(){let qualified=if package.is_empty(){name.into()}else{format!("{package}.{name}")};
                        result.classes.entry(qualified).or_default().push(json!({"path":path,"symbol":row["id"],"language":"kotlin"}));}
                }
            }
            for row in file["javaNamespace"]["types"].as_array().into_iter().flatten(){
                if row["topLevel"]==true{if let Some(name)=row["name"].as_str(){result.classes.entry(name.into()).or_default().push(json!({"path":path,"symbol":row["symbol"],"language":"java"}));}}
            }
            for row in file["gradleStructure"]["declarations"].as_array().into_iter().flatten(){
                if row["kind"]=="android-setting"&&row["name"]=="namespace"&&row["value"]["kind"]=="literal"{
                    if let Some(namespace)=row["value"]["value"].as_str(){result.namespaces.entry(path.into()).or_default().insert(namespace.into());}
                }
            }
            if file["androidXml"].is_object(){
                for row in file["androidXml"]["declarations"].as_array().into_iter().flatten(){
                    if row["kind"]!="android-resource"{continue;}
                    if let (Some(kind),Some(name))=(row["resourceType"].as_str(),row["name"].as_str()){
                        result.resources.entry((kind.into(),name.into())).or_default().push(json!({"path":path,"symbol":row["id"],"evidence":"original XML resource declaration"}));
                    }
                }
                // Conventional Android file resource name, not a resolved build variant.
                if let Some((_,tail))=path.rsplit_once("/res/"){
                    if let Some((folder,name))=tail.split_once('/'){
                        let kind=folder.split('-').next().unwrap_or("");let name=name.strip_suffix(".xml").filter(|name|!name.contains('/'));
                        if kind!="values"&&!kind.is_empty(){if let Some(name)=name{result.resources.entry((kind.into(),name.into())).or_default().push(json!({"path":path,"symbol":format!("xml-file:{path}"),"evidence":"conventional resource source path"}));}}
                    }
                }
            }
        }result
    }
    pub(crate) fn link(&self,unit:&Value,row:&Value,gradle:&super::gradle_kotlin::ProjectIndex)->Value{
        let target=row["target"].as_str().unwrap_or("");let kind=row["kind"].as_str().unwrap_or("");let mut candidates=vec![];let mut qualified=BTreeSet::<String>::new();
        if kind=="android-component-class"&&!target.contains("$")&&!target.starts_with('@'){
            if target.starts_with('.')||!target.contains('.') {
                let mut namespaces=BTreeSet::new();
                if let Some(package)=row["manifestPackage"].as_str(){if !package.is_empty()&&!package.contains('$'){namespaces.insert(package.to_owned());}}
                // Modern manifests commonly omit package. Resolve only retained
                // exact literal Gradle namespace candidates for the owner.
                let owner=gradle.owner(unit);
                for module in owner["ownerCandidates"].as_array().into_iter().flatten(){
                    for path in module["candidateBuildPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
                        if let Some(values)=self.namespaces.get(path){namespaces.extend(values.iter().cloned());}
                    }
                }
                for namespace in namespaces{qualified.insert(if target.starts_with('.') {format!("{namespace}{target}")}else{format!("{namespace}.{target}")});}
            }else{qualified.insert(target.into());}
            for name in &qualified{if let Some(rows)=self.classes.get(name){candidates.extend(rows.iter().cloned().map(|mut row|{row["qualifiedName"]=json!(name);row}));}}
        }else if kind=="android-resource-reference"{
            let resource_type=row["resourceType"].as_str().unwrap_or("");
            if !resource_type.contains(':'){if let Some(rows)=self.resources.get(&(resource_type.to_owned(),target.to_owned())){candidates.extend(rows.iter().cloned());}}
        }
        json!({"kind":kind,"path":row["path"],"line":row["line"],"owner":row["owner"],"target":target,"qualifiedCandidates":qualified,"candidateSymbols":candidates,
            "resolution":if candidates.is_empty(){"unresolved"}else if candidates.len()==1{"source-candidate"}else{"ambiguous-source-candidates"},"runtimeBindingEstablished":false,"manifestMergeObserved":false,"resourceSelectionObserved":false})
    }
}
