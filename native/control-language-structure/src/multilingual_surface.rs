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
