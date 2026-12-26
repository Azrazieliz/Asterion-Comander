//! Realize arbitrary verified binary predicates from the owned lexical
//! form inventory. Generate a new grammatical clause; then parse that
//! actual surface back into the same S/V/O roles and polarity. Failure to
//! establish the lexical or structural evidence leaves the exact symbolic
//! proposition available, instead of claiming fluent realization.
use super::*;

fn cap(text:&str)->Option<String>{let mut chars=text.chars();Some(format!("{}{}",chars.next()?.to_uppercase(),chars.as_str()))}
fn nominal_span(nodes:&[Value],root:u64)->Option<(u64,u64,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],id:u64,seen:&mut BTreeSet<u64>)->Option<()>{if !seen.insert(id){return None;}for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){
  if !matches!(child["relation"].as_str()?.split(':').next()?,"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"punct"){return None;}visit(nodes,child["id"].as_u64()?,seen)?;
 }Some(())}
 let mut seen=BTreeSet::new();visit(nodes,root,&mut seen)?;let mut intervals=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|seen.contains(&id))).map(|n|Some((n["byteSpan"][0].as_u64()?,n["byteSpan"][1].as_u64()?))).collect::<Option<Vec<_>>>()?;intervals.sort_unstable();
 let start=intervals.first()?.0;let end=intervals.last()?.1;Some((start,end,seen))
}
fn agreement(subject:&Value,original:&str)->Option<bool>{
 // The generated finite verb must agree with the actual grammatical
 // subject. Proper names and explicit singular determiners are admitted;
 // unresolved common-noun number is not guessed from a final letter.
 let lower=original.to_lowercase();match lower.as_str(){"i"|"you"|"we"|"they"=>return Some(false),"he"|"she"|"it"=>return Some(true),_=>{}}
 let tag=subject["tag"].as_str().unwrap_or("");if tag.contains("Number=Plur"){return Some(false);}if tag.contains("Number=Sing")||subject["partOfSpeech"]=="PROPN"||lower.split_whitespace().next().is_some_and(|v|matches!(v,"a"|"an"|"this"|"that")){return Some(true);}if lower.split_whitespace().next().is_some_and(|v|matches!(v,"these"|"those")){return Some(false);}None
}
fn verify_graph(graph:&Value,text:&str,subject:&str,object:&str,verb:&str,particles:&[&str],negative:bool,singular:bool)->Option<Value>{
 if graph["originalSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return None;}
 let nodes=graph["tokens"].as_array()?;let root=graph["root"].as_u64()?;let predicate=nodes.iter().find(|n|n["id"].as_u64()==Some(root)&&n["head"]==0&&n["partOfSpeech"]=="VERB"&&n["surface"]==verb)?;
 let tag=predicate["tag"].as_str().unwrap_or("");
 if tag.contains("Mood=Imp")||tag.contains("Tense=Past")||tag.contains("VerbForm=Part")||tag.contains("VerbForm=Ger")||!negative&&!tag.contains("VerbForm=Fin"){return None;}
 let mut left=None;let mut right=None;let mut covered=BTreeSet::from([root]);let mut auxiliary=false;let mut negation=false;let mut observed_particles=Vec::<(u64,u64,String)>::new();
 for child in nodes.iter().filter(|n|n["head"].as_u64()==Some(root)){
  let id=child["id"].as_u64()?;match child["relation"].as_str()?{
   "nsubj" if left.is_none()=>left=Some(id),"obj" if right.is_none()=>right=Some(id),
   "aux" if negative&&!auxiliary&&child["surface"].as_str()==Some(if singular{"does"}else{"do"})=>{auxiliary=true;covered.insert(id);},
   "advmod"|"neg" if negative&&!negation&&child["surface"]=="not"=>{negation=true;covered.insert(id);},
   "compound:prt" if !particles.is_empty()&&matches!(child["partOfSpeech"].as_str(),Some("PART"|"ADP"|"ADV"))&&!nodes.iter().any(|n|n["head"]==id)=>{let a=child["byteSpan"][0].as_u64()?;let b=child["byteSpan"][1].as_u64()?;let surface=child["surface"].as_str()?;if text.get(a as usize..b as usize)!=Some(surface){return None;}observed_particles.push((a,b,surface.to_owned()));covered.insert(id);},
   "punct" if child["surface"]=="."=>{covered.insert(id);},_=>return None,
  }
 }
 let (left,right)=(left?,right?);let subject_node=nodes.iter().find(|n|n["id"].as_u64()==Some(left))?;
 if agreement(subject_node,subject)!=Some(singular)||(negative!=(auxiliary&&negation)){return None;}
 let (a,b,aa)=nominal_span(nodes,left)?;let(c,d,bb)=nominal_span(nodes,right)?;
 if text.get(a as usize..b as usize)?!=subject||text.get(c as usize..d as usize)?!=object{return None;}
 covered.extend(aa);covered.extend(bb);if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|v|!covered.contains(&v))){return None;}
 let predicate_span=predicate["byteSpan"].clone();let start=predicate_span[0].as_u64()?;let end=predicate_span[1].as_u64()?;
 if !(b<start&&end<c)||text.get(start as usize..end as usize)!=Some(verb){return None;}
 observed_particles.sort_by_key(|r|r.0);if observed_particles.iter().map(|r|r.2.as_str()).ne(particles.iter().copied())||observed_particles.iter().any(|r|r.0<end||r.1>c){return None;}
 Some(json!({"subjectSpan":[a,b],"predicateSpan":predicate_span,"objectSpan":[c,d],"exactParticleSpans":observed_particles,"sourceTokensCovered":covered,"negative":negative,"thirdPersonSingular":singular,"tokenGraph":graph}))
}

pub(super) fn realize(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if s.language!="en"{return Ok(None);}
 let Ok(term)=decode::<Atom>(atom,"verified open response atom")else{return Ok(None);};if term.validate(true).is_err()||term.arguments.len()!=2{return Ok(None);}
 let (Some(subject),Some(object))=(term.arguments[0].as_str(),term.arguments[1].as_str())else{return Ok(None);};
 let lemma=term.predicate.to_lowercase();if lemma.is_empty()||lemma!=term.predicate{return Ok(None);}let words=lemma.split(' ').collect::<Vec<_>>();if !(1..=3).contains(&words.len())||words.iter().any(|w|w.is_empty()||!w.chars().all(char::is_alphabetic)){return Ok(None);}let head=words[0];let particles=&words[1..];
 let Some(subject)=cap(&addressed(s,subject))else{return Ok(None);};let object=if object=="you"{"me".into()}else{addressed(s,object)};
 if subject.len()+object.len()>512||subject.is_empty()||object.is_empty()||subject.chars().chain(object.chars()).any(|c|!c.is_alphanumeric()&&!matches!(c,' '|'\''|'-'|'’')){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory<control_language_structure::embedded::required_memory(){return Ok(None);}
 let model=control_language_structure::embedded::model(memory)?;let Some(space)=&model.semantic else{return Ok(None);};
 let mut phrase_witnesses=vec![];if !particles.is_empty(){let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/3);for id in bank.original_candidates(&lemma,"v",cancel)?.into_keys(){if let Some(row)=bank.original_verb_role_witness(&lemma,&id,2,cancel)?{phrase_witnesses.push(row);}}if phrase_witnesses.is_empty(){return Ok(None);}}
 let mut forms=vec![];for (surface,rows) in &space.forms{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native open lexical realization".into());}
  if !surface.chars().all(char::is_alphabetic){continue;}if let Some((_,count))=rows.iter().find(|(target,_)|target==head){forms.push((surface.clone(),*count));}
 }
 // General English present agreement: a distinct third-person form ends
 // in the sibilant spelling; all actual candidate surfaces still have to
 // be attested by the owned original form–lemma source. No verb-specific
 // response vocabulary, exception table, or memorized sentence is used.
 forms.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
 let mut realized=vec![];
 for singular in [true,false]{
  for (surface,count) in &forms{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native open lexical realization".into());}
   if (term.negative||!singular)&&surface!=head||!term.negative&&singular&&(surface==head||!surface.ends_with('s')){continue;}
   let verb=surface.as_str();let phrase=std::iter::once(verb).chain(particles.iter().copied()).collect::<Vec<_>>().join(" ");let text=if term.negative{format!("{subject} {} not {phrase} {object}.",if singular{"does"}else{"do"})}else{format!("{subject} {phrase} {object}.")};
   let direct=control_language_structure::analyze(model,&text,memory/4,cancel)?;
   let structural=if let Some(w)=verify_graph(&direct,&text,&subject,&object,verb,particles,term.negative,singular){Some(w)}else{
    let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&text,6,8,memory/4,cancel)?;
    lattice["hypotheses"].as_array().into_iter().flatten().find_map(|r|verify_graph(&r["graph"],&text,&subject,&object,verb,particles,term.negative,singular))
   };
   if let Some(witness)=structural{realized.push(json!({"state":"realized","text":text,"meaning":{"act":"assert","atoms":[atom]},"realizer":"source-lexical-structural-replay/1","lexicalEvidence":{"lemma":lemma,"surface":surface,"originalAttestedCount":count,"originalCompleteMultiwordPredicateRoleWitnesses":phrase_witnesses,"originalSemanticSourceRevision":space.revision,"sourceProvenance":space.provenance},"structuralReplay":witness,"exactRoleAndPolarityReplay":true,"corpusSurfaceFormAttested":true,"independentBroadGenerationQualified":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));}
  }
 }
 // Distinct successful surface readings can reflect uncertainty over
 // number/tense. Do not select one arbitrarily as independently verified.
 let mut seen=BTreeSet::new();realized.retain(|v|seen.insert(v["text"].to_string()));
 Ok(if realized.len()==1{realized.pop()}else{None})
}
