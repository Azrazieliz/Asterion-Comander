//! Compiler-feedback-driven source adaptation. Candidate construction uses
//! exact compiler diagnostics and dependency signatures, not a catalog of
//! application-specific repairs. The generic iterator lowering preserves the
//! original loop's body and one-time receiver evaluation.
use super::{tokens,pairs,Token};
use crate::cognition::engineering::{digest,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: compiler feedback source adaptation".into())}else{Ok(())}}
fn required_text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_INPUT: compiler feedback {k} missing"))}
fn canonical(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&path.split('/').all(|s|!s.is_empty()&&s!="."&&s!="..")}
fn same_type(a:&str,b:&str)->bool{a==b||a.rsplit('.').next()==b.rsplit('.').next()}
fn lexical(name:&str)->BTreeSet<String>{
 let mut pieces=vec![];let mut current=String::new();
 for c in name.chars(){if c.is_alphanumeric(){if c.is_uppercase()&&!current.is_empty(){pieces.push(std::mem::take(&mut current));}current.extend(c.to_lowercase());}else if !current.is_empty(){pieces.push(std::mem::take(&mut current));}}
 if !current.is_empty(){pieces.push(current);}pieces.into_iter().map(|mut p|{if p.ends_with("ies")&&p.len()>3{p.truncate(p.len()-3);p.push('y');}else if p.ends_with('s')&&p.len()>3&&!p.ends_with("ss"){p.pop();}p}).collect()
}
#[derive(Clone,Debug)]
struct Diagnostic{path:String,line:usize,method:String,receiver:String,owner:String,text:String,direct_iterator:bool}
fn diagnostics(raw:&str)->Vec<Diagnostic>{
 let lines=raw.lines().collect::<Vec<_>>();let mut result=vec![];
 for(i,line)in lines.iter().enumerate(){
  let (prefix,direct)=if let Some(p)=line.strip_suffix(": error: cannot find symbol"){(p,false)}else if let Some(p)=line.strip_suffix(": error: for-each not applicable to expression type"){(p,true)}else{continue;};
  let Some((path,line_number))=prefix.rsplit_once(':')else{continue;};let Ok(line_number)=line_number.parse::<usize>()else{continue;};
  let end=(i+1..lines.len()).find(|&j|lines[j].contains(": error:")).unwrap_or(lines.len());let mut method=None;let mut receiver=None;let mut owner=None;
  for row in &lines[i+1..end]{
   if direct{if let Some(value)=row.trim().strip_prefix("found:").map(str::trim){owner=Some(value.to_owned());}continue;}
   if let Some(value)=row.trim().strip_prefix("symbol:").map(str::trim).and_then(|v|v.strip_prefix("method ")).and_then(|v|v.strip_suffix("()")){method=Some(value.to_owned());}
   if let Some(value)=row.trim().strip_prefix("location:").map(str::trim).and_then(|v|v.strip_prefix("variable ")){if let Some((r,t))=value.split_once(" of type "){receiver=Some(r.trim().to_owned());owner=Some(t.trim().to_owned());}}
  }
  if direct{if let Some(owner)=owner.filter(|v|v.starts_with("Iterator<")||v.starts_with("java.util.Iterator<")){result.push(Diagnostic{path:path.to_owned(),line:line_number,method:String::new(),receiver:String::new(),owner,text:lines[i..end].join("\n"),direct_iterator:true});}}
  else if let(Some(method),Some(receiver),Some(owner))=(method,receiver,owner){result.push(Diagnostic{path:path.to_owned(),line:line_number,method,receiver,owner,text:lines[i..end].join("\n"),direct_iterator:false});}
 }result
}
#[derive(Clone)]
struct Method{name:String,element:String,declaration:String,artifact:String,owner:String}
fn available(q:&Value,d:&Diagnostic)->Result<Vec<Method>,String>{
 let mut methods=vec![];
 for item in q["dependencySignatures"].as_array().ok_or("E_INPUT: actual dependency signature observations")?{
  let owner=required_text(item,"class")?;let raw=required_text(item,"javap")?;let hash=required_text(item,"artifactSha256")?;
  if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit())||item["signatureSha256"]!=sha(raw){return Err("E_REVISION: dependency signature source identity changed".into());}
  if !same_type(owner,&d.owner){continue;}
  if !raw.lines().any(|line|line.contains(&format!("class {owner}"))||line.contains(&format!("interface {owner}"))){return Err("E_REVISION: dependency signature declaring class does not match".into());}
  for line in raw.lines(){
   let Some(rest)=line.trim().strip_prefix("public java.util.Iterator<")else{continue;};let Some((element,tail))=rest.split_once("> ")else{continue;};let Some((name,after))=tail.split_once("()")else{continue;};
   if !after.starts_with(';')&&!after.starts_with(" throws "){continue;}
   if !element.chars().all(|c|c.is_alphanumeric()||matches!(c,'.'|'$'|'_'))||!name.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'$')){continue;}
   methods.push(Method{name:name.to_owned(),element:element.to_owned(),declaration:line.trim().to_owned(),artifact:hash.to_owned(),owner:owner.to_owned()});
  }
 }Ok(methods)
}
struct Edit{start:usize,end:usize,replacement:String,evidence:Value}
fn loop_candidate(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,d:&Diagnostic,methods:&[Method])->Result<Option<Edit>,String>{
 let mut candidates=vec![];
 for(i,tok)in t.iter().enumerate(){
  if tok.word!="for"||t.get(i+1).is_none_or(|v|v.word!="("){continue;}
  let Some(&close)=p.get(&(i+1))else{continue;};
  let Some(colon)=(i+2..close).find(|&n|t[n].word==":")else{continue;};
  // This generic lowering only admits a simple exact zero-argument
  // receiver call in an enhanced loop, never an arbitrary code replacement.
  if colon<i+4||close<=colon+1{continue;}
  let variable=&t[colon-1];if !variable.identifier{continue;}
  let declaration=&source[t[i+2].byte..variable.end];let typ=t[i+2..colon-1].iter().filter(|x|x.word!="final").map(|x|x.word.as_str()).collect::<String>();
  if typ.is_empty()||(!typ.chars().all(|ch|ch.is_alphanumeric()||matches!(ch,'.'|'_'|'$'))){continue;}
  let (element,expression,method_evidence)=if d.direct_iterator{
   if !t[colon+1..close].iter().any(|token|token.line==d.line){continue;}
   let Some((_,inside))=d.owner.split_once('<')else{continue;};let Some(element)=inside.strip_suffix('>')else{continue;};
   if !element.chars().all(|v|v.is_alphanumeric()||matches!(v,'.'|'_'|'$'))||!(typ=="var"||same_type(element,&typ)){continue;}
   let expression=source[t[colon+1].byte..t[close-1].end].to_owned();
   (element.to_owned(),expression.clone(),json!({"compilerObservedIteratorType":d.owner,"originalIteratorExpression":expression,"replacementMethodInferred":false}))
  }else{
   if close!=colon+6||t[colon+1].word!=d.receiver||t[colon+2].word!="."||t[colon+3].word!=d.method||t[colon+3].line!=d.line||t[colon+4].word!="("||t[colon+5].word!=")"{continue;}
   let wanted=lexical(&d.method);let mut ranked=methods.iter().filter_map(|m|{
    if m.name==d.method||!(typ=="var"||same_type(&m.element,&typ)){return None;}
    let offered=lexical(&m.name);let common=wanted.intersection(&offered).count();if common==0{return None;}
    Some((common,offered.len().abs_diff(wanted.len()),m))
   }).collect::<Vec<_>>();
   ranked.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.name.cmp(&b.2.name)));
   let Some((common,difference,method))=ranked.first().copied()else{continue;};
   if ranked.get(1).is_some_and(|r|r.0==common&&r.1==difference){continue;}
   (method.element.clone(),format!("{}.{}()",d.receiver,method.name),json!({"failedMethod":d.method,"receiver":d.receiver,"receiverType":d.owner,"replacementMethod":method.name,"availableSignature":method.declaration,"dependencyClass":method.owner,"dependencyArtifactSha256":method.artifact,"lexicalRoleOverlap":common,"replacementMethodInferred":true}))
  };
  let body_start=close+1;let Some(body_tok)=t.get(body_start)else{continue;};
  let (body_end,interior)=if body_tok.word=="{"{
   let Some(&end)=p.get(&body_start)else{continue;};(end,&source[body_tok.end..t[end].byte])
  }else{
   if matches!(body_tok.word.as_str(),"if"|"for"|"while"|"do"|"try"|"switch"|"synchronized"|"{"){continue;}
   let mut at=body_start;let mut end=None;
   while at<t.len(){if t[at].word==";"{end=Some(at);break;}if matches!(t[at].word.as_str(),"("|"["|"{"){at=p.get(&at).copied().unwrap_or(at)+1;}else if matches!(t[at].word.as_str(),"}"|")"){break;}else{at+=1;}}
   let Some(end)=end else{continue;};(end,&source[body_tok.byte..t[end].end])
  };
  let used=t.iter().filter(|x|x.identifier).map(|x|x.word.as_str()).collect::<BTreeSet<_>>();
  let cursor=(0usize..).map(|n|format!("__controlIterator{n}")).find(|s|!used.contains(s.as_str())).ok_or("E_RESOURCE: fresh Java iterator scope")?;
  let replacement=format!("for (java.util.Iterator<{element}> {cursor} = {expression}; {cursor}.hasNext();) {{ {declaration} = {cursor}.next(); {interior} }}");
  let start=tok.byte;let end=t[body_end].end;let proof=json!({"compilerLine":d.line,"compilerDiagnostic":d.text,"methodEvidence":method_evidence,"iteratorElementType":element,"originalLoopVariableDeclaration":declaration,"originalBodySha256":sha(interior),"originalBodyPreserved":true,"receiverEvaluatedOnce":true,"freshCursor":cursor,"semanticEquivalenceEstablished":false});
  candidates.push(Edit{start,end,replacement,evidence:proof});
 }
 if candidates.len()!=1{return Ok(None);}Ok(candidates.pop())
}
pub(crate) fn propose(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let snapshot=&q["snapshot"];let observation=&q["compilerObservation"];let files=snapshot["files"].as_array().ok_or("E_INPUT: exact original source snapshot")?;
 let raw=required_text(observation,"diagnosticText")?;
 if observation["compiler"]!="javac"||observation["exitCode"].as_i64().is_none_or(|v|v==0)||observation["diagnosticSha256"]!=sha(raw){return Err("E_INTEGRITY: exact failed compiler observation required".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: compiler feedback source exceeds physical grant".into());}
 let mut map=BTreeMap::new();for f in files{check(c)?;let path=required_text(f,"path")?;let source=required_text(f,"source")?;let hash=sha(source);if !canonical(path)||map.insert(path,source).is_some()||f["sha256"]!=hash||observation["sourcePins"][path]!=hash{return Err("E_REVISION: compiler snapshot source pins changed".into());}}
 let parsed=diagnostics(raw);let mut unresolved=vec![];let mut edits=BTreeMap::<&str,Vec<Edit>>::new();
 let expected_count=raw.lines().filter(|l|l.contains(": error:")).count();
 for d in &parsed{check(c)?;let choices=map.iter().filter(|(p,_)|d.path==**p||d.path.ends_with(&format!("/{p}"))).collect::<Vec<_>>();
  if choices.len()!=1{unresolved.push(json!({"diagnostic":d.text,"reason":"compiler path identity ambiguous"}));continue;}
  let (&path,&source)=choices[0];let t=tokens(source,"java",c)?;let paired=pairs(&t)?;let methods=if d.direct_iterator{vec![]}else{available(q,d)?};
  if let Some(e)=loop_candidate(source,&t,&paired,d,&methods)?{edits.entry(path).or_default().push(e);}
  else{unresolved.push(json!({"diagnostic":d.text,"reason":"no unique typed, lexically corresponding iterator adaptation"}));}
 }
 if expected_count>parsed.len(){unresolved.push(json!({"reason":"additional compiler diagnostic types not admitted","count":expected_count-parsed.len()}));}
 let mut candidates=vec![];let mut receipts=vec![];
 for(path,mut rows)in edits{check(c)?;let source=map[path];rows.sort_by_key(|e|e.start);if rows.windows(2).any(|p|p[0].end>p[1].start){return Err("E_SCOPE: compiler source adaptations overlap".into());}
  let mut result=source.to_owned();for e in rows.iter().rev(){result.replace_range(e.start..e.end,&e.replacement);}
  for e in rows{receipts.push(json!({"path":path,"sourceSpan":[e.start,e.end],"beforeSha256":sha(&source[e.start..e.end]),"replacement":e.replacement,"derivation":e.evidence}));}
  candidates.push(json!({"path":path,"beforeSha256":sha(source),"source":result,"sha256":sha(&result)}));
 }
 let pin=digest("control.compiler-feedback.source-repair",&json!({"snapshot":snapshot,"observation":observation,"dependencySignatures":q["dependencySignatures"]}))?;
 Ok(json!({"schema":"asterion.control.compiler-feedback-source-candidate/1","state":if candidates.is_empty(){"compiler-feedback-unresolved"}else{"compiler-guided-source-candidate"},"complete":true,"objectiveComplete":false,"inputDigest":pin,"candidateFiles":candidates,"sourceAdaptations":receipts,"unresolvedDiagnostics":unresolved,"originalCompilerDiagnostics":expected_count,"candidateCompilerReexecutionObserved":false,"independentBehaviorEstablished":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn feedback_adapter_derives_iterator_from_original_typed_signature_and_rejects_ambiguous_alternatives(){
  let source="class Audit { void run(Roster r){ for(final String member:r.memberSet()){if(member.isEmpty())continue; use(member);} } }";
  let raw="Audit.java:1: error: cannot find symbol\n  symbol: method memberSet()\n  location: variable r of type Roster\n1 error";
  let signature="public class api.Roster {\n public java.util.Iterator<java.lang.String> members();\n public java.util.Iterator<java.lang.String> warnings();\n}";
  let q=json!({"snapshot":{"files":[{"path":"Audit.java","source":source,"sha256":sha(source)}]},"compilerObservation":{"compiler":"javac","exitCode":1,"diagnosticText":raw,"diagnosticSha256":sha(raw),"sourcePins":{"Audit.java":sha(source)}},"dependencySignatures":[{"class":"api.Roster","javap":signature,"signatureSha256":sha(signature),"artifactSha256":"a".repeat(64)}]});
  let result=propose(&q,&AtomicBool::new(false)).unwrap();assert_eq!(result["state"],"compiler-guided-source-candidate");
  let next=result["candidateFiles"][0]["source"].as_str().unwrap();assert!(next.contains("r.members()")&&next.contains("final String member = __controlIterator0.next()")&&next.contains("if(member.isEmpty())continue; use(member);"));assert_eq!(result["candidateCompilerReexecutionObserved"],false);assert_eq!(result["publicationAuthorized"],false);
  let mut changed=q.clone();changed["compilerObservation"]["sourcePins"]["Audit.java"]=json!("0".repeat(64));assert!(propose(&changed,&AtomicBool::new(false)).is_err());
  let mut ambiguous=q.clone();let extra="public class api.Roster {\n public java.util.Iterator<java.lang.String> members();\n public java.util.Iterator<java.lang.String> member();\n}";ambiguous["dependencySignatures"][0]["javap"]=json!(extra);ambiguous["dependencySignatures"][0]["signatureSha256"]=json!(sha(extra));
  assert_eq!(propose(&ambiguous,&AtomicBool::new(false)).unwrap()["state"],"compiler-feedback-unresolved");
 }
}


// Consume an actual host compiler observation for the exact isolated prior
// candidate. The original source snapshot is never replaced in its owner;
// a failed compile supplies the next source derivation, not an arbitrary
// fixed attempt limit. Repeated source identity is a substantive blocker.
pub(crate) fn continue_candidate(q:&Value,c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 let original=&q["snapshot"];let prior=&q["priorCompilerCandidate"];let original_observation=&q["priorCompilerObservation"];let observed=&q["compilerObservation"];
 let root=digest("control.compiler-feedback.source-repair",&json!({"snapshot":original,"observation":original_observation,"dependencySignatures":q["dependencySignatures"]}))?;
 let prior_root=if prior["schema"]=="asterion.control.compiler-feedback-source-candidate/1"{&prior["inputDigest"]}else if prior["schema"]=="asterion.control.compiler-feedback-continuation/1"{&prior["originalCompilerInputDigest"]}else{return Err("E_REVISION: original compiler candidate schema".into());};
 if prior_root!=&json!(root)||prior["state"]!="compiler-guided-source-candidate"||prior["publicationAuthorized"]!=false||prior["originalSnapshotModified"]!=false{return Err("E_REVISION: prior exact isolated compiler candidate changed".into());}
 let mut current=original.clone();let originals=original["files"].as_array().ok_or("E_INPUT: original retained repository")?;
 let mut source_pins=BTreeMap::new();let mut original_pins=BTreeMap::new();
 for f in originals{check(c)?;let path=required_text(f,"path")?;let hash=sha(required_text(f,"source")?);if !canonical(path)||f["sha256"]!=hash||original_pins.insert(path.to_owned(),hash.clone()).is_some(){return Err("E_REVISION: original retained repository source changed".into());}source_pins.insert(path.to_owned(),hash);}
 let mut cumulative=BTreeMap::<String,Value>::new();
 for f in prior["candidateFiles"].as_array().ok_or("E_INPUT: prior exact compiler candidate files")?{
  let path=required_text(f,"path")?;let source=required_text(f,"source")?;let digest=sha(source);
  if f["sha256"]!=digest||f["beforeSha256"]!=original_pins.get(path).cloned().ok_or("E_REVISION: prior candidate source outside original repository")?||cumulative.insert(path.to_owned(),f.clone()).is_some(){return Err("E_REVISION: prior candidate original/replacement source digest changed".into());}
  source_pins.insert(path.to_owned(),digest.clone());
  let candidate=current["files"].as_array_mut().unwrap().iter_mut().find(|row|row["path"]==path).ok_or("E_REVISION: prior candidate source not retained")?;
  candidate["source"]=json!(source);candidate["sha256"]=json!(digest);
 }
 let raw=observed["diagnosticText"].as_str().ok_or("E_INPUT: compiler diagnostic text may be empty but must be exact")?;
 let exit=observed["exitCode"].as_i64().ok_or("E_INPUT: exact compiler result code")?;
 if observed["compiler"]!="javac"||observed["diagnosticSha256"]!=sha(raw)||observed["sourcePins"]!=json!(source_pins){return Err("E_REVISION: actual compiler observation does not match exact current isolated candidate".into());}
 let compiler=required_text(observed,"compilerArtifactSha256")?;
 if compiler.len()!=64||!compiler.bytes().all(|v|v.is_ascii_hexdigit())||original_observation.get("compilerArtifactSha256").is_some_and(|v|v!=compiler){return Err("E_REVISION: compiler artifact differs from original observed tool".into());}
 let artifacts=observed["dependencyArtifactSha256s"].as_array().ok_or("E_INPUT: exact compiler dependency artifact observations")?;
 for dependency in q["dependencySignatures"].as_array().ok_or("E_INPUT: original dependency signatures")?{if !artifacts.contains(&dependency["artifactSha256"]){return Err("E_REVISION: compilation dependency differs from observed signature source".into());}}
 let current_pin=digest("control.compiler-feedback.isolated-candidate-source",&json!(source_pins))?;
 let mut history=if prior["schema"]=="asterion.control.compiler-feedback-continuation/1"{prior["compilationTrail"].as_array().cloned().ok_or("E_REVISION: prior compiler trail")?}else{vec![]};
 if history.iter().any(|r|r["isolatedSourceDigest"]==current_pin){return Err("E_INTEGRITY: duplicate compiler observation for the same isolated source; no new revision".into());}
 history.push(json!({"isolatedSourceDigest":current_pin,"compiler":"javac","compilerArtifactSha256":compiler,"dependencyArtifactSha256s":artifacts,"exitCode":exit,"diagnosticSha256":observed["diagnosticSha256"],"sourcePins":source_pins,"actualHostObservationSupplied":true,"nativeInvokedCompiler":false}));
 let mut adaptations=prior["sourceAdaptations"].as_array().cloned().unwrap_or_default();let mut blockers=vec![];let mut next_pin=None;
 let state=if exit==0{"compiler-guided-source-candidate-compiled"}else{
  let mut next=q.clone();next["snapshot"]=current;next.as_object_mut().unwrap().remove("priorCompilerCandidate");next.as_object_mut().unwrap().remove("priorCompilerObservation");
  let proposed=propose(&next,c)?;
  blockers=proposed["unresolvedDiagnostics"].as_array().cloned().unwrap_or_default();
  if proposed["state"]!="compiler-guided-source-candidate"{"compiler-feedback-stalled"}else{
   let mut new_pins=source_pins.clone();let last_cumulative=cumulative.clone();
   for f in proposed["candidateFiles"].as_array().ok_or("E_INVARIANT: continued compiler candidate files")?{
    let path=required_text(f,"path")?;let after=required_text(f,"sha256")?;
    if source_pins.get(path).is_none_or(|v|f["beforeSha256"]!=*v)||sha(required_text(f,"source")?)!=after{return Err("E_INVARIANT: continued compiler candidate source pin".into());}
    new_pins.insert(path.to_owned(),after.to_owned());let before=original_pins.get(path).ok_or("E_REVISION: continued source outside original")?;
    if after==before{cumulative.remove(path);}else{let mut row=f.clone();row["beforeSha256"]=json!(before);cumulative.insert(path.to_owned(),row);}
   }
   let pin=digest("control.compiler-feedback.isolated-candidate-source",&json!(new_pins))?;
   if history.iter().any(|r|r["isolatedSourceDigest"]==pin){cumulative=last_cumulative;blockers.push(json!({"reason":"native continuation would repeat previously compiled source","sourceDigest":pin}));"compiler-feedback-stalled"}
   else{next_pin=Some(pin);adaptations.extend(proposed["sourceAdaptations"].as_array().cloned().unwrap_or_default());"compiler-guided-source-candidate"}
  }
 };
 Ok(json!({"schema":"asterion.control.compiler-feedback-continuation/1","state":state,"complete":true,"objectiveComplete":false,"originalCompilerInputDigest":root,"candidateFiles":cumulative.into_values().collect::<Vec<_>>(),"sourceAdaptations":adaptations,"compilationTrail":history,"nextIsolatedSourceDigest":next_pin,"unresolvedDiagnostics":blockers,"candidateCompilerReexecutionObserved":state!="compiler-guided-source-candidate","candidateCompilationSucceeded":exit==0,"hostCompilerObservationVerifiedAgainstExactCandidatePins":true,"nativeInvokedCompiler":false,"independentBehaviorEstablished":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
#[cfg(test)]
mod continuation_tests{
 use super::*;
 #[test]fn compiler_continuation_verifies_receipt_for_exact_candidate(){
  let source="class Audit { void run(Roster r){ for(String member:r.members()) use(member); } }";
  let raw="Audit.java:1: error: for-each not applicable to expression type\n  required: array or java.lang.Iterable\n  found: Iterator<String>\n1 error";
  let sig="public class api.Roster {\n public java.util.Iterator<java.lang.String> members();\n}";
  let q=json!({"snapshot":{"files":[{"path":"Audit.java","source":source,"sha256":sha(source)}]},"compilerObservation":{"compiler":"javac","compilerArtifactSha256":"b".repeat(64),"exitCode":1,"diagnosticText":raw,"diagnosticSha256":sha(raw),"sourcePins":{"Audit.java":sha(source)}},"dependencySignatures":[{"class":"api.Roster","javap":sig,"signatureSha256":sha(sig),"artifactSha256":"a".repeat(64)}]});
  let c=AtomicBool::new(false);let candidate=propose(&q,&c).unwrap();assert_eq!(candidate["state"],"compiler-guided-source-candidate");let next=candidate["candidateFiles"][0]["source"].as_str().unwrap();assert!(next.contains("r.members()")&&next.contains("use(member);"));
  let mut follow=q.clone();follow["priorCompilerCandidate"]=candidate.clone();follow["priorCompilerObservation"]=q["compilerObservation"].clone();follow["compilerObservation"]=json!({"compiler":"javac","compilerArtifactSha256":"b".repeat(64),"dependencyArtifactSha256s":["a".repeat(64)],"exitCode":0,"diagnosticText":"","diagnosticSha256":sha(""),"sourcePins":{"Audit.java":candidate["candidateFiles"][0]["sha256"]}});
  let assessed=continue_candidate(&follow,&c).unwrap();assert_eq!(assessed["state"],"compiler-guided-source-candidate-compiled");assert_eq!(assessed["nativeInvokedCompiler"],false);assert_eq!(assessed["independentBehaviorEstablished"],false);
  let mut bad=follow.clone();bad["compilerObservation"]["sourcePins"]["Audit.java"]=json!("0".repeat(64));assert!(continue_candidate(&bad,&c).is_err());
  let mut bad=follow.clone();bad["compilerObservation"]["dependencyArtifactSha256s"]=json!(["0".repeat(64)]);assert!(continue_candidate(&bad,&c).is_err());
  let mut bad=follow;bad["compilerObservation"]["exitCode"]=json!(1);bad["compilerObservation"]["diagnosticText"]=json!("Audit.java:1: error: unrelated type error");bad["compilerObservation"]["diagnosticSha256"]=json!(sha("Audit.java:1: error: unrelated type error"));assert_eq!(continue_candidate(&bad,&c).unwrap()["state"],"compiler-feedback-stalled");
 }
}
