//! Native frame-to-surface planning for arbitrary acquired predicate/role
//! combinations. Grammar operators arrange role constituents, source
//! morphology supplies finite forms, and an independent dependency replay
//! must recover every exact role, marker, polarity and speech force.
//! No sentence bank or domain-specific reply patterns.
use super::{analyze,joint_structure,StructureModel,Result,narrative_surface,hash};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
static PROFILE:OnceLock<Value>=OnceLock::new();
mod search;
pub use search::realize_search;
const SCHEMA:&str="asterion.control.compositional-frame-realization/1";
fn profile()->Result<&'static Value>{if let Some(v)=PROFILE.get(){return Ok(v);}let raw=include_bytes!("../assets/native-narrative-english-surface.json");let value=serde_json::from_slice(raw).map_err(|e|format!("E_LANGUAGE: original morphology {e}"))?;let _=PROFILE.set(value);PROFILE.get().ok_or_else(||"E_LANGUAGE: source morphology profile unavailable".into())}
/// The same immutable original-fit morphology inventory is shared by
/// canonical scoped meaning generation. No learned parameters are fitted or
/// modified here.
pub fn original_surface_inventory()->Result<&'static Value>{profile()}
/// Productive source-induced English inflection proposals, admitted only
/// by independent full-scope grammar replay at the caller.
pub fn original_finite_surface_candidates(lemma:&str,tense:&str,singular:bool)->Result<Vec<Value>>{Ok(narrative_surface::forms(profile()?,lemma,tense,singular))}
fn cap(v:&str)->String{let mut chars=v.chars();chars.next().map(|c|format!("{}{}",c.to_uppercase(),chars.as_str())).unwrap_or_default()}
fn normalized(v:&str)->String{v.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
#[derive(Clone,Debug)]
struct Role{index:usize,name:String,display:String,canonical:Value,case:Option<String>,wh:bool}
#[derive(Clone)]
struct Frame{lemma:String,roles:Vec<Role>,tense:String,negative:bool,question:bool,person:String,singular:bool,source:Value}
fn safe_surface(v:&str)->bool{!v.is_empty()&&v.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'\''|'’'|'-'))}
fn frame(v:&Value)->Option<Frame>{
 let lemma=v["predicate"].as_str()?.to_lowercase();if lemma.is_empty()||!lemma.chars().all(char::is_alphabetic){return None;}
 let mut roles=vec![];let mut unique=BTreeSet::new();
 for(i,r)in v["roles"].as_array()?.iter().enumerate(){
  let role=r["role"].as_str()?.to_owned();if !matches!(role.as_str(),"subject"|"object"|"complement"|"indirect-object"|"temporal"|"location")&&!role.starts_with("oblique:"){return None;}if matches!(role.as_str(),"subject"|"object"|"complement"|"indirect-object")&&!unique.insert(role.clone()){return None;}
  let wh=r["value"].get("var").is_some();let display=r["display"].as_str().or_else(||r["value"].as_str())?.to_owned();if !safe_surface(&display){return None;}
  let case=r["case"].as_str().map(str::to_owned).or_else(||role.strip_prefix("oblique:").map(str::to_owned));
  if case.as_deref().is_some_and(|p|!safe_surface(p)||p.split_whitespace().count()!=1){return None;}
  if role=="location"&&case.is_none()&&!wh{return None;}if role=="indirect-object"&&case.is_some(){return None;}
  roles.push(Role{index:i,name:role,display,canonical:r["value"].clone(),case,wh});
 }
 if roles.is_empty()||roles.iter().filter(|r|r.name=="subject").count()!=1{return None;}
 let subject=roles.iter().find(|r|r.name=="subject")?;let display=subject.display.to_lowercase();
 let (person,singular)=if let Some(p)=v["subjectPerson"].as_str(){(p.to_owned(),v["subjectNumber"]!="Plur")}else{match display.as_str(){"i"=>("1".into(),true),"we"=>("1".into(),false),"you"=>("2".into(),false),"they"=>("3".into(),false),_=>("3".into(),v["subjectNumber"]!="Plur")}};
 let tense=match v["tense"].as_str().unwrap_or("present"){"past"|"Past"=>"Past","present"|"Pres"=>"Pres",_=>return None};
 if roles.iter().any(|r|r.wh)&&v["speechAct"]!="query"{return None;}
 Some(Frame{lemma,roles,tense:tense.into(),negative:v["negative"]==true,question:v["speechAct"]=="query",person,singular,source:v.clone()})
}
fn noun_span(nodes:&[Value],root:u64,excluded:&BTreeSet<u64>,text:&str)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],root:u64,excluded:&BTreeSet<u64>,seen:&mut BTreeSet<u64>)->Option<()>{if !seen.insert(root){return None;}for n in children(nodes,root){let i=id(n)?;if excluded.contains(&i){continue;}if !matches!(rel(n),"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"){return None;}visit(nodes,i,excluded,seen)?;}Some(())}
 let mut seen=BTreeSet::new();visit(nodes,root,excluded,&mut seen)?;let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();
 if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}let a=spans.first()?.0;let b=spans.last()?.1;Some((text.get(a..b)?.into(),json!([a,b]),seen))
}
fn grammatical_order(f:&Frame)->Vec<Vec<usize>>{
 let subject=f.roles.iter().position(|r|r.name=="subject").unwrap();let mut base=f.roles.iter().enumerate().filter(|(i,_)|*i!=subject).map(|(i,_)|i).collect::<Vec<_>>();
 // Structural role ordering constraints permit a general adjunct order
 // search, not just a fixed SVO sentence shape. The independent reparser
 // selects only a complete exact frame realization.
 base.sort_by_key(|i|match f.roles[*i].name.as_str(){"indirect-object"=>0,"object"=>1,"temporal"=>3,"location"=>4,_=>2});
 let mut orders=vec![base.clone()];let mut seen=BTreeSet::from([base.clone()]);let mut queue=std::collections::VecDeque::from([base]);
 while let Some(p)=queue.pop_front(){if orders.len()>=16{break;}for i in 0..p.len().saturating_sub(1){let mut q=p.clone();q.swap(i,i+1);
  // A direct object and indirect object have distinct unmarked slots.
  if let(Some(io),Some(o))=(q.iter().position(|i|f.roles[*i].name=="indirect-object"),q.iter().position(|i|f.roles[*i].name=="object")){if io>o{continue;}}
  if seen.insert(q.clone()){orders.push(q.clone());queue.push_back(q);if orders.len()>=16{break;}}
 }}orders
}
fn finite_forms_all(f:&Frame,p:&Value,auxiliary:bool)->Vec<Value>{
 let lemma=if auxiliary{"do"}else{f.lemma.as_str()};let number=if f.singular{"Sing"}else{"Plur"};let mut direct=p["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|r|r["tense"]==f.tense&&r["mood"]=="Ind"&&(f.tense=="Past"&&lemma!="be"||r["person"]==f.person&&r["number"]==number)).cloned().collect::<Vec<_>>();
 direct.sort_by_key(|r|std::cmp::Reverse(r["observations"].as_u64().unwrap_or(0)));direct.dedup_by(|a,b|a["surface"]==b["surface"]);
 if direct.is_empty()&&!auxiliary&&f.person=="3"&&lemma!="be"{direct=narrative_surface::forms(p,lemma,&f.tense,f.singular);}
 // English bare/present person inflection is source-attested independently
 // of a particular subject string. Never invent an irregular auxiliary.
 if direct.is_empty()&&auxiliary{let form=if f.tense=="Past"{"did"}else if f.person=="3"&&f.singular{"does"}else{"do"};if p["finiteVerbForms"]["do"].as_array().into_iter().flatten().any(|r|r["surface"]==form&&r["tense"]==f.tense){direct.push(json!({"surface":form,"tense":f.tense,"sourceAttestedAuxiliary":true}));}}
 direct
}
fn finite_forms(f:&Frame,p:&Value,auxiliary:bool)->Vec<Value>{let mut forms=finite_forms_all(f,p,auxiliary);forms.truncate(4);forms}
fn subject_agreement(n:&Value,f:&Frame,display:&str)->bool{
 let lower=display.to_lowercase();if matches!(lower.as_str(),"i"|"we"|"you"|"they"|"he"|"she"|"it"|"who"|"what"){return true;}
 let tag=n["tag"].as_str().unwrap_or("");let observed=if tag.contains("Number=Sing")||n["partOfSpeech"]=="PROPN"{Some(true)}else if tag.contains("Number=Plur"){Some(false)}else{None};
 if f.source["subjectNumber"].as_str().is_some(){observed.is_none_or(|v|v==f.singular)}else{observed==Some(f.singular)}
}
fn verify(g:&Value,text:&str,f:&Frame,surface:&str,aux:Option<&str>)->Option<Value>{verify_clause(g,text,f,surface,aux,true)}
fn verify_clause(g:&Value,text:&str,f:&Frame,surface:&str,aux:Option<&str>,terminal:bool)->Option<Value>{
 if g["originalSha256"]!=hash(text.as_bytes()){return None;}
 let ns=g["tokens"].as_array()?;let root=ns.iter().find(|n|n["head"]==0&&pos(n)=="VERB"&&word(n).eq_ignore_ascii_case(surface))?;let rid=id(root)?;
 let tag=root["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return None;}
 if aux.is_none(){if !tag.contains("VerbForm=Fin"){return None;}if tag.contains("Tense=Past")&&f.tense!="Past"||tag.contains("Tense=Pres")&&f.tense!="Pres"{return None;}}
 let mut covered=BTreeSet::from([rid]);let mut matched=BTreeSet::new();let mut proof=vec![];let mut neg=false;let mut aux_seen=false;let mut end=false;
 for n in children(ns,rid){let i=id(n)?;let surface=word(n).to_lowercase();
  match rel(n){
   "punct" if surface==if f.question{"?"}else{"."}=>{end=true;covered.insert(i);continue;},
   "punct" if !terminal&&surface==","=>{covered.insert(i);continue;},
   "aux" if aux.is_some_and(|x|x.eq_ignore_ascii_case(&surface))&&!aux_seen=>{aux_seen=true;covered.insert(i);continue;},
   "advmod"|"neg" if surface=="not"&&f.negative&&!neg=>{neg=true;covered.insert(i);continue;},_=>{}
  }
  let primary=rel(n);let mut excluded=BTreeSet::new();let mut case=None;let mut case_span=Value::Null;
  for c in children(ns,i).filter(|n|rel(n)=="case"){if case.is_some()||children(ns,id(c)?).next().is_some(){return None;}case=Some(word(c).to_lowercase());case_span=c["byteSpan"].clone();excluded.insert(id(c)?);}
  let candidate=f.roles.iter().filter(|r|!matched.contains(&r.index)).filter(|r|{
   let role_ok=match r.name.as_str(){"subject"=>primary=="nsubj"&&n["relation"]!="nsubj:pass","object"=>primary=="obj","indirect-object"=>primary=="iobj","temporal"=>n["relation"]=="obl:tmod"||r.wh&&primary=="advmod","location"=>n["relation"]=="obl:loc"||r.wh&&primary=="advmod",_=>primary=="obl"};
   role_ok&&r.case.as_ref().map(|p|p.to_lowercase())==case
  }).collect::<Vec<_>>();
  let(text_value,span,ids)=noun_span(ns,i,&excluded,text)?;let matches=candidate.into_iter().filter(|r|normalized(&r.display)==normalized(&text_value)).collect::<Vec<_>>();let [role]=matches.as_slice()else{return None;};
  if role.name=="subject"&&!subject_agreement(n,f,&text_value){return None;}
  if role.wh&&!n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel")){return None;}
  matched.insert(role.index);covered.extend(ids);covered.extend(excluded);proof.push(json!({"roleIndex":role.index,"role":role.name,"canonicalValue":role.canonical,"generatedSourceSpan":span,"generatedCaseSpan":case_span,"generatedGrammaticalRelation":n["relation"],"interrogativeRole":role.wh}));
 }
 if terminal&&!end||aux_seen!=aux.is_some()||neg!=f.negative||matched.len()!=f.roles.len()||ns.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return None;}
 Some(json!({"exactRoleCoverage":true,"exactPolarityCoverage":true,"originalSpeechForceReplayed":terminal,"sourceRoleWitnesses":proof,"generatedPredicateSpan":root["byteSpan"],"structuralReplay":g}))
}
fn verify_copular(g:&Value,text:&str,f:&Frame,surface:&str)->Option<Value>{verify_copular_clause(g,text,f,surface,true)}
fn verify_copular_clause(g:&Value,text:&str,f:&Frame,surface:&str,terminal:bool)->Option<Value>{
 if g["originalSha256"]!=hash(text.as_bytes()){return None;}let ns=g["tokens"].as_array()?;let root=ns.iter().find(|r|r["head"]==0&&matches!(pos(r),"NOUN"|"PROPN"|"ADJ"|"PRON"|"NUM"))?;let root_id=id(root)?;
 let subjects=children(ns,root_id).filter(|n|rel(n)=="nsubj").collect::<Vec<_>>();let [subj]=subjects.as_slice()else{return None;};let cops=children(ns,root_id).filter(|n|rel(n)=="cop"&&word(n).eq_ignore_ascii_case(surface)).collect::<Vec<_>>();let [cop]=cops.as_slice()else{return None;};
 let subject=f.roles.iter().find(|r|r.name=="subject")?;let complement=f.roles.iter().find(|r|matches!(r.name.as_str(),"object"|"complement"))?;if f.roles.len()!=2{return None;}
 let mut excluded=BTreeSet::from([id(subj)?,id(cop)?]);let mut negative=false;let mut punct=false;
 for n in children(ns,root_id){let i=id(n)?;match rel(n){"advmod"|"neg" if word(n).eq_ignore_ascii_case("not")=>{negative=true;excluded.insert(i);},"punct" if word(n)==if f.question{"?"}else{"."}=>{punct=true;excluded.insert(i);},_=>{}}}
 if negative!=f.negative||terminal&&!punct{return None;}
 let(a,ap,aa)=noun_span(ns,id(subj)?,&BTreeSet::new(),text)?;let(b,bp,bb)=noun_span(ns,root_id,&excluded,text)?;
 if normalized(&a)!=normalized(&subject.display)||normalized(&b)!=normalized(&complement.display)||!subject_agreement(subj,f,&a)||subject.wh&&!subj["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel"))||complement.wh&&!root["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel")){return None;}
 let mut covered=excluded;covered.extend(aa);covered.extend(bb);if ns.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return None;}
 let tag=cop["tag"].as_str().unwrap_or("");if tag.contains("Tense=Past")&&f.tense!="Past"||tag.contains("Tense=Pres")&&f.tense!="Pres"{return None;}
 Some(json!({"exactRoleCoverage":true,"exactPolarityCoverage":true,"originalSpeechForceReplayed":true,"sourceRoleWitnesses":[{"roleIndex":subject.index,"role":"subject","canonicalValue":subject.canonical,"generatedSourceSpan":ap},{"roleIndex":complement.index,"role":complement.name,"canonicalValue":complement.canonical,"generatedSourceSpan":bp}],"generatedPredicateSpan":cop["byteSpan"],"structuralReplay":g}))
}
fn copular_candidate(f:&Frame,surface:&str)->Option<String>{
 let a=f.roles.iter().find(|r|r.name=="subject")?;let b=f.roles.iter().find(|r|matches!(r.name.as_str(),"object"|"complement"))?;
 let neg=if f.negative{" not"}else{""};let text=if f.question&&b.wh{format!("{} {surface} {}{neg}",b.display,a.display)}else if f.question&&!a.wh{format!("{surface} {}{neg} {}",a.display,b.display)}else{format!("{} {surface}{neg} {}",a.display,b.display)};
 Some(format!("{}{}",cap(&text),if f.question{"?"}else{"."}))
}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn candidate_with_fronted(f:&Frame,order:&[usize],surface:&str,aux:Option<&str>,fronted:Option<usize>)->Option<String>{
 let subject=f.roles.iter().find(|r|r.name=="subject")?;let wh=fronted.and_then(|i|f.roles.get(i)).filter(|r|r.wh);
 let mut words=vec![];
 // Fronted interrogative role is a typed operation, not a stored question
 // pattern. The role itself remains in the source verifier.
 if let Some(r)=wh.filter(|r|r.name!="subject"){if let Some(case)=&r.case{words.push(case.clone());}words.push(r.display.clone());}
 let invert=f.question&&wh.is_none_or(|r|r.name!="subject");
 if invert{if let Some(a)=aux{words.push(a.into());}}
 words.push(subject.display.clone());if !invert{if let Some(a)=aux{words.push(a.into());}}
 if f.negative{words.push("not".into());}words.push(surface.into());
 for &i in order{let r=&f.roles[i];if fronted==Some(i)&&r.name!="subject"{continue;}if let Some(case)=&r.case{words.push(case.clone());}words.push(r.display.clone());}
 Some(format!("{}{}",cap(&words.join(" ")),if f.question{"?"}else{"."}))
}
fn candidate(f:&Frame,order:&[usize],surface:&str,aux:Option<&str>)->Option<String>{candidate_with_fronted(f,order,surface,aux,f.roles.iter().position(|r|r.wh))}
/// Candidate role permutations and original finite-form evidence establish
/// a new surface only after independent exact structural reconstruction.
pub fn realize(model:&StructureModel,source:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>>{
 let Some(f)=frame(source)else{return Ok(None);};let p=profile()?;
 let subject_wh=f.roles.iter().any(|r|r.name=="subject"&&r.wh);let copular=f.lemma=="be";let auxiliary=!copular&&(f.negative||f.question&&!subject_wh);let forms=finite_forms(&f,p,auxiliary);if forms.is_empty(){return Ok(None);}
 let orders=grammatical_order(&f);let mut attempted=0;let mut accepted=vec![];
 for form in &forms{let Some(v)=form["surface"].as_str()else{continue;};let(surface,aux)=if auxiliary{(f.lemma.as_str(),Some(v))}else{(v,None)};
  for order in &orders{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native compositional surface".into());}if attempted>=20{break;}attempted+=1;let text=if copular{copular_candidate(&f,surface)}else{candidate(&f,order,surface,aux)};let Some(text)=text else{continue;};let graph=analyze(model,&text,memory,cancel)?;
   let check=|g:&Value|if copular{verify_copular(g,&text,&f,surface)}else{verify(g,&text,&f,surface,aux)};let direct=check(&graph);let witness=if direct.is_some(){direct}else if attempted<=8{let lattice=joint_structure::analyze_hypotheses(model,&text,6,8,memory/4,cancel)?;lattice["hypotheses"].as_array().into_iter().flatten().find_map(|r|check(&r["graph"]))}else{None};
   if let Some(w)=witness{accepted.push(json!({"schema":SCHEMA,"text":text,"originalSemanticFrame":f.source,"actualFiniteMorphology":form,"actualAuxiliary":aux,"generatedRoleOrder":order,"sourceMorphologyRevision":p["revision"],"sourceMorphologyFitSha256":p["fitSha256"],"independentSemanticRoleReplay":w,"exactRoleAndPolarityReplay":true,"speechForcePreserved":true,"worldFactsAsserted":false,"newSourceFactsAsserted":false}));break;}
  }
  if !accepted.is_empty(){break;}
 }
 if let Some(mut row)=accepted.into_iter().next(){row["surfaceCandidatesAttempted"]=json!(attempted);return Ok(Some(row));}Ok(None)
}

fn descendants(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut ids=BTreeSet::from([root]);for _ in 0..32{let old=ids.clone();ids.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))).filter_map(id));if old==ids{break;}}ids}
fn projected(graph:&Value,root:u64,selected:&BTreeSet<u64>,excluded:&BTreeSet<u64>)->Value{
 let mut copy=graph.clone();let mut ns=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|selected.contains(&i)&&!excluded.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut ns{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}}copy["root"]=json!(root);copy["tokens"]=json!(ns);copy
}
fn realized_verb<'a>(f:&'a Frame,r:&'a Value)->Option<(&'a str,Option<&'a str>)>{let auxiliary=r["actualAuxiliary"].as_str();Some((if auxiliary.is_some(){f.lemma.as_str()}else{r["actualFiniteMorphology"]["surface"].as_str()?},auxiliary))}
fn verify_pair(graph:&Value,text:&str,main:&Frame,sub:&Frame,mr:&Value,sr:&Value,marker:&str)->Option<Value>{
 let ns=graph["tokens"].as_array()?;let root=ns.iter().find(|r|r["head"]==0&&pos(r)=="VERB")?;let main_id=id(root)?;
 let subordinate_role=if marker=="and"{"conj"}else{"advcl"};let marker_role=if marker=="and"{"cc"}else{"mark"};
 let rows=children(ns,main_id).filter(|n|rel(n)==subordinate_role&&pos(n)=="VERB").collect::<Vec<_>>();let [subnode]=rows.as_slice()else{return None;};let sub_id=id(subnode)?;
 let markers=children(ns,sub_id).filter(|n|rel(n)==marker_role&&word(n).eq_ignore_ascii_case(marker)).collect::<Vec<_>>();let [mark]=markers.as_slice()else{return None;};let mark_id=id(mark)?;if children(ns,mark_id).next().is_some(){return None;}
 let secondary=descendants(ns,sub_id);let all=ns.iter().filter_map(id).collect::<BTreeSet<_>>();let primary=all.difference(&secondary).copied().collect::<BTreeSet<_>>();
 let first=projected(graph,main_id,&primary,&BTreeSet::new());let second=projected(graph,sub_id,&secondary,&BTreeSet::from([mark_id]));
 let(mv,ma)=realized_verb(main,mr)?;let(sv,sa)=realized_verb(sub,sr)?;
 let main_witness=verify_clause(&first,text,main,mv,ma,false)?;let sub_witness=verify_clause(&second,text,sub,sv,sa,false)?;
 Some(json!({"mainClauseWitness":main_witness,"subordinateClauseWitness":sub_witness,"exactConnectiveSourceSpan":mark["byteSpan"],"connective":marker,"allOriginalGeneratedRolesCovered":true,"independentCompositeDependencyReplay":graph}))
}
/// Verify one explicit source-replayed semantic frame within an already
/// decoded combined original grammar graph. The caller projects the actual
/// component subtree and exact source spans; we never parse it separately
/// or synthesize missing roles to make the answer pass.
pub fn replay_composed_component(row:&Value,graph:&Value,text:&str)->Option<Value>{
 if row["exactRoleAndPolarityReplay"]!=true||row["speechForcePreserved"]!=true{return None;}let f=frame(&row["originalSemanticFrame"])?;if f.question{return None;}let(surface,aux)=realized_verb(&f,row)?;if f.lemma=="be"{verify_copular_clause(graph,text,&f,surface,false)}else{verify_clause(graph,text,&f,surface,aux,false)}
}
/// Decode a competing complete generated component using ONLY the exact
/// original surface operand inventory. This distinguishes a genuine alternate
/// binding/polarity reading from an incomplete dependency hypothesis without
/// inventing a word meaning or re-parsing the clause independently.
pub fn replay_composed_component_alternative(row:&Value,graph:&Value,text:&str)->Option<Value>{
 let original=frame(&row["originalSemanticFrame"])?;if original.question||row["exactRoleAndPolarityReplay"]!=true{return None;}let(surface,aux)=realized_verb(&original,row)?;let nodes=graph["tokens"].as_array()?;let mut selected=Vec::<Value>::new();let mut used=BTreeSet::new();let mut negative=false;
 let mut bind=|label:&str,display:&str,case:Option<String>|->Option<()>{let values=original.roles.iter().filter(|r|!used.contains(&r.index)&&normalized(&r.display)==normalized(display)).collect::<Vec<_>>();let [value]=values.as_slice()else{return None;};used.insert(value.index);selected.push(json!({"role":label,"display":display,"value":value.canonical,"case":case}));Some(())};
 if original.lemma=="be"{let root=nodes.iter().find(|r|r["head"]==0&&matches!(pos(r),"NOUN"|"PROPN"|"ADJ"|"PRON"|"NUM"))?;let root=id(root)?;let subjects=children(nodes,root).filter(|r|rel(r)=="nsubj").collect::<Vec<_>>();let [subject]=subjects.as_slice()else{return None;};let cops=children(nodes,root).filter(|r|rel(r)=="cop"&&word(r).eq_ignore_ascii_case(surface)).collect::<Vec<_>>();let [cop]=cops.as_slice()else{return None;};let mut excluded=BTreeSet::from([id(subject)?,id(cop)?]);for child in children(nodes,root){if matches!(rel(child),"advmod"|"neg")&&word(child).eq_ignore_ascii_case("not"){negative=true;excluded.insert(id(child)?);}if rel(child)=="punct"{excluded.insert(id(child)?);}}
  let(a,_,_)=noun_span(nodes,id(subject)?,&BTreeSet::new(),text)?;let(b,_,_)=noun_span(nodes,root,&excluded,text)?;bind("subject",&a,None)?;bind("complement",&b,None)?;
 }else{let root=nodes.iter().find(|r|r["head"]==0&&pos(r)=="VERB"&&word(r).eq_ignore_ascii_case(surface))?;let root=id(root)?;for child in children(nodes,root){let relation=rel(child);let raw=word(child);if matches!(relation,"advmod"|"neg")&&raw.eq_ignore_ascii_case("not"){negative=true;continue;}if relation=="punct"||relation=="aux"&&aux.is_some_and(|v|v.eq_ignore_ascii_case(raw)){continue;}let mut excluded=BTreeSet::new();let cases=children(nodes,id(child)?).filter(|r|rel(r)=="case").collect::<Vec<_>>();let case=match cases.as_slice(){[]=>None,[mark]=>{excluded.insert(id(mark)?);Some(word(mark).to_lowercase())},_=>return None};let label=match relation{"nsubj"=>"subject".into(),"obj"=>"object".into(),"iobj"=>"indirect-object".into(),"obl" if child["relation"]=="obl:tmod"=>"temporal".into(),"obl" if child["relation"]=="obl:loc"=>"location".into(),"obl"=>format!("oblique:{}",case.as_deref()?),_=>return None};let(display,_,_)=noun_span(nodes,id(child)?,&excluded,text)?;bind(&label,&display,case)?;}}
 if used.len()!=original.roles.len(){return None;}let proposed=json!({"predicate":original.lemma,"roles":selected,"negative":negative,"tense":original.tense,"speechAct":"assert"});let candidate=frame(&proposed)?;let proof=if candidate.lemma=="be"{verify_copular_clause(graph,text,&candidate,surface,false)?}else{verify_clause(graph,text,&candidate,surface,aux,false)?};Some(json!({"actualOriginalOperandConstrainedAlternativeFrame":proposed,"actualIndependentCombinedRoleReplay":proof,"actualWorldFactsAsserted":false}))
}
fn sentence_fragment(v:&Value)->Option<&str>{v["text"].as_str().map(|t|t.trim_end_matches(['.','?','!']).trim_end())}
fn lower_initial_function_word(text:&str)->String{
 let first=text.split_whitespace().next().unwrap_or("");if matches!(first,"A"|"An"|"The"|"It"|"They"|"We"|"You"){format!("{}{}",first.to_lowercase(),&text[first.len()..])}else{text.to_owned()}
}
/// Compose two independently verified event frames using a *supplied
/// established source relation*. The actual generated subordinate-clause
/// surface is decoded back into both original roles and exact connector.
/// Reported causal claims are still attributed, never causal proof.
pub fn compose_pair(model:&StructureModel,left:&Value,right:&Value,source_relation:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>>{
 let relation=source_relation["relation"].as_str().unwrap_or("");if source_relation["actualSourceWitness"].is_null(){return Ok(None);}
 let (Some(a),Some(b))=(frame(&left["originalSemanticFrame"]),frame(&right["originalSemanticFrame"]))else{return Ok(None);};if a.question||b.question||a.lemma=="be"||b.lemma=="be"{return Ok(None);}
 let(Some(la),Some(lb))=(sentence_fragment(left),sentence_fragment(right))else{return Ok(None);};
 let directions:Vec<(&Frame,&Frame,&Value,&Value,&str,&str,&str)>=match relation{
  "event_before"=>vec![(&a,&b,left,right,la,lb,"before"),(&b,&a,right,left,lb,la,"after")],
  "event_reported_cause"=>vec![(&b,&a,right,left,lb,la,"because")],
  "source_logical_rule_explanation" if source_relation["logicalRuleNotPhysicalCausalIdentification"]==true=>vec![(&a,&b,left,right,la,lb,"because")],
  "event_overlap"=>vec![(&a,&b,left,right,la,lb,"while"),(&b,&a,right,left,lb,la,"while")],
  "event_temporal_association"=>vec![(&a,&b,left,right,la,lb,"when")],
  "event_reported_contrast"=>vec![(&b,&a,right,left,lb,la,"although")],"source_coordinated_conjunction"=>vec![(&a,&b,left,right,la,lb,"and"),(&b,&a,right,left,lb,la,"and")],_=>return Ok(None)};
 let mut attempted=0;
 for(main,sub,mr,sr,mt,st,marker)in directions{for fronted in [false,true]{
  if marker=="and"&&fronted{continue;}
  if right["originalReferenceContinuity"].is_object(){let starts_right=if fronted{std::ptr::eq(sub,&b)}else{std::ptr::eq(main,&b)};if starts_right{continue;}}
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native composite discourse".into());}attempted+=1;
  let text=if fronted{format!("{} {}, {}.",cap(marker),lower_initial_function_word(st),lower_initial_function_word(mt))}else{format!("{mt} {marker} {}.",lower_initial_function_word(st))};
  let graph=analyze(model,&text,memory,cancel)?;let direct=verify_pair(&graph,&text,main,sub,mr,sr,marker);
  let proof=if direct.is_some(){direct}else{let lattice=joint_structure::analyze_hypotheses(model,&text,6,8,memory/4,cancel)?;lattice["hypotheses"].as_array().into_iter().flatten().find_map(|r|verify_pair(&r["graph"],&text,main,sub,mr,sr,marker))};
  if let Some(proof)=proof{return Ok(Some(json!({"schema":"asterion.control.compositional-source-relation-surface/1","text":text,"originalLeftFrame":a.source,"originalRightFrame":b.source,"originalSourceRelation":source_relation,"generatedMainSubordinateMarker":marker,"generatedSubordinateFronted":fronted,"actualCompositeReplay":proof,"surfaceCandidatesAttempted":attempted,"exactOriginalFrameAndRelationCoverage":true,"causalIdentificationEstablished":false,"newWorldFactsAsserted":false})));}
 }}
 Ok(None)
}
