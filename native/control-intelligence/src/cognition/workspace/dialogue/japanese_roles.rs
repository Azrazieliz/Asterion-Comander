//! Source-acquired case-marked transitive role composition. Unlike the
//! French/German finite-verb path, this language source has no VerbForm=Fin
//! or Tense annotations. Keep a distinct unmarked clause namespace; never
//! silently convert it into a tense-qualified English world statement.
use super::*;
const SCHEMA:&str="asterion.control.native-case-marked-role-frame/1";
/// Classify source speech force separately from role reconstruction. A
/// full-width Unicode question mark has the same compatibility spelling as
/// the attested ASCII question mark; its original byte span is unchanged.
/// Absence of a known question mark is NOT evidence for a new assertion.
fn source_force(text:&str,profile:&Value)->Option<(bool,Value)>{
 use unicode_normalization::UnicodeNormalization;
 let raw=text.trim_end();let last=raw.chars().last()?;let start=raw.len()-last.len_utf8();
 let canonical=last.to_string().nfkc().collect::<String>();
 let interrogative=|c:char|matches!(c,'?'|'？'|'﹖'|'؟'|'⁇'|'⁈'|'⁉');
 if raw[..start].chars().any(interrogative){return None;}
 if interrogative(last){let witness=profile["originalQuestionPunctuation"].get(&canonical)?;
  if witness["occurrences"].as_u64().unwrap_or(0)==0{return None;}
  return Some((true,json!({"force":"question","originalMark":last.to_string(),"originalByteSpan":[start,raw.len()],"unicodeCompatibilitySpelling":canonical,"originalSourceEvidence":witness})));
 }
 if !matches!(last,'。'|'.'){return None;}
 Some((false,json!({"force":"explicitly-punctuated-declarative","originalMark":last.to_string(),"originalByteSpan":[start,raw.len()]})))
}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("")}
fn children<'a>(nodes:&'a[Value],root:u64)->impl Iterator<Item=&'a Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn span(n:&Value)->Option<(usize,usize)>{Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))}
fn phrase(nodes:&[Value],root:u64,exclude:u64,text:&str)->Option<(String,BTreeSet<u64>,Value)>{
 fn visit(nodes:&[Value],root:u64,exclude:u64,seen:&mut BTreeSet<u64>)->Option<()>{if !seen.insert(root){return None;}for n in children(nodes,root){let i=id(n)?;if i==exclude{continue;}if !matches!(rel(n),"compound"|"flat"|"fixed"|"nummod"|"amod"|"det"){return None;}visit(nodes,i,exclude,seen)?;}Some(())}
 let mut seen=BTreeSet::new();visit(nodes,root,exclude,&mut seen)?;let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))).map(span).collect::<Option<Vec<_>>>()?;spans.sort();if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}let a=spans.first()?.0;let b=spans.last()?.1;Some((text.get(a..b)?.into(),seen,json!([a,b])))
}
// A surface alone is not an interrogative meaning. Combine corroborating
// original dictionary and annotated English senses with the independently
// established Japanese case slot inside one fully covered question.
fn participant_term(s:&Interaction,raw:&str,role:&str,question:bool,pronoun:bool)->Option<(Value,Value)>{
 use control_language_structure::jmdict_interrogative_runtime as wh;
 if wh::has_candidate(raw){
  if !question{return None;}let evidence=wh::evidence(raw,role)?;
  return Some((json!({"var":"answer"}),evidence));
 }
 if pronoun{return None;}
 let term=open_frame_term(s,raw,if role=="nsubj"{0}else{1},question).ok()?;
 term.is_string().then_some((term,Value::Null))
}
fn derive(s:&Interaction,text:&str,graph:&Value,profile:&Value,rank:usize,projection:bool)->Vec<Value>{let Some((question,witness))=source_force(text,profile)else{return vec![];};derive_force(s,text,graph,profile,rank,projection,question,witness)}
fn derive_force(s:&Interaction,text:&str,graph:&Value,profile:&Value,rank:usize,projection:bool,question:bool,force_witness:Value)->Vec<Value>{
 let Some(nodes)=graph["tokens"].as_array()else{return vec![];};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{return vec![];};let Some(rid)=id(root)else{return vec![];};
 if projection&&!question{return vec![];}
 let mut covered=BTreeSet::from([rid]);let mut participant=vec![];
 for n in children(nodes,rid){let Some(i)=id(n)else{return vec![];};if rel(n)=="punct"&&n["partOfSpeech"]=="PUNCT"{covered.insert(i);continue;}if !matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON"|"NUM")){return vec![];}
  if !projection&&!matches!(rel(n),"nsubj"|"obj"){return vec![];}let marker=children(nodes,i).filter(|v|rel(v)=="case"&&v["partOfSpeech"]=="ADP").collect::<Vec<_>>();let [marker]=marker.as_slice()else{return vec![];};let Some(mid)=id(marker)else{return vec![];};
  let original=&profile["caseRoleEvidence"][word(marker)]["roles"];let roles=if projection{["nsubj","obj"].into_iter().filter(|r|original[*r]["conditionalRoleFrequency"].as_f64().unwrap_or(0.)>=0.9&&original[*r]["occurrences"].as_u64().unwrap_or(0)>=20).collect::<Vec<_>>()}else{vec![rel(n)]};let [role]=roles.as_slice()else{return vec![];};if original[*role]["occurrences"].as_u64().unwrap_or(0)<2{return vec![];}
  let Some((raw,ids,source_span))=phrase(nodes,i,mid,text)else{return vec![];};let Some((mark_a,_))=span(marker)else{return vec![];};let source_end=source_span[1].as_u64().unwrap_or(u64::MAX)as usize;if source_end>mark_a||text.get(source_end..mark_a).is_none_or(|x|!x.chars().all(char::is_whitespace)){return vec![];}
  let is_pron=n["partOfSpeech"]=="PRON";
  if is_pron&&raw!=word(n){return vec![];}
  let Some((term,wh))=participant_term(s,&raw,role,question,is_pron)else{return vec![];};
  covered.extend(ids);covered.insert(mid);participant.push((*role,term,source_span,marker["byteSpan"].clone(),word(marker),original[*role].clone(),wh));
 }
 if participant.len()!=2||nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return vec![];}let Some(subject)=participant.iter().find(|n|n.0=="nsubj")else{return vec![];};let Some(object)=participant.iter().find(|n|n.0=="obj")else{return vec![];};
 if !subject.6.is_null()&&!object.6.is_null(){return vec![];}
 let mut order=vec![(subject.2[0].as_u64().unwrap_or(u64::MAX),"subject"),(object.2[0].as_u64().unwrap_or(u64::MAX),"object"),(root["byteSpan"][0].as_u64().unwrap_or(u64::MAX),"predicate")];order.sort();let role_order=order.iter().map(|(_,r)|*r).collect::<Vec<_>>().join(" ");if profile["sourceRootRoleOrderEvidence"][&role_order]["occurrences"].as_u64().unwrap_or(0)<10{return vec![];}
 let surface=word(root);let Some(forms)=profile["sourceUnmarkedTransitiveVerbForms"].as_object()else{return vec![];};let mut out=vec![];
 for(lemma,attested)in forms.iter().filter(|(lemma,r)|lemma.as_str()==surface&&r.get(surface).is_some()){
  if attested[surface]["occurrences"].as_u64().unwrap_or(0)<1{continue;}let atom=Atom{predicate:format!("ja:unmarked:{lemma}"),arguments:vec![subject.1.clone(),object.1.clone()],negative:false};if atom.validate(!question).is_err(){continue;}
  let evidence=json!({"language":"ja","sourceSpeechForce":force_witness,"sourceCaseRoleProfileRevision":profile["revision"],"sourceCaseRoleFitSha256":profile["sourceSha256"],"sourceRootOrder":role_order,"sourceRootOrderEvidence":profile["sourceRootRoleOrderEvidence"][&role_order],"sourceLemma":lemma,"sourceObservedForm":surface,"sourceUnmarkedTransitiveFormEvidence":attested[surface],"sourceInterrogativeEvidence":[subject.6,object.6],"sourceSubjectSpan":subject.2,"sourceSubjectCaseSpan":subject.3,"sourceSubjectCase":subject.4,"sourceSubjectCaseEvidence":subject.5,"sourceObjectSpan":object.2,"sourceObjectCaseSpan":object.3,"sourceObjectCase":object.4,"sourceObjectCaseEvidence":object.5,"sourcePredicateSpan":root["byteSpan"],"completeSourceCoverage":true,"sourceTokensCovered":covered,"structureRank":rank,"queryOnlyCaseRoleProjection":projection,"canonicalUnmarkedSourceFormOnly":true,"sourceTemporalAndPolarityScopeQualified":false,"crossLanguageRoleEquivalenceAsserted":false,"generalLanguageQualified":false,"externalModel":false});
  let role_participant=|role:&str,value:&Value,span:&Value|{let head=nodes.iter().find(|n|n["byteSpan"][0]==span[0]&&n["partOfSpeech"]!="ADP");json!({"entity":value,"role":role,"originalSourceSpan":span,"sourceHeadTag":head.map(|n|n["tag"].clone()),"sourceHeadSurface":head.map(|n|n["surface"].clone()),"sourcePossessiveMarkers":[],"actualOriginalCaseRoleWitness":true,"grammaticalRoleNotWorldFact":true})};
  out.push(json!({"meaning":{"act":if question{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence,"sourceRoleParticipants":[role_participant("subject",&subject.1,&subject.2),role_participant("object",&object.1,&object.2)]},"sourceEvidence":evidence}));
 }out
}
/// Independent source-case reconstruction from exact spelling segmentation.
/// This is not a guessed dependency rewrite: both case roles must have
/// high original conditional role evidence, the source nominal form must be
/// attested, and the final verb surface must have original unmarked
/// transitive evidence. Only a wholly covered two-participant source
/// sentence with attested role order qualifies. Alternate ambiguous
/// segmentations survive as separate meanings; no forced interpretation.
fn case_source_projection(s:&Interaction,text:&str,pack:&control_language_structure::multilingual_pack::Pack,profile:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((question,force_witness))=source_force(text,profile)else{return Ok(vec![]);};
  let role=|m:&str|->Option<&'static str>{let roles=["nsubj","obj"].into_iter().filter(|r|profile["caseRoleEvidence"][m]["roles"][*r]["conditionalRoleFrequency"].as_f64().unwrap_or(0.)>=0.9&&profile["caseRoleEvidence"][m]["roles"][*r]["occurrences"].as_u64().unwrap_or(0)>=20).collect::<Vec<_>>();if let [r]=roles.as_slice(){Some(*r)}else{None}};
  let proper_nominal=|word:&str|{let row=&profile["sourceNominalSurfaceOccurrences"][word];let n=["NOUN","PROPN","NUM"].iter().map(|k|row[*k].as_u64().unwrap_or(0)).sum::<u64>();let pron=row["PRON"].as_u64().unwrap_or(0);n>=1&&pron==0};
  let eligible=|w:&str|proper_nominal(w)||(question&&control_language_structure::jmdict_interrogative_runtime::has_candidate(w));
 let Some(forms)=profile["sourceUnmarkedTransitiveVerbForms"].as_object()else{return Ok(vec![]);};
 let Some(body_end)=force_witness["originalByteSpan"][0].as_u64().map(|v|v as usize).or_else(||{let raw=text.trim_end();raw.chars().last().map(|v|raw.len()-v.len_utf8())})else{return Ok(vec![]);};let Some(body)=text.get(..body_end)else{return Ok(vec![]);};
 let allow=|slot:usize,w:&str|match slot{0|2=>eligible(w),1|3=>role(w).is_some(),4=>forms.get(w).and_then(|r|r.get(w)).and_then(|r|r["occurrences"].as_u64()).is_some_and(|n|n>=2),_=>false};
 let Some(witnessed)=control_language_structure::source_role_segmentation::paths(body,5,memory/2,allow,cancel)?else{return Ok(vec![]);};
 let Some(segmenter)=pack.model.training.get("sourceSegmentation")else{return Ok(vec![]);};
 let mut candidates=control_language_structure::source_segmentation::segment_with_grant(segmenter,text,8,memory/2,cancel)?.into_iter().map(|p|(p,"independent-original-boundary-fit")).collect::<Vec<_>>();
 for mut p in witnessed{p.push(control_language_structure::source_segmentation::SegmentedSpan{start:body_end,end:text.trim_end().len(),known:true});candidates.push((p,"complete-original-role-conditioned-spelling-search"));}
 let mut rows=vec![];for(rank,(path,origin))in candidates.iter().enumerate(){let mut surface=path.iter().map(|p|text.get(p.start..p.end).map(|w|(w,p.start,p.end,p.known))).collect::<Option<Vec<_>>>().unwrap_or_default();let Some(last)=surface.last().copied()else{continue;};let terminal=last.1==body_end&&last.2==text.trim_end().len();if terminal{surface.pop();}
  let [a,ma,b,mb,v]=surface.as_slice()else{continue;};
  let(Some(ra),Some(rb))=(role(ma.0),role(mb.0))else{continue;};if ra==rb{continue;}
  if !eligible(a.0)||!eligible(b.0){continue;}
  if surface.windows(2).any(|p|text.get(p[0].2..p[1].1).is_none_or(|x|!x.chars().all(char::is_whitespace)))||text.get(..a.1).is_none_or(|v|!v.trim().is_empty())||text.get(if terminal{last.2}else{v.2}..).is_none_or(|v|!v.trim().is_empty()){continue;}
  let (subject,sc,object,oc)=if ra=="nsubj"{(a,ma,b,mb)}else{(b,mb,a,ma)};
  let order=if ra=="nsubj"{"subject object predicate"}else{"object subject predicate"};if profile["sourceRootRoleOrderEvidence"][order]["occurrences"].as_u64().unwrap_or(0)<10{continue;}
  let (Some((st,sw)),Some((ot,ow)))=(participant_term(s,subject.0,"nsubj",question,!proper_nominal(subject.0)),participant_term(s,object.0,"obj",question,!proper_nominal(object.0)))else{continue;};if !sw.is_null()&&!ow.is_null(){continue;}
  let Some(forms)=profile["sourceUnmarkedTransitiveVerbForms"].as_object()else{continue;};for(lemma,attested)in forms.iter().filter(|(lemma,r)|lemma.as_str()==v.0&&r.get(v.0).is_some()){if attested[v.0]["occurrences"].as_u64().unwrap_or(0)<2{continue;}
   let atom=Atom{predicate:format!("ja:unmarked:{lemma}"),arguments:vec![st.clone(),ot.clone()],negative:false};if atom.validate(!question).is_err(){continue;}
   let evidence=json!({"language":"ja","sourceSpeechForce":force_witness,"sourceCaseRoleProfileRevision":profile["revision"],"sourceCaseRoleFitSha256":profile["sourceSha256"],"sourceRootOrder":order,"sourceRootOrderEvidence":profile["sourceRootRoleOrderEvidence"][order],"sourceLemma":lemma,"sourceObservedForm":v.0,"sourceUnmarkedTransitiveFormEvidence":attested[v.0],"sourceInterrogativeEvidence":[sw,ow],"sourceSubjectSpan":[subject.1,subject.2],"sourceSubjectCaseSpan":[sc.1,sc.2],"sourceSubjectCase":sc.0,"sourceSubjectCaseEvidence":profile["caseRoleEvidence"][sc.0]["roles"]["nsubj"],"sourceSubjectNominalEvidence":profile["sourceNominalSurfaceOccurrences"][subject.0],"sourceObjectSpan":[object.1,object.2],"sourceObjectCaseSpan":[oc.1,oc.2],"sourceObjectCase":oc.0,"sourceObjectCaseEvidence":profile["caseRoleEvidence"][oc.0]["roles"]["obj"],"sourceObjectNominalEvidence":profile["sourceNominalSurfaceOccurrences"][object.0],"sourcePredicateSpan":[v.1,v.2],"sourceSegmentationRank":rank,"actualSegmentationRoute":origin,"smallBoundaryCorpusAbsenceUsedAsSemanticVeto":false,"independentSourceCaseReconstruction":true,"completeSourceCoverage":true,"canonicalUnmarkedSourceFormOnly":true,"sourceTemporalAndPolarityScopeQualified":false,"crossLanguageRoleEquivalenceAsserted":false,"generalLanguageQualified":false,"externalModel":false});
   rows.push(json!({"meaning":{"act":if question{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence},"sourceEvidence":evidence}));
  }
 }Ok(rows)
}
pub(super) fn read(s:&Interaction,text:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let profile=match control_language_structure::case_role_runtime::get(memory/4){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let newly_loaded=!control_language_structure::multilingual_pack::loaded("ja");let pack=match control_language_structure::multilingual_pack::get("ja",memory/2){Ok(Some(p))=>p,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let available=if newly_loaded{(memory/2).saturating_sub(pack.manifest["residentBytes"].as_u64().unwrap_or(0))}else{memory/2};if available<8<<20{return Ok(None);}
 let graph=control_language_structure::analyze(&pack.model,text,available,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/2,cancel)?;
 let graphs=std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();
 let mut rows=vec![];for(rank,g)in graphs.iter().enumerate(){rows.extend(derive(s,text,g,profile,rank,false));}if rows.is_empty(){for(rank,g)in graphs.iter().enumerate(){rows.extend(derive(s,text,g,profile,rank,true));}}if rows.is_empty(){rows=case_source_projection(s,text,pack,profile,available/2,cancel)?;}
 let Some((question,_))=source_force(text,profile)else{return Ok(None);};rows.retain(|r|r["meaning"]["act"]==if question{"query"}else{"assert"});
 let mut seen=BTreeSet::new();rows.retain(|r|seen.insert(r["meaning"]["atoms"].to_string()));if rows.len()!=1{return Ok(None);}let mut row=rows.pop().unwrap();row["sourceEvidence"]["nativeModelRevision"]=json!(pack.model.revision);row["meaning"]["foreignRoleShape"]=row["sourceEvidence"].clone();Ok(Some(row))
}
/// Owner metalinguistic propositions are delimitated by an independently
/// acquired equivalence operator. Missing punctuation is only a boundary
/// representation deficit, not permission to invent a Japanese tense,
/// negation, assertion, participant or clause content.
pub(super) fn read_delimited_owner_clause(s:&Interaction,text:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if text.trim().is_empty()||text.trim_end().ends_with(['?','？','!','！']){return Ok(None);}
 let raw=text.trim_end();let synthetic=!raw.ends_with(['。','.']);let source=if synthetic{format!("{raw}。")}else{raw.to_owned()};let Some(mut row)=read(s,&source,grant,cancel)?else{return Ok(None);};let proof=&row["sourceEvidence"];
 if row["meaning"]["act"]!="assert"||proof["canonicalUnmarkedSourceFormOnly"]!=true||proof["completeSourceCoverage"]!=true||proof["sourceTemporalAndPolarityScopeQualified"]!=false{return Ok(None);}
 for key in ["sourceSubjectSpan","sourceObjectSpan","sourcePredicateSpan","sourceSubjectCaseSpan","sourceObjectCaseSpan"]{let Some((a,b))=proof[key][0].as_u64().zip(proof[key][1].as_u64())else{return Ok(None);};if a>=b||raw.get(a as usize..b as usize).is_none(){return Ok(None);}}
 if synthetic&&(proof["sourceSpeechForce"]["originalByteSpan"]!=json!([raw.len(),source.len()])||proof["sourceSpeechForce"]["originalMark"]!="。"){return Ok(None);}
 let e=&mut row["sourceEvidence"];e["actualOriginalOwnerDelimitedClauseSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));e["actualOriginalOwnerDelimitedClauseSemanticCoverage"]=json!(true);e["actualSyntheticTerminalBoundaryOnly"]=json!(synthetic);e["actualOriginalOwnerPairedClauseDoesNotAssertWorldFact"]=json!(true);e["actualNoTenseOrPolarityInvented"]=json!(true);let adjusted=e.clone();row["meaning"]["foreignRoleShape"]=adjusted;Ok(Some(row))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}let sel=automatic_language::candidates(s,grant)?;if !sel.languages.iter().any(|l|l=="ja"){return Ok(false);}let Some(row)=read(s,&s.text,grant,cancel)?else{return Ok(false);};let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or("");let Some(witness)=automatic_language::lexical_witness(&sel,"ja",lemma,"VERB",grant,cancel)?else{return Ok(false);};if automatic_language::english_source_conflict(s,&sel,grant,cancel)?{return Ok(false);}
 s.meaning=row["meaning"].clone();s.meaning["sourceLanguageIdentification"]=witness;s.interpretations=json!([{"meaning":s.meaning,"originalCaseMarkedStructure":row,"originalUtteranceSource":s.source,"externalEffectsAuthorized":false}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="ja".into();experience(s,"language.native-case-marked-role-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn reply(s:&Interaction)->Option<String>{
 if s.language!="ja"||s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true{return None;}
 let status=s.answers["status"].as_str()?;
 if s.meaning["act"]=="assert"&&status=="supported"{return Some(format!("記録しました。{}",s.text));}
 if s.meaning["act"]!="query"{return None;}
 if status=="supported"&&s.meaning["atoms"][0]["arguments"].as_array()?.iter().any(|a|a["var"]=="answer"){
  let mut labels=BTreeSet::new();
  for solution in s.answers["solutions"].as_array()?{
   let name=solution["bindings"]["answer"].as_str()?;labels.insert(scoped_subject_label(s,name));
  }
  if labels.is_empty(){return None;}return Some(format!("{}。",labels.into_iter().collect::<Vec<_>>().join("、")));
 }
 match status{"supported"=>Some("はい、記録された情報が裏付けています。".into()),"refuted"=>Some("いいえ、記録された情報と矛盾しています。".into()),"inconsistent"=>Some("記録された情報が互いに矛盾しています。".into()),"unknown"=>Some("この関係を裏付ける情報が不足しています。".into()),_=>None}
}

pub(super) fn embedded_query(s:&Interaction,graph:&Value,rank:usize,memory:u64)->Result<Vec<Value>,String>{
 let profile=match control_language_structure::case_role_runtime::get(memory/4){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(vec![]),Err(e)=>return Err(e)};
 let witness=json!({"force":"question","originalMatrixScope":true,"syntheticPunctuation":false,"sourceContentGraph":graph["root"]});
 let mut rows=derive_force(s,&s.text,graph,profile,rank,false,true,witness.clone());
 if rows.is_empty(){rows=derive_force(s,&s.text,graph,profile,rank,true,true,witness);}
 Ok(rows)
}

/// Synthesize a source-qualified original-language relational sentence using
/// acquired case/order evidence, then independently read the generated
/// sentence back into the exact requested semantic atom.
pub(super) fn render_original_atom(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if atom.negative{return Ok(None);}let Some(lemma)=atom.predicate.strip_prefix("ja:unmarked:")else{return Ok(None);};
 let [a,b]=atom.arguments.as_slice()else{return Ok(None);};let (Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let profile=match control_language_structure::case_role_runtime::get(memory/4){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if profile["sourceUnmarkedTransitiveVerbForms"][lemma][lemma]["occurrences"].as_u64().unwrap_or(0)==0{return Ok(None);}
 let markers=|role:&str|{let mut rows=profile["caseRoleEvidence"].as_object().into_iter().flat_map(|m|m.iter()).filter_map(|(mark,v)|{let r=&v["roles"][role];let count=r["occurrences"].as_u64()?;let p=r["conditionalRoleFrequency"].as_f64()?;if count<2||p<0.7{return None;}Some((count,mark.clone(),r.clone()))}).collect::<Vec<_>>();rows.sort_by_key(|r|std::cmp::Reverse(r.0));rows.truncate(3);rows};
 let subject=markers("nsubj");let object=markers("obj");let mut orders=vec![];for key in ["subject object predicate","object subject predicate"]{let n=profile["sourceRootRoleOrderEvidence"][key]["occurrences"].as_u64().unwrap_or(0);if n>=10{orders.push((n,key));}}orders.sort_by_key(|x|std::cmp::Reverse(x.0));
 for(_,order)in orders{for(_,sm,se)in &subject{for(_,om,oe)in &object{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Japanese source realization".into());}let first=format!("{}{}",scoped_subject_label(s,a),sm);let second=format!("{}{}",scoped_subject_label(s,b),om);let text=if order.starts_with("subject"){format!("{first}{second}{lemma}。")}else{format!("{second}{first}{lemma}。")};
  let Some(replay)=read(s,&text,grant,cancel)?else{continue;};if replay["meaning"]["atoms"]!=json!([atom]){continue;}
  return Ok(Some(json!({"text":text,"realizer":"native-source-case-role-replay/1","meaning":{"act":"assert","atoms":[atom]},"sourceCaseEvidence":[se,oe],"sourceOrderEvidence":profile["sourceRootRoleOrderEvidence"][order],"exactSemanticReplay":true,"sourceSurfaceEvidence":replay["sourceEvidence"],"externalModel":false})));
 }}}
 Ok(None)
}

/// The common source-factor path uses actual original case-role evidence.
/// Unqualified Japanese pronoun identity remains unresolved; no person,
/// polarity or tense is invented to obtain an otherwise complete reading.
pub(super) fn factorized_source_rows(s:&Interaction,graph:&Value,rank:usize,ask:bool,memory:u64)->Result<Vec<Value>,String>{let profile=control_language_structure::case_role_runtime::get(memory/4)?;let mut rows=derive(s,&s.text,graph,profile,rank,false);if rows.is_empty(){rows=derive(s,&s.text,graph,profile,rank,true);}Ok(rows.into_iter().filter(|r|r["meaning"]["act"]==if ask{"query"}else{"assert"}).map(|mut row|{let e=row["sourceEvidence"].clone();row["completeSourceCoverage"]=e["completeSourceCoverage"].clone();row["sourceTokensCovered"]=e["sourceTokensCovered"].clone();row["sourceRoles"]=json!({"subjectSpan":e["sourceSubjectSpan"],"predicateSpan":e["sourcePredicateSpan"],"objectSpan":e["sourceObjectSpan"],"originalPredicate":e["sourceObservedForm"]});row["lexicalEvidence"]=json!({"sourceAttestedVerb":e["sourceUnmarkedTransitiveFormEvidence"]["occurrences"].as_u64().unwrap_or(0)>0,"lemma":e["sourceLemma"],"actualOriginalCaseRoleSourceWitness":e});row}).collect())}
