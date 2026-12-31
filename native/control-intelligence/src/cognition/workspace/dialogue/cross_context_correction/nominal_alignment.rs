//! Exact source-role alignment between nominal descriptions. Content word
//! occurrences, whole-phrase concepts, inflection evidence and grammatical
//! attachment are distinct. Match complete dependency subtrees by
//! bottom-up polynomial assignment; lexical overlap alone cannot move a
//! modifier onto a different parent or erase a meaningful connector.
//! Unique lexical alignment never establishes individual/entity identity.
use super::*;
use serde::{Deserialize,Serialize};
#[derive(Clone,Deserialize,Serialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Component{index:usize,token:u64,parent:Option<usize>,span:Value,surface:String,pos:String,role:String,head:bool,forms:BTreeSet<String>,qualified_structure:bool,operator_scope:Vec<Value>}
fn role(n:&Value)->String{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("").into()}
fn part(pos:&str)->Option<&'static str>{match pos{"NOUN"|"PROPN"=>Some("n"),"ADJ"=>Some("a"),"ADV"=>Some("r"),"VERB"=>Some("v"),_=>None}}
fn components(text:&str,graph:Option<&Value>,model:Option<&control_language_structure::StructureModel>,pack:Option<&control_language_structure::multilingual_pack::Pack>,memory:u64)->Result<(Vec<Component>,Vec<Value>),String>{
 let mut out=vec![];let mut function=vec![];
 if let Some(nodes)=graph.and_then(|g|g["tokens"].as_array()){
  let indexed=nodes.iter().enumerate().map(|(i,n)|n["id"].as_u64().map(|token|(token,(i,n))).ok_or("E_SCOPE: original nominal dependency token identity")).collect::<Result<BTreeMap<_,_>,_>>().map_err(str::to_owned)?;
  if indexed.len()!=nodes.len(){return Err("E_INTEGRITY: duplicate original nominal dependency token".into());}
  for(index,n)in nodes.iter().enumerate(){let Some((a,b))=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())else{return Err("E_SCOPE: original nominal role source span".into());};let surface=text.get(a as usize..b as usize).ok_or("E_SCOPE: original nominal role source bytes")?.to_lowercase();
   let pos=n["partOfSpeech"].as_str().unwrap_or("").to_owned();let grammatical=role(n);if matches!(pos.as_str(),"DET"|"ADP"|"PART"|"PUNCT")&&matches!(grammatical.as_str(),"det"|"case"|"mark"|"punct"|"fixed"){
    let tag=n["tag"].as_str().unwrap_or("");let profiles=pack.map(|p|control_language_structure::source_morphosyntax::token_profiles(p,n,memory/8)).transpose()?.flatten();let feature=|key:&str|profiles.as_ref().and_then(|r|control_language_structure::source_morphosyntax::unique_feature(r,key)).or_else(||tag.split('|').find_map(|v|v.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v.to_owned())));
    let article_type=feature("Definite").is_some()||feature("PronType").as_deref()==Some("Art")||model.is_some_and(|m|m.language=="en"&&pos=="DET"&&grammatical=="det"&&matches!(surface.as_str(),"a"|"an"|"the"));let quantified=foreign_roles::quantified_operator(n)||feature("Poss").as_deref()==Some("Yes")||feature("NumType").is_some()||feature("PronType").as_deref().is_some_and(|v|matches!(v,"Dem"|"Neg"|"Tot"|"Int"|"Rel"))||control_language_structure::role_normalization::explicitly_quantified(n)&&!article_type;
    let article=pos=="DET"&&grammatical=="det"&&!quantified&&article_type;
    function.push(json!({"sourceTokenIndex":index,"originalTokenId":n["id"],"originalHeadTokenId":n["head"],"originalSpan":[a,b],"surface":surface,"originalPredictedRole":grammatical,"originalPredictedPartOfSpeech":pos,"actualOriginalArticleMorphology":article,"actualOriginalGrammaticalPunctuation":pos=="PUNCT","actualOriginalSemanticOperatorScopeRequired":!article&&pos!="PUNCT","actualOriginalMorphologicalProfiles":profiles}));continue;
   }
   let mut forms=BTreeSet::from([surface.clone()]);if let Some(sp)=model.and_then(|m|m.semantic.as_ref()){forms.extend(sp.lemmas(&surface));}
   if let Some(pack)=pack{if let Some(profile)=control_language_structure::source_morphosyntax::token_profiles(pack,n,memory/8)?{for p in profile["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten(){if let Some(lemma)=p["lemma"].as_str(){forms.insert(lemma.into());}}}}
   out.push(Component{index,token:n["id"].as_u64().unwrap_or(0),parent:None,span:json!([a,b]),surface,pos,role:grammatical,head:n["head"]==0,forms,qualified_structure:true,operator_scope:vec![]});
  }
  let content=out.iter().map(|n|(n.token,n.index)).collect::<BTreeMap<_,_>>();
  let nearest=|start:u64|->Result<Option<usize>,String>{let mut current=start;let mut seen=BTreeSet::new();while current!=0{if !seen.insert(current){return Err("E_INTEGRITY: cyclic original nominal attachment".into());}if let Some(index)=content.get(&current){return Ok(Some(*index));}let Some((_,node))=indexed.get(&current)else{return Err("E_SCOPE: original nominal attachment target absent".into());};current=node["head"].as_u64().ok_or("E_SCOPE: original nominal parent identity")?;}Ok(None)};
  for n in &mut out{let original=indexed.get(&n.token).ok_or("E_SCOPE: nominal source content")?.1;let head=original["head"].as_u64().ok_or("E_SCOPE: original nominal source attachment")?;n.parent=nearest(head)?;if n.parent==Some(n.index){return Err("E_INTEGRITY: nominal content self-attachment".into());}n.head=n.parent.is_none();if n.head&&head!=0{n.qualified_structure=false;}}
  for row in &mut function{let parent=nearest(row["originalHeadTokenId"].as_u64().ok_or("E_SCOPE: original nominal operator attachment")?)?;row["actualOriginalContentParentIndex"]=json!(parent);let mut function_path=vec![];let mut next=row["originalHeadTokenId"].as_u64().unwrap_or(0);let mut seen=BTreeSet::new();while next!=0&&!content.contains_key(&next){if !seen.insert(next){return Err("E_INTEGRITY: circular original semantic function attachment".into());}let (_,node)=indexed.get(&next).ok_or("E_SCOPE: original grammatical function parent")?;function_path.push(json!([node["surface"].as_str().unwrap_or("").to_lowercase(),node["relation"],node["partOfSpeech"]]));next=node["head"].as_u64().ok_or("E_SCOPE: original semantic function parent identity")?;}row["actualOriginalFunctionParentPath"]=json!(function_path);if let Some(parent)=parent{if row["actualOriginalSemanticOperatorScopeRequired"]==true{if let Some(n)=out.iter_mut().find(|n|n.index==parent){n.operator_scope.push(row.clone());}}}else if row["actualOriginalSemanticOperatorScopeRequired"]==true{return Err("E_SCOPE: semantic nominal operator without content attachment".into());}}
 }else{
  // No structural source permission/representation: exact lexical spelling
  // is still available, but a word's grammatical role remains unknown.
  for (index,(start,raw)) in text.split_whitespace().scan(0usize,|cursor,w|{let at=*cursor+text[*cursor..].find(w)?;*cursor=at+w.len();Some((at,w))}).enumerate(){
   out.push(Component{index,token:index as u64+1,parent:None,span:json!([start,start+raw.len()]),surface:raw.to_lowercase(),pos:"X".into(),role:"unresolved".into(),head:false,forms:BTreeSet::from([raw.to_lowercase()]),qualified_structure:false,operator_scope:vec![]});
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
#[path="nominal_alignment/attachment_assignment.rs"] mod attachment_assignment;
#[path="nominal_alignment/receipt_replay.rs"] mod receipt_replay;
pub(super) fn replay_exact_nominal(receipt:&Value,source:&str,target:&str,source_language:&str,target_language:&str)->bool{receipt_replay::checked(receipt,source,target,source_language,target_language)}
pub(super) fn qualify_original_role_bijection(edges:&[Vec<usize>],memory:u64,c:&AtomicBool)->Result<Option<Vec<usize>>,String>{attachment_assignment::unique_flat(edges,memory,c)}
/// Original meaning of a required grammatical connector must not be erased
/// in a nominal equivalence. In the absence of independent cross-language
/// operator transport, exact same-language attachment is the only proven
/// connector equivalence. Article omission remains lexical-description
/// evidence only and never establishes universal referent identity.
fn qualified_operator_scope(a:&Component,b:&Component,language:&str,target_language:&str)->bool{
 let scope=|v:&Component|{let mut counts=BTreeMap::<String,usize>::new();for r in &v.operator_scope{*counts.entry(json!([r["surface"],r["originalPredictedRole"],r["originalPredictedPartOfSpeech"],r["actualOriginalFunctionParentPath"]]).to_string()).or_default()+=1;}counts};
 if a.operator_scope.is_empty()&&b.operator_scope.is_empty(){return true;}language==target_language&&a.operator_scope.len()==b.operator_scope.len()&&scope(a)==scope(b)
}
fn sense_inventory(language:&str,form:&str,lexical_part:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 if language=="en"{let mut rows=BTreeMap::new();for(id,ordinal)in english.original_candidates(form,lexical_part,c)?{let concept=english.original_concept(&id,c)?.ok_or("E_INTEGRITY: exact native source lexical concept disappeared")?;rows.insert(id.clone(),json!({"englishSourceSynset":id,"actualNativeEnglishOriginalConceptId":id,"actualNativeEnglishOriginalConcept":concept,"actualOriginalOrdinal":ordinal,"sourceLanguage":"en"}));}Ok(rows)}else{Ok(inter.english_senses(language,form,Some(lexical_part),c)?.into_iter().filter_map(|r|Some((r["englishSourceSynset"].as_str()?.to_owned(),r))).collect())}
}
pub(super) fn project(language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Option<Value>,String>{project_between(language,"en",foreign,canonical,inter,english,c)}
pub(super) fn project_between(language:&str,target_language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<Option<Value>,String>{let mut work=inter.memory_budget().min(english.memory_budget())/128;project_between_measured(language,target_language,foreign,canonical,inter,english,&mut work,c)}
pub(super) fn project_between_measured(language:&str,target_language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if language==target_language&&foreign.to_lowercase()==canonical.to_lowercase(){return Ok(Some(json!({"exactSourceLabel":true,"foreign":foreign,"canonical":canonical,"actualSourceLanguage":language,"actualTargetSourceLanguage":target_language,"fullLexicalComponentCoverage":true,"uniqueComponentRoleAlignment":true,"actualSourceHeadsAligned":true,"actualSameOriginalLanguageWholeLabel":true,"actualNoNewEntityIdentityEstablished":true})));}
 if !matches!(language,"en"|"fr"|"de"|"ja")||!matches!(target_language,"en"|"fr"|"de"|"ja"){return Ok(None);}
 let memory=inter.memory_budget().min(english.memory_budget());if (foreign.len()+canonical.len())as u64*24>memory/8{return Err("E_RESOURCE: original nominal source extent".into());}
 let fpack=if language=="en"{None}else{match control_language_structure::multilingual_pack::get(language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}};
 let epack=if target_language=="en"{None}else{match control_language_structure::multilingual_pack::get(target_language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}};
 let emodel=if target_language=="en"{match control_language_structure::embedded::model(memory){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{epack.map(|p|&p.model)};
 let fmodel=if language=="en"{match control_language_structure::embedded::model(memory){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{fpack.map(|p|&p.model)};
 let fg=if let Some(model)=fmodel{match control_language_structure::analyze(model,foreign,memory/2,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};
 let eg=if let Some(model)=emodel{match control_language_structure::analyze(model,canonical,memory/2,c){Ok(v)=>Some(v),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};
 if fg.is_none()||eg.is_none(){return Err("E_RESOURCE: actual original grammar needed for multilingual nominal role identity".into());}
 let structural_work=fg.as_ref().and_then(|g|g["tokens"].as_array()).map_or(0,Vec::len).saturating_add(eg.as_ref().and_then(|g|g["tokens"].as_array()).map_or(0,Vec::len))as u64;if *work<structural_work{*work=0;return Err("E_RESOURCE: original nominal structural work incomplete".into());}*work-=structural_work;
 let (a,ff)=components(foreign,fg.as_ref(),fmodel,fpack,memory)?;let(b,ef)=components(canonical,eg.as_ref(),emodel,epack,memory)?;
 let mut foreign_senses=BTreeMap::<(String,String),BTreeMap<String,Value>>::new();let mut english_senses=BTreeMap::<(String,String),BTreeMap<String,Value>>::new();
 let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();let mut evidence=vec![];let mut used=0u64;
 let charge=|work:&mut u64|->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original nominal lexical alternatives".into());}if *work==0{return Err("E_RESOURCE: original nominal lexical alternative work incomplete".into());}*work-=1;Ok(())};
 let admit=|used:&mut u64,extent:u64|->Result<(),String>{*used=used.saturating_add(extent.saturating_mul(4));if *used>memory/4{return Err("E_RESOURCE: original nominal source concept evidence memory".into());}Ok(())};
 for x in &a{for y in &b{
  if !compatible(x,y){continue;}charge(work)?;
  let same=x.surface==y.surface;let proper=same&&x.pos=="PROPN"&&y.pos=="PROPN";
  if same&&(language==target_language||proper){edges.entry(x.index).or_default().insert(y.index);let row=json!({"foreignSourceWord":x.surface,"canonicalSourceWord":y.surface,"foreignOriginalTokenIndex":x.index,"canonicalOriginalTokenIndex":y.index,"actualExactSameOriginalComponent":true,"actualExactProperLabelAcrossLanguagesOnly":proper&&language!=target_language,"actualOriginalReferentNotProven":true,"foreignOriginalRole":x.role,"canonicalOriginalRole":y.role,"actualSourceHeadAlignment":x.head&&y.head});admit(&mut used,crate::cognition::workspace::serialized_extent(&row)?)?;evidence.push(row);}
  if x.pos=="PROPN"&&y.pos=="PROPN"&&!same{continue;}
  let mut parts=BTreeSet::new();if let(Some(p),Some(q))=(part(&x.pos),part(&y.pos)){if p==q{parts.insert(p);}}
  // Original shared lexical noun/adjective concepts can establish a
  // competing lexical category at the exact same grammatical role;
  // the predictive POS is not a categorical semantic exclusion.
  if x.head&&y.head||matches!(x.role.as_str(),"compound"|"nmod"|"flat")&&matches!(y.role.as_str(),"compound"|"nmod"|"flat"){parts.insert("n");}
  if x.role=="amod"&&y.role=="amod"{parts.insert("a");}
  for lexical_part in parts{for xf in &x.forms{
   let fk=(xf.clone(),lexical_part.to_owned());if !foreign_senses.contains_key(&fk){charge(work)?;let senses=sense_inventory(language,xf,lexical_part,inter,english,c)?;admit(&mut used,crate::cognition::workspace::serialized_extent(&senses)?)?;foreign_senses.insert(fk.clone(),senses);}
   for yf in &y.forms{
    let ek=(yf.clone(),lexical_part.to_owned());if !english_senses.contains_key(&ek){charge(work)?;let senses=sense_inventory(target_language,yf,lexical_part,inter,english,c)?;admit(&mut used,crate::cognition::workspace::serialized_extent(&senses)?)?;english_senses.insert(ek.clone(),senses);}
    for(id,v)in &foreign_senses[&fk]{charge(work)?;if let Some(target)=english_senses[&ek].get(id){
     edges.entry(x.index).or_default().insert(y.index);
     let row=json!({"foreignSourceWord":xf,"canonicalSourceWord":yf,"foreignOriginalTokenIndex":x.index,"canonicalOriginalTokenIndex":y.index,"foreignOriginalSpan":x.span,"canonicalOriginalSpan":y.span,"foreignOriginalRole":x.role,"canonicalOriginalRole":y.role,"actualSourceHeadAlignment":x.head&&y.head,"actualSharedOriginalLexicalCategory":lexical_part,"actualCompetingPredictedMorphology":part(&x.pos)!=Some(lexical_part)||part(&y.pos)!=Some(lexical_part),"originalSharedIli":v,"actualTargetOriginalConceptWitness":target,"roleLexicalEquivalenceNotReferentIdentity":true});
     used=used.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if used>memory/4{return Err("E_RESOURCE: original nominal source concept evidence".into());}evidence.push(row);
    }}
   }
  }}
 }}
 let phrase_forms=|text:&str,parts:&[Component]|{let mut forms=BTreeSet::from([text.to_lowercase()]);let words=parts.iter().map(|n|n.surface.clone()).collect::<Vec<_>>();if !words.is_empty(){forms.insert(words.join(" "));for(i,n)in parts.iter().enumerate(){if n.head{for lemma in &n.forms{let mut form=words.clone();form[i]=lemma.clone();forms.insert(form.join(" "));}}}}forms};
 let ff_lemmas=phrase_forms(foreign,&a);let ef_lemmas=phrase_forms(canonical,&b);let mut whole=vec![];
 let mut target_phrases=BTreeMap::<&String,BTreeMap<String,Value>>::new();for phrase in &ef_lemmas{charge(work)?;let senses=sense_inventory(target_language,phrase,"n",inter,english,c)?;admit(&mut used,crate::cognition::workspace::serialized_extent(&senses)?)?;target_phrases.insert(phrase,senses);}
 for f in &ff_lemmas{charge(work)?;for(id,r)in sense_inventory(language,f,"n",inter,english,c)?{for (e,ids) in &target_phrases{charge(work)?;if let Some(target)=ids.get(&id){let row=json!({"foreignSourcePhraseLemma":f,"canonicalSourcePhraseLemma":e,"actualOriginalSharedWholePhraseConcept":r,"actualTargetOriginalWholePhraseConceptWitness":target});used=used.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if used>memory/4{return Err("E_RESOURCE: original whole nominal concept evidence".into());}whole.push(row);}}}}
 if evidence.is_empty()&&whole.is_empty(){return Ok(None);}
 let assignment=attachment_assignment::complete(&a,&b,&edges,language,target_language,work,memory/8,c)?;
 let solution=assignment.as_ref().map(|v|v.0.clone());
 let mut unique=assignment.as_ref().is_some_and(|v|v.1)&&a.iter().all(|n|n.qualified_structure)&&b.iter().all(|n|n.qualified_structure);
 if let Some(m)=&solution{for(&l,&r)in m{
  let x=a.iter().find(|n|n.index==l).unwrap();let y=b.iter().find(|n|n.index==r).unwrap();
  if x.surface!=y.surface&&(x.pos=="PROPN"&&!ff.iter().any(|n|n["originalPredictedRole"]=="det")||y.pos=="PROPN"&&!ef.iter().any(|n|n["originalPredictedRole"]=="det")){unique=false;}
 }}
 let head_a=a.iter().filter(|x|x.head).map(|x|x.index).collect::<Vec<_>>();let head_b=b.iter().filter(|x|x.head).map(|x|x.index).collect::<Vec<_>>();
 let head=matches!((head_a.as_slice(),head_b.as_slice()),([x],[y]) if edges.get(x).is_some_and(|v|v.contains(y)));
 Ok(Some(json!({"foreign":foreign,"canonical":canonical,"actualSourceLanguage":language,"actualTargetSourceLanguage":target_language,"actualOriginalLexicalOverlap":evidence,"actualOriginalWholePhraseConceptAlternatives":whole,"foreignOriginalGrammaticalTokens":ff,"canonicalOriginalGrammaticalTokens":ef,"foreignContentTokenIndices":a.iter().map(|n|n.index).collect::<Vec<_>>(),"canonicalContentTokenIndices":b.iter().map(|n|n.index).collect::<Vec<_>>(),"actualOriginalForeignHeadTokenIndices":head_a,"actualOriginalCanonicalHeadTokenIndices":head_b,"actualSourceHeadsAligned":head,"actualOriginalRoleAssignment":solution,"actualParentPreservingRoleAssignment":assignment.as_ref().map(|v|&v.2),"actualWholeNominalDependencyHierarchyPreserved":solution.is_some(),"actualNominalAttachmentProofInput":if solution.is_some(){json!({"schema":"asterion.control.original-nominal-attachment-replay/1","sourceTextSha256":asterion_store::persistence::hash(foreign.as_bytes()),"targetTextSha256":asterion_store::persistence::hash(canonical.as_bytes()),"sourceLanguage":language,"targetLanguage":target_language,"sourceModelRevision":fmodel.map(|m|m.revision.clone()),"targetModelRevision":emodel.map(|m|m.revision.clone()),"sourceOriginalTokens":fg.as_ref().map(|g|&g["tokens"]),"targetOriginalTokens":eg.as_ref().map(|g|&g["tokens"]),"sourceComponents":a,"targetComponents":b})}else{Value::Null},"actualNoCrossLanguageHomographIdentityAssumed":true,"actualSemanticFunctionScopePreserved":solution.is_some(),"fullLexicalComponentCoverage":solution.is_some(),"uniqueComponentRoleAlignment":unique,"actualCompleteRoleAssignmentSearch":true,"compoundConceptOrderMayDiffer":true,"componentCoverageNotUniversalReferentIdentity":true,"ownerConfirmationRequired":true})))
}
