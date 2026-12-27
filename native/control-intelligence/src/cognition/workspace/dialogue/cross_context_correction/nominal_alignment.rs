//! Exact source-role alignment between nominal descriptions. Content word
//! occurrences, whole-phrase concepts, inflection evidence and grammatical
//! attachment are distinct. Matching is a polynomial bipartite assignment,
//! not a last-word heuristic or an exponential enumeration of word pairs.
//! Unique lexical alignment never establishes individual/entity identity.
use super::*;
#[derive(Clone)]
struct Component{index:usize,span:Value,surface:String,pos:String,role:String,head:bool,forms:BTreeSet<String>,qualified_structure:bool}
fn role(n:&Value)->String{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("").into()}
fn part(pos:&str)->Option<&'static str>{match pos{"NOUN"|"PROPN"=>Some("n"),"ADJ"=>Some("a"),"ADV"=>Some("r"),"VERB"=>Some("v"),_=>None}}
fn components(text:&str,graph:Option<&Value>,model:Option<&control_language_structure::StructureModel>,pack:Option<&control_language_structure::multilingual_pack::Pack>,memory:u64)->Result<(Vec<Component>,Vec<Value>),String>{
 let mut out=vec![];let mut function=vec![];
 if let Some(nodes)=graph.and_then(|g|g["tokens"].as_array()){
  for(index,n)in nodes.iter().enumerate(){let Some((a,b))=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())else{return Err("E_SCOPE: original nominal role source span".into());};let surface=text.get(a as usize..b as usize).ok_or("E_SCOPE: original nominal role source bytes")?.to_lowercase();
   let pos=n["partOfSpeech"].as_str().unwrap_or("").to_owned();let grammatical=role(n);if matches!(pos.as_str(),"DET"|"ADP"|"PART"|"PUNCT")&&matches!(grammatical.as_str(),"det"|"case"|"mark"|"punct"|"fixed"){
    function.push(json!({"sourceTokenIndex":index,"originalSpan":[a,b],"surface":surface,"originalPredictedRole":grammatical,"originalPredictedPartOfSpeech":pos}));continue;
   }
   let mut forms=BTreeSet::from([surface.clone()]);if let Some(sp)=model.and_then(|m|m.semantic.as_ref()){forms.extend(sp.lemmas(&surface));}
   if let Some(pack)=pack{if let Some(profile)=control_language_structure::source_morphosyntax::token_profiles(pack,n,memory/8)?{for p in profile["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten(){if let Some(lemma)=p["lemma"].as_str(){forms.insert(lemma.into());}}}}
   out.push(Component{index,span:json!([a,b]),surface,pos,role:grammatical,head:n["head"]==0,forms,qualified_structure:true});
  }
 }else{
  // No structural source permission/representation: exact lexical spelling
  // is still available, but a word's grammatical role remains unknown.
  for (index,(start,raw)) in text.split_whitespace().scan(0usize,|cursor,w|{let at=*cursor+text[*cursor..].find(w)?;*cursor=at+w.len();Some((at,w))}).enumerate(){
   out.push(Component{index,span:json!([start,start+raw.len()]),surface:raw.to_lowercase(),pos:"X".into(),role:"unresolved".into(),head:false,forms:BTreeSet::from([raw.to_lowercase()]),qualified_structure:false});
  }
 }
 Ok((out,function))
}
fn compatible(a:&Component,b:&Component)->bool{
 if !a.qualified_structure||!b.qualified_structure{return a.surface==b.surface;}
 if a.head!=b.head{return false;}
 if a.head&&b.head{return true;}
 // Different adjective/noun order is immaterial, but grammatical role
 // attachment is not. A nominal complement must remain a complement.
 a.role==b.role||matches!((a.role.as_str(),b.role.as_str()),("compound","nmod")|("nmod","compound")|("flat","compound")|("compound","flat"))
}
fn matching(a:&[Component],b:&[Component],edges:&BTreeMap<usize,BTreeSet<usize>>,exclude:Option<(usize,usize)>,work:&mut u64,c:&AtomicBool)->Result<Option<BTreeMap<usize,usize>>,String>{
 if a.len()!=b.len()||a.is_empty(){return Ok(None);}
 let mut owners=BTreeMap::<usize,usize>::new();let mut order=a.iter().map(|n|n.index).collect::<Vec<_>>();order.sort_by_key(|i|edges.get(i).map_or(0,BTreeSet::len));
 for start in order{
  let mut agenda=std::collections::VecDeque::from([start]);let mut parents=BTreeMap::<usize,(usize,usize)>::new();let mut seen_left=BTreeSet::from([start]);let mut seen_right=BTreeSet::new();let mut free=None;
  while let Some(left)=agenda.pop_front(){for &right in edges.get(&left).into_iter().flatten(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nominal role assignment".into());}if *work==0{return Err("E_RESOURCE: original nominal role assignment incomplete".into());}*work-=1;
   if exclude==Some((left,right))||!seen_right.insert(right){continue;}
   if let Some(prior)=owners.get(&right).copied(){if seen_left.insert(prior){parents.insert(prior,(left,right));agenda.push_back(prior);}}else{free=Some((left,right));break;}
  }if free.is_some(){break;}}
  let Some((mut left,mut right))=free else{return Ok(None);};loop{owners.insert(right,left);let Some((prior,edge))=parents.get(&left).copied()else{break;};left=prior;right=edge;}
 }
 Ok(Some(owners.into_iter().map(|(r,l)|(l,r)).collect()))
}
pub(super) fn project(language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Option<Value>,String>{project_between(language,"en",foreign,canonical,inter,english,c)}
pub(super) fn project_between(language:&str,target_language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Option<Value>,String>{
 if foreign.eq_ignore_ascii_case(canonical){return Ok(Some(json!({"exactSourceLabel":true,"foreign":foreign,"canonical":canonical,"fullLexicalComponentCoverage":true,"uniqueComponentRoleAlignment":true,"actualSourceHeadsAligned":true})));}
 let memory=inter.memory_budget().min(english.memory_budget());if (foreign.len()+canonical.len())as u64*24>memory/8{return Err("E_RESOURCE: original nominal source extent".into());}
 let fpack=match control_language_structure::multilingual_pack::get(language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
 let epack=if target_language=="en"{None}else{match control_language_structure::multilingual_pack::get(target_language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}};
 let emodel=if target_language=="en"{match control_language_structure::embedded::model(memory){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{epack.map(|p|&p.model)};
 let fg=if let Some(pack)=fpack{match control_language_structure::analyze(&pack.model,foreign,memory/2,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};
 let eg=if let Some(model)=emodel{match control_language_structure::analyze(model,canonical,memory/2,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};
 if fg.is_none()||eg.is_none(){return Err("E_RESOURCE: actual original grammar needed for multilingual nominal role identity".into());}
 let (a,ff)=components(foreign,fg.as_ref(),fpack.map(|p|&p.model),fpack,memory)?;let(b,ef)=components(canonical,eg.as_ref(),emodel,epack,memory)?;
 let mut foreign_senses=BTreeMap::<(String,String),Vec<Value>>::new();let mut english_senses=BTreeMap::<(String,String),BTreeMap<String,Value>>::new();
 let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();let mut evidence=vec![];let mut used=0u64;let mut work=memory/128;
 for x in &a{for y in &b{
  if !compatible(x,y){continue;}if work==0{return Err("E_RESOURCE: original nominal source concept alternatives".into());}work-=1;
  let same=x.surface==y.surface;
  if same{edges.entry(x.index).or_default().insert(y.index);evidence.push(json!({"foreignSourceWord":x.surface,"canonicalSourceWord":y.surface,"foreignOriginalTokenIndex":x.index,"canonicalOriginalTokenIndex":y.index,"actualExactSameOriginalComponent":true,"foreignOriginalRole":x.role,"canonicalOriginalRole":y.role,"actualSourceHeadAlignment":x.head&&y.head}));}
  if x.pos=="PROPN"&&y.pos=="PROPN"&&!same{continue;}
  let mut parts=BTreeSet::new();if let(Some(p),Some(q))=(part(&x.pos),part(&y.pos)){if p==q{parts.insert(p);}}
  // Original shared lexical noun/adjective concepts can establish a
  // competing lexical category at the exact same grammatical role;
  // the predictive POS is not a categorical semantic exclusion.
  if x.head&&y.head||matches!(x.role.as_str(),"compound"|"nmod"|"flat")&&matches!(y.role.as_str(),"compound"|"nmod"|"flat"){parts.insert("n");}
  if x.role=="amod"&&y.role=="amod"{parts.insert("a");}
  for lexical_part in parts{for xf in &x.forms{
   let fk=(xf.clone(),lexical_part.to_owned());if !foreign_senses.contains_key(&fk){foreign_senses.insert(fk.clone(),inter.english_senses(language,xf,Some(lexical_part),c)?);}
   for yf in &y.forms{
    let ek=(yf.clone(),lexical_part.to_owned());if !english_senses.contains_key(&ek){let senses=if target_language=="en"{english.original_candidates(yf,lexical_part,c)?.into_keys().map(|id|(id.clone(),json!({"actualNativeEnglishOriginalConceptId":id}))).collect()}else{inter.english_senses(target_language,yf,Some(lexical_part),c)?.into_iter().filter_map(|r|Some((r["englishSourceSynset"].as_str()?.to_owned(),r))).collect()};english_senses.insert(ek.clone(),senses);}
    for v in &foreign_senses[&fk]{if let Some(target)=v["englishSourceSynset"].as_str().and_then(|id|english_senses[&ek].get(id)){
     edges.entry(x.index).or_default().insert(y.index);
     let row=json!({"foreignSourceWord":xf,"canonicalSourceWord":yf,"foreignOriginalTokenIndex":x.index,"canonicalOriginalTokenIndex":y.index,"foreignOriginalSpan":x.span,"canonicalOriginalSpan":y.span,"foreignOriginalRole":x.role,"canonicalOriginalRole":y.role,"actualSourceHeadAlignment":x.head&&y.head,"actualSharedOriginalLexicalCategory":lexical_part,"actualCompetingPredictedMorphology":part(&x.pos)!=Some(lexical_part)||part(&y.pos)!=Some(lexical_part),"originalSharedIli":v,"actualTargetOriginalConceptWitness":target,"roleLexicalEquivalenceNotReferentIdentity":true});
     used=used.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if used>memory/4{return Err("E_RESOURCE: original nominal source concept evidence".into());}evidence.push(row);
    }}
   }
  }}
 }}
 let phrase_forms=|text:&str,parts:&[Component]|{let mut forms=BTreeSet::from([text.to_lowercase()]);let words=parts.iter().map(|n|n.surface.clone()).collect::<Vec<_>>();if !words.is_empty(){forms.insert(words.join(" "));for(i,n)in parts.iter().enumerate(){if n.head{for lemma in &n.forms{let mut form=words.clone();form[i]=lemma.clone();forms.insert(form.join(" "));}}}}forms};
 let ff_lemmas=phrase_forms(foreign,&a);let ef_lemmas=phrase_forms(canonical,&b);let mut whole=vec![];
 let mut target_phrases=BTreeMap::<&String,BTreeMap<String,Value>>::new();for phrase in &ef_lemmas{let senses=if target_language=="en"{english.original_candidates(phrase,"n",c)?.into_keys().map(|id|(id.clone(),json!({"actualNativeEnglishOriginalConceptId":id}))).collect()}else{inter.english_senses(target_language,phrase,Some("NOUN"),c)?.into_iter().filter_map(|r|Some((r["englishSourceSynset"].as_str()?.to_owned(),r))).collect()};target_phrases.insert(phrase,senses);}
 for f in &ff_lemmas{for r in inter.english_senses(language,f,Some("NOUN"),c)?{for (e,ids) in &target_phrases{if let Some(target)=r["englishSourceSynset"].as_str().and_then(|id|ids.get(id)){let row=json!({"foreignSourcePhraseLemma":f,"canonicalSourcePhraseLemma":e,"actualOriginalSharedWholePhraseConcept":r,"actualTargetOriginalWholePhraseConceptWitness":target});used=used.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if used>memory/4{return Err("E_RESOURCE: original whole nominal concept evidence".into());}whole.push(row);}}}}
 if evidence.is_empty()&&whole.is_empty(){return Ok(None);}
 let solution=matching(&a,&b,&edges,None,&mut work,c)?;
 let mut unique=solution.is_some()&&a.iter().all(|n|n.qualified_structure)&&b.iter().all(|n|n.qualified_structure);
 if let Some(m)=&solution{for(&l,&r)in m{
  if matching(&a,&b,&edges,Some((l,r)),&mut work,c)?.is_some(){unique=false;break;}
  let x=a.iter().find(|n|n.index==l).unwrap();let y=b.iter().find(|n|n.index==r).unwrap();
  if x.surface!=y.surface&&(x.pos=="PROPN"&&!ff.iter().any(|n|n["originalPredictedRole"]=="det")||y.pos=="PROPN"&&!ef.iter().any(|n|n["originalPredictedRole"]=="det")){unique=false;}
 }}
 let head_a=a.iter().filter(|x|x.head).map(|x|x.index).collect::<Vec<_>>();let head_b=b.iter().filter(|x|x.head).map(|x|x.index).collect::<Vec<_>>();
 let head=matches!((head_a.as_slice(),head_b.as_slice()),([x],[y]) if edges.get(x).is_some_and(|v|v.contains(y)));
 Ok(Some(json!({"foreign":foreign,"canonical":canonical,"actualSourceLanguage":language,"actualTargetSourceLanguage":target_language,"actualOriginalLexicalOverlap":evidence,"actualOriginalWholePhraseConceptAlternatives":whole,"foreignOriginalGrammaticalTokens":ff,"canonicalOriginalGrammaticalTokens":ef,"foreignContentTokenIndices":a.iter().map(|n|n.index).collect::<Vec<_>>(),"canonicalContentTokenIndices":b.iter().map(|n|n.index).collect::<Vec<_>>(),"actualOriginalForeignHeadTokenIndices":head_a,"actualOriginalCanonicalHeadTokenIndices":head_b,"actualSourceHeadsAligned":head,"actualOriginalRoleAssignment":solution,"fullLexicalComponentCoverage":solution.is_some(),"uniqueComponentRoleAlignment":unique,"actualCompleteRoleAssignmentSearch":true,"compoundConceptOrderMayDiffer":true,"componentCoverageNotUniversalReferentIdentity":true,"ownerConfirmationRequired":true})))
}
