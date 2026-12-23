//! Static semantics of declared Gradle Kotlin DSL configuration. Parse exact
//! settings/build declarations, plugin IDs, Android configuration and project
//! dependency expressions. Never execute a build script or claim resolved
//! dynamic plugin, version-catalog, compiler or source-set behavior.
use super::{Token,tokens,pairs};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
fn word(t:&[Token],i:usize)->&str{t.get(i).map(|t|t.word.as_str()).unwrap_or("")}
fn ident(t:&[Token],at:&mut usize,end:usize)->Option<String>{if *at>=end||!t[*at].identifier{return None;}let mut id=t[*at].word.clone();*at+=1;
    while *at+1<end&&word(t,*at)=="."&&t[*at+1].identifier{id.push('.');id.push_str(&t[*at+1].word);*at+=2;}Some(id)}
struct Parser<'a>{source:&'a str,path:&'a str,t:Vec<Token>,pairs:BTreeMap<usize,usize>,rows:Vec<Value>,bindings:BTreeMap<String,String>,memory:u64,cancel:&'a AtomicBool}
impl Parser<'_>{
    fn text(&self,start:usize,end:usize)->Option<&str>{if start>=end{return None;}self.source.get(self.t.get(start)?.byte..self.t.get(end-1)?.end)}
    fn string(&self,start:usize,end:usize)->Option<String>{
        if end!=start+1{return None;}
        if self.t.get(start)?.identifier{return self.bindings.get(word(&self.t,start)).cloned();}
        if word(&self.t,start)!="<literal>"{return None;}let raw=self.text(start,end)?;
        if self.path.ends_with(".gradle")&&raw.starts_with('\'')&&raw.ends_with('\''){
            let width=if raw.starts_with("'''"){3}else{1};let body=raw.get(width..raw.len().checked_sub(width)?)?;
            let mut out=String::new();let mut chars=body.chars();
            while let Some(c)=chars.next(){if c=='\\'{out.push(match chars.next()?{'n'=>'\n','r'=>'\r','t'=>'\t','b'=>'\x08','\''=>'\'','\\'=>'\\',_=>return None});}else{out.push(c);}}return Some(out);
        }
        let triple=raw.starts_with("\"\"\"");if !raw.starts_with('"')||!raw.ends_with('"'){return None;}let width=if triple{3}else{1};
        let body=raw.get(width..raw.len().checked_sub(width)?)?;let mut result=String::new();let mut chars=body.chars().peekable();
        while let Some(c)=chars.next(){
            if !triple&&c=='\\'{result.push(match chars.next()?{'n'=>'\n','r'=>'\r','t'=>'\t','b'=>'\x08','"'=>'"','\\'=>'\\','$'=>'$',_=>return None});}
            else if c=='$'{
                let mut name=String::new();if chars.peek()==Some(&'{'){chars.next();let mut closed=false;while let Some(v)=chars.next(){if v=='}'{closed=true;break;}if !v.is_alphanumeric()&&v!='_'{return None;}name.push(v);}if !closed{return None;}}
                else{while chars.peek().is_some_and(|v|v.is_alphanumeric()||*v=='_'){name.push(chars.next()?);}}
                if name.is_empty(){return None;}result.push_str(self.bindings.get(&name)?);
            }else{result.push(c);}
        }Some(result)
    }
    fn args(&self,open:usize,close:usize)->Option<Vec<(usize,usize)>>{let mut result=vec![];let mut at=open+1;let mut start=at;while at<close{
        match word(&self.t,at){"("|"["|"{"=>{at=self.pairs.get(&at)?.checked_add(1)?;},","=>{if start==at{return None;}result.push((start,at));at+=1;start=at;},_=>at+=1}}
        if start<close{result.push((start,close));}Some(result)}
    fn call(&self,start:usize,end:usize)->Option<(String,Vec<(usize,usize)>)>{let mut at=start;let name=ident(&self.t,&mut at,end)?;if word(&self.t,at)!="("{return None;}let close=*self.pairs.get(&at)?;if close+1!=end{return None;}Some((name,self.args(at,close)?))}
    fn literal(&self,start:usize,end:usize)->Option<Value>{if let Some(value)=self.string(start,end){return Some(json!(value));}let text=self.text(start,end)?;if text=="true"{return Some(json!(true));}if text=="false"{return Some(json!(false));}if text.chars().all(|c|c.is_ascii_digit()||c=='-' ){return text.parse::<i64>().ok().map(|n|json!(n));}None}
    fn static_value(&self,start:usize,end:usize)->Value{
        if let Some(value)=self.literal(start,end){return json!({"kind":"literal","value":value});}
        let mut at=start;if let Some(name)=ident(&self.t,&mut at,end){if at==end&&name.starts_with("libs."){return json!({"kind":"version-catalog-alias","alias":name,"resolved":false});}}
        if let Some((name,args))=self.call(start,end){if name=="file"&&args.len()==1{if let Some(path)=self.string(args[0].0,args[0].1){return json!({"kind":"file-path","path":path});}}}
        json!({"kind":"dynamic-unresolved","expressionSha256":self.text(start,end).map(|text|asterion_store::persistence::hash(text.as_bytes()))})
    }
    fn dependency(&self,start:usize,end:usize)->Option<Value>{
        if let Some(coordinate)=self.string(start,end){let parts=coordinate.split(':').collect::<Vec<_>>();if (2..=4).contains(&parts.len())&&parts.iter().all(|p|!p.is_empty()){return Some(json!({"kind":"external-module","coordinate":coordinate,"resolved":false}));}return None;}
        let mut at=start;if let Some(name)=ident(&self.t,&mut at,end){if at==end&&name.starts_with("libs."){return Some(json!({"kind":"version-catalog-alias","alias":name,"resolved":false}));}}
        let (call,args)=self.call(start,end)?;if args.len()!=1{return None;}let(mut a,b)=args[0];
        if call=="project"{if word(&self.t,a)=="path"&&word(&self.t,a+1)=="="{a+=2;}let module=self.string(a,b)?;if !module.starts_with(':'){return None;}return Some(json!({"kind":"project","module":module,"resolved":false}));}
        if matches!(call.as_str(),"platform"|"enforcedPlatform"|"testFixtures"){return Some(json!({"kind":call,"dependency":self.dependency(a,b)?}));}None
    }
    fn record(&mut self,scope:&[String],kind:&str,start:usize,end:usize,fields:Value){let mut row=json!({"kind":kind,"scope":scope,"path":self.path,"startByte":self.t[start].byte,"endByte":self.t[end-1].end,"line":self.t[start].line,"sourceDeclared":true,"buildExecutionObserved":false});if !self.bindings.is_empty(){row["staticLiteralBindings"]=json!(self.bindings);}if let Some(fields)=fields.as_object(){for(key,value)in fields{row[key]=value.clone();}}self.rows.push(row);}
    fn boundary(&self,start:usize,end:usize)->usize{let mut at=start;while at<end{if word(&self.t,at)==";"{return at;}if at>start&&self.t[at].line>self.t[at-1].line&&!matches!(word(&self.t,at),"."|"+"){return at;}if matches!(word(&self.t,at),"("|"["|"{"){if let Some(close)=self.pairs.get(&at){at=close+1;continue;}}at+=1;}at}
    fn known_scope(scope:&[String],name:&str)->bool{
        match scope.last().map(String::as_str){None=>matches!(name,"plugins"|"android"|"dependencies"|"pluginManagement"|"dependencyResolutionManagement"|"buildscript"|"kotlin"),
            Some("android")=>matches!(name,"defaultConfig"|"buildFeatures"|"externalNativeBuild"|"buildTypes"|"productFlavors"|"sourceSets"|"compileOptions"|"packaging"|"lint"),
            Some("defaultConfig")=>matches!(name,"ndk"|"externalNativeBuild"),Some("externalNativeBuild")=>matches!(name,"cmake"|"ndkBuild"),
            Some("pluginManagement"|"dependencyResolutionManagement"|"buildscript")=>matches!(name,"repositories"|"plugins"|"dependencies"|"versionCatalogs"),
            Some("buildTypes"|"productFlavors"|"sourceSets")=>true,Some("kotlin")=>matches!(name,"compilerOptions"|"jvmToolchain"),_=>false}
    }
    fn scan(&mut self,start:usize,end:usize,scope:&[String],depth:usize)->Result<(),String>{
        if depth>=256{return Err("E_RESOURCE: Gradle DSL scope stack admission".into());}let mut i=start;
        while i<end{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Gradle original source analysis".into());}
            let needed=(self.source.len() as u64).saturating_mul(64).saturating_add((self.rows.len()as u64).saturating_mul(2048));
            if needed>self.memory{return Err("E_RESOURCE: Gradle static declaration and loop expansion admission".into());}
            // Interpret only finite, source-literal iteration and interpolation.
            // No arbitrary settings code, function evaluation or environment access.
            if word(&self.t,i)=="for"&&word(&self.t,i+1)=="("{
                if let Some(close)=self.pairs.get(&(i+1)).copied(){if word(&self.t,close+1)=="{"{
                    if let Some(body_end)=self.pairs.get(&(close+1)).copied(){
                        let variable=self.t.get(i+2).filter(|token|token.identifier).map(|token|token.word.clone());
                        let values=if word(&self.t,i+3)=="in"{self.call(i+4,close).filter(|(name,_)|name=="listOf").and_then(|(_,args)|args.into_iter().map(|(a,b)|self.string(a,b)).collect::<Option<Vec<_>>>())}else{None};
                        if let(Some(variable),Some(values))=(variable,values){
                            let previous=self.bindings.get(&variable).cloned();
                            for value in values{self.bindings.insert(variable.clone(),value);self.scan(close+2,body_end,scope,depth+1)?;}
                            if let Some(previous)=previous{self.bindings.insert(variable,previous);}else{self.bindings.remove(&variable);}
                        }else{self.record(scope,"dynamic-loop-unresolved",i,body_end+1,json!({"expressionSha256":self.text(i,body_end+1).map(|text|asterion_store::persistence::hash(text.as_bytes()))}));}
                        i=body_end+1;continue;
                    }
                }}
            }
            if matches!(word(&self.t,i),"{"|"("|"["){i=self.pairs.get(&i).map_or(i+1,|close|close+1);continue;}
            let mut at=i;let Some(name)=ident(&self.t,&mut at,end)else{i+=1;continue;};
            if word(&self.t,at)=="="&&word(&self.t,at+1)!="="{let stop=self.boundary(at+1,end);if stop>at+1{
                let kind=if scope.first().is_some_and(|s|s=="android"){Some("android-setting")}else if scope.is_empty()&&name=="rootProject.name"{Some("root-project-name")}else{None};
                if let Some(kind)=kind{let value=self.static_value(at+1,stop);self.record(scope,kind,i,stop,json!({"name":name,"value":value}));}i=stop;continue;}}
            // Groovy Gradle command syntax is a static declaration form, not
            // an invitation to evaluate Groovy scripts. Only source literals
            // and existing admitted project/dependency expressions enter it.
            if self.path.ends_with(".gradle")&&at<end&&!matches!(word(&self.t,at),"("|"{"|"}"|";"){
                let stop=self.boundary(at,end);
                if stop>at{
                    let mut handled=false;
                    if scope.first().is_some_and(|s|s=="android")&&self.literal(at,stop).is_some(){
                        self.record(scope,"android-setting",i,stop,json!({"name":name,"value":self.static_value(at,stop)}));handled=true;
                    }else if scope.is_empty()&&matches!(name.as_str(),"include"|"includeBuild"){
                        let mut cursor=at;let mut parts=vec![];let mut valid=true;
                        while cursor<stop{if let Some(value)=self.string(cursor,cursor+1){parts.push(value);}else{valid=false;break;}cursor+=1;if cursor<stop{if word(&self.t,cursor)!=","{valid=false;break;}cursor+=1;}}
                        if valid{for value in parts{if name=="include"&&value.starts_with(':'){self.record(scope,"included-project",i,stop,json!({"module":value}));}else if name=="includeBuild"{self.record(scope,"included-build",i,stop,json!({"path":value}));}}handled=true;}
                    }else if scope.last().is_some_and(|s|s=="dependencies"){
                        if let Some(dependency)=self.dependency(at,stop){self.record(scope,"dependency",i,stop,json!({"configuration":name,"dependency":dependency}));handled=true;}
                    }else if scope.last().is_some_and(|s|s=="plugins")&&name=="id"{
                        if let Some(id)=self.string(at,at+1){let mut pos=at+1;let mut version=Value::Null;let mut apply=Value::Null;let mut valid=true;
                            while pos<stop{let key=word(&self.t,pos);if pos+1>=stop||!matches!(key,"version"|"apply"){valid=false;break;}let value=self.static_value(pos+1,pos+2);if key=="version"{version=value;}else{apply=value;}pos+=2;}
                            if valid{self.record(scope,"plugin",i,stop,json!({"plugin":{"kind":"plugin-id","id":id},"version":version,"apply":apply}));handled=true;}
                        }
                    }
                    if handled{i=stop;continue;}
                }
            }
            if word(&self.t,at)=="("{let Some(close)=self.pairs.get(&at).copied()else{break;};let args=self.args(at,close).unwrap_or_default();let mut stop=close+1;
                if scope.last().is_some_and(|s|s=="plugins")&&args.len()==1&&matches!(name.as_str(),"id"|"kotlin"|"alias"){
                    let plugin=if name=="alias"{self.static_value(args[0].0,args[0].1)}else if let Some(id)=self.string(args[0].0,args[0].1){json!({"kind":"plugin-id","id":if name=="kotlin"{format!("org.jetbrains.kotlin.{id}")}else{id}})}else{self.static_value(args[0].0,args[0].1)};
                    let mut version=Value::Null;let mut apply=Value::Null;while stop+1<end&&matches!(word(&self.t,stop),"version"|"apply"){
                        let key=word(&self.t,stop);let a=stop+1;let mut b=a+1;if key=="version"&&self.t[a].identifier{let mut cursor=a;if ident(&self.t,&mut cursor,end).is_some(){b=cursor;}}
                        let value=self.static_value(a,b);if key=="version"{version=value;}else{apply=value;}stop=b;}
                    self.record(scope,"plugin",i,stop,json!({"plugin":plugin,"version":version,"apply":apply}));
                }else if scope.last().is_some_and(|s|s=="dependencies")&&args.len()==1{if let Some(dependency)=self.dependency(args[0].0,args[0].1){self.record(scope,"dependency",i,stop,json!({"configuration":name,"dependency":dependency}));}}
                else if scope.is_empty()&&matches!(name.as_str(),"include"|"includeBuild"){
                    for(a,b)in &args{if let Some(value)=self.string(*a,*b){if name=="include"&&value.starts_with(':'){self.record(scope,"included-project",i,stop,json!({"module":value}));}else if name=="includeBuild"{self.record(scope,"included-build",i,stop,json!({"pathValue":value}));}}}
                }else if scope.is_empty()&&name=="project"&&args.len()==1&&word(&self.t,stop)=="."&&word(&self.t,stop+1)=="projectDir"&&word(&self.t,stop+2)=="="{
                    let expr_start=stop+3;let end_value=self.boundary(expr_start,end);if let Some(module)=self.string(args[0].0,args[0].1){self.record(scope,"project-directory",i,end_value,json!({"module":module,"value":self.static_value(expr_start,end_value)}));}stop=end_value;
                }
                if word(&self.t,stop)=="{"{if let Some(close)=self.pairs.get(&stop).copied(){if Self::known_scope(scope,&name){let mut nested=scope.to_vec();nested.push(name.clone());self.scan(stop+1,close,&nested,depth+1)?;}stop=close+1;}}
                i=stop;continue;
            }
            if word(&self.t,at)=="{"{if let Some(close)=self.pairs.get(&at).copied(){if Self::known_scope(scope,&name){let mut nested=scope.to_vec();nested.push(name);self.scan(at+1,close,&nested,depth+1)?;}i=close+1;continue;}}
            i=at.max(i+1);
        }Ok(())
    }
}
pub(super) fn analyze(source:&str,path:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
    if (source.len()as u64).saturating_mul(64)>memory{return Err("E_RESOURCE: static Gradle declaration source memory".into());}
    let groovy=path.ends_with(".gradle");let t=tokens(source,if groovy{"groovy"}else{"kotlin"},cancel)?;let p=pairs(&t)?;let mut parser=Parser{source,path,t,pairs:p,rows:vec![],bindings:BTreeMap::new(),memory,cancel};let end=parser.t.len();parser.scan(0,end,&[],0)?;
    Ok(json!({"schema":"asterion.control.gradle-kotlin-declarations/2","dialect":if groovy{"groovy"}else{"kotlin"},"kind":if matches!(path.rsplit('/').next(),Some("settings.gradle.kts"|"settings.gradle")){"settings"}else{"build"},"declarations":parser.rows,"buildExecutionObserved":false,"dependencyResolutionObserved":false,"dynamicDeclarationsEvaluated":false}))
}


/// Resolve declared Gradle project paths against the exact retained settings
/// roots and build units. This is source-level candidate linkage, never
/// execution of settings/build scripts or dependency resolution.
#[derive(Default)]
pub(crate) struct ProjectIndex{
    roots:BTreeMap<String,RootProject>,
    build_paths:std::collections::BTreeSet<String>,
}
#[derive(Default)]
struct RootProject{
    settings_path:String,
    modules:BTreeMap<String,Option<String>>,
    mappings:BTreeMap<String,Vec<Option<String>>>,
}
fn source_dir(path:&str)->&str{path.rsplit_once('/').map_or("",|(dir,_)|dir)}
fn local_path(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&!path.chars().any(char::is_control)&&path.split('/').all(|part|!part.is_empty()&&part!="."&&part!="..")}
fn root_join(root:&str,path:&str)->String{if root.is_empty(){path.into()}else if path.is_empty(){root.into()}else{format!("{root}/{path}")}}
fn relative_project_path(root:&str,path:&str)->Option<String>{
    if path.starts_with('/')||path.contains('\\')||path.chars().any(char::is_control){return None;}
    let mut parts=root.split('/').filter(|part|!part.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    for part in path.split('/'){match part{""|"."=>{},".."=>{parts.pop()?;},_=>parts.push(part.into())}}
    Some(parts.join("/"))
}
fn gradle_module_dir(module:&str)->Option<String>{
    if module==":"{return Some(String::new());}
    let path=module.strip_prefix(':')?.replace(':',"/");local_path(&path).then_some(path)
}
impl ProjectIndex{
    pub(crate) fn new<'a>(units:impl Iterator<Item=&'a Value>)->Self{
        let units=units.collect::<Vec<_>>();let mut result=Self::default();
        for unit in &units{let path=unit["path"].as_str().unwrap_or("");let name=path.rsplit('/').next().unwrap_or("");
            if matches!(name,"build.gradle.kts"|"build.gradle"){result.build_paths.insert(path.into());}
            if !matches!(name,"settings.gradle.kts"|"settings.gradle"){continue;}
            let mut root=RootProject{settings_path:path.into(),..RootProject::default()};
            root.modules.insert(":".into(),Some(String::new()));
            for declaration in unit["file"]["gradleStructure"]["declarations"].as_array().into_iter().flatten(){
                let Some(module)=declaration["module"].as_str()else{continue;};
                if declaration["kind"]=="included-project"{root.modules.insert(module.into(),gradle_module_dir(module));}
                else if declaration["kind"]=="project-directory"{
                    let directory=if declaration["value"]["kind"]=="file-path"{declaration["value"]["path"].as_str().filter(|relative|relative_project_path(source_dir(path),relative).is_some()).map(str::to_owned)}else{None};
                    root.mappings.entry(module.into()).or_default().push(directory);
                }
            }
            result.roots.insert(source_dir(path).into(),root);
        }
        result
    }
    pub(crate) fn owner(&self,unit:&Value)->Value{
        let path=unit["path"].as_str().unwrap_or("");let directory=source_dir(path);
        let mut candidates=vec![];let mut best=None;
        for(root_dir,root)in &self.roots{for(module,default)in &root.modules{
            let relative=match root.mappings.get(module){Some(mappings)=>mappings.last().and_then(Option::as_ref),None=>default.as_ref()};
            let Some(full)=relative.and_then(|relative|relative_project_path(root_dir,relative))else{continue;};
            if !full.is_empty()&&directory!=full&& !directory.strip_prefix(full.as_str()).is_some_and(|tail|tail.starts_with('/')){continue;}
            let score=(full.len(),root_dir.len());if best.is_some_and(|prior|prior>score){continue;}
            if best.is_none_or(|prior|prior<score){candidates.clear();best=Some(score);}
            let builds=["build.gradle.kts","build.gradle"].into_iter().map(|name|root_join(&full,name)).filter(|candidate|self.build_paths.contains(candidate)).collect::<Vec<_>>();
            let relative_path=if full.is_empty(){path}else{path.strip_prefix(full.as_str()).unwrap_or(path).trim_start_matches('/')};
            let source_set=relative_path.strip_prefix("src/").and_then(|tail|tail.split_once('/')).map(|(set,_)|set);
            candidates.push(json!({"module":module,"directory":full,"settingsSourcePath":root.settings_path,"candidateBuildPaths":builds,"conventionalSourceSet":source_set,"sourceSetResolvedByBuild":false}));
        }}
        json!({"kind":"gradle-source-owner","path":path,"target":path,"ownerCandidates":candidates,"resolution":if candidates.is_empty(){"unresolved"}else if candidates.len()==1{"declared-directory-source-candidate"}else{"ambiguous"},"runtimeBindingEstablished":false,"buildExecutionObserved":false,"dependencyResolutionObserved":false})
    }
    pub(crate) fn link(&self,unit:&Value,row:&Value)->Value{
        let path=unit["path"].as_str().unwrap_or("");let module=row["module"].as_str().or_else(||row["dependency"]["module"].as_str()).unwrap_or("");
        let directory=source_dir(path);let settings=row["kind"]=="included-project";
        let selected=if settings{self.roots.get_key_value(directory)}else{self.roots.iter().filter(|(root,_)|root.is_empty()||directory==root.as_str()||directory.strip_prefix(root.as_str()).is_some_and(|tail|tail.starts_with('/'))).max_by_key(|(root,_)|root.len())};
        let(mut candidates,mut settings_path,mut module_dir,mut reason)=(vec![],Value::Null,Value::Null,"settings-source-unavailable");
        if let Some((root_dir,root))=selected{
            settings_path=json!(root.settings_path);
            if let Some(default)=root.modules.get(module){
                let resolved=match root.mappings.get(module){Some(mappings)=>mappings.last().and_then(Option::as_ref),None=>default.as_ref()};
                if let Some(full)=resolved.and_then(|relative|relative_project_path(root_dir,relative)){module_dir=json!(full);
                    for name in ["build.gradle.kts","build.gradle"]{let build=root_join(&full,name);if self.build_paths.contains(&build){candidates.push(build);}}
                    reason=if candidates.is_empty(){"declared-module-build-source-unavailable"}else if candidates.len()==1{"declared-project-source-candidate"}else{"ambiguous-build-source"};
                }else{reason="dynamic-or-ambiguous-project-directory";}
            }else{reason="project-not-declared-in-retained-settings";}
        }
        json!({"kind":"gradle-project-link","path":path,"line":row["line"],"target":module,"configuration":row["configuration"],"settingsSourcePath":settings_path,
            "declaredProjectDirectory":module_dir,"candidateSourcePaths":candidates,"resolution":reason,"sourceDeclarationKind":row["kind"],"runtimeBindingEstablished":false,"buildExecutionObserved":false,"dependencyResolutionObserved":false})
    }
}
