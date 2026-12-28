//! A correction history is an exact proposition/source lineage, not a
//! chronological list of text fragments. Only explicit prior source and
//! proposition identity links qualify an edge. Branches remain distinct;
//! historical source claims are not current world facts.
use super::*;
fn role_key(a:&Atom)->String{json!([a.predicate,a.arguments]).to_string()}
fn precedes(older:&Value,newer:&Value)->bool{
 if older["revisionSource"]!=newer["revisionSource"]{return true;}
 let old_end=older["actualOriginalCorrectionSourceByteSpan"][1].as_u64();let new_start=newer["actualOriginalCorrectionSourceByteSpan"][0].as_u64();
 old_end.zip(new_start).is_some_and(|(a,b)|a<=b&&older["digest"]!=newer["digest"])
}
/// Prior local role evidence is superseded only by an actual subsequent
/// source-bound owner repair of that same original role interpretation.
/// A change of fact polarity alone does not change a lexical meaning.
pub(super) fn active_local_mappings(mut rows:Vec<Value>)->Vec<Value>{
 let mut retired=BTreeSet::new();let mut links=BTreeMap::<usize,Vec<Value>>::new();
 let mut index=BTreeMap::<(String,String,String),Vec<usize>>::new();
 for(i,row)in rows.iter().enumerate(){let(Ok(foreign),Ok(target),Some(source))=(decode::<Atom>(&row["foreignAtom"],"actual retained original language role"),decode::<Atom>(&row["targetAtom"],"actual retained canonical language role"),row["revisionSource"].as_str())else{continue;};index.entry((role_key(&foreign),target.key(),source.into())).or_default().push(i);}
 for(newer,row)in rows.iter().enumerate(){let(Ok(foreign),Ok(target))=(decode::<Atom>(&row["foreignAtom"],"actual revised original language role"),decode::<Atom>(&row["targetAtom"],"actual revised canonical language role"))else{continue;};
  for prior in row["actualRevisionChanges"].as_array().into_iter().flatten(){let Some(old_target)=atom(&prior["priorAtom"])else{continue;};if role_key(&target)==role_key(&old_target)||!prior["replacementAtoms"].as_array().into_iter().flatten().any(|a|a==&json!(target)){continue;}
   for old_source in prior["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str){for &older in index.get(&(role_key(&foreign),old_target.key(),old_source.into())).into_iter().flatten(){
    if newer==older||row["revisionSource"]==rows[older]["revisionSource"]||row["historicalConditionalOnly"]==true&&rows[older]["historicalConditionalOnly"]!=true{continue;}
    retired.insert(older);links.entry(newer).or_default().push(json!({"actualPriorLocalMappingRevisionSource":old_source,"actualPriorMappingRecordDigest":rows[older]["actualRevisionRecordDigest"],"actualExactOwnerSourceRoleRevision":prior,"actualPriorOriginalForeignRole":rows[older]["foreignAtom"],"actualReplacementCanonicalRole":target,"actualGlobalLexicalMeaningNotChanged":true}));
   }}
  }
 }
 for (i,witnesses) in links{rows[i]["actualQualifiedLocalRevisionLineage"]=json!(witnesses);}
 rows.into_iter().enumerate().filter_map(|(i,mut row)|{row.as_object_mut().map(|m|m.remove("actualRevisionChanges"));(!retired.contains(&i)).then_some(row)}).collect()
}
/// Extend an independently selected topic only through exact original
/// revision lineage. A linked record may contain unrelated correction arms;
/// retain only the reached change ordinals, not its other statements.
pub(super) fn extend_topic(selected:Vec<Value>,all:&[Value])->Vec<Value>{
 let mut ids=BTreeMap::<String,usize>::new();let mut nodes=vec![];let mut source_index=BTreeMap::<(String,String),Vec<usize>>::new();
 for (r,record) in all.iter().enumerate(){let Some(source)=record["revisionSource"].as_str()else{continue;};for (j,change)in record["changes"].as_array().into_iter().flatten().enumerate(){let Some(prior)=atom(&change["priorAtom"])else{continue;};let id=nodes.len();ids.insert(json!([record["digest"],j]).to_string(),id);nodes.push((r,j,prior));for replacement in change["replacementAtoms"].as_array().into_iter().flatten().filter_map(atom){source_index.entry((source.into(),replacement.key())).or_default().push(id);}}}
 let mut links=vec![BTreeSet::<usize>::new();nodes.len()];for(i,(r,j,prior))in nodes.iter().enumerate(){for source in all[*r]["changes"][*j]["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str){for &parent in source_index.get(&(source.into(),prior.key())).into_iter().flatten(){if parent!=i&&precedes(&all[nodes[parent].0],&all[*r]){links[i].insert(parent);links[parent].insert(i);}}}}
 let mut reached=BTreeSet::new();let mut agenda=vec![];let mut direct=BTreeMap::<String,Value>::new();
 for row in selected{let record=&row["record"];let digest=record["digest"].as_str().unwrap_or("").to_owned();let choices=row["actualSelectedOriginalChangeOrdinals"].as_array().map(|v|v.iter().filter_map(Value::as_u64).map(|i|i as usize).collect::<Vec<_>>()).unwrap_or_else(||(0..record["changes"].as_array().map_or(0,Vec::len)).collect());for j in choices{if let Some(&id)=ids.get(&json!([record["digest"],j]).to_string()){agenda.push(id);}}direct.insert(digest,row);}
 while let Some(i)=agenda.pop(){if reached.insert(i){agenda.extend(links[i].iter().copied());}}
 let mut ordinals=BTreeMap::<usize,BTreeSet<usize>>::new();for i in reached{let(r,j,_)=&nodes[i];ordinals.entry(*r).or_default().insert(*j);}
 let mut out=vec![];for(r,selected_changes)in ordinals{let record=&all[r];let id=record["digest"].as_str().unwrap_or("");let mut row=direct.remove(id).unwrap_or_else(||json!({"record":record,"actualExactSourceRevisionLineageTopicContinuation":true,"actualNoOtherCorrectionArmsAdmitted":true}));row["actualSelectedOriginalChangeOrdinals"]=json!(selected_changes);out.push(row);}out
}
#[derive(Clone)]
struct Step<'a>{record:&'a Value,change:&'a Value,topic:&'a Value,prior:Atom,replacements:Vec<Atom>}
fn prior_label(step:&Step<'_>)->Option<String>{
 if step.change["actualOriginalUtteranceCorrection"]==true{
  let factor=&step.change["actualExactSourceLocalRevisionWitness"]["actualPriorOriginalClauseFactor"];
  if let Some(text)=step.record["originalCorrectionText"].as_str().filter(|v|step.record["actualOriginalCorrectionSourceSha256"]==asterion_store::persistence::hash(v.as_bytes())){
   if let Some((a,b))=factor["actualOriginalSentenceSpan"][0].as_u64().zip(factor["actualOriginalSentenceSpan"][1].as_u64()){
    if let Some(raw)=text.get(a as usize..b as usize).filter(|v|!v.trim().is_empty()&&factor["actualOriginalSentenceSha256"]==asterion_store::persistence::hash(v.as_bytes())){return Some(raw.into());}
   }
  }
 }
 let roots=step.change["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut candidates=step.record["originalPriorSourceTexts"].as_array().into_iter().flatten().filter(|r|r["source"].as_str().is_some_and(|id|roots.contains(id))).filter_map(|r|r["originalText"].as_str().map(|text|(r,text))).collect::<Vec<_>>();
 let has_exact=candidates.iter().any(|(r,_)|r["actualOriginalSemanticAtoms"].as_array().into_iter().flatten().any(|a|a==&json!(step.prior)));
 if has_exact{candidates.retain(|(r,_)|r["actualOriginalSemanticAtoms"].as_array().is_some_and(|atoms|!atoms.is_empty()&&atoms.iter().all(|a|a==&json!(step.prior))));}
 let labels=candidates.into_iter().map(|(_,text)|text).collect::<BTreeSet<_>>();if labels.len()==1{labels.into_iter().next().map(str::to_owned)}else{None}
}
/// A multi-arm correction's whole text is not a faithful surface for
/// one selected proposition. Reuse an exact original clause only when its
/// source factor and current replacement target identify the same arm.
fn correction_label(step:&Step<'_>)->Option<String>{
 let raw=step.record["originalCorrectionText"].as_str()?;if step.record["actualOriginalCorrectionSourceSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return None;}
 let owner=&step.record["actualOwnerRoleCorrection"];let mut referenced=BTreeSet::new();
 for target in owner["target"]["batchTargets"].as_array().into_iter().flatten(){if target["priorAtom"]==json!(step.prior)&&step.replacements.iter().any(|a|target["replacementAtom"]==json!(a)){if let Some(a)=atom(&target["actualOriginalCorrectionAtom"]){referenced.insert(a.key());}if let Some(a)=atom(&target["sourceLexicalMapping"]["originalForeignAtom"]){referenced.insert(a.key());}}}
 for a in &step.replacements{referenced.insert(a.key());}
 let mut labels=BTreeSet::new();for row in owner["actualOriginalClauseFactors"].as_array().into_iter().flatten(){
  if !row["meaning"]["atoms"].as_array().is_some_and(|atoms|!atoms.is_empty()&&atoms.iter().all(|v|atom(v).is_some_and(|a|referenced.contains(&a.key())))){continue;}
  let Some((a,b))=row["actualOriginalSentenceSpan"][0].as_u64().zip(row["actualOriginalSentenceSpan"][1].as_u64())else{continue;};
  let Some(text)=raw.get(a as usize..b as usize)else{continue;};if row["actualOriginalSentenceSha256"]==asterion_store::persistence::hash(text.as_bytes()){labels.insert(text.to_owned());}
 }
 if labels.len()==1{return labels.into_iter().next();}None
}
fn actual_surface(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<String>,String>{
 if *budget<16{return Ok(None);}*budget-=16;
 let output=if s.language=="en"{realize_scoped_leaf(s,&json!(a),grant,c)}else{super::super::surface_graph::realize_multilingual(s,a,grant,c).map(|v|v.and_then(|r|r["text"].as_str().map(str::to_owned)))};
 match output{Ok(v)=>Ok(v.filter(|x|!x.trim().is_empty())),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
fn quote(lang:&str,text:&str)->String{match lang{"fr"=>format!("« {text} »"),"de"=>format!("„{text}“"),"ja"=>format!("「{text}」"),_=>format!("“{text}”")}}
fn prefix(lang:&str,kind:&str)->&'static str{match (lang,kind){
 ("fr","prior")=>"Au départ :",("fr","correction")=>"Votre correction :",("fr","later")=>"Puis votre correction suivante :",("fr","current")=>"État actuel :",("fr",_)=>"La formulation originale n’est pas disponible pour ce point.",
 ("de","prior")=>"Ursprünglich:",("de","correction")=>"Deine Korrektur:",("de","later")=>"Danach deine weitere Korrektur:",("de","current")=>"Aktueller Stand:",("de",_)=>"Die ursprüngliche Formulierung ist hierfür nicht verfügbar.",
 ("ja","prior")=>"当初：",("ja","correction")=>"訂正：",("ja","later")=>"その後の訂正：",("ja","current")=>"現在の状態：",("ja",_)=>"この部分の元の表現は確認できません。",
 (_,"prior")=>"Originally:",(_,"correction")=>"Your correction:",(_,"later")=>"Your later correction:",(_,"current")=>"Current evidence:",_=>"The original wording for this point isn't available."
}}
fn status(lang:&str,status:&str)->&'static str{match(lang,status){
 ("fr","supported")=>"confirme la proposition corrigée",("fr","refuted")=>"contredit la proposition corrigée",("fr","inconsistent")=>"est contradictoire",("fr",_)=>"ne permet pas encore de conclure",
 ("de","supported")=>"stützt die korrigierte Aussage",("de","refuted")=>"widerspricht der korrigierten Aussage",("de","inconsistent")=>"ist widersprüchlich",("de",_)=>"erlaubt noch keine Schlussfolgerung",
 ("ja","supported")=>"訂正後の命題を支持しています",("ja","refuted")=>"訂正後の命題を反証しています",("ja","inconsistent")=>"証拠が矛盾しています",("ja",_)=>"結論は確定していません",
 (_,"supported")=>"supports the corrected proposition",(_,"refuted")=>"contradicts the corrected proposition",(_,"inconsistent")=>"conflicts",_=>"does not establish the corrected proposition"
}}
pub(super) fn communicate(s:&Interaction,found:&[Value],grant:&Value,c:&AtomicBool)->Result<(String,Vec<Value>,BTreeSet<String>,Value),String>{
 let lang=s.language.as_str();let mut budget=grant["work"].as_u64().unwrap_or(0);let mut steps=vec![];let mut roots=BTreeSet::new();let mut seen=BTreeSet::new();
 for topic in found.iter().rev(){let record=&topic["record"];roots.extend(record["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  for (ordinal,change) in record["changes"].as_array().into_iter().flatten().enumerate(){if topic["actualSelectedOriginalChangeOrdinals"].as_array().is_some_and(|v|!v.iter().any(|n|n.as_u64()==Some(ordinal as u64))){continue;}let Some(prior)=atom(&change["priorAtom"])else{continue;};let replacements=change["replacementAtoms"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();if replacements.is_empty(){continue;}let key=json!([record["digest"],change]).to_string();if !seen.insert(key){continue;}
   steps.push(Step{record,change,topic,prior,replacements});
  }
 }
 let mut endpoints=BTreeMap::<(String,String),Vec<usize>>::new();for(i,step)in steps.iter().enumerate(){if let Some(source)=step.record["revisionSource"].as_str(){for a in &step.replacements{endpoints.entry((source.into(),a.key())).or_default().push(i);}}}
 let mut incoming=vec![BTreeSet::<usize>::new();steps.len()];let mut outgoing=incoming.clone();let mut links=vec![];
 for(i,step)in steps.iter().enumerate(){for source in step.change["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str){for &j in endpoints.get(&(source.into(),step.prior.key())).into_iter().flatten(){if i==j||!precedes(steps[j].record,step.record){continue;}if incoming[i].insert(j){outgoing[j].insert(i);links.push(json!({"actualPriorRevisionOrdinal":j,"actualSubsequentRevisionOrdinal":i,"actualExactSharedSourceRevision":source,"actualExactSharedSourceProposition":step.prior,"actualNoChronologicalGuess":true}));}}}}
 // Paths are only compressed when both ends have one exact lineage edge.
 // A branch or a competing prior source starts a new independent scope.
 let mut visited=BTreeSet::new();let mut chains=vec![];
 let starts=(0..steps.len()).filter(|&i|incoming[i].len()!=1||incoming[i].iter().next().is_some_and(|&j|outgoing[j].len()!=1)).collect::<Vec<_>>();
 for start in starts{if visited.contains(&start){continue;}let mut chain=vec![];let mut at=start;
  loop{if !visited.insert(at){break;}chain.push(at);if outgoing[at].len()!=1{break;}let next=*outgoing[at].iter().next().unwrap();if incoming[next].len()!=1||visited.contains(&next){break;}at=next;}
  if !chain.is_empty(){chains.push(chain);}
 }
 let mut unresolved_cycles=vec![];for i in 0..steps.len(){if visited.insert(i){unresolved_cycles.push(i);chains.push(vec![i]);}}
 let mut paragraphs=vec![];let mut reports=vec![];
 for chain in &chains{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source correction lineage communication".into());}let first=&steps[chain[0]];
  let prior=actual_surface(s,&first.prior,grant,c,&mut budget)?.or_else(||prior_label(first).map(|t|quote(lang,&t)));
  let mut lines=vec![if let Some(text)=prior{format!("{} {text}",prefix(lang,"prior"))}else{prefix(lang,"unavailable").into()}];
  for (position,&i)in chain.iter().enumerate(){let step=&steps[i];let mut surfaces=vec![];let mut assessments=vec![];
   for a in &step.replacements{let surface=actual_surface(s,a,grant,c,&mut budget)?;if let Some(text)=surface.clone(){surfaces.push(text);}let proof=if budget>0{budget-=1;current(s,a)?}else{json!({"query":a,"status":"unknown","closureComplete":false,"actualPhysicalProofGrantExhausted":true})};assessments.push(json!({"replacementAtom":a,"currentProof":proof,"actualNativeSurface":surface,"historicalReplacementNotAutomaticallyPresentFact":true}));}
   let correction=if surfaces.len()==step.replacements.len(){surfaces.join(if lang=="ja"{""}else{" "})}else{correction_label(step).map(|t|quote(lang,&t)).unwrap_or_else(||prefix(lang,"unavailable").into())};
   lines.push(format!("{} {correction}",prefix(lang,if position==0{"correction"}else{"later"})));
   // Only the last source event in this exact linear chain is presented as
   // the candidate current account. The whole proof remains in the receipt.
   if position+1==chain.len(){let states=assessments.iter().filter_map(|r|r["currentProof"]["status"].as_str()).collect::<BTreeSet<_>>();if states.len()==1{lines.push(format!("{} {}.",prefix(lang,"current"),status(lang,states.into_iter().next().unwrap())));}else{let mut unresolved=0usize;for a in &assessments{if let Some(text)=a["actualNativeSurface"].as_str(){lines.push(format!("{} {text} — {}.",prefix(lang,"current"),status(lang,a["currentProof"]["status"].as_str().unwrap_or("unknown"))));}else{unresolved+=1;}}if unresolved>0{lines.push(format!("{} {}",prefix(lang,"current"),prefix(lang,"unavailable")));}}}
   let mut topic=(*step.topic).clone();topic.as_object_mut().map(|m|m.remove("record"));reports.push(json!({"actualHistoricalRevision":{"revisionSource":step.record["revisionSource"],"digest":step.record["digest"],"originalCorrectionText":step.record["originalCorrectionText"]},"sourceTopicQualification":topic,"selectedChange":step.change,"currentReplacementProofs":assessments,"actualOriginalRevisionOrdinal":i,"actualExactSourceRevisionChain":chain,"originalPriorClaimNotRepresentedAsCurrentFact":true,"originalSourceCorrectionReused":true}));
  }paragraphs.push(lines.join("\n"));
 }
 let records=steps.iter().map(|r|(r.record["digest"].as_str().unwrap_or("").to_owned(),r.record)).collect::<BTreeMap<_,_>>();let proof=json!({"actualOriginalRevisionSteps":steps.len(),"actualSharedOriginalRevisionRecords":records,"actualExactSourceLineageEdges":links,"actualLinearSourceRevisionChains":chains,"actualBranchesNotCollapsed":true,"actualUnresolvedLineageCycleOrdinals":unresolved_cycles,"actualHistoricalStatementsNotCurrentFacts":true,"actualAllOriginalSourceStepsRetained":true,"externalEffectsAuthorized":false});
 Ok((paragraphs.join("\n\n"),reports,roots,proof))
}
