//! Shared semantic role representation for source-trained multilingual
//! structural packs. Lexical predicates are namespaced by learned language;
//! cross-language equivalence is acquired by the same validated role mapping
//! as monolingual wording, not a hardcoded translation dictionary.
use super::*;
const SCHEMA:&str="asterion.control.native-multilingual-role-frame/1";
fn phrase(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],id:u64,excluded:&BTreeSet<u64>,seen:&mut BTreeSet<u64>)->Option<()>{
  if !seen.insert(id){return None;}for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){
   let child=n["id"].as_u64()?;if excluded.contains(&child){continue;}
   if !matches!(n["relation"].as_str()?.split(':').next()?,"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"punct"){return None;}visit(nodes,child,excluded,seen)?;
  }Some(())
 }
 let mut seen=BTreeSet::new();visit(nodes,root,excluded,&mut seen)?;
 let selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|seen.contains(&id))&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
 let first=selected.first()?;let last=selected.last()?;let a=first["byteSpan"][0].as_u64()?as usize;let mut b=last["byteSpan"][1].as_u64()?as usize;
 if text.get(b..)?.trim().is_empty(){let raw=text.get(a..b)?;b=a+raw.trim_end_matches(['.','?','!']).len();}
 if a>=b{return None;}Some((text.get(a..b)?.into(),json!([a,b]),seen))
}
fn term(s:&Interaction,nodes:&[Value],id:u64,text:&str,excluded:&BTreeSet<u64>,ask:bool,slot:usize,inventory:&Value)->Option<(Value,Value,BTreeSet<u64>)>{
 let node=nodes.iter().find(|r|r["id"].as_u64()==Some(id))?;let (raw,span,ids)=phrase(nodes,id,text,excluded)?;
 let tag=node["tag"].as_str().unwrap_or("");let word=raw.to_lowercase();
 let interrogative=ask&&raw.split_whitespace().count()==1&&matches!(node["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"))&&
  (tag.contains("PronType=Int")||tag.contains("PronType=Rel")||inventory["interrogativeForms"].get(&word).is_some());
 let value=if interrogative{json!({"var":"answer"})}else{open_frame_term(s,&raw,slot,ask).ok()?};
 Some((value,span,ids))
}
fn derive(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize)->Vec<Value>{
 let Some(nodes)=graph["tokens"].as_array()else{return vec![];};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")else{return vec![];};
 let Some(rid)=root["id"].as_u64()else{return vec![];};let ask=text.trim_end().ends_with('?');
 let tag=root["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return vec![];}
 let mut covered=BTreeSet::from([rid]);let mut left=None;let mut right=None;let mut oblique=None;let mut neg_markers=vec![];
 for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){
  let Some(id)=n["id"].as_u64()else{return vec![];};let word=n["surface"].as_str().unwrap_or("").to_lowercase();
  match n["relation"].as_str().unwrap_or(""){
   "nsubj" if left.is_none()=>left=Some(id),"obj" if right.is_none()=>right=Some(id),"obl"|"obl:arg" if oblique.is_none()=>oblique=Some(id),
   "advmod"|"neg" if n["tag"].as_str().is_some_and(|v|v.contains("Polarity=Neg"))||pack.surface["negativeForms"].get(&word).is_some()=>{neg_markers.push(word);covered.insert(id);},
   "punct"=>{covered.insert(id);},_=>return vec![],
  }
 }
 // The ordinary French negative construction has a pas marker, optionally
 // the corpus-attested preverbal ne/n'. Do not flatten negative restriction
 // ne ... que or an unknown negative construction into Boolean denial.
 let negative=if neg_markers.is_empty(){false}else if language=="fr"&&neg_markers.iter().any(|w|w=="pas")&&neg_markers.iter().all(|w|matches!(w.as_str(),"pas"|"ne"|"n'")){true}else{return vec![];};
 let Some(l)=left else{return vec![];};let mut excluded=BTreeSet::new();let (r,case)=match(right,oblique){
  (Some(r),None)=>(r,None),
  (None,Some(r))=>{
   let rows=nodes.iter().filter(|n|n["head"].as_u64()==Some(r)&&n["relation"]=="case"&&n["partOfSpeech"]=="ADP").collect::<Vec<_>>();
   let [case]=rows.as_slice()else{return vec![];};let Some(id)=case["id"].as_u64()else{return vec![];};excluded.insert(id);covered.insert(id);
   let word=case["surface"].as_str().unwrap_or("").to_lowercase();if pack.surface["caseForms"].get(&word).is_none(){return vec![];}(r,Some(word))
  },_=>return vec![],
 };
 let (Some((a,ap,aa)),Some((b,bp,bb)))=(term(s,nodes,l,text,&excluded,ask,0,&pack.surface),term(s,nodes,r,text,&excluded,ask,1,&pack.surface))else{return vec![];};
 covered.extend(aa);covered.extend(bb);
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id)))||a.is_object()&&b.is_object(){return vec![];}
 let surface=root["surface"].as_str().unwrap_or("").to_lowercase();let Some(space)=&pack.model.semantic else{return vec![];};let mut out=vec![];
 for lemma in space.lemmas(&surface){
  let profiles=pack.surface["finiteVerbForms"][&lemma].as_array().into_iter().flatten().filter(|v|v["surface"]==surface&&v["tense"]=="Pres"&&v["mood"]=="Ind").cloned().collect::<Vec<_>>();
  if profiles.is_empty(){continue;}
  let count=profiles.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>();
  let pred=if let Some(case)=&case{format!("{language}:preposition:{lemma}:{case}")}else{format!("{language}:{lemma}")};
  let atom=Atom{predicate:pred,arguments:vec![a.clone(),b.clone()],negative};if atom.validate(!ask).is_err(){continue;}
  let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"formProfiles":profiles,"sourceAttestedCount":count,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"sourcePredicateSpan":root["byteSpan"],"case":case,"negativeMarkers":neg_markers,"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"sourceTokensCovered":covered,"structureRank":rank,"completeSourceCoverage":true,"generalLanguageQualified":false,"externalModel":false});
  out.push(json!({"meaning":{"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence},"sourceEvidence":evidence}));
 }
 out
}
pub(super) fn read(s:&Interaction,text:&str,language:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let newly_loaded=!control_language_structure::multilingual_pack::loaded(language);let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>p,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let available=if newly_loaded{memory.saturating_sub(pack.manifest["residentBytes"].as_u64().unwrap_or(0))}else{memory};
 let graph=control_language_structure::analyze(&pack.model,text,available,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/4,cancel)?;
 let mut rows=derive(s,text,language,pack,&graph,0);
 for (i,p) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){rows.extend(derive(s,text,language,pack,&p["graph"],i+1));}
 // An independently recovered interrogative role is not a literal
 // previously unknown proper name just because another lattice hypothesis
 // mislabels the same surface span. Preserve an actual known namesake as
 // ambiguity, but reject ungrounded literal WH alternatives.
 let mut interrogative_spans=BTreeSet::new();
 for row in &rows{for (slot,key) in ["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate(){if row["meaning"]["atoms"][0]["arguments"][slot]["var"]=="answer"{interrogative_spans.insert(row["sourceEvidence"][*key].to_string());}}}
 rows.retain(|row|["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate().all(|(slot,key)|{
  let arg=&row["meaning"]["atoms"][0]["arguments"][slot];
  if !interrogative_spans.contains(&row["sourceEvidence"][*key].to_string())||arg.is_object(){return true;}
  arg.as_str().is_some_and(|name|s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|v|v.as_str()==Some(name))&&f.valid.contains(s.time)))
 }));
 let mut seen=BTreeSet::new();rows.retain(|r|seen.insert(r["meaning"]["atoms"].to_string()));
 if rows.len()==1{Ok(rows.pop())}else{Ok(None)}
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let language=s.language.split(['-','_']).next().unwrap_or("");
 let selected=if language=="fr"{"fr"}else if matches!(s.language.as_str(),"auto"|"en")&&s.text.chars().any(|c|matches!(c,'é'|'è'|'ê'|'ë'|'à'|'â'|'î'|'ï'|'ô'|'ù'|'û'|'ç'|'É'|'À')){"fr"}else{return Ok(false);};
 let Some(row)=read(s,&s.text,selected,grant,cancel)?else{return Ok(false);};
 s.meaning=row["meaning"].clone();s.interpretations=json!([{"meaning":s.meaning,"originalForeignStructure":row,"originalUtteranceSource":s.source,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=selected.into();experience(s,"language.native-multilingual-role-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn lexical_context(atom:&Atom,text:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let Some(rest)=atom.predicate.strip_prefix("fr:")else{return Ok(Value::Null);};let lemma=if let Some(v)=rest.strip_prefix("preposition:"){v.split(':').next().unwrap_or(v)}else{rest};
 let pack=match control_language_structure::multilingual_pack::get("fr",memory){Ok(Some(p))=>p,Ok(None)=>return Ok(Value::Null),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let Some(space)=&pack.model.semantic else{return Ok(Value::Null);};
 let forms=pack.surface["finiteVerbForms"][lemma].clone();let rep=space.representation(lemma);
 let form=text.split(|c:char|!c.is_alphabetic()).find(|w|space.lemmas(w).iter().any(|v|v==lemma));if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual lexical context".into());}
 Ok(json!({"language":"fr","lexicalLemma":lemma,"observedSourceForm":form,"originalFiniteFormProfiles":forms,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"sourceRepresentationRevision":space.revision,"distributionalRepresentation":rep,"sourceCorpusEvidenceNotBilingualTruth":true,"externalModel":false}))
}
fn render(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if atom.negative||atom.arguments.len()!=2{return Ok(None);}let Some(lemma)=atom.predicate.strip_prefix("fr:").filter(|v|!v.contains(':'))else{return Ok(None);};
 let (Some(a),Some(b))=(atom.arguments[0].as_str(),atom.arguments[1].as_str())else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get("fr",memory)?else{return Ok(None);};
 let subject=scoped_subject_label(s,a);let object=scoped_subject_label(s,b);
 let forms=control_language_structure::multilingual_surface::present_forms(&pack.surface,lemma,"3","Sing");
 let mut candidates=vec![];
 for form in forms{
  let Some(text)=control_language_structure::multilingual_surface::ordered_clause(&pack.surface,&subject,&form,&object)else{continue;};
  let Some(row)=read(s,&text,"fr",grant,cancel)?else{continue;};
  if row["meaning"]["atoms"]!=json!([atom]){continue;}
  let count=row["sourceEvidence"]["sourceAttestedCount"].as_u64().unwrap_or(0);
  candidates.push((count,text,row["sourceEvidence"].clone()));
 }
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
 Ok(candidates.into_iter().next().map(|(_,text,replay)|json!({"text":text,"realizer":"native-corpus-multilingual-role-replay/1","meaning":{"act":"assert","atoms":[atom]},"sourceSurfaceEvidence":replay,"exactSemanticReplay":true,"externalModel":false})))
}
pub(super) fn reply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if s.language!="fr"||s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true{return Ok(None);}
 let status=s.answers["status"].as_str().unwrap_or("");
 if s.meaning["act"]=="assert"&&status=="supported"{return Ok(Some(format!("J’ai retenu votre déclaration : {}",s.text)));}
 if s.meaning["act"]!="query"{return Ok(None);}
 if status=="unknown"{return Ok(Some("Je ne dispose pas d’éléments suffisants pour établir cette relation.".into()));}
 if status=="refuted"{return Ok(Some("Les éléments dont je dispose contredisent cette relation.".into()));}
 if status=="inconsistent"{return Ok(Some("Les informations disponibles se contredisent.".into()));}
 if status!="supported"{return Ok(None);}
 let original=if let Some(rows)=s.meaning["roleEquivalenceTransfer"].as_array(){rows.first().map(|r|r["originalAtom"].clone()).unwrap_or(Value::Null)}else{s.meaning["atoms"][0].clone()};
 let Ok(query)=decode::<Atom>(&original,"foreign response projection")else{return Ok(None);};
 let mut names=BTreeSet::new();let mut realized=vec![];
 for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){
  if let Ok(bindings)=decode::<Bindings>(&row["bindings"],"foreign query bindings"){
   for name in bindings.values().filter_map(Value::as_str){names.insert(scoped_subject_label(s,name));}
   let atom=semantic::substitute_atom(&query,&bindings)?;
   if let Some(text)=render(s,&atom,grant,cancel)?{if !realized.contains(&text){realized.push(text);}}
  }
 }
 if !realized.is_empty(){
  let text=realized.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");
  s.answers["foreignSurfaceRealization"]=json!(realized);return Ok(Some(text));
 }
 Ok(Some(if names.is_empty(){"Oui, d’après les informations établies.".into()}else{format!("{}.",names.into_iter().collect::<Vec<_>>().join(", "))}))
}
