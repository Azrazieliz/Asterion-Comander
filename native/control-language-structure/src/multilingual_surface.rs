//! Native corpus acquisition of surface realization profiles. Dependency
//! role order, finite verb inflections, interrogative and negative markers,
//! and case forms are learned from original multilingual CoNLL-U fit rows;
//! no language-specific phrase table or external model is required.
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
const SCHEMA:&str="asterion.control.multilingual-surface-inventory/1";
fn feature<'a>(features:&'a str,name:&str)->Option<&'a str>{features.split('|').find_map(|f|f.split_once('=').filter(|(k,_)|*k==name).map(|(_,v)|v))}
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
#[derive(Clone)]
struct Token{id:usize,form:String,lemma:String,pos:String,features:String,head:usize,relation:String}
fn tokens(sentence:&str)->Vec<Token>{
 sentence.lines().filter_map(|line|{
  if line.starts_with('#'){return None;}let p=line.split('\t').collect::<Vec<_>>();if p.len()!=10{return None;}
  let id=p[0].parse().ok()?;let head=p[6].parse().ok()?;
  Some(Token{id,form:p[1].to_owned(),lemma:p[2].to_lowercase(),pos:p[3].into(),features:p[5].into(),head,relation:p[7].into()})
 }).collect()
}
pub fn acquire(text:&str,language:&str,source:Value)->Result<Value,String>{
 if text.is_empty()||language.is_empty(){return Err("E_LANGUAGE: original multilingual fit text and language required".into());}
 let mut orders=BTreeMap::<String,u64>::new();let mut forms=BTreeMap::<String,BTreeMap<(String,String,String,String,String),u64>>::new();
 let mut interrogatives=BTreeMap::<String,u64>::new();let mut negative=BTreeMap::<String,u64>::new();let mut cases=BTreeMap::<String,u64>::new();let mut pronouns=BTreeMap::<String,BTreeMap<String,u64>>::new();let mut interrogative_roles=BTreeMap::<String,BTreeMap<(String,String),u64>>::new();let mut transitive_predicates=BTreeMap::<String,u64>::new();
 let mut sentences=0usize;let mut total=0usize;let mut transitive=0usize;
 for sentence in text.split("\n\n"){
  let rows=tokens(sentence);if rows.is_empty(){continue;}sentences+=1;total+=rows.len();
  for t in &rows{
   if feature(&t.features,"PronType").is_some_and(|v|v.split(',').any(|p|p=="Int")){let word=t.form.to_lowercase();*interrogatives.entry(word.clone()).or_default()+=1;if matches!(t.relation.as_str(),"nsubj"|"obj"|"iobj"){let case=feature(&t.features,"Case").unwrap_or("_").to_owned();*interrogative_roles.entry(word).or_default().entry((t.relation.clone(),case)).or_default()+=1;}}
   if feature(&t.features,"Polarity")==Some("Neg"){*negative.entry(t.form.to_lowercase()).or_default()+=1;}
   if t.relation=="case"&&t.pos=="ADP"{*cases.entry(t.form.to_lowercase()).or_default()+=1;}
   if t.pos=="PRON"{
    let profile=format!("{}:{}",feature(&t.features,"Person").unwrap_or("_"),feature(&t.features,"Number").unwrap_or("_"));
    *pronouns.entry(t.form.to_lowercase()).or_default().entry(profile).or_default()+=1;
   }
   if t.pos=="VERB"&&feature(&t.features,"VerbForm")==Some("Fin"){
    let profile=(t.form.to_lowercase(),feature(&t.features,"Person").unwrap_or("_").into(),feature(&t.features,"Number").unwrap_or("_").into(),feature(&t.features,"Tense").unwrap_or("_").into(),feature(&t.features,"Mood").unwrap_or("_").into());
    *forms.entry(t.lemma.clone()).or_default().entry(profile).or_default()+=1;
   }
  }
  let Some(root)=rows.iter().find(|t|t.head==0&&t.pos=="VERB"&&feature(&t.features,"VerbForm")==Some("Fin"))else{continue;};
  let subj=rows.iter().filter(|t|t.head==root.id&&t.relation=="nsubj").collect::<Vec<_>>();
  let obj=rows.iter().filter(|t|t.head==root.id&&t.relation=="obj").collect::<Vec<_>>();
  let ([s],[o])=(subj.as_slice(),obj.as_slice())else{continue;};
  if rows.iter().any(|t|t.head==root.id&&(t.relation.contains("pass")||matches!(t.relation.as_str(),"ccomp"|"xcomp"|"advcl"|"conj"))){continue;}
  let mut order=[(s.id,"subject"),(root.id,"predicate"),(o.id,"object")];order.sort_by_key(|v|v.0);
  let name=order.iter().map(|(_,role)|*role).collect::<Vec<_>>().join(" ");*orders.entry(name).or_default()+=1;*transitive_predicates.entry(root.lemma.clone()).or_default()+=1;transitive+=1;
 }
 let form_rows=forms.into_iter().map(|(lemma,profiles)|{
  let mut rows=profiles.into_iter().map(|((surface,person,number,tense,mood),count)|json!({"surface":surface,"person":person,"number":number,"tense":tense,"mood":mood,"observations":count})).collect::<Vec<_>>();
  rows.sort_by(|a,b|b["observations"].as_u64().cmp(&a["observations"].as_u64()).then(a["surface"].as_str().cmp(&b["surface"].as_str())));(lemma,rows)
 }).collect::<BTreeMap<_,_>>();
 let dominant=orders.iter().max_by_key(|(_,n)|*n).and_then(|(name,count)|{
  let tied=orders.values().filter(|n|*n==count).count();(tied==1).then(||json!({"roles":name.split_whitespace().collect::<Vec<_>>(),"observations":count,"alternatives":orders.len()}))
 });
 let interrogative_roles=interrogative_roles.into_iter().map(|(surface,rows)|(surface,rows.into_iter().map(|((role,case),observations)|json!({"role":role,"case":case,"observations":observations})).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
 let mut out=json!({"schema":SCHEMA,"language":language,"source":source,"fitSha256":hash(text.as_bytes()),"fitSentences":sentences,"fitTokens":total,"finiteTransitiveRoleObservations":transitive,"roleOrderCounts":orders,"dominantRoleOrder":dominant,"finiteVerbForms":form_rows,"interrogativeForms":interrogatives,"interrogativeRoleProfiles":interrogative_roles,"rootTransitivePredicates":transitive_predicates,"negativeForms":negative,"caseForms":cases,"pronounProfiles":pronouns,"externalModelUsed":false,"heldoutParametersUpdated":false,"generalGenerationQualified":false});
 out["revision"]=json!(hash(&serde_json::to_vec(&out).map_err(|e|e.to_string())?));Ok(out)
}
pub fn present_forms(profile:&Value,lemma:&str,person:&str,number:&str)->Vec<String>{
 let mut forms=BTreeSet::new();
 for row in profile["finiteVerbForms"][lemma].as_array().into_iter().flatten(){
  if row["person"]==person&&row["number"]==number&&row["tense"]=="Pres"&&row["mood"]=="Ind"&&row["observations"].as_u64().unwrap_or(0)>0{
   if let Some(form)=row["surface"].as_str(){forms.insert(form.to_owned());}
  }
 }
 forms.into_iter().collect()
}
pub fn ordered_clause(profile:&Value,subject:&str,predicate:&str,object:&str)->Option<String>{
 let roles=profile["dominantRoleOrder"]["roles"].as_array()?;
 if roles.len()!=3{return None;}
 let words=roles.iter().map(|r|match r.as_str()?{"subject"=>Some(subject),"predicate"=>Some(predicate),"object"=>Some(object),_=>None}).collect::<Option<Vec<_>>>()?;
 Some(format!("{}.",words.join(" ")))
}

/// Produce native finite clauses using independently acquired role orders,
/// finite morphology and negative vocabulary. Every candidate must still be
/// decoded to its requested atom by the runtime; corpus frequency is only
/// a search priority. Oblique source-case roles retain their exact marker.
fn clause_candidates_impl(profile:&Value,subject:&str,predicate:&str,object:&str,case:Option<&str>,negative:bool,compatibility:bool)->Vec<Value>{
 let mut orders=profile["roleOrderCounts"].as_object().into_iter().flatten().filter_map(|(name,n)|Some((n.as_u64()?,name.split_whitespace().map(str::to_owned).collect::<Vec<_>>()))).filter(|(_,r)|r.len()==3&&["subject","predicate","object"].iter().all(|role|r.iter().any(|v|v.as_str()==*role))).collect::<Vec<_>>();
 orders.sort_by_key(|r|std::cmp::Reverse(r.0));if compatibility{orders.truncate(3);}
 let mut negatives=profile["negativeForms"].as_object().into_iter().flatten().filter_map(|(word,n)|n.as_u64().map(|n|(n,word.clone()))).collect::<Vec<_>>();
 negatives.sort_by_key(|r|std::cmp::Reverse(r.0));if compatibility{negatives.truncate(6);}
 let object=case.map(|c|format!("{c} {object}")).unwrap_or_else(||object.to_owned());
 let mut proposals=vec![];let mut unique=BTreeSet::new();
 for(count,order)in orders{
  let stem=order.iter().map(|r|match r.as_str(){"subject"=>subject.to_owned(),"predicate"=>predicate.to_owned(),_=>object.clone()}).collect::<Vec<_>>();let Some(p)=order.iter().position(|v|v=="predicate")else{continue;};
  let mut emit=|parts:Vec<String>,markers:Vec<String>|{let text=format!("{}.",parts.join(" "));if unique.insert(text.clone()){proposals.push(json!({"text":text,"originalRoleOrder":order,"sourceOrderObservations":count,"negativeMarkers":markers,"sourceCaseMarker":case,"sourcePolarityReplayRequired":true}));}};
  if !negative{emit(stem,vec![]);continue;}
  // Search around the finite verb and sentence tail; exact parser replay
  // excludes restrictions, invalid positions and wrong semantic polarity.
  for(_,before)in negatives.iter().filter(|(_,v)|v=="ne"||v=="n'"){for(_,after)in negatives.iter().filter(|(_,v)|v=="pas"){
   let mut parts=stem.clone();parts.insert(p+1,after.clone());parts.insert(p,before.clone());emit(parts,vec![before.clone(),after.clone()]);
  }}
  for(_,marker)in &negatives{
   for slot in [p+1,stem.len(),p]{let mut parts=stem.clone();parts.insert(slot,marker.clone());emit(parts,vec![marker.clone()]);}
  }
 }
 if compatibility{proposals.truncate(48);}proposals
}
pub fn clause_candidates(profile:&Value,subject:&str,predicate:&str,object:&str,case:Option<&str>,negative:bool)->Vec<Value>{clause_candidates_impl(profile,subject,predicate,object,case,negative,true)}
/// All original corpus-attested constituent orders and grammatical
/// marker proposals. The caller retains the candidate frontier under its
/// physical resource grant and independently replays the full source role.
pub fn complete_clause_candidates(profile:&Value,subject:&str,predicate:&str,object:&str,case:Option<&str>,negative:bool)->Vec<Value>{clause_candidates_impl(profile,subject,predicate,object,case,negative,false)}

/// Acquire finite-inflection edits from actual original surface profiles,
/// holding out whole lemma identities before selecting reusable edits. An
/// unseen form is a qualified morphological hypothesis of an already observed
/// verb lemma, not an invented dictionary entry or attested surface.
mod finite_transfer {
 use super::*;use std::sync::{Arc,Mutex,OnceLock};
 #[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]struct Rule{lemma_tail:String,surface_tail:String,stem_end:String,person:String,number:String,tense:String,mood:String}
 #[derive(Clone)]struct Qualified{rule:Rule,fit:BTreeSet<String>,held_correct:BTreeSet<String>,held_total:usize}
 type Cache=BTreeMap<String,Arc<Vec<Qualified>>>;static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
 fn held(lemma:&str)->bool{let bytes=hash(lemma.as_bytes());u64::from_str_radix(&bytes[..8],16).unwrap_or(0)%5==0}
 fn edit(lemma:&str,surface:&str)->Option<(String,String,String)>{let l=lemma.chars().collect::<Vec<_>>();let s=surface.chars().collect::<Vec<_>>();let common=l.iter().zip(&s).take_while(|(a,b)|a==b).count();if common<2||l.len()-common>6||s.len()-common>6||l==s{return None;}Some((l[common..].iter().collect(),s[common..].iter().collect(),l[..common].iter().collect()))}
 fn applies(lemma:&str,r:&Rule)->Option<String>{let stem=lemma.strip_suffix(&r.lemma_tail)?;if stem.chars().count()<2||!stem.ends_with(&r.stem_end){return None;}Some(format!("{stem}{}",r.surface_tail))}
 fn qualified_counts(correct:usize,total:usize)->bool{correct>=3&&(correct*100>=total*90||correct>=12&&correct*100>=total*85)}
 fn build(profile:&Value)->Vec<Qualified>{let Some(forms)=profile["finiteVerbForms"].as_object()else{return vec![];};let mut fit=BTreeMap::<Rule,BTreeSet<String>>::new();for(lemma,rows)in forms{if held(lemma){continue;}for row in rows.as_array().into_iter().flatten().filter(|r|r["tense"]=="Pres"&&r["mood"]=="Ind"){let Some(surface)=row["surface"].as_str()else{continue;};let Some((lemma_tail,surface_tail,stem))=edit(lemma,surface)else{continue;};let chars=stem.chars().collect::<Vec<_>>();for n in 0..=chars.len().min(2){let rule=Rule{lemma_tail:lemma_tail.clone(),surface_tail:surface_tail.clone(),stem_end:chars[chars.len()-n..].iter().collect(),person:row["person"].as_str().unwrap_or("_").into(),number:row["number"].as_str().unwrap_or("_").into(),tense:"Pres".into(),mood:"Ind".into()};fit.entry(rule).or_default().insert(lemma.clone());}}}
 let mut qualified=vec![];for(rule,support)in fit.into_iter().filter(|(_,r)|r.len()>=4){let mut correct=BTreeSet::new();let mut total=0;for(lemma,rows)in forms.iter().filter(|(l,_)|held(l)){let Some(predicted)=applies(lemma,&rule)else{continue;};let observed=rows.as_array().into_iter().flatten().filter(|r|r["person"]==rule.person&&r["number"]==rule.number&&r["tense"]==rule.tense&&r["mood"]==rule.mood).collect::<Vec<_>>();if observed.is_empty(){continue;}total+=1;if observed.iter().any(|r|r["surface"]==predicted){correct.insert(lemma.clone());}}
  if qualified_counts(correct.len(),total){qualified.push(Qualified{rule,fit:support,held_correct:correct,held_total:total});}}
 qualified.sort_by(|a,b|b.held_total.cmp(&a.held_total).then(b.fit.len().cmp(&a.fit.len())).then(a.rule.cmp(&b.rule)));qualified
 }
 fn acquired(profile:&Value)->Arc<Vec<Qualified>>{let Some(revision)=profile["revision"].as_str()else{return Arc::new(vec![]);};let cache=CACHE.get_or_init(||Mutex::new(BTreeMap::new()));if let Ok(rows)=cache.lock(){if let Some(v)=rows.get(revision){return v.clone();}}let rules=Arc::new(build(profile));if let Ok(mut rows)=cache.lock(){if rows.len()>=8{rows.clear();}rows.insert(revision.into(),rules.clone());}rules}
 pub(super) fn generation(profile:&Value,lemma:&str,person:&str,number:&str)->Vec<Value>{let Some(original)=profile["finiteVerbForms"][lemma].as_array()else{return vec![];};let direct=original.iter().filter(|v|v["tense"]=="Pres"&&v["mood"]=="Ind"&&v["person"]==person&&v["number"]==number&&v["observations"].as_u64().unwrap_or(0)>0).cloned().collect::<Vec<_>>();if !direct.is_empty(){return direct;}let rules=acquired(profile);let mut out=BTreeMap::<String,Value>::new();for q in rules.iter().filter(|q|q.rule.person==person&&q.rule.number==number){let r=&q.rule;let Some(surface)=applies(lemma,r)else{continue;};let fit=q.fit.iter().filter(|l|l.as_str()!=lemma).count();let held_correct=q.held_correct.iter().filter(|l|l.as_str()!=lemma).count();let held_total=q.held_total-if q.held_correct.contains(lemma){1}else{0};if fit<4||!qualified_counts(held_correct,held_total){continue;}let receipt=json!({"schema":"asterion.control.source-finite-inflection-transfer/1","sourceInventoryRevision":profile["revision"],"sourceObservedLemma":lemma,"originalLemmaTail":r.lemma_tail,"originalTargetFormTail":r.surface_tail,"sourceStemContext":r.stem_end,"independentFitLemmaCount":fit,"independentHeldCorrectLemmaCount":held_correct,"independentHeldLemmaCount":held_total,"targetLemmaExcludedFromCounts":true,"formDirectlyAttested":false,"generalRoleMeaningEstablished":false,"actualExistingQualifiedInflectionRuleAppliedForward":true});let row=json!({"surface":surface,"person":person,"number":number,"tense":"Pres","mood":"Ind","observations":0,"sourceMorphologicalTransfer":receipt});out.entry(surface).or_insert(row);}out.into_values().collect()}
 pub(super) fn candidates(profile:&Value,surface:&str)->Vec<Value>{let rules=acquired(profile);let mut out=BTreeMap::<String,Value>::new();for q in rules.iter(){let r=&q.rule;let Some(stem)=surface.strip_suffix(&r.surface_tail)else{continue;};if stem.chars().count()<2||!stem.ends_with(&r.stem_end){continue;}let lemma=format!("{stem}{}",r.lemma_tail);let Some(original)=profile["finiteVerbForms"][&lemma].as_array()else{continue;};if original.iter().any(|v|v["tense"]=="Pres"&&v["mood"]=="Ind"&&v["person"]==r.person&&v["number"]==r.number){continue;}let fit=q.fit.iter().filter(|l|**l!=lemma).count();let held_correct=q.held_correct.iter().filter(|l|**l!=lemma).count();let held_total=q.held_total-if q.held_correct.contains(&lemma){1}else{0};if fit<4||!qualified_counts(held_correct,held_total){continue;}let evidence=json!({"schema":"asterion.control.source-finite-inflection-transfer/1","sourceInventoryRevision":profile["revision"],"sourceObservedLemma":lemma,"originalLemmaTail":r.lemma_tail,"originalTargetFormTail":r.surface_tail,"sourceStemContext":r.stem_end,"independentFitLemmaCount":fit,"independentHeldCorrectLemmaCount":held_correct,"independentHeldLemmaCount":held_total,"minimumQualification":"90% on small independent sets or 85% with at least twelve correct held lemmas; provisional only","fitLemmaExamples":q.fit.iter().filter(|l|**l!=lemma).take(6).collect::<Vec<_>>(),"heldLemmaExamples":q.held_correct.iter().filter(|l|**l!=lemma).take(6).collect::<Vec<_>>(),"targetLemmaExcludedFromCounts":true,"formDirectlyAttested":false,"generalRoleMeaningEstablished":false});let profile_row=json!({"surface":surface,"person":r.person,"number":r.number,"tense":r.tense,"mood":r.mood,"observations":0,"sourceMorphologicalTransfer":evidence});let key=json!([lemma,r.person,r.number]).to_string();out.entry(key).or_insert(json!({"lemma":lemma,"profile":profile_row}));if out.len()>24{return vec![];}}out.into_values().collect()}
}
pub fn finite_present_candidates(profile:&Value,surface:&str,exact_lemmas:Option<&Vec<String>>)->Vec<Value>{let mut direct=vec![];for lemma in exact_lemmas.into_iter().flatten(){for row in profile["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|v|v["surface"]==surface&&v["tense"]=="Pres"&&v["mood"]=="Ind"){direct.push(json!({"lemma":lemma,"profile":row}));}}if !direct.is_empty(){direct}else{finite_transfer::candidates(profile,surface)}}

/// Complete present-form source domain. A directly attested form retains
/// priority; missing forms may use only the same independently qualified
/// source-induced morphological rule already used by the native parser.
pub fn native_present_generation_candidates(profile:&Value,lemma:&str,person:&str,number:&str)->Vec<Value>{finite_transfer::generation(profile,lemma,person,number)}
