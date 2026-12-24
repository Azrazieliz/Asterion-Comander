//! Native reported exception-boundary repair. The original reporter's
//! behavioral contrast is source evidence, not an instruction naming the
//! defect site. Search exact reachable source handlers, synthesize call
//! boundary alternatives and select only from actual isolated interpreter
//! observations. No original repository execution occurs during inference.
use super::{digest,resident_bytes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native exception frontier".into())}else{Ok(())}}
fn ident(s:&str)->bool{!s.is_empty()&&s.bytes().enumerate().all(|(i,b)|b.is_ascii_alphabetic()||b==b'_'||i>0&&b.is_ascii_digit())}
#[derive(Clone,Debug)]
struct Report{module:String,entry:String,base:String,subclass:String,keyword:String,index:i64,error_message:String,yield_value:String}
fn report(text:&str)->Option<Report>{
 let normal=text.to_ascii_lowercase();if !normal.contains("propagate the original")||!normal.contains("both modes"){return None;}
 let mut imported=None;let mut error=None;
 for line in text.lines(){let t=line.trim();
  if let Some(after)=t.strip_prefix("from "){if let Some((module,entry))=after.split_once(" import "){if module.split('.').all(ident)&&ident(entry){imported=Some((module.to_owned(),entry.to_owned()));}}}
  if let Some(after)=t.strip_prefix("class "){if let Some((sub,rest))=after.split_once('('){if let Some(base)=rest.strip_suffix("):"){if ident(sub)&&ident(base){error=Some((base.to_owned(),sub.to_owned()));}}}}
 }
 let(module,entry)=imported?;let(base,subclass)=error?;
 // Infer a named boolean contrast and the reported numeric index from
 // the original snippet. No target function within the library is named.
 let mut keywords=BTreeSet::new();for line in text.lines(){let t=line.trim();if let Some(rest)=t.strip_prefix("for "){if let Some((k,v))=rest.split_once(" in "){if ident(k)&&v.contains("False")&&v.contains("True"){keywords.insert(k.to_owned());}}}}
 if keywords.len()!=1{return None;}let keyword=keywords.into_iter().next()?;
 let line=text.lines().find(|line|line.contains(&format!("{entry}("))&&line.contains(&format!("{keyword}={keyword}")))?;
 let left=line.find('[')?;let right=line[left+1..].find(']')?+left+1;let index=line[left+1..right].trim().parse::<i64>().ok()?;if index<0{return None;}
 let error_message=text.lines().filter_map(|line|line.trim().strip_prefix(&format!("raise {subclass}(")).and_then(|v|v.strip_suffix(')')).and_then(|v|serde_json::from_str::<String>(v).ok())).next()?;
 let yield_value=text.lines().filter_map(|line|line.trim().strip_prefix("yield ").and_then(|v|serde_json::from_str::<String>(v).ok())).next()?;
 Some(Report{module,entry,base,subclass,keyword,index,error_message,yield_value})
}
pub(super) fn recognizes(q:&Value)->bool{q["probeObjective"].as_str().and_then(report).is_some()}
#[derive(Clone)]struct Line<'a>{start:usize,end:usize,indent:usize,text:&'a str}
fn lines(source:&str)->Vec<Line<'_>>{let mut start=0;source.split_inclusive('\n').map(|s|{let a=start;start+=s.len();Line{start:a,end:start,indent:s.bytes().take_while(|b|*b==b' ').count(),text:s.trim()}}).collect()}
fn functions<'a>(source:&'a str)->BTreeMap<String,(usize,usize)>{
 let rows=lines(source);let mut starts=vec![];for(i,row)in rows.iter().enumerate(){if row.indent!=0{continue;}if let Some(rest)=row.text.strip_prefix("def "){if let Some((name,_))=rest.split_once('('){if ident(name){starts.push((name.to_owned(),i));}}}}
 let mut out=BTreeMap::new();for(name,i)in starts{let end=rows[i+1..].iter().find(|r|r.indent==0&&(r.text.starts_with("def ")||r.text.starts_with("class ")||r.text.starts_with('@'))).map_or(source.len(),|r|r.start);out.insert(name,(rows[i].start,end));}out
}
fn invoked(source:&str)->BTreeSet<String>{
 let b=source.as_bytes();let mut at=0;let mut names=BTreeSet::new();while at<b.len(){
  if b[at]==b'#'{while at<b.len()&&b[at]!=b'\n'{at+=1;}continue;}
  if matches!(b[at],b'\''|b'"'){let q=b[at];let triple=b.get(at..at+3)==Some(&[q,q,q]);at+=if triple{3}else{1};while at<b.len(){if b[at]==b'\\'{at=(at+2).min(b.len());continue;}if triple&&b.get(at..at+3)==Some(&[q,q,q]){at+=3;break;}if !triple&&b[at]==q{at+=1;break;}at+=1;}continue;}
  if b[at].is_ascii_alphabetic()||b[at]==b'_'{let a=at;at+=1;while at<b.len()&&(b[at].is_ascii_alphanumeric()||b[at]==b'_'){at+=1;}let mut j=at;while j<b.len()&&matches!(b[j],b' '|b'\t'){j+=1;}if b.get(j)==Some(&b'('){names.insert(source[a..at].to_owned());}}else{at+=1;}
 }names
}
fn nested_assignment(line:&str)->Option<(String,String,String)>{
 let(lhs,rhs)=line.split_once(" = ")?;let lhs=lhs.trim();if !ident(lhs){return None;}let(outer,rest)=rhs.split_once('(')?;if !ident(outer)||!rest.ends_with(')'){return None;}let inner=&rest[..rest.len()-1];let(name,body)=inner.split_once('(')?;if !ident(name)||!body.ends_with(')'){return None;}
 // Confirm the inner expression occupies the entire outer argument list.
 let mut depth=0isize;let mut quote=None;let mut escape=false;
 for(i,ch)in inner.char_indices(){if let Some(q)=quote{if escape{escape=false;continue;}if ch=='\\'{escape=true;continue;}if ch==q{quote=None;}continue;}match ch{'\''|'"'=>quote=Some(ch),'('=>depth+=1,')'=>{depth-=1;if depth==0&&i+1!=inner.len(){return None;}}_=>{}}if depth<0{return None;}}
 if depth!=0||quote.is_some(){return None;}Some((lhs.to_owned(),outer.to_owned(),inner.to_owned()))
}
#[derive(Clone)]struct Clause{header:String,body:String,raw:String}
fn indent_more(raw:&str,n:usize)->String{let pad=" ".repeat(n);raw.split_inclusive('\n').map(|l|if l.trim().is_empty(){l.to_owned()}else{format!("{pad}{l}")}).collect()}
fn alternatives(source:&str,span:(usize,usize),base:&str)->Vec<(usize,usize,String,String)>{
 let raw=&source[span.0..span.1];let rows=lines(raw);let mut candidates=vec![];
 for(i,line)in rows.iter().enumerate(){if line.text!="try:"{continue;}let indent=line.indent;let Some(body_line)=rows.get(i+1)else{continue;};if body_line.indent!=indent+4{continue;}
  let Some((variable,outer,inner))=nested_assignment(body_line.text)else{continue;};
  let Some(first)=rows.get(i+2)else{continue;};if first.indent!=indent||!first.text.starts_with("except "){continue;}
  let mut clauses=vec![];let mut at=i+2;
  while at<rows.len()&&rows[at].indent==indent&&(rows[at].text.starts_with("except ")||rows[at].text=="else:"){
   let start=at;at+=1;while at<rows.len()&&(rows[at].indent>indent||rows[at].text.is_empty()){at+=1;}
   let end=if at==rows.len(){raw.len()}else{rows[at].start};let body=raw[rows[start].end..end].to_owned();if body.trim().is_empty(){break;}
   clauses.push(Clause{header:rows[start].text.to_owned(),body,raw:raw[rows[start].start..end].to_owned()});
  }
  let Some(specific)=clauses.iter().find(|r|r.header==format!("except {base}:"))else{continue;};
  let other=clauses.iter().filter(|r|r.header.starts_with("except ")&&r.header!=specific.header).collect::<Vec<_>>();let otherwise=clauses.iter().find(|r|r.header=="else:");
  if other.is_empty()||otherwise.is_none()||rows.get(at).is_some_and(|r|r.text=="finally:"){continue;}
  let end=if at==rows.len(){raw.len()}else{rows[at].start};let prefix=" ".repeat(indent);let body_prefix=" ".repeat(indent+4);let mut temp="__control_inner_argument".to_owned();while invoked(raw).contains(&temp)||raw.contains(&temp){temp.push('_');}
  // Candidate family: move the nested call boundary inward/outward, or
  // preserve a subclass rather than the whole source exception scope.
  let inside=format!("{prefix}try:\n{body_prefix}{temp} = {inner}\n{}{}else:\n{body_prefix}try:\n{}{variable} = {outer}({temp})\n{}{}",specific.raw,prefix," ".repeat(indent+8),other.iter().map(|r|indent_more(&r.raw,4)).collect::<String>(),indent_more(&otherwise.unwrap().raw,4));
  let outside=format!("{prefix}try:\n{body_prefix}{temp} = {inner}\n{}{}else:\n{body_prefix}try:\n{}{variable} = {outer}({temp})\n{}{}",other.iter().map(|r|r.raw.clone()).collect::<String>(),prefix," ".repeat(indent+8),indent_more(&specific.raw,4),indent_more(&otherwise.unwrap().raw,4));
  let subclass=format!("{prefix}try:\n{}{}except {base} as __control_error:\n{}if type(__control_error) is not {base}:\n{}raise\n{}{}{}",raw[body_line.start..body_line.end].to_owned(),prefix,body_prefix," ".repeat(indent+8),specific.body,other.iter().map(|r|r.raw.clone()).collect::<String>(),otherwise.unwrap().raw);
  let removed=format!("{prefix}try:\n{}{}{}",raw[body_line.start..body_line.end].to_owned(),other.iter().map(|r|r.raw.clone()).collect::<String>(),otherwise.unwrap().raw);
  for(kind,replacement)in [("narrow-original-handler-to-inner-call",inside),("move-original-handler-to-outer-call",outside),("preserve-original-exception-subclass",subclass),("remove-original-specific-handler",removed)]{candidates.push((span.0+line.start,span.0+end,kind.into(),replacement));}
 }
 candidates
}
fn scenarios(r:&Report)->Vec<Value>{
 let mut rows=vec![];let mut ids=BTreeSet::new();let mut add=|length:i64,indices:Vec<i64>,error:&str,mode:&str|{
  let body=json!({"prefixLength":length,"indices":indices,"sourceException":error,"expectationMode":mode});
  if ids.insert(body.to_string()){rows.push(body);}
 };
 add(r.index,vec![r.index],"reported-subclass","paired-reference");
 for length in [0,1,2,3,r.index]{for error in ["reported-subclass","reported-base","other-exception","none"]{
  for idx in [0,length,length+1]{add(length,vec![idx],error,"paired-reference");}
  if length>0{add(length,vec![0,0,length],"none","paired-reference");}
 }}
 for idx in [vec![-1],vec![1,0],vec![0,-1]]{add(3,idx,"none","original-preservation");}
 rows
}
pub(super) fn propose(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=q["probeObjective"].as_str().ok_or("E_SOURCE: original exception contrast")?;let r=report(objective).ok_or("E_SOURCE: original paired exception contrast unresolved")?;
 let mut source_files=BTreeMap::new();for f in q["snapshot"]["files"].as_array().into_iter().flatten(){let path=f["path"].as_str().ok_or("E_SOURCE: source path")?;let text=f["source"].as_str().ok_or("E_SOURCE: source text")?;source_files.insert(path,text);}
 let mut entries=vec![];for (path,text)in &source_files{check(c)?;let fs=functions(text);if fs.contains_key(&r.entry){entries.push((*path,*text,fs));}}
 if entries.len()!=1{return Ok(json!({"state":"objective-exception-entry-unresolved","complete":true,"objectiveComplete":false}));}
 let(path,source,fs)=entries.pop().unwrap();let source_sha=asterion_store::persistence::hash(source.as_bytes());let mut reachable=BTreeSet::new();let mut queue=VecDeque::from([r.entry.clone()]);let mut edits=vec![];
 while let Some(name)=queue.pop_front(){check(c)?;if !reachable.insert(name.clone()){continue;}let Some(&span)=fs.get(&name)else{continue;};
  for called in invoked(&source[span.0..span.1]){if fs.contains_key(&called)&&!reachable.contains(&called){queue.push_back(called);}}
  for(a,b,kind,replacement)in alternatives(source,span,&r.base){let mut changed=source.to_owned();changed.replace_range(a..b,&replacement);
   let edit=json!({"sourcePath":path,"sourceFunction":name,"span":[a,b],"before":&source[a..b],"replacement":replacement,"beforeSha256":source_sha,"afterSha256":asterion_store::persistence::hash(changed.as_bytes()),"construction":kind});
   edits.push(json!({"candidateId":digest("control.source.exception-boundary.edit",&edit)?,"edit":edit}));}
 }
 if edits.is_empty(){return Ok(json!({"state":"objective-exception-frontier-unresolved","complete":true,"objectiveComplete":false,"reachableFunctions":reachable}));}
 let body=json!({"schema":"asterion.control.original-exception-boundary-plan/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"entry":{"module":r.module,"symbol":r.entry,"booleanKeyword":r.keyword},"originalSourcePath":path,"sourceSha256":source_sha,"originalReportedBaseException":r.base,"originalReportedSubclass":r.subclass,"originalReportedExceptionMessage":r.error_message,"originalReportedYieldValue":r.yield_value,"inferredReachableFunctions":reachable,"probes":scenarios(&r),"candidateEdits":edits,"candidateCompileOrExecutionObserved":false,"independentEvaluationEstablished":false,"publicationAuthorized":false});
 let bytes=resident_bytes(&body)?.saturating_mul(2);if bytes>q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20){return Err("E_RESOURCE: original exception boundary source frontier".into());}
 let pin=digest("control.source.exception-boundary.plan",&body)?;
 Ok(json!({"schema":"asterion.control.original-exception-boundary-frontier/1","state":"objective-compiler-exception-frontier-proposed","complete":true,"objectiveComplete":false,"plan":body,"planDigest":pin,"actualInterpreterReexecutionRequired":true,"ownerSuppliedEntryPoints":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
pub(super) fn assess(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let p=&q["plan"];let pin=digest("control.source.exception-boundary.plan",p)?;if q["planDigest"]!=pin||p["schema"]!="asterion.control.original-exception-boundary-plan/1"{return Err("E_REVISION: original exception frontier changed".into());}
 let probes=p["probes"].as_array().ok_or("E_INPUT: original probes")?;let baseline=q["baseline"].as_array().filter(|r|r.len()==probes.len()).ok_or("E_INPUT: original exception observations")?;
 let expected=baseline.iter().zip(probes).map(|(r,p)|if r["probe"]!=*p{Err("E_REVISION: original exception probe".to_owned())}else{Ok(if p["expectationMode"]=="original-preservation"{r["original"].clone()}else{r["reference"].clone()})}).collect::<Result<Vec<_>,_>>()?;
 let candidates=p["candidateEdits"].as_array().ok_or("E_INPUT: frozen exception edits")?;let actual=q["observations"].as_array().filter(|r|r.len()==candidates.len()).ok_or("E_INPUT: complete exception candidate observations")?;let mut evidence=vec![];let mut best=None::<(usize,Value)>;
 for candidate in candidates{check(c)?;let mut found=actual.iter().filter(|r|r["candidateId"]==candidate["candidateId"]);let r=found.next().ok_or("E_INPUT: missing exception candidate")?;if found.next().is_some()||r["sourceSha256"]!=candidate["edit"]["afterSha256"]{return Err("E_REVISION: exact exception source candidate".into());}
  let matched=if r["compiled"]==true&&r["executed"]==true{r["outputs"].as_array().filter(|r|r.len()==expected.len()).map(|r|r.iter().zip(&expected).filter(|(a,b)|a==b).count()).unwrap_or(0)}else{0};
  evidence.push(json!({"candidateId":candidate["candidateId"],"compiled":r["compiled"],"executed":r["executed"],"matchedGeneratedProbes":matched,"totalGeneratedProbes":expected.len(),"passed":matched==expected.len()}));
  if matched==expected.len(){let cost=candidate["edit"]["replacement"].as_str().unwrap_or("").len();if best.as_ref().is_none_or(|(n,_)|cost<*n){best=Some((cost,candidate.clone()));}}
 }
 Ok(json!({"schema":"asterion.control.original-exception-boundary-assessment/1","state":if best.is_some(){"objective-derived-exception-source-candidate-selected"}else{"objective-exception-frontier-needs-evidence"},"complete":true,"objectiveComplete":false,"planDigest":pin,"selectedCandidate":best.map(|(_,v)|v),"actualInterpreterObservations":evidence,"generatedProbeCount":expected.len(),"independentlyAuthoredEvaluationEstablished":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
#[cfg(test)]mod tests{use super::*;#[test]fn nested_source_boundary_is_derived(){
 let source="def execute(iterator):\n    try:\n        value = next(islice(iterator,0,None))\n    except ValueError:\n        raise ValueError('bad')\n    except StopIteration:\n        raise IndexError()\n    else:\n        value += 1\n    return value\n";
 let out=alternatives(source,(0,source.len()),"ValueError");assert_eq!(out.len(),4);assert!(out[0].3.contains("__control_inner_argument = islice"));assert!(out[0].3.contains("value = next(__control_inner_argument)"));
}}
