//! Joint source-trained syntax inference. The original implementation chose
//! a single independent tag at every token and one greedy parse action;
//! early errors were irreversible. This decoder retains lexical/tag and
//! structural alternatives and evaluates them in the same actual source-
//! trained transition model. Scores are hypotheses, not accepted meaning.
use super::*;
#[derive(Clone)]struct Tagged{tags:Vec<usize>,score:f64}
#[derive(Clone)]struct Parse{state:State,margins:Vec<i64>,score:f64,steps:usize}
fn log_weights(scores:&[i64],indices:&[usize])->Vec<(usize,f64)>{
 let maximum=indices.iter().map(|&i|scores[i]).max().unwrap_or(0);
 // The owned perceptron weights are stored as 128 times the averaged
 // training update. This returns relative normalized model evidence only.
 let normal=indices.iter().map(|&i|((scores[i]-maximum)as f64/128.).exp()).sum::<f64>().ln();
 indices.iter().map(|&i|(i,(scores[i]-maximum)as f64/128.-normal)).collect()
}
fn tag_lattice(model:&StructureModel,tokens:&[Token],width:usize,c:&AtomicBool)->Result<(Vec<Tagged>,Vec<Value>)>{
 let mut beam=vec![Tagged{tags:vec![],score:0.}];let mut lattice=vec![];let mut sites=vec![];
 for (i,t) in tokens.iter().enumerate(){cancelled(c)?;
  let scores=model.tagger.scores(&tag_features(tokens,i));let all=(0..scores.len()).collect::<Vec<_>>();let ranked=log_weights(&scores,&all);
  let mut coarse=BTreeMap::<String,(usize,f64)>::new();
  for &(tag,score) in &ranked{let category=model.tags[tag].split('|').next().unwrap_or("").to_owned();if coarse.get(&category).is_none_or(|&(_,old)|score>old){coarse.insert(category,(tag,score));}}
  let mut alternatives=coarse.into_values().collect::<Vec<_>>();alternatives.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
  // Preserve all coarse POS alternatives in the receipt. An independent
  // lexical tag need not survive the sequence beam to be inspected.
  lattice.push(json!({"token":i+1,"sourceSpan":[t.start,t.end],"surface":t.form,"coarseAlternatives":alternatives.iter().map(|&(id,score)|json!({"tag":model.tags[id],"relativeLogScore":score})).collect::<Vec<_>>() }));
  let mut next=vec![];for row in &beam{for &(id,score) in alternatives.iter().take(width){let mut tags=row.tags.clone();tags.push(id);next.push(Tagged{tags,score:row.score+score});}}
  next.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.tags.cmp(&b.tags)));next.truncate(width);beam=next;sites.push(alternatives);
 }
 // An early categorical error may suppress every globally top independent
 // sequence. A separate single-site frontier keeps the strongest alternatives
 // outside that beam, ranked by their actual score deficit, not by a verb list.
 let baseline=beam.first().cloned().ok_or("E_STRUCTURE: empty native tag lattice")?;let mut contrast=vec![];
 for (i,site) in sites.iter().enumerate(){for &(tag,score) in site.iter().skip(1){let mut tags=baseline.tags.clone();tags[i]=tag;contrast.push(Tagged{tags,score:baseline.score+score-site[0].1});}}
 contrast.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.tags.cmp(&b.tags)));let mut known=beam.iter().map(|r|r.tags.clone()).collect::<BTreeSet<_>>();
 for row in contrast{if beam.len()>=width.saturating_mul(2){break;}if known.insert(row.tags.clone()){beam.push(row);}}
 Ok((beam,lattice))
}
fn parse_for(model:&StructureModel,tokens:&[Token],tags:&[usize],width:usize,c:&AtomicBool)->Result<Vec<Parse>>{
 let root=model.relations.iter().position(|r|r=="root").ok_or("E_MODEL: dependency root relation")?;
 let mut beam=vec![Parse{state:State::new(tokens.len()),margins:vec![0;tokens.len()+1],score:0.,steps:0}];let mut finished=vec![];
 let limit=max_steps(tokens.len())?;
 for _ in 0..limit{cancelled(c)?;let mut next=vec![];
  for row in beam{if row.state.done(){finished.push(row);continue;}
   let scores=model.parser.scores(&state_features(&row.state,tokens,tags,&model.tags,&model.relations));let allowed=(0..scores.len()).filter(|&i|row.state.legal(action(i),root)).collect::<Vec<_>>();
   if allowed.is_empty(){continue;}
   let mut ranked=log_weights(&scores,&allowed);ranked.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
   for &(id,score) in ranked.iter().take(width){let mut child=row.clone();child.score+=score;child.steps+=1;
    if let Some((_,token))=child.state.step(action(id)){let competing=allowed.iter().filter(|&&other|other!=id).map(|&other|scores[other]).max();child.margins[token]=competing.map_or(0,|v|scores[id].saturating_sub(v));}
    next.push(child);
   }
  }
  if next.is_empty(){break;}
  next.sort_by(|a,b|b.score.total_cmp(&a.score));let mut seen=BTreeSet::new();next.retain(|p|seen.insert((p.state.stack.clone(),p.state.buffer.clone(),p.state.heads.clone(),p.state.relations.clone())));next.truncate(width);beam=next;
  // Finished paths have no additional nonpositive transition scores. Once
  // the retained complete frontier dominates every partial path, no later
  // extension of this beam can improve it.
  finished.sort_by(|a,b|b.score.total_cmp(&a.score));finished.truncate(width);
  if finished.len()==width&&beam.first().is_none_or(|p|p.score<=finished.last().unwrap().score){break;}
 }
 finished.sort_by(|a,b|b.score.total_cmp(&a.score));finished.truncate(width);Ok(finished)
}
pub fn analyze_hypotheses(model:&StructureModel,text:&str,width:usize,maximum_graphs:usize,memory:u64,c:&AtomicBool)->Result<Value>{
 let tokens=tokenize(text,model,memory,c)?;if tokens.is_empty()||width==0||maximum_graphs==0{return Err("E_STRUCTURE: original tokens and positive search grant required".into());}
 let per_state=(tokens.len()as u64).saturating_mul(192).saturating_add(4096);
 let minimum=per_state.saturating_mul(width as u64).saturating_mul(width as u64).saturating_add((tokens.len()as u64).saturating_mul(width as u64).saturating_mul(maximum_graphs as u64).saturating_mul(1024)).saturating_add(1<<20);
 if minimum>memory{return Err(format!("E_RESOURCE: joint syntax hypothesis workspace requires {minimum} bytes"));}
 let (tagged,lattice)=tag_lattice(model,&tokens,width,c)?;
 let mut candidates=vec![];let mut completed=0usize;
 for row in tagged.iter(){cancelled(c)?;for tree in parse_for(model,&tokens,&row.tags,width,c)?{completed+=1;let joint=row.score+tree.score;candidates.push((joint,row.score,tree.score,row.tags.clone(),tree));}}
 candidates.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)).then(a.4.state.heads.cmp(&b.4.state.heads)).then(a.4.state.relations.cmp(&b.4.state.relations)));
 let mut seen=BTreeSet::new();let mut hypotheses=vec![];
 for (joint,tag,structure,tags,tree) in candidates{if !seen.insert((tags.clone(),tree.state.heads.clone(),tree.state.relations.clone())){continue;}
  let graph=render_structure(model,text,&tokens,&tags,&tree.state,&tree.margins,c)?;
  hypotheses.push(json!({"graph":graph,"tagLogScore":tag,"transitionLogScore":structure,"jointRelativeLogScore":joint,"transitionSteps":tree.steps,"meaningEstablished":false}));if hypotheses.len()>=maximum_graphs{break;}
 }
 let baseline=analyze(model,text,memory,c)?;
 Ok(json!({"schema":"asterion.control.joint-structure-hypotheses/1","modelRevision":model.revision,"originalSha256":hash(text.as_bytes()),"originalGreedyStructure":baseline,"tagLattice":lattice,"retainedTagAssignments":tagged.len(),"completeNativeStructuresScored":completed,"hypotheses":hypotheses,"exactWholeSearch":false,"candidateActivated":false,"externalModel":false,"meaningEstablished":false,"externalEffectsAuthorized":false,"generalLanguageQualified":false}))
}
