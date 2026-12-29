//! Information-gain clarification over the complete original candidate
//! inventory. A user selection narrows source alternatives, not facts,
//! and does not qualify the original objective or authorize any action.
use super::*;

fn label(lang:&str,key:&str)->&'static str{match (lang,key){
 ("fr","other")=>"Un autre sens ou aucun de ceux-ci.",("de","other")=>"Eine andere oder keine dieser Bedeutungen.",("ja","other")=>"これら以外の意味、または該当なし。",(_,"other")=>"Another meaning, or none of these.",
 ("fr","complement")=>"Un autre sens parmi les possibilités restantes.",("de","complement")=>"Eine andere der verbleibenden Bedeutungen.",("ja","complement")=>"残っている別の意味。",(_,"complement")=>"A different meaning among the remaining possibilities.",
 ("fr",_)=>"Sens appartenant à cette catégorie :",("de",_)=>"Bedeutungen dieser Kategorie:",("ja",_)=>"この分類に属する意味：",_=>"Meanings in this category:"
}}
fn description(source:&Value)->String{source["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")}
fn display(lang:&str,source:&Value,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<(String,Value),String>{
 let def=description(source);let id=source["synset"].as_str().ok_or("E_SOURCE: frontier original concept")?;
 if !matches!(lang,"fr"|"de"|"ja"){return Ok((def,Value::Null));}
 let rows=if let Some(ili)=source["originalSynset"]["ili"].as_str(){match foreign.target_sense_candidates(lang,id,ili,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)}}else{vec![]};
 let forms=rows.iter().filter_map(|r|r["foreignLemma"].as_str()).collect::<BTreeSet<_>>();let gloss=if forms.is_empty(){format!("[EN] {def}")}else{format!("{} — [EN] {def}",forms.into_iter().collect::<Vec<_>>().join(", "))};Ok((gloss,json!(rows)))
}
pub(super) fn acquire_options(lang:&str,record:&Value,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<Value>>,String>{
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut options=vec![];let mut labels=BTreeMap::<String,usize>::new();
 for candidate in record["actualOptions"].as_array().into_iter().flatten(){if *work==0||c.load(Ordering::Acquire){return Ok(None);}*work-=1;let Some(id)=candidate["synset"].as_str()else{return Ok(None);};let Some(source)=bank.original_concept(id,c)?else{return Ok(None);};let def=description(&source);if def.is_empty(){return Ok(None);}let (surface,foreign_rows)=display(lang,&source,&mut foreign,c)?;
  let mut row=candidate.clone();row["definition"]=json!(def);row["actualDisplayDefinition"]=json!(surface);row["actualOriginalSenseSource"]=json!({"sourceRoot":source["sourceRoot"],"originalSynsetFileSha256":source["originalSynsetFileSha256"],"originalSynset":id});row["actualSharedOriginalForeignLexemeWitness"]=foreign_rows;
  row["actualExactOriginalCategoryRelations"]=json!(["hypernym","instance_hypernym"].into_iter().flat_map(|k|source["originalSynset"][k].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>());*labels.entry(surface).or_default()+=1;options.push(row);
 }
 // If two original source senses share the same visible gloss, preserve
 // both and use their original lexical-member identities as distinction.
 for row in &mut options{if labels.get(row["actualDisplayDefinition"].as_str().unwrap_or("")).copied().unwrap_or(0)>1{let Some(id)=row["synset"].as_str()else{return Ok(None);};let Some(source)=bank.original_concept(id,c)?else{return Ok(None);};let members=source["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");row["actualDisplayDefinition"]=json!(format!("{} [{}]",row["actualDisplayDefinition"].as_str().unwrap_or(""),members));}}
 Ok(Some(options))
}
pub(super) fn prompt(record:&mut Value,prompt_source:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<String>,String>{
 let lang=record["actualPromptLanguage"].as_str().unwrap_or("en");let form=record["actualOriginalSourceForm"].as_str().unwrap_or("");let remaining=record["actualRemainingSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let rows=record["actualOptions"].as_array().into_iter().flatten().filter(|r|r["synset"].as_str().is_some_and(|id|remaining.contains(id))).collect::<Vec<_>>();if rows.len()!=remaining.len()||rows.len()<2{return Ok(None);}
 let mut partitions=Vec::<Value>::new();let mut category=BTreeMap::<String,BTreeSet<String>>::new();
 // A balanced, independently explicit category partition is valuable only
 // if both sides are nonempty and strictly smaller than the original
 // candidate set. Lack of a source category is not semantic negation.
 if rows.len()>3{
  for row in &rows{for id in row["actualExactOriginalCategoryRelations"].as_array().into_iter().flatten().filter_map(Value::as_str){if *work==0||c.load(Ordering::Acquire){return Ok(None);}*work-=1;category.entry(id.into()).or_default().insert(row["synset"].as_str().unwrap_or("").into());}}
  let mut ranked=category.into_iter().filter(|(_,ids)|ids.len()>1&&ids.len()<rows.len()).collect::<Vec<_>>();ranked.sort_by_key(|(id,ids)|(rows.len().abs_diff(ids.len().saturating_mul(2)),id.clone()));
  let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
  for (id,members) in ranked{if *work==0||c.load(Ordering::Acquire){return Ok(None);}*work-=1;let Some(source)=bank.original_concept(&id,c)?else{continue;};let (surface,witness)=display(lang,&source,&mut foreign,c)?;if surface.is_empty(){continue;}
   let complement=remaining.iter().filter(|id|!members.contains(**id)).map(|v|(*v).to_owned()).collect::<Vec<_>>();partitions.push(json!({"actualLabel":format!("{} {}",label(lang,"category"),surface),"actualSenseIds":members,"actualOriginalCategorySource":source,"actualOriginalCategoryForeignWitness":witness,"actualOriginalCategoryMembershipIsNotWorldFact":true}));partitions.push(json!({"actualLabel":label(lang,"complement"),"actualSenseIds":complement,"actualComplementIsRemainingOriginalCandidatesNotWorldNegation":true}));break;
  }
 }
 if partitions.is_empty(){for row in rows{partitions.push(json!({"actualLabel":row["actualDisplayDefinition"],"actualSenseIds":[row["synset"]],"actualExactOriginalLexicalCandidate":true}));}}
 partitions.push(json!({"actualLabel":label(lang,"other"),"actualSenseIds":[],"actualUnrepresentedMeaningRetained":true}));
 let intro=match lang{"fr"=>format!("Que signifie « {form} » ici ?"),"de"=>format!("Was bedeutet „{form}“ hier?"),"ja"=>format!("ここで「{form}」はどの意味ですか？"),_=>format!("What do you mean by ‘{form}’ here?")};
 let text=format!("{intro}\n{}",partitions.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["actualLabel"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"));
 if text.len()as u64>memory/8{return Ok(None);}record["actualPresentedOptions"]=json!(partitions);record["actualPromptSource"]=json!(prompt_source);record["actualClarificationTextSha256"]=json!(hash(&text));record["actualExactClarificationPrompt"]=json!(&text);Ok(Some(text))
}
