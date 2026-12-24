//! Source-visible, read-only branch observations for isolated JVM behavioral
//! diagnosis. Instrumentation evaluates the original condition once and
//! returns the same boolean. It is not a candidate repair; actual baseline
//! output parity is required before trace evidence can guide a repair.
use super::{tokens,pairs,symbols,Token};
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
fn condition_sites(source:&str,path:&str,c:&AtomicBool)->Result<Vec<Value>,String>{
 let t=tokens(source,"java",c)?;let paired=pairs(&t)?;let starts=std::iter::once(0).chain(source.match_indices('\n').map(|(i,_)|i+1)).collect::<Vec<_>>();let declarations=symbols(&t,&paired,"java",path,&starts);
 let mut rows=vec![];for(i,token)in t.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: Java branch instrumentation".into());}
  if !matches!(token.word.as_str(),"if"|"while")||t.get(i+1).is_none_or(|x|x.word!="("){continue;}
  let Some(&end)=paired.get(&(i+1))else{continue;};if end<=i+2{continue;}
  // Java flow-scoped pattern variables cannot be safely moved into a helper
  // invocation. Reject all instanceof conditions rather than guessing.
  if t[i+2..end].iter().any(|x|x.word=="instanceof"){continue;}
  let Some(owner)=declarations.iter().filter(|s|s.kind=="function"&&s.start<i&&i<=s.end).min_by_key(|s|s.end-s.start)else{continue;};
  let start=t[i+2].byte;let stop=t[end-1].end;let expression=source.get(start..stop).ok_or("E_SOURCE: branch token span")?;
  let identity=asterion_store::persistence::hash(format!("{path}:{start}:{stop}:{expression}").as_bytes());
  rows.push(json!({"id":identity,"sourcePath":path,"sourceSpan":[start,stop],"line":token.line,"kind":token.word,"ownerDeclaration":owner.id,"ownerName":owner.name,"originalExpression":expression,"originalExpressionSha256":asterion_store::persistence::hash(expression.as_bytes())}));
 }Ok(rows)
}
pub(crate) fn instrument(source:&str,path:&str,owner:&str,c:&AtomicBool)->Result<Value,String>{
 if source.contains("\\u"){return Err("E_SOURCE: original Java preprocessing needed before trace instrumentation".into());}
 let (package,_)=owner.rsplit_once('.').ok_or("E_SOURCE: complete original Java owner")?;
 let rows=condition_sites(source,path,c)?;let digest=asterion_store::persistence::hash(source.as_bytes());let helper=format!("AsterionSourceTrace{}",&digest[..12]);if source.contains(&helper){return Err("E_SOURCE: trace helper would collide with original source".into());}
 let mut edits=vec![];for row in &rows{let start=row["sourceSpan"][0].as_u64().unwrap()as usize;let end=row["sourceSpan"][1].as_u64().unwrap()as usize;let expression=row["originalExpression"].as_str().unwrap();let id=row["id"].as_str().unwrap();edits.push((start,end,format!("{helper}.observe({id:?}, ({expression}))")));}
 // Nested condition expressions are unusual but overlapping edits would
 // change source identity. Exclude overlapping candidate spans explicitly.
 edits.sort_by_key(|row|row.0);if edits.windows(2).any(|p|p[0].1>p[1].0){return Err("E_SOURCE: overlapping Java condition spans".into());}
 let mut modified=source.to_owned();for(start,end,new)in edits.into_iter().rev(){modified.replace_range(start..end,&new);}
 let helper_source=format!(r#"package {package};
public final class {helper} {{
 private static final ThreadLocal<java.util.ArrayList<String>> EVENTS = ThreadLocal.withInitial(java.util.ArrayList::new);
 public static boolean observe(String id, boolean value) {{
  java.util.ArrayList<String> active = EVENTS.get();
  if (active.size() < 16384) active.add(id + ":" + value);
  return value;
 }}
 public static void reset() {{ EVENTS.get().clear(); }}
 public static java.util.List<String> snapshot() {{ return new java.util.ArrayList<>(EVENTS.get()); }}
}}
"#);
 Ok(json!({"schema":"asterion.control.java-branch-trace-candidate/1","originalPath":path,"originalSha256":digest,"branchSites":rows,"modifiedSource":modified,"modifiedSha256":asterion_store::persistence::hash(modified.as_bytes()),"helperClass":format!("{package}.{helper}"),"helperPath":format!("{}/{}.java",package.replace('.',"/"),helper),"helperSource":helper_source,"actualOutputParityEstablished":false,"candidateRepairEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

/// A cursor re-entry repair is derived only after an observed failing trace
/// and an observed passing control both reach a mutating branch. Look for an
/// explicit backwards cursor reset before a labelled re-entry to an enclosing
/// scanning loop, then recover the forward scan width from the original
/// sibling continuation. This proposes a source edit, never a proof.
pub(crate) fn reentry_candidates(source:&str,path:&str,observation:&Value,c:&AtomicBool)->Result<Value,String>{
 let rows=condition_sites(source,path,c)?;
 let cases=observation["cases"].as_array().ok_or("E_EVIDENCE: branch observations absent")?;
 if observation["actualOutputParityEstablished"]!=true{return Err("E_EVIDENCE: no instrumented baseline parity".into());}
 let failing=cases.iter().filter(|v|v["actual"]!=v["expected"]).collect::<Vec<_>>();
 let passing=cases.iter().filter(|v|v["actual"]==v["expected"]).collect::<Vec<_>>();
 let events=|v:&Value| v["trace"].as_array().into_iter().flatten().filter_map(|x|x.as_str().map(str::to_owned)).collect::<Vec<_>>();
 let t=tokens(source,"java",c)?;let paired=pairs(&t)?;
 let mut candidates=vec![];
 for row in &rows{
  let true_event=format!("{}:true",row["id"].as_str().unwrap());
  if !failing.iter().any(|v|events(v).contains(&true_event))||!passing.iter().any(|v|events(v).contains(&true_event)){continue;}
  let Some(first)=t.iter().position(|x|x.byte as u64==row["sourceSpan"][0].as_u64().unwrap())else{continue;};
  if first<2||t[first-2].word!="if"{continue;}
  let Some(&cond_end)=paired.get(&(first-1))else{continue;};let block=cond_end+1;
  if t.get(block).is_none_or(|x|x.word!="{"){continue;}let Some(&block_end)=paired.get(&block)else{continue;};
  let Some(reenter)=((block+1)..block_end.saturating_sub(2)).find(|&i|t[i].word=="continue"&&t[i+1].identifier&&t[i+2].word==";")else{continue;};
  let label=&t[reenter+1].word;
  let Some(loop_at)=(0..first).rev().find(|&i|i+6<t.len()&&t[i].word==*label&&t[i+1].word==":"&&t[i+2].word=="while"&&t[i+3].word=="("&&t[i+4].identifier&&t[i+5].word=="<"&&t[i+6].identifier)else{continue;};
  let cursor=&t[loop_at+4].word;let bound=&t[loop_at+6].word;
  let Some(&loop_cond_end)=paired.get(&(loop_at+3))else{continue;};let Some(&loop_end)=paired.get(&(loop_cond_end+1))else{continue;};if loop_end<=block_end{continue;}
  if !((block+1)..reenter.saturating_sub(3)).any(|i|t[i].word==*bound&&t[i+1].word=="-"&&t[i+2].word=="-"&&t[i+3].word==";"){continue;}
  let Some(reset)=((block+1)..reenter.saturating_sub(5)).find(|&i|t[i].word==*cursor&&t[i+1].word=="="&&t[i+2].identifier&&t[i+2].word!=*cursor&&t[i+3].word=="+"&&t[i+4].word=="1"&&t[i+5].word==";")else{continue;};
  let saved=&t[reset+2].word;
  if !(loop_at..block).any(|i|i+3<block&&t[i].word==*saved&&t[i+1].word=="="&&t[i+2].word==*cursor&&t[i+3].word==";"){continue;}
  // The nearest original forward cursor increment in the sibling flow
  // supplies the scan width, not an externally supplied variable or constant.
  let Some(forward)=((block_end+1)..loop_end.saturating_sub(4)).find(|&i|t[i].word==*cursor&&t[i+1].word=="+"&&t[i+2].word=="="&&t[i+3].identifier&&t[i+4].word==";")else{continue;};
  let width=&t[forward+3].word;
  if !(loop_at..block).any(|i|i+3<block&&t[i].word==*width&&t[i+1].word=="="&&t[i+2].identifier){continue;}
  let start=t[reset].byte;let end=t[reset+5].end;
  let replacement=format!("{cursor} = {cursor} + {width} - 1;");
  let mut revised=source.to_owned();revised.replace_range(start..end,&replacement);
  candidates.push(json!({"sourcePath":path,"beforeSha256":asterion_store::persistence::hash(source.as_bytes()),"afterSha256":asterion_store::persistence::hash(revised.as_bytes()),"replacementSource":revised,"editSpan":[start,end],"originalStatement":&source[start..end],"replacementStatement":replacement,"branch":row,"loopCursor":cursor,"loopBound":bound,"savedCursor":saved,"sourceForwardWidth":width,"sourceForwardSpan":[t[forward].byte,t[forward+4].end],"basis":"observed passing and failing control both reach source-mutating scan branch; preserve consumed cursor extent on re-entry after one-element deletion","externalBehavioralReceiptAuthenticated":false,"actualRepairEstablished":false}));
 }
 Ok(json!({"state":if candidates.is_empty(){"trace-reentry-repair-unresolved"}else{"native-trace-reentry-candidates-proposed"},"candidates":candidates,"actualRepairEstablished":false,"sourceModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
