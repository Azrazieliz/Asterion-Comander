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
struct Parser<'a>{source:&'a str,path:&'a str,t:Vec<Token>,pairs:BTreeMap<usize,usize>,rows:Vec<Value>,cancel:&'a AtomicBool}
impl Parser<'_>{
    fn text(&self,start:usize,end:usize)->Option<&str>{if start>=end{return None;}self.source.get(self.t.get(start)?.byte..self.t.get(end-1)?.end)}
    fn string(&self,start:usize,end:usize)->Option<String>{if end!=start+1||word(&self.t,start)!="<literal>"{return None;}let raw=self.text(start,end)?;let triple=raw.starts_with("\"\"\"");if !raw.starts_with('"')||!raw.ends_with('"'){return None;}let width=if triple{3}else{1};let body=raw.get(width..raw.len().checked_sub(width)?)?;let mut result=String::new();let mut chars=body.chars();while let Some(c)=chars.next(){if !triple&&c=='\\'{result.push(match chars.next()?{'n'=>'\n','r'=>'\r','t'=>'\t','b'=>'\x08','"'=>'"','\\'=>'\\','$'=>'$',_=>return None});}
        else if c=='$'{return None;}else{result.push(c);}}Some(result)}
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
    fn record(&mut self,scope:&[String],kind:&str,start:usize,end:usize,fields:Value){let mut row=json!({"kind":kind,"scope":scope,"path":self.path,"startByte":self.t[start].byte,"endByte":self.t[end-1].end,"line":self.t[start].line,"sourceDeclared":true,"buildExecutionObserved":false});if let Some(fields)=fields.as_object(){for(key,value)in fields{row[key]=value.clone();}}self.rows.push(row);}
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
            if matches!(word(&self.t,i),"{"|"("|"["){i=self.pairs.get(&i).map_or(i+1,|close|close+1);continue;}
            let mut at=i;let Some(name)=ident(&self.t,&mut at,end)else{i+=1;continue;};
            if word(&self.t,at)=="="&&word(&self.t,at+1)!="="{let stop=self.boundary(at+1,end);if stop>at+1{
                let kind=if scope.first().is_some_and(|s|s=="android"){Some("android-setting")}else if scope.is_empty()&&name=="rootProject.name"{Some("root-project-name")}else{None};
                if let Some(kind)=kind{let value=self.static_value(at+1,stop);self.record(scope,kind,i,stop,json!({"name":name,"value":value}));}i=stop;continue;}}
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
pub(super) fn analyze(source:&str,path:&str,cancel:&AtomicBool)->Result<Value,String>{
    let t=tokens(source,"kotlin",cancel)?;let p=pairs(&t)?;let mut parser=Parser{source,path,t,pairs:p,rows:vec![],cancel};let end=parser.t.len();parser.scan(0,end,&[],0)?;
    Ok(json!({"schema":"asterion.control.gradle-kotlin-declarations/1","kind":if path.ends_with("settings.gradle.kts"){"settings"}else{"build"},"declarations":parser.rows,"buildExecutionObserved":false,"dependencyResolutionObserved":false,"dynamicDeclarationsEvaluated":false}))
}
