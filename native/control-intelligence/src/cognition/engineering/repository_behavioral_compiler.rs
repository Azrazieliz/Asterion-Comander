//! Original issue contrast to owned source guard invention. Actual compiler
//! execution is delegated to an explicitly authorized isolated host; no
//! repository code is run by native inference or silently published.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original behavioral compiler frontier".into())}else{Ok(())}}
#[derive(Clone,Debug)]
struct Tok{word:String,a:usize,b:usize}
fn lex(s:&str)->Vec<Tok>{
 let bytes=s.as_bytes();let mut result=vec![];let mut i=0;
 while i<bytes.len(){
  if bytes[i].is_ascii_whitespace(){i+=1;continue;}
  if bytes[i..].starts_with(b"//"){i+=2;while i<bytes.len()&&bytes[i]!=b'\n'{i+=1;}continue;}
  if bytes[i..].starts_with(b"/*"){i+=2;while i+1<bytes.len()&&!bytes[i..].starts_with(b"*/"){i+=1;}i=(i+2).min(bytes.len());continue;}
  let a=i;
  if matches!(bytes[i],b'"'|b'\''){let quote=bytes[i];i+=1;while i<bytes.len(){if bytes[i]==b'\\'{i=(i+2).min(bytes.len());continue;}let b=bytes[i];i+=1;if b==quote{break;}}}
  else if bytes[i].is_ascii_alphanumeric()||matches!(bytes[i],b'_'|b'$'){i+=1;while i<bytes.len()&&(bytes[i].is_ascii_alphanumeric()||matches!(bytes[i],b'_'|b'$')){i+=1;}}
  else {i+=s[i..].chars().next().unwrap().len_utf8();}
  if let Some(word)=s.get(a..i){result.push(Tok{word:word.to_owned(),a,b:i});}
 }
 result
}
fn id(s:&str)->bool{!s.is_empty()&&s.bytes().enumerate().all(|(i,c)|c.is_ascii_alphabetic()||matches!(c,b'_'|b'$')||i>0&&c.is_ascii_digit())}
fn one_edit(a:&str,b:&str)->bool{
 if a==b{return true;}let a=a.as_bytes();let b=b.as_bytes();
 if a.len().abs_diff(b.len())>1{return false;}
 if a.len()==b.len(){return a.iter().zip(b).filter(|(x,y)|x!=y).count()==1;}
 let (small,large)=if a.len()<b.len(){(a,b)}else{(b,a)};
 (0..large.len()).any(|i|small.iter().copied().eq(large[..i].iter().chain(&large[i+1..]).copied()))
}
#[derive(Clone)]
struct Invocation{owner:String,method:String,input:String,a:usize,b:usize}
fn invocations(s:&str)->Vec<Invocation>{
 let w=lex(s);let mut out=vec![];
 for row in w.windows(6){
  if id(&row[0].word)&&row[1].word=="."&&id(&row[2].word)&&row[3].word=="("&&row[5].word==")"{
   if let Ok(input)=serde_json::from_str::<String>(&row[4].word){out.push(Invocation{owner:row[0].word.clone(),method:row[2].word.clone(),input,a:row[0].a,b:row[5].b});}
  }
 }
 out
}
fn original_contrast(s:&str)->Option<(Invocation,Invocation)>{
 let calls=invocations(s);if calls.len()!=2{return None;}
 let (a,b)=(&calls[0],&calls[1]);if a.input!=b.input||a.input.is_empty(){return None;}
 let gap=s.get(a.b..b.a)?.to_ascii_lowercase();let tail=s.get(b.b..)?.trim().to_ascii_lowercase();
 if !gap.contains("returns")||!gap.contains("as expected")||!gap.contains("while")||!tail.starts_with("returns false"){return None;}
 // Reference execution is the stable type-checked JDK parsing interface
 // explicitly mentioned by the original reporter, not an arbitrary call.
 if !matches!((a.owner.as_str(),a.method.as_str()),("Float","parseFloat")|("Double","parseDouble")|("Integer","parseInt")|("Long","parseLong")){return None;}
 Some((a.clone(),b.clone()))
}
fn guards(source:&str,span:[usize;2])->Vec<(usize,usize,String)>{
 let Some(body)=source.get(span[0]..span[1])else{return vec![];};let tokens=lex(body);let mut out=vec![];
 for i in 0..tokens.len(){
  if tokens[i].word!="if"||tokens.get(i+1).is_none_or(|t|t.word!="("){continue;}
  let mut depth=1usize;let mut end=i+2;
  while end<tokens.len(){match tokens[end].word.as_str(){"("=>depth+=1,")"=>{depth-=1;if depth==0{break;}},_=>{}}end+=1;}
  if end>=tokens.len()||end<=i+2{continue;}
  let rest=&tokens[end+1..];let start=if rest.first().is_some_and(|t|t.word=="{"){1}else{0};
  if rest.get(start..start+3).is_some_and(|r|r[0].word=="return"&&r[1].word=="false"&&r[2].word==";"){
   let a=tokens[i+1].b+span[0];let b=tokens[end].a+span[0];if let Some(value)=source.get(a..b){out.push((a,b,value.to_owned()));}
  }
 }
 out
}
fn probes(input:&str,source_method:&str)->Vec<Value>{
 let mut rows=BTreeMap::<String,&str>::new();rows.insert(input.into(),"original-reported-contrast");
 let chars=input.chars().collect::<Vec<_>>();
 // Relational neighborhood: preserve input syntax and mutate existing
 // character positions, length, and source-attested leading sign. These
 // are derived scenarios, not independently supplied tests.
 for(i,&ch)in chars.iter().enumerate(){
  let mut removed=chars.clone();removed.remove(i);rows.entry(removed.iter().collect()).or_insert("reference-neighborhood");
  if ch.is_ascii_digit(){for d in ['0','1','7','9']{let mut v=chars.clone();v[i]=d;rows.entry(v.iter().collect()).or_insert("reference-neighborhood");}}
  else if ch.is_ascii_punctuation(){let mut v=chars.clone();v.insert(i,ch);rows.entry(v.iter().collect()).or_insert("reference-neighborhood");}
 }
 if chars.last().is_some_and(|ch|ch.is_ascii_punctuation()){
  for append in ['0','7','a']{rows.entry(format!("{input}{append}")).or_insert("reference-neighborhood");}
 }
 if source_method.contains("'-'"){
  let existing=rows.keys().cloned().collect::<Vec<_>>();
  for v in existing{if !v.starts_with('-'){rows.entry(format!("-{v}")).or_insert("reference-neighborhood");}}
 }
 for v in ["unrelated","", "+", " ", "12e3","1,2"]{rows.entry(v.into()).or_insert("original-preservation");}
 rows.into_iter().map(|(input,mode)|json!({"input":input,"expectationMode":mode})).collect()
}
// A reporter's explicit test snippet establishes constructor identity,
// invocation and expected boolean without a manually supplied entry point.
#[derive(Clone,Debug)]
struct InstanceIssue{class:String,variable:String,method:String,input:String,arguments:Vec<String>}
fn original_instance_issue(s:&str)->Option<InstanceIssue>{
 let lower=s.to_ascii_lowercase();
 if !lower.contains("returns false")||!(lower.contains("valid ")||lower.contains("expected true")){return None;}
 let t=lex(s);let mut matches=vec![];
 for w in t.windows(9){
  if !id(&w[0].word)||!id(&w[1].word)||w[2].word!="="||w[3].word!="new"||w[4].word!=w[0].word||w[5].word!="("||!id(&w[6].word)||w[7].word!=")"{continue;}
  let array=&w[6].word;let mut values=None;
  for i in 0..t.len().saturating_sub(6){
   if t[i].word!="String"||t[i+1].word!="["||t[i+2].word!="]"||t[i+3].word!=*array||t[i+4].word!="="||t[i+5].word!="{"{continue;}
   let mut args=vec![];let mut j=i+6;
   while j<t.len(){let Ok(arg)=serde_json::from_str::<String>(&t[j].word)else{break;};args.push(arg);j+=1;if j>=t.len(){break;}if t[j].word=="}"{values=Some(args);break;}if t[j].word!=","{break;}j+=1;}
  }
  let Some(arguments)=values else{continue;};
  for call in invocations(s){if call.owner==w[1].word&&!call.input.is_empty(){matches.push(InstanceIssue{class:w[0].word.clone(),variable:call.owner,method:call.method,input:call.input,arguments:arguments.clone()});}}
 }
 if matches.len()==1{matches.pop()}else{None}
}
/// A narrow inferred neighborhood of URI path text. Only punctuation
/// actually observed in the reported path is introduced into candidates.
/// Reference URI syntax does not stand in for the repository's full policy.
fn uri_neighborhood(report:&InstanceIssue)->Option<(Vec<char>,Vec<Value>)>{
 let input=&report.input;let (scheme,rest)=input.split_once("://")?;
 if !report.arguments.iter().any(|a|a==scheme)||rest.is_empty(){return None;}
 let slash=rest.find('/')?;let authority=&rest[..slash];if authority.is_empty(){return None;}
 let path=&rest[slash..];if path.contains(['?','#',' '])||path.ends_with('/')||path.contains("//"){return None;}
 let punctuation=path.chars().filter(|ch|ch.is_ascii_punctuation()&&*ch!='/').collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 if punctuation.is_empty(){return None;}
 let base=format!("{scheme}://{authority}");
 let clean=path.chars().map(|ch|if ch.is_ascii_punctuation()&&ch!='/'{'a'}else{ch}).collect::<String>();
 let mut probes=BTreeMap::new();probes.insert(input.to_string(),"explicit-positive");
 probes.entry(format!("{base}{clean}")).or_insert("reference-neighborhood");
 for ch in &punctuation{
  probes.entry(format!("{base}/a{ch}b")).or_insert("reference-neighborhood");
  probes.entry(format!("{base}/a/b{ch}c")).or_insert("reference-neighborhood");
  let replaced=path.chars().map(|c|if c==*ch{'a'}else{c}).collect::<String>();
  probes.entry(format!("{base}{replaced}")).or_insert("reference-neighborhood");
 }
 for invalid in [format!("{base}/a b"),format!("invalid-scheme://{authority}{path}"),format!("{scheme}:///a"),"".to_owned()]{probes.entry(invalid).or_insert("original-preservation");}
 Some((punctuation,probes.into_iter().map(|(input,mode)|json!({"input":input,"expectationMode":mode})).collect()))
}
/// Discover literal positive character-class insertion slots in original
/// source strings. Preserve existing regex text and Java string escapes;
/// actual compilation and behavior decide whether a slot is meaningful.
fn regex_character_slots(source:&str,chars:&[char])->Vec<(usize,String,String)>{
 let mut alternatives=BTreeSet::new();
 for tok in lex(source){
  if !tok.word.starts_with('"')||!tok.word.ends_with('"'){continue;}
  let b=tok.word.as_bytes();let mut i=1;let mut start=None;
  while i+1<b.len(){
   if b[i]==b'\\'{i=(i+2).min(b.len());continue;}
   if b[i]==b'['&&start.is_none(){start=Some(i+1);i+=1;continue;}
   if b[i]==b']'{if let Some(a)=start.take(){
    if a<i&&b[a]!=b'^'{
     let class=&tok.word[a..i];
     for &ch in chars{
      if class.contains(ch)||matches!(ch,'"'|'\\'|'['|']'|'^'|'-'){continue;}
      alternatives.insert((tok.a+i,String::new(),ch.to_string()));
     }
    }
   }}
   i+=1;
  }
 }
 alternatives.into_iter().collect()
}
fn instance_regex_proposal(q:&Value,discover:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let objective=q["probeObjective"].as_str().unwrap_or("");
 let Some(report)=original_instance_issue(objective)else{return Ok(None);};
 let Some((punctuation,probes))=uri_neighborhood(&report)else{return Ok(None);};
 let mut candidates=vec![];
 for file in q["snapshot"]["files"].as_array().into_iter().flatten(){
  check(c)?;let Some(path)=file["path"].as_str()else{continue;};
  if path.rsplit('/').next()!=Some(format!("{}.java",report.class).as_str()){continue;}
  let Some(source)=file["source"].as_str()else{continue;};let tokens=lex(source);
  if !tokens.windows(2).any(|w|w[0].word=="class"&&w[1].word==report.class){continue;}
  if !tokens.windows(7).any(|w|w[0].word=="public"&&w[1].word=="boolean"&&w[2].word==report.method&&w[3].word=="("&&w[4].word=="String"&&id(&w[5].word)&&w[6].word==")"){continue;}
  if !tokens.windows(7).any(|w|w[0].word=="public"&&w[1].word==report.class&&w[2].word=="("&&w[3].word=="String"&&w[4].word=="["&&w[5].word=="]"&&id(&w[6].word)){continue;}
  let Some(p)=tokens.iter().position(|t|t.word=="package")else{continue;};
  let package=tokens[p+1..].iter().take_while(|t|t.word!=";").map(|t|t.word.as_str()).collect::<String>();
  if package.is_empty(){continue;}
  candidates.push((path,source,format!("{package}.{}",report.class)));
 }
 if candidates.len()!=1{return Ok(None);}
 let(path,source,owner)=candidates.pop().unwrap();let sha=asterion_store::persistence::hash(source.as_bytes());
 let mut edits=vec![];
 for (offset,before,replacement) in regex_character_slots(source,&punctuation){
  check(c)?;let mut changed=source.to_owned();changed.insert_str(offset,&replacement);
  let body=json!({"sourcePath":path,"beforeSha256":sha,"span":[offset,offset],"before":before,"replacement":replacement,"afterSha256":asterion_store::persistence::hash(changed.as_bytes()),"construction":"source-attested-positive-character-class-extension"});
  edits.push(json!({"candidateId":digest("control.source.behavioral.compiler.edit",&body)?,"edit":body}));
 }
 if edits.is_empty(){return Ok(None);}
 let plan_body=json!({"schema":"asterion.control.original-behavioral-compiler-plan/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"sourceIndexDigest":discover["sourceIndexDigest"],"entry":{"language":"java","path":path,"type":owner,"symbol":report.method},"originalSourceSha256":sha,"sourceRoleBinding":{"reportedMethod":report.method,"reportedVariable":report.variable,"exactSymbol":true,"constructor":{"parameterTypes":["String[]"],"arguments":[report.arguments]},"confirmedMeaningEstablished":false},"reference":{"class":"java.net.URI","method":"create","interpretation":"syntactic URI success for only inferred local valid-path neighborhood; not the repository's full validation contract"},"probes":probes,"candidateEdits":edits,"typedNativeBodyLowered":false,"candidateCompileOrExecutionObserved":false,"independentlyAuthoredEvaluationEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let bytes=resident_bytes(&plan_body)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 if bytes>memory{return Err("E_RESOURCE: compiler behavior plan requires additional physical memory".into());}
 let pin=digest("control.source.behavioral.compiler.plan",&plan_body)?;
 Ok(Some(json!({"schema":"asterion.control.original-behavioral-compiler-frontier/1","originalSnapshotModified":false,"state":"objective-compiler-behavioral-frontier-proposed","complete":true,"objectiveComplete":false,"plan":plan_body,"planDigest":pin,"actualCompilerReexecutionRequired":true,"ownerSuppliedEntryPoints":false,"generalEngineeringQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}

pub(super) fn propose(q:&Value,discover:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let objective=q["probeObjective"].as_str().unwrap_or("");let Some((reference,reported))=original_contrast(objective)else{
  if let Some(plan)=instance_regex_proposal(q,discover,c)?{return Ok(Some(plan));}
  return match super::repository_semantic_search::internal_source_contracts(q,objective,discover,c){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>Err(e),Err(_)=>Ok(None)};
 };
 let mut candidates=vec![];
 for row in discover["evaluatedEntryCandidates"].as_array().into_iter().flatten(){
  check(c)?;let e=&row["entry"];let sig=&row["declaredValueSignature"];
  if e["language"]!="java"||sig["returnType"]!="boolean"||sig["parameterTypes"]!=json!(["String"]){continue;}
  let Some(owner)=e["type"].as_str().and_then(|v|v.rsplit('.').next())else{continue;};
  let Some(symbol)=e["symbol"].as_str()else{continue;};
  if owner!=reported.owner||!one_edit(symbol,&reported.method){continue;}
  candidates.push((symbol==reported.method,row));
 }
 let exact=candidates.iter().any(|(exact,_)|*exact);if exact{candidates.retain(|(e,_)|*e);}
 if candidates.len()!=1{return Ok(None);}
 let (exact,row)=candidates[0];let entry=&row["entry"];let sig=&row["declaredValueSignature"];
 let file=q["snapshot"]["files"].as_array().and_then(|f|f.iter().find(|f|f["path"]==entry["path"])).ok_or("E_SOURCE: objective source identity")?;
 let source=file["source"].as_str().ok_or("E_SOURCE: original source text")?;let sha=asterion_store::persistence::hash(source.as_bytes());
 if row["originalSourceSha256"]!=sha{return Err("E_REVISION: compiler frontier source declaration changed".into());}
 let span:[usize;2]=serde_json::from_value(row["sourceSpan"].clone()).map_err(|_|"E_SOURCE: original method span")?;
 let method=source.get(span[0]..span[1]).ok_or("E_SOURCE: original method boundary")?;
 // The original index declaration span starts at the method name.
 // Its preceding lexical declaration modifiers must be original public
 // static value-method tokens, not text from documentation or another body.
 let tokens=lex(source);
 let modifiers=tokens.iter().rev().filter(|t|t.b<=span[0]).take_while(|t|!matches!(t.word.as_str(),";"|"{"|"}")).map(|t|t.word.as_str()).collect::<BTreeSet<_>>();
 if !modifiers.contains("public")||!modifiers.contains("static")||!modifiers.contains("boolean"){return Ok(None);}
 let parameter=sig["parameters"][0]["name"].as_str().filter(|v|id(v)).ok_or("E_SOURCE: original parameter identity")?;
 let guard_rows=guards(source,span);if guard_rows.is_empty(){return Ok(None);}
 let predicates=tokens.windows(4).filter_map(|t|if t[0].word=="Character"&&t[1].word=="."&&t[3].word=="("&&matches!(t[2].word.as_str(),"isDigit"|"isLetter"|"isLetterOrDigit"|"isWhitespace"|"isSpaceChar"|"isUpperCase"|"isLowerCase"|"isAlphabetic"){Some(t[2].word.clone())}else{None}).collect::<BTreeSet<_>>();
 let mut edits=vec![];let mut seen=BTreeSet::new();
 for(a,b,base)in &guard_rows{
  check(c)?;let mut replacements=vec![("disable-original-rejecting-guard","false".to_owned()),("negate-original-guard",format!("!({base})"))];
  for (_,_,other)in &guard_rows{if other!=base{replacements.push(("compose-original-guard",format!("({base}) && ({other})")));}}
  let n=reported.input.encode_utf16().count();
  for operator in ["<","<=","==",">"]{replacements.push(("derive-string-length-guard",format!("({base}) && {parameter}.length() {operator} {n}")));}
  for predicate in &predicates{for quantifier in ["anyMatch","noneMatch","allMatch"]{replacements.push(("compose-source-attested-character-quantifier",format!("({base}) && {parameter}.chars().{quantifier}(Character::{predicate})")));}}
  for(kind,replacement)in replacements{
   if !seen.insert((*a,*b,replacement.clone())){continue;}
   let mut changed=source.to_owned();changed.replace_range(*a..*b,&replacement);
   let body=json!({"sourcePath":entry["path"],"beforeSha256":sha,"span":[a,b],"before":base,"replacement":replacement,"afterSha256":asterion_store::persistence::hash(changed.as_bytes()),"construction":kind});
   edits.push(json!({"candidateId":digest("control.source.behavioral.compiler.edit",&body)?,"edit":body}));
  }
 }
 let plan_body=json!({"schema":"asterion.control.original-behavioral-compiler-plan/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"sourceIndexDigest":discover["sourceIndexDigest"],"entry":entry,"originalSourceDeclaration":row["sourceDeclaration"],"originalSourceSha256":sha,"sourceRoleBinding":{"reportedMethod":reported.method,"exactSymbol":exact,"uniqueOneEditSymbolHypothesis":!exact,"confirmedMeaningEstablished":false},"reference":{"class":format!("java.lang.{}",reference.owner),"method":reference.method,"interpretation":"success of original explicitly invoked standard parser on derived local neighborhood; inferred expectation, not a fully declared contract"},"probes":probes(&reported.input,method),"candidateEdits":edits,"typedNativeBodyLowered":sig["bodyLowered"],"candidateCompileOrExecutionObserved":false,"independentlyAuthoredEvaluationEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let bytes=resident_bytes(&plan_body)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 if bytes>memory{return Err("E_RESOURCE: compiler behavior plan requires additional physical memory".into());}
 let pin=digest("control.source.behavioral.compiler.plan",&plan_body)?;
 Ok(Some(json!({"schema":"asterion.control.original-behavioral-compiler-frontier/1","originalSnapshotModified":false,"state":"objective-compiler-behavioral-frontier-proposed","complete":true,"objectiveComplete":false,"plan":plan_body,"planDigest":pin,"actualCompilerReexecutionRequired":true,"ownerSuppliedEntryPoints":false,"generalEngineeringQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
pub(super) fn assess(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let p=&q["plan"];let pin=digest("control.source.behavioral.compiler.plan",p)?;
 if q["planDigest"]!=pin||p["schema"]!="asterion.control.original-behavioral-compiler-plan/1"{return Err("E_REVISION: original compiler candidate plan changed".into());}
 let probes=p["probes"].as_array().ok_or("E_INPUT: original generated probes")?;let baseline=q["baseline"].as_array().filter(|v|v.len()==probes.len()).ok_or("E_INPUT: exact original probe observations")?;
 let expected=baseline.iter().zip(probes).map(|(o,p)|{
  if o["input"]!=p["input"]{return Err("E_REVISION: original observed probe identity".to_owned());}
  let mode=p["expectationMode"].as_str().unwrap_or("");
  if mode=="explicit-positive"{Ok(true)}else if mode=="original-preservation"{o["original"].as_bool().ok_or("E_INPUT: prior source behavior".to_owned())}else{o["referenceSuccess"].as_bool().ok_or("E_INPUT: original reference observation".to_owned())}
 }).collect::<Result<Vec<_>,_>>()?;
 let candidates=p["candidateEdits"].as_array().ok_or("E_INPUT: frozen candidate edits")?;let actual=q["observations"].as_array().ok_or("E_INPUT: actual compiler observations")?;
 if actual.len()!=candidates.len(){return Err("E_INPUT: complete frozen candidate frontier observations".into());}
 let mut selected=None;let mut evidence=vec![];
 for candidate in candidates{
  check(c)?;let mut matching=actual.iter().filter(|r|r["candidateId"]==candidate["candidateId"]);let r=matching.next().ok_or("E_INPUT: missing frozen candidate observation")?;if matching.next().is_some()||r["sourceSha256"]!=candidate["edit"]["afterSha256"]{return Err("E_REVISION: candidate observation source identity".into());}
  let vals=r["outputs"].as_array();
  let matches=if r["compiled"]==true&&r["executed"]==true{vals.filter(|x|x.len()==expected.len()).map(|x|x.iter().zip(&expected).filter(|(v,e)|v.as_bool()==Some(**e)).count()).unwrap_or(0)}else{0};
  let passed=matches==expected.len();evidence.push(json!({"candidateId":candidate["candidateId"],"compiled":r["compiled"],"executed":r["executed"],"matchedGeneratedProbes":matches,"totalGeneratedProbes":expected.len(),"passed":passed}));
  if passed{
   // Prefer exact minimal source span and shorter replacement only after
   // every frozen generated reference/preservation scenario has matched.
   let edit=&candidate["edit"];let cost=edit["replacement"].as_str().unwrap_or("").len();
   if selected.as_ref().is_none_or(|(old,_)|cost<*old){selected=Some((cost,candidate.clone()));}
  }
 }
 Ok(json!({"schema":"asterion.control.original-behavioral-compiler-assessment/1","originalSnapshotModified":false,"state":if selected.is_some(){"objective-derived-compiler-source-candidate-selected"}else{"objective-compiler-frontier-needs-evidence"},"complete":true,"objectiveComplete":false,"planDigest":pin,"selectedCandidate":selected.map(|(_,v)|v),"actualCompilerObservations":evidence,"generatedProbeCount":expected.len(),"independentlyAuthoredEvaluationEstablished":false,"sourceSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn reported_contrast_and_exact_guard_candidates_are_source_bound(){
  let issue=r#"A reference Float.parseFloat("2.") returns 2.0 as expected, while NumberUtils.isParseable("2.") returns false."#;
  let(a,b)=original_contrast(issue).unwrap();assert_eq!(a.input,b.input);assert!(one_edit("isParsable",&b.method));
  assert!(original_contrast(r#"Float.parseFloat("2.") returns 2.0 as expected, while NumberUtils.isParseable("3.") returns false."#).is_none());
  let source="public static boolean test(String s) { if (s.length()==0) { return false; } if (s.charAt(0)=='-') { return false; } return true; }";
  let g=guards(source,[0,source.len()]);assert_eq!(g.len(),2);assert_eq!(&source[g[1].0..g[1].1],"s.charAt(0)=='-'");assert!(probes("2.",source).iter().any(|v|v["input"]=="-2."));
 }
}
#[cfg(test)]mod instance_tests{
 use super::*;
 #[test]fn reported_instance_constructor_and_lexical_slots_are_inferred(){
  let objective=r#"A valid URL returns false. String[] types = {"https"}; Reader entry = new Reader(types); entry.check("https://example.net/a;b");"#;
  let report=original_instance_issue(objective).unwrap();assert_eq!(report.class,"Reader");assert_eq!(report.method,"check");assert_eq!(report.arguments,vec!["https"]);
  let (characters,probes)=uri_neighborhood(&report).unwrap();assert_eq!(characters,vec![';']);assert!(probes.iter().any(|r|r["expectationMode"]=="explicit-positive"));
  let source=r#"package sample; public class Reader { private static final String PAT="[a-z]+"; public Reader(String[] a){} public boolean check(String value){return false;} }"#;
  let slots=regex_character_slots(source,&characters);assert_eq!(slots.len(),1);assert_eq!(&source[slots[0].0..slots[0].0+1],"]");
  let q=json!({"probeObjective":objective,"snapshot":{"files":[{"path":"sample/Reader.java","source":source}]},"grant":{"memoryBytes":16777216}});
  let result=instance_regex_proposal(&q,&json!({"sourceIndexDigest":"original"}),&AtomicBool::new(false)).unwrap().unwrap();assert_eq!(result["plan"]["entry"]["type"],"sample.Reader");assert_eq!(result["plan"]["candidateEdits"].as_array().unwrap().len(),1);
 }
}
