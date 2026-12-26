//! Allocate actual multimodal evidence across all meaningful original objective
//! clauses and source-derived evidence obligations. Relevance is not source
//! truth. Conflicting and insufficient witnesses should not disappear behind
//! many repeated high-scoring outputs from one source.
use super::*;

struct Clause{start:usize,end:usize,text:String,kind:&'static str}
fn tokens(v:&str)->BTreeSet<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>1&&!matches!(*w,"the"|"and"|"or"|"of"|"to"|"with"|"from"|"in"|"on"|"is"|"are"|"this"|"that"|"those"|"these"|"please"|"can"|"could"|"me")).map(str::to_owned).collect()}
fn words(s:&str)->Vec<(usize,usize,String)>{
 let mut result=Vec::new();let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){result.push((a,i,s[a..i].to_lowercase()));}}if let Some(a)=start{result.push((a,s.len(),s[a..].to_lowercase()));}result
}
fn trimmed_range(s:&str,start:usize,end:usize)->Option<(usize,usize)>{
 let raw=s.get(start..end)?;let t=raw.trim_matches(|c:char|c.is_whitespace()||matches!(c,';'|'?'|'!'|','|'—'));if t.is_empty(){return None;}let a=start+raw.find(t)?;Some((a,a+t.len()))
}
fn directive(v:&str)->bool{matches!(v,"what"|"which"|"where"|"when"|"why"|"how"|"whether"|"explain"|"compare"|"describe"|"identify"|"show"|"assess"|"determine"|"verify"|"evaluate"|"tell"|"read"|"locate"|"analyze"|"analyse"|"interpret"|"check"|"count"|"find"|"summarize"|"résume"|"explique"|"comparez"|"comment"|"pourquoi"|"quel"|"quels"|"quelle")}
fn clauses(s:&str)->Vec<Clause>{
 let mut split=BTreeSet::<usize>::new();let mut protected=BTreeSet::<usize>::new();let mut quote=None;let mut level=0i32;
 for(i,ch)in s.char_indices(){
  if matches!(ch,'"'|'“'|'”'|'«'|'»'){quote=if quote.is_some(){None}else{Some(ch)};continue;}
  if quote.is_some(){protected.insert(i);continue;}if level>0{protected.insert(i);}if matches!(ch,'('| '[' | '{'){level+=1;}else if matches!(ch,')'|']'|'}'){level=(level-1).max(0);}
  if level==0&&matches!(ch,';'|'?'|'\n'){split.insert(i+ch.len_utf8());}
 }
 let w=words(s);for(i,(a,_,t))in w.iter().enumerate(){if protected.contains(a)||!matches!(t.as_str(),"and"|"also"|"then"|"but"|"et"|"puis"|"mais")||i==0||i+1>=w.len(){continue;}
  // Keep noun-phrase conjunctions intact. Split only an explicit repeated
  // request/independent interrogative or a new directive after discourse cue.
  if w.get(i+1).is_some_and(|x|directive(&x.2))&&w[..i].iter().any(|r|directive(&r.2)){split.insert(*a);}
 }
 split.insert(s.len());let mut result=Vec::new();let mut start=0;
 for b in split{if let Some((a,z))=trimmed_range(s,start,b){let t=&s[a..z];if tokens(t).len()>=2{result.push(Clause{start:a,end:z,text:t.to_owned(),kind:"actual-original-objective-clause"});}}start=b;}
 if result.len()<2{vec![Clause{start:0,end:s.len(),text:s.to_owned(),kind:"actual-original-objective-whole"}]}else{if result.len()>8{let a=result[7].start;result.truncate(7);result.push(Clause{start:a,end:s.len(),text:s[a..].to_owned(),kind:"remaining-original-objective-clauses-coalesced-without-omission"});}result}
}
fn roots(row:&Value)->BTreeSet<String>{row["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn family(row:&Value)->String{row["comparisonId"].as_str().unwrap_or("source-comparison").split(':').next().unwrap_or("source-comparison").to_owned()}
fn state(row:&Value)->&str{row["conditionalComparisonState"].as_str().unwrap_or("unresolved")}
fn conflicting(row:&Value)->bool{let s=state(row);s.contains("inconsistent")||s.contains("conflict")||s.contains("not-supported")||s.contains("disagree")||s.contains("contradict")||s.contains("competing")}
fn unresolved(row:&Value)->bool{let s=state(row);s.contains("unresolved")||s.contains("unknown")||s.contains("requires")||s.contains("further-grounding")||s.contains("unavailable")||s.contains("no-native")||s.contains("not-established")}
fn description(row:&Value)->String{format!("{}; {}",row["originalSourceClaimText"].as_str().unwrap_or(""),row["conditionalEvidenceExplanation"].as_str().unwrap_or(""))}
#[derive(Clone)]struct Candidate{index:usize,lexical:usize,alignment:Option<f64>,rank:f64}
fn align(text:&str,descriptions:&[String],memory:u64,c:&AtomicBool)->Result<BTreeMap<usize,f64>,String>{
 if memory<96<<20||text.trim().is_empty()||descriptions.is_empty(){return Ok(BTreeMap::new());}
 match control_perception_core::vision_narrative::source_goal_language_alignment(text,descriptions,memory/2,c){
  Ok(v)=>Ok(v["candidateAlignments"].as_array().into_iter().flatten().filter_map(|r|Some((r["index"].as_u64()?as usize,r["uncalibratedSourceLanguageAlignment"].as_f64()?))).collect()),
  Err(e) if e.starts_with("E_CANCELLED:")=>Err(e),Err(_)=>Ok(BTreeMap::new())
 }
}
fn candidates(text:&str,ledger:&[Value],descriptions:&[String],memory:u64,reuse_whole_objective_alignment:bool,c:&AtomicBool)->Result<Vec<Candidate>,String>{
 let q=tokens(text);let dense=if reuse_whole_objective_alignment{ledger.iter().enumerate().filter_map(|(i,r)|Some((i,r["separateOwnedOriginalObjectiveRelevanceAlignment"].as_f64()?))).collect::<BTreeMap<_,_>>()}else{align(text,descriptions,memory,c)?};let top=dense.values().copied().fold(f64::NEG_INFINITY,f64::max);let mut out=Vec::new();
 for(i,row)in ledger.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original multimodal objective evidence coverage".into());}let labels=tokens(row["originalSourceClaimText"].as_str().unwrap_or(""));let text_terms=tokens(&descriptions[i]);let lex=q.intersection(&labels).count();let overlap=q.intersection(&text_terms).count();let semantic=dense.get(&i).copied();
  if lex==0&&overlap==0&&semantic.is_none_or(|a|a<0.08||a<top-0.12){continue;}
  let score=lex as f64*1.6+overlap as f64*0.35+semantic.unwrap_or(0.).max(0.)*2.;
  out.push(Candidate{index:i,lexical:lex,alignment:semantic,rank:score});
 }
 out.sort_by(|x,y|y.rank.total_cmp(&x.rank));out.truncate(12);Ok(out)
}
fn source_obligation_text(o:&Value)->String{
 [o["originalObjectiveReference"].as_str(),o["originalObjectiveRelationToken"].as_str(),o["originalObjectiveTerm"].as_str(),o["requiredIndependentEvidenceKind"].as_str(),o["normalizedRequestedRelation"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(" ")
}
fn obligation_unresolved(o:&Value)->bool{let s=o["status"].as_str().unwrap_or("");!matches!(s,"source-coordinate-condition-supported"|"original-source-label-evidence-available")}
fn cand_receipt(row:&Value,x:&Candidate)->Value{json!({"actualComparisonId":row["comparisonId"],"actualSourceRoots":row["actualSourceRoots"],"actualOriginalStatementCandidate":row["originalSourceClaimText"],"actualConditionalComparisonState":row["conditionalComparisonState"],"actualConditionalEvidenceExplanation":row["conditionalEvidenceExplanation"],"actualOriginalObjectiveClauseExactLabelOverlap":x.lexical,"separateNativeObjectiveClauseEvidenceLanguageAlignment":x.alignment,"conditionalEvidenceRelevanceNotSourceTruth":true})}
pub(super) struct Coverage{pub retained_indices:Vec<usize>,pub receipt:Value}
pub(super) fn allocate(objective:&str,ledger:&[Value],goal:&Value,grant:&Value,c:&AtomicBool)->Result<Coverage,String>{
 let clauses=clauses(objective);let descriptions=ledger.iter().map(description).collect::<Vec<_>>();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut candidates_by_clause=Vec::new();
 for clause in &clauses{candidates_by_clause.push(candidates(&clause.text,ledger,&descriptions,memory,clauses.len()==1&&clause.text==objective,c)?);}
 let mut selected=Vec::<usize>::new();let mut selected_set=BTreeSet::new();let mut families=BTreeSet::<String>::new();let mut source_set=BTreeSet::<String>::new();
 // First cover each distinct original objective clause. Then preserve strong
 // competing interpretations and prefer independent source families over
 // repeated restatement of the leading model's own hypothesis.
 for rows in &candidates_by_clause{if let Some(best)=rows.first(){if selected_set.insert(best.index){selected.push(best.index);families.insert(family(&ledger[best.index]));source_set.extend(roots(&ledger[best.index]));}}}
 for rows in &candidates_by_clause{if selected.len()>=18{break;}if let Some(best)=rows.first(){if let Some(counter)=rows.iter().find(|r|r.index!=best.index&&conflicting(&ledger[r.index])&&r.rank>=best.rank*0.48){if selected_set.insert(counter.index){selected.push(counter.index);families.insert(family(&ledger[counter.index]));source_set.extend(roots(&ledger[counter.index]));}}}}
 let mut possible=candidates_by_clause.iter().flatten().cloned().collect::<Vec<_>>();
 while selected.len()<18{possible.retain(|p|!selected_set.contains(&p.index));if possible.is_empty(){break;}let score=|r:&Candidate|{let row=&ledger[r.index];let novel=roots(row).difference(&source_set).count().min(3)as f64;r.rank+if families.contains(&family(row)){0.}else{0.65}+novel*0.25+if conflicting(row){0.25}else{0.}};let Some((i,_))=possible.iter().enumerate().max_by(|(_,x),(_,y)|score(x).total_cmp(&score(y)))else{break;};let candidate=possible.swap_remove(i);selected_set.insert(candidate.index);selected.push(candidate.index);families.insert(family(&ledger[candidate.index]));source_set.extend(roots(&ledger[candidate.index]));}
 // If no clause-specific source comparison survives relevance estimation,
 // retain a small bounded independent view of actual source evidence, without
 // classifying it as relevant or elevating any hypothesis into fulfillment.
 if selected.is_empty(){selected.extend(0..ledger.len().min(5));selected_set.extend(selected.iter().copied());}
 let source_obligations=goal["independentVisualGoalEvidenceObligations"]["sourceDerivedEvaluationObligations"].as_array().cloned().unwrap_or_default();
 let mut rows_out=Vec::new();for(clause,ranked)in clauses.iter().zip(&candidates_by_clause){let q=tokens(&clause.text);let related=ranked.iter().filter(|x|selected_set.contains(&x.index)).take(5).collect::<Vec<_>>();let mut actual_roots=BTreeSet::new();let mut actual_families=BTreeSet::new();let mut state_set=BTreeSet::new();
  for c0 in &related{actual_roots.extend(roots(&ledger[c0.index]));actual_families.insert(family(&ledger[c0.index]));state_set.insert(state(&ledger[c0.index]).to_owned());}
  let obligations=source_obligations.iter().filter(|o|!q.is_disjoint(&tokens(&source_obligation_text(o)))||clauses.len()==1).take(8).cloned().collect::<Vec<_>>();
  let missing=obligations.iter().filter(|o|obligation_unresolved(o)).cloned().collect::<Vec<_>>();
  let status=if related.is_empty(){"no-source-specific-comparison-relevant-to-this-original-clause"}else if related.iter().any(|r|conflicting(&ledger[r.index])){"competing-or-disconfirming-source-evidence-remains"}else if !missing.is_empty()||related.iter().any(|r|unresolved(&ledger[r.index])){"source-evidence-relevant-but-independent-obligations-unresolved"}else{"conditionally-relevant-source-evidence-without-independent-fulfillment-proof"};
  rows_out.push(json!({"actualOriginalObjectiveClause":clause.text,"actualObjectiveUtf8ByteRange":[clause.start,clause.end],"originalObjectiveClauseOrigin":clause.kind,"actualClauseSourceRoots":actual_roots,"distinctSourceComparisonFamilies":actual_families,"actualConditionalSourceStateAlternatives":state_set,"actualRelevantSourceComparisonCandidates":related.iter().map(|r|cand_receipt(&ledger[r.index],r)).collect::<Vec<_>>(),"actualRelatedIndependentEvidenceObligations":obligations,"unresolvedIndependentEvidenceObligations":missing,"conditionalClauseEvidenceCoverageState":status,"objectiveClauseFulfillmentEstablished":false}));
 }
 let global_missing=source_obligations.iter().filter(|o|obligation_unresolved(o)).take(12).cloned().collect::<Vec<_>>();
 Ok(Coverage{retained_indices:selected,receipt:json!({"schema":"asterion.control.original-multimodal-objective-evidence-coverage/1","originalNaturalLanguageObjective":objective,"actualOriginalObjectiveClauseEvidenceCoverage":rows_out,"actualUnresolvedIndependentObjectiveEvidenceObligations":global_missing,"sourceEvidenceRelevanceNotFulfillment":true,"sourceComparisonCounterevidencePreservedWhereRelevant":true,"unknownInterveningOrUnseenEvidenceNotInferred":true,"externalActionAuthorized":false})})
}
pub(super) fn statements(v:&Value)->Vec<String>{
 let rows=v["actualOriginalObjectiveClauseEvidenceCoverage"].as_array().into_iter().flatten().collect::<Vec<_>>();
 if rows.len()<2{return vec![];}
 rows.into_iter().take(6).map(|row|{
  let goal=row["actualOriginalObjectiveClause"].as_str().unwrap_or("source objective").chars().take(120).collect::<String>();
  let state=row["conditionalClauseEvidenceCoverageState"].as_str().unwrap_or("unresolved").replace('-', " ");
  let candidate=row["actualRelevantSourceComparisonCandidates"].as_array().and_then(|r|r.first()).and_then(|r|r["actualOriginalStatementCandidate"].as_str()).unwrap_or("No relevant source comparison was retained.").chars().take(120).collect::<String>();
  let evidence=row["actualRelevantSourceComparisonCandidates"].as_array().and_then(|r|r.first()).and_then(|r|r["actualConditionalEvidenceExplanation"].as_str()).unwrap_or("Independent evidence remains unresolved.").chars().take(240).collect::<String>();format!("For ‘{goal}’: {state}. Leading source context: {candidate}. {evidence}")
 }).collect()
}
