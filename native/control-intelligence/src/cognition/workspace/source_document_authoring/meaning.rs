//! Produce original attributed native-language findings from the actual
//! selected document propositions. Exact quotations remain available, but
//! a draft can organize and explain their semantic relationships without
//! treating source assertions as independently established world facts.
use super::*;
fn admitted_atoms(body:&Value)->Vec<Atom>{
 if body["actualOriginalCompleteSourceTokenCoverage"]!=true||body["actualNoCompetingAdmittedSourceRoleAlternative"]!=true||
    body["actualPartialScopeAgreementNotWholePropositionInterpretation"]==true||body["conditionalOrModalScopeNotFlattened"]!=true||
    body["actualOriginalClauseMarkers"].as_array().is_some_and(|v|!v.is_empty())||
    body["actualOriginalRelatedClauseScopes"].as_array().is_some_and(|v|!v.is_empty()){return vec![];}
 // Complex scoped operators are not silently flattened. A fully acquired
 // native proposition can carry polarity; other operator interpretations
 // remain represented only by the original attributed clause.
 let ops=body["actualOriginalLocalOperatorWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut out=Vec::new();
 for row in body["actualOriginalCompleteNativeSourceAtoms"].as_array().into_iter().flatten().chain(body.get("actualOriginalCompleteNativeSourceAtom").into_iter()){
  let Ok(atom)=decode::<Atom>(row,"actual document source proposition")else{continue;};
  if atom.validate(false).is_err()||atom.arguments.iter().any(|v|!semantic::variables(v).is_empty()){continue;}
  if !ops.is_empty()&&atom.predicate!="source_scoped_predication"{continue;}
  if !out.contains(&atom){out.push(atom);}
 }out
}
fn rendering(text:&str,citations:&[String],lang:&str,opposed:bool)->String{
 let refs=citations.join(" ");
 let lead=match(lang,opposed){("fr",true)=>"Les documents attribuent cette lecture, en présence d’une affirmation opposée",("fr",false)=>"Les documents indiquent",("de",true)=>"Die Quellen enthalten diese Aussage neben einer gegenteiligen Aussage",("de",false)=>"Die Quellen berichten",("ja",true)=>"反対の記述もある資料中の記述",("ja",false)=>"資料の記述",(_,true)=>"The sources report this claim alongside an opposing claim",_=>"The sources report"};
 format!("{lead}: {text} {refs}")
}
#[derive(Clone)]
struct Claim{atom:Atom,witnesses:Vec<Value>,citations:BTreeSet<String>}
fn claims(s:&Interaction,passages:&[Value])->Result<BTreeMap<String,Claim>,String>{
 let facts=s.knowledge.bases.iter().map(|f|(f.id.as_str(),f)).collect::<BTreeMap<_,_>>();
 let mut out=BTreeMap::<String,Claim>::new();
 for selected in passages{
  let Some(citation)=selected["actualCitation"].as_str()else{continue;};
  for pin in selected["actualExactNativeClauseWitnesses"].as_array().into_iter().flatten(){
   let Some(f)=pin["actualOriginalFactId"].as_str().and_then(|id|facts.get(id).copied())else{continue;};
   if f.atom.predicate!="source_attributed_scoped_clause"||!f.valid.contains(s.time)||s.evidence.exact_attributed_document_clause(f)?.as_ref()!=Some(pin)||
      pin["actualSourceRoot"]!=selected["actualOriginalSourceRoot"]||pin["actualOriginalDocumentSha256"]!=selected["actualOriginalSourceSha256"]{continue;}
   let Some(body)=f.atom.arguments.get(1)else{continue;};
   for atom in admitted_atoms(body){
    let key=atom.key();let item=out.entry(key).or_insert_with(||Claim{atom:atom.clone(),witnesses:vec![],citations:BTreeSet::new()});
    // Native identity includes polarity and complete argument roles.
    if item.atom!=atom{continue;}if !item.witnesses.contains(pin){item.witnesses.push(pin.clone());}item.citations.insert(citation.into());
   }
  }
 }
 Ok(out)
}
pub(super) fn compose(s:&Interaction,passages:&[Value],blocks:&mut Vec<Value>,language:&str,grant:&Value,work:u64,c:&AtomicBool)->Result<Value,String>{
 let inventory=claims(s,passages)?;let mut output=Vec::new();let mut deferred=Vec::new();
 if inventory.is_empty()||work==0{return Ok(json!({"rows":[],"actualUnrealizedSourcePropositionCount":inventory.len(),"actualWorkReserved":0}));}
 let per=work/inventory.len()as u64;
 let mut child=grant.clone();child["work"]=json!(per);
 let mut heading_written=false;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut retained=0u64;
 for claim in inventory.values(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native semantic document synthesis".into());}
  let exact=json!(claim.atom);let opposed=inventory.contains_key(&claim.atom.opposite().key());
  if per==0{deferred.push(exact);continue;}
  let surface=match dialogue::realize_document_conclusion_receipt(s,&exact,&child,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
  let Some(surface)=surface else{deferred.push(exact);continue;};
  let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty())else{deferred.push(exact);continue;};
  if surface["actualExactNativeSourceSurfaceAtom"]!=exact||surface["actualExactNativeSourceSurfaceSha256"]!=sha(text)||surface["actualExactNativeGeneratedLanguageUnits"]!=true||
      surface["actualSpeechUnits"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|u|u["language"]!=language)){
      deferred.push(exact);continue;
  }
  let extent=crate::cognition::engineering::resident_bytes(&surface)?.saturating_mul(2).saturating_add(text.len()as u64*4+1024);
  if retained.saturating_add(extent)>memory/8{deferred.push(exact);continue;}retained+=extent;
  if !heading_written{blocks.push(heading(1,match language{"fr"=>"Synthèse attribuée aux sources","de"=>"Quellenbezogene Zusammenfassung","ja"=>"資料に基づく要点",_=>"Source-attributed findings"}));heading_written=true;}
  let citations=claim.citations.iter().cloned().collect::<Vec<_>>();let index=blocks.len();
  blocks.push(block("paragraph",rendering(text,&citations,language,opposed)));
  output.push(json!({"actualOriginalNativeSourceAtom":claim.atom,"actualOriginalClauseWitnesses":claim.witnesses,"actualOriginalCitations":citations,
      "actualNativeSurfaceReceipt":surface,"actualDocumentBlockIndex":index,"actualOpposingSourcePropositionRetained":opposed,
      "actualSourceClaimTruthIndependentlyEstablished":false,"actualOriginalSourceContentSummarized":true}));
 }
 Ok(json!({"rows":output,"actualUnrealizedSourcePropositionCount":deferred.len(),"actualUnrealizedOriginalSourcePropositions":deferred,"actualWorkReserved":per.saturating_mul(inventory.len()as u64)}))
}
pub(super) fn validate(s:&Interaction,passages:&[Value],blocks:&[Value],language:&str,report:&Value)->Result<bool,String>{
 if report.is_null(){return Ok(true);}let inventory=claims(s,passages)?;let Some(rows)=report["rows"].as_array()else{return Ok(false);};let mut used=BTreeSet::new();
 for row in rows{
  let Ok(atom)=decode::<Atom>(&row["actualOriginalNativeSourceAtom"],"draft source finding")else{return Ok(false);};
  let Some(claim)=inventory.get(&atom.key()).filter(|v|v.atom==atom)else{return Ok(false);};
  let citations=claim.citations.iter().cloned().collect::<Vec<_>>();
  let opposed=inventory.contains_key(&atom.opposite().key());
  let receipt=&row["actualNativeSurfaceReceipt"];let Some(text)=receipt["text"].as_str()else{return Ok(false);};
  let Some(index)=row["actualDocumentBlockIndex"].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(false);};
  if !used.insert(index)||row["actualOriginalClauseWitnesses"]!=json!(claim.witnesses)||row["actualOriginalCitations"]!=json!(citations)||
     row["actualOpposingSourcePropositionRetained"]!=opposed||row["actualSourceClaimTruthIndependentlyEstablished"]!=false||
     receipt["actualExactNativeSourceSurfaceAtom"]!=json!(atom)||receipt["actualExactNativeSourceSurfaceSha256"]!=sha(text)||
     receipt["actualExactNativeGeneratedLanguageUnits"]!=true||receipt["actualSpeechUnits"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|u|u["language"]!=language))||
     blocks.get(index).is_none_or(|b|b["kind"]!="paragraph"||b["text"]!=rendering(text,&citations,language,opposed)){return Ok(false);}
 }
 Ok(true)
}
