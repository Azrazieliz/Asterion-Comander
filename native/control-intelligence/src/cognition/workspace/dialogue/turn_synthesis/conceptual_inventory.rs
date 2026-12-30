//! Shared original-source concept inquiry. A lexical concept is a native
//! source identity with acquired context proposals, actual relation edges
//! and explicitly retained unmapped senses, not a string translation or
//! a claim of world knowledge. Every language uses the same concept graph.
use super::*;
use std::collections::VecDeque;
#[path="conceptual_contrast.rs"] mod conceptual_contrast;
struct Budget{remaining:u64,memory:u64,extent:u64}
impl Budget{
 fn take(&mut self,c:&AtomicBool)->Result<bool,String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source concept inquiry".into());}if self.remaining==0{return Ok(false);}self.remaining-=1;Ok(true)}
 fn keep(&mut self,v:&Value)->Result<bool,String>{let n=crate::cognition::workspace::serialized_extent(v)?.saturating_mul(4);if self.extent.saturating_add(n)>self.memory{return Ok(false);}self.extent+=n;Ok(true)}
}
struct Inventory{rows:Vec<Value>,unmapped:Vec<Value>,coverage:bool,whole:bool,lookup:String}
type Lexical=control_language_structure::lexical_knowledge::Bank;
type Interlingual=control_language_structure::interlingual_bank::Bank;

fn source_candidates(language:&str,form:&str,part:&str,english:&mut Lexical,foreign:&mut Interlingual,c:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,bool),String>{
 if language=="en"{let mut out=Vec::new();for(id,ordinal)in english.original_candidates(form,part,c)?{let Some(concept)=english.original_concept(&id,c)?else{continue;};out.push(json!({"synset":id,"originalConcept":concept,"actualOriginalLemma":form,"actualOriginalOrdinal":ordinal,"actualExactOriginalLexicalMember":true}));}return Ok((out,vec![],true));}
 let source=foreign.source_lemma_evidence(language,form,Some(part),c)?;let mut rows=Vec::new();for sense in foreign.english_senses(language,form,Some(part),c)?{rows.push(json!({"synset":sense["englishSourceSynset"],"originalConcept":sense["englishOriginalConcept"],"actualOriginalForeignSense":sense,"actualOriginalForeignLemmaEvidence":source,"actualOriginalLemma":form,"actualExactOriginalSharedInterlingualConcept":true}));}
 let coverage=source["originalUnmappedSourceSenseRows"].is_array();let unmapped=source["originalUnmappedSourceSenseRows"].as_array().cloned().unwrap_or_default();Ok((rows,unmapped,coverage))
}
fn inventory(model:&control_language_structure::StructureModel,term:&Value,graph:&Value,english:&mut Lexical,foreign:&mut Interlingual,budget:&mut Budget,c:&AtomicBool)->Result<Inventory,String>{
 let phrase=term["nominalLookupText"].as_str().unwrap_or("");let head=term["headSurface"].as_str().unwrap_or("");let part=match term["headPartOfSpeech"].as_str(){Some("ADJ")=>"a",Some("VERB")=>"v",_=>"n"};
 let mut forms=vec![(phrase.to_owned(),true)];if !phrase.eq_ignore_ascii_case(head){forms.push((head.to_owned(),false));}
 if let Some(node)=graph["tokens"].as_array().into_iter().flatten().find(|r|r["id"]==term["actualOriginalHeadTokenId"]){for lemma in grammar_forms(model,node){if !forms.iter().any(|(x,_)|x==&lemma){forms.push((lemma,phrase.eq_ignore_ascii_case(head)));}}}
 let mut output=Inventory{rows:vec![],unmapped:vec![],coverage:true,whole:false,lookup:phrase.to_owned()};let mut found=false;let mut seen=BTreeSet::<String>::new();
 // Compare all acquired original forms of an exact nominal before a
 // head-only reading. A foreign unmapped source sense is evidence of an
 // unresolved distinction, not permission to guess the meaning.
 for whole in [true,false]{for(form,_)in forms.iter().filter(|(_,w)|*w==whole){if form.is_empty(){continue;}if !budget.take(c)?{output.coverage=false;return Ok(output);}let (rows,unmapped,complete)=match source_candidates(&model.language,form,part,english,foreign,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{output.coverage=false;continue;},Err(e)=>return Err(e)};
   output.coverage&=complete;if !rows.is_empty()||!unmapped.is_empty(){found=true;output.lookup=form.clone();output.whole=whole;}
   for mut row in rows{row["actualWholeOriginalNominal"]=json!(whole);let k=json!([row["synset"],row["actualOriginalLemma"]]).to_string();if seen.insert(k){if !budget.keep(&row)?{output.coverage=false;return Ok(output);}output.rows.push(row);}}
   for value in unmapped{let row=json!({"actualOriginalLookupForm":form,"actualOriginalUnmappedSense":value,"actualWholeOriginalNominal":whole});if !budget.keep(&row)?{output.coverage=false;return Ok(output);}if !output.unmapped.contains(&row){output.unmapped.push(row);}}
  }if found{break;}}
 Ok(output)
}
fn context_ranking(s:&Interaction,model:&control_language_structure::StructureModel,term:&Value,graph:&Value,inventory:&Inventory,budget:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(Value::Null);};let Some((index,node))=nodes.iter().enumerate().find(|(_,n)|n["id"]==term["actualOriginalHeadTokenId"])else{return Ok(Value::Null);};
 // Reuse the already computed original contextual graph when the exact
 // source, model revision and token occurrence still match. No replay of
 // a different language sentence or stale context contributes.
 let current=&s.objective_analysis["originalContextualSenseGraph"];if s.objective_analysis["originalObjective"]==s.text&&s.objective_analysis["modelRevision"]==model.revision{
  if let Some(row)=current["originalTokens"].as_array().into_iter().flatten().find(|r|r["sourceToken"]==node["id"]&&r["sourceSpan"]==node["byteSpan"]){return Ok(json!({"actualOriginalContextRankings":row["lemmaCandidates"],"actualReusedOriginalObjectiveContextGraph":true,"actualOriginalSourceRoot":current["sourceRoot"],"actualOriginalModelSourceSha256":current["modelSourceSha256"],"contextualMeaningEstablished":false}));}
 }
 if !inventory.whole||inventory.lookup.split_whitespace().count()>1||!budget.take(c)?{return Ok(Value::Null);}
 let lemma=&inventory.lookup;
 if model.language=="en"{let words=nodes.iter().map(|n|word(n).to_owned()).collect::<Vec<_>>();let mut bank=control_language_structure::contextual_sense::Bank::new(budget.memory);return match bank.rank(lemma,pos(node),&words,index,c){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(Value::Null),Err(e)=>Err(e)};}
 let work=budget.remaining/3;if work==0{return Ok(Value::Null);}match control_language_structure::contextual_sense::rank_foreign(model,nodes,index,lemma,&s.text,budget.memory,work,c){Ok(r)=>{budget.remaining=budget.remaining.saturating_sub(r["actualWorkConsumed"].as_u64().unwrap_or(0));Ok(r)},Err(e)if e.starts_with("E_RESOURCE")=>Ok(Value::Null),Err(e)=>Err(e)}
}
fn rank_of(ranking:&Value,synset:&str)->Option<usize>{
 let direct=ranking["rankings"].as_array().and_then(|v|v.iter().position(|r|r["synset"]==synset));direct.or_else(||ranking["actualOriginalContextRankings"].as_array().into_iter().flatten().filter_map(|row|row["rankings"].as_array().and_then(|v|v.iter().position(|r|r["synset"]==synset))).min())
}
fn concept_labels(language:&str,concept:&Value,foreign:&mut Interlingual,c:&AtomicBool)->Result<Vec<String>,String>{
 let source=&concept["originalSynset"];if language=="en"{return Ok(source["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect());}
 let(Some(id),Some(ili))=(concept["synset"].as_str(),source["ili"].as_str())else{return Ok(vec![]);};let rows=foreign.target_sense_candidates(language,id,ili,None,c)?;Ok(rows.iter().filter_map(|r|r["foreignSourceSurface"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect())
}
fn render_list(language:&str,rows:&[String])->String{let Some(last)=rows.last()else{return String::new();};if rows.len()==1{return last.clone();}let(separator,join)=match language{"fr"=>(", "," et "),"de"=>(", "," und "),"ja"=>("、","、"),_=>(", "," and ")};format!("{}{}{}",rows[..rows.len()-1].join(separator),join,last)}
struct Ancestry{paths:BTreeMap<String,Vec<String>>,complete:bool}
fn ancestry(start:&str,bank:&mut Lexical,budget:&mut Budget,c:&AtomicBool)->Result<Ancestry,String>{
 let mut paths=BTreeMap::from([(start.to_owned(),vec![start.to_owned()])]);let mut frontier=VecDeque::from([start.to_owned()]);let mut complete=true;
 while let Some(current)=frontier.pop_front(){if !budget.take(c)?{complete=false;break;}let path=paths[&current].clone();let Some(row)=bank.original_concept(&current,c)?else{return Err("E_INTEGRITY: original lexical ancestry concept missing".into());};let syn=&row["originalSynset"];
  for kind in ["hypernym","instance_hypernym"]{for next in syn[kind].as_array().into_iter().flatten().filter_map(Value::as_str){if paths.contains_key(next){continue;}let mut n=path.clone();n.push(next.into());if !budget.keep(&json!(n))?{complete=false;continue;}paths.insert(next.into(),n);frontier.push_back(next.into());}}
 }Ok(Ancestry{paths,complete})
}
fn prior_context(s:&Interaction,language:&str,term:&Value,inventory:&Inventory,english:&mut Lexical,foreign:&mut Interlingual,ancestors:&mut BTreeMap<String,Ancestry>,budget:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let label=norm(term["nominalLookupText"].as_str().unwrap_or(""));let mut evidence=Vec::new();
 for belief in s.knowledge.live_relation_beliefs("be",2,s.time).filter(|b|!b.atom.negative&&!b.epistemic.conditional()&&b.valid.contains(s.time)&&b.atom.arguments.first().and_then(Value::as_str).is_some_and(|v|norm(v)==label)){
  if !budget.take(c)?{break;}if s.knowledge.live_relation_beliefs("be",2,s.time).any(|b|b.atom==belief.atom.opposite()&&!b.epistemic.conditional()){continue;}
  let Some(category)=belief.atom.arguments.get(1).and_then(Value::as_str)else{continue;};let (lang,word)=category.split_once(':').filter(|(l,_)|matches!(*l,"en"|"fr"|"de"|"ja")).unwrap_or(("en",category));let mut targets=source_candidates(lang,word,"n",english,foreign,c)?.0;
  if lang=="en"&&language!="en"{targets.extend(source_candidates(language,word,"n",english,foreign,c)?.0);}let ids=targets.iter().filter_map(|r|r["synset"].as_str()).collect::<BTreeSet<_>>();
  for sense in &inventory.rows{let Some(id)=sense["synset"].as_str()else{continue;};if !ancestors.contains_key(id){ancestors.insert(id.into(),ancestry(id,english,budget,c)?);}
   for(target,path)in ancestors[id].paths.iter().filter(|(id,_)|ids.contains(id.as_str())){let row=json!({"actualCandidateConcept":id,"actualOriginalCategoryConcept":target,"actualExactCategoryPath":path,"actualCurrentContextCategoryAtom":belief.atom,"actualContextBelief":belief.id,"actualContextSourceRoots":belief.sources,"actualContextEvidenceNotUniqueSenseSelection":true});if !budget.keep(&row)?{return Ok(evidence);}evidence.push(row);}
  }
 }Ok(evidence)
}
fn owner_line(language:&str,label:&str,body:&str)->String{match language{"fr"=>format!("Dans ta terminologie, « {label} » signifie : {body}."),"de"=>format!("In deiner Terminologie bedeutet „{label}“: {body}."),"ja"=>format!("あなたの定義では「{label}」は次の意味です：{body}。"),_=>format!("In your terminology, ‘{label}’ means {body}.")}}
fn original_gloss(language:&str,text:&str)->String{match language{"fr"=>format!("Définition originale (anglais) : {text}"),"de"=>format!("Originaldefinition (Englisch): {text}"),"ja"=>format!("原資料の英語定義：{text}"),_=>text.into()}}
fn category_line(language:&str,names:&[String])->String{let terms=render_list(language,names);match language{"fr"=>format!("Catégorie plus générale : {terms}."),"de"=>format!("Übergeordnete Kategorie: {terms}."),"ja"=>format!("より広い分類：{terms}。"),_=>format!("Broader category: {terms}.")}}
fn uncertain(language:&str)->&'static str{match language{"fr"=>"Le contexte actuel ne suffit pas à choisir un seul de ces sens.","de"=>"Der aktuelle Kontext reicht nicht aus, um genau eine dieser Bedeutungen festzulegen.","ja"=>"今の文脈では、これらの意味を一つに絞り込む根拠が十分ではありません。",_=>"The current context does not establish one intended sense."}}
fn gap(language:&str)->&'static str{match language{"fr"=>"Une partie des sens ou des relations d’origine reste à examiner. Je ne les considère pas comme absents.","de"=>"Ein Teil der ursprünglichen Bedeutungen oder Beziehungen ist noch ungeprüft. Daraus folgt nicht, dass sie fehlen.","ja"=>"原資料の意味や関係の一部は未確認です。存在しないとは判断していません。",_=>"Some original senses or relationships remain unresolved; that is not evidence that they do not exist."}}
fn comparison_line(language:&str,names:&[String],shared:&[String],same:bool)->String{
 let terms=render_list(language,names);let categories=render_list(language,shared);
 if same{match language{"fr"=>format!("{terms} partagent au moins un même sens dans les sources, sans être nécessairement interchangeables."),"de"=>format!("{terms} haben mindestens eine gemeinsame ursprüngliche Bedeutung, sind aber nicht in jedem Kontext austauschbar."),"ja"=>format!("{terms} には原資料上の共通する意味が少なくとも一つありますが、常に置き換えられるわけではありません。"),_=>format!("{terms} share at least one original meaning, but that does not make them interchangeable.")}}
 else{match language{"fr"=>format!("{terms} se rejoignent dans une catégorie plus générale, {categories}, tout en gardant leurs sens propres."),"de"=>format!("{terms} teilen die übergeordnete Kategorie {categories}, behalten aber ihre eigenen Bedeutungen."),"ja"=>format!("{terms} はより広い分類 {categories} を共有しますが、それぞれの意味は異なります。"),_=>format!("{terms} share the broader category {categories}, while retaining their separate meanings.")}}
}
pub(super) fn answer(s:&mut Interaction,intent:Value,model:&control_language_structure::StructureModel,english:&mut Lexical,foreign:&mut Interlingual,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let language=model.language.as_str();let graph=&intent["originalDependencyGraph"];let terms=intent["terms"].as_array().cloned().unwrap_or_default();if terms.is_empty(){return Ok(false);}
 let work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut budget=Budget{remaining:work,memory:memory/4,extent:0};let mut ancestors=BTreeMap::<String,Ancestry>::new();let mut concepts=Vec::new();let mut paragraphs=Vec::new();let mut unresolved=Vec::new();
 for term in &terms{
  let lookup=term["nominalLookupText"].as_str().unwrap_or("");let surface=if lookup.trim().is_empty(){term["originalText"].as_str().unwrap_or("")}else{lookup};
  if let Some(record)=source_lexeme_context::prior_definition(s,lookup).filter(|r|r["language"].as_str().unwrap_or("en")==language){let Some(body)=record["definitionBody"]["text"].as_str()else{continue;};let label=record["lexicalLabel"].as_str().unwrap_or(surface);let line=owner_line(language,label,body);let row=json!({"originalTerm":term,"actualExactOwnerDefinedConcept":record,"actualOwnerDefinitionSourceIsNotIndependentWorldFact":true,"text":line});if budget.keep(&row)?{paragraphs.push(line);concepts.push(row);}else{unresolved.push(json!({"actualOriginalTerm":term,"actualOwnerDefinitionResourceDeferred":true}));}continue;}
  let canonical=norm(lookup);if term["headPartOfSpeech"]=="PROPN"&&s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|v|v.as_str().is_some_and(|x|norm(x)==canonical))&&f.valid.contains(s.time)){unresolved.push(json!({"actualOriginalTerm":term,"actualOwnedNamedEntityNotDictionaryNamesake":true}));continue;}
  let mut inv=inventory(model,term,graph,english,foreign,&mut budget,c)?;if inv.rows.is_empty()&&inv.unmapped.is_empty(){unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalConceptNotEstablished":true,"actualOriginalSenseInventorySearchComplete":inv.coverage}));continue;}
  let ranking=context_ranking(s,model,term,graph,&inv,&mut budget,c)?;let prior=match prior_context(s,language,term,&inv,english,foreign,&mut ancestors,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{inv.coverage=false;vec![]},Err(e)=>return Err(e)};
  inv.rows.sort_by_key(|r|(std::cmp::Reverse(prior.iter().filter(|v|v["actualCandidateConcept"]==r["synset"]).count()),r["synset"].as_str().and_then(|id|rank_of(&ranking,id)).unwrap_or(usize::MAX),r["actualOriginalOrdinal"].as_u64().unwrap_or(u64::MAX)));
  // Distinct exact original senses retain all independently attested
  // source forms while using one definition/relationship surface each.
  let mut sense_rows=BTreeMap::<String,Value>::new();let mut order=Vec::new();for row in inv.rows{let Some(id)=row["synset"].as_str().map(str::to_owned)else{continue;};if let Some(existing)=sense_rows.get_mut(&id){existing["actualOriginalLexicalMembershipWitnesses"].as_array_mut().unwrap().push(row);continue;}order.push(id.clone());sense_rows.insert(id,json!({"synset":row["synset"],"originalConcept":row["originalConcept"],"actualOriginalLexicalMembershipWitnesses":[row]}));}
  let count=order.len();let one=count==1&&inv.coverage&&inv.whole&&inv.unmapped.is_empty();let heading=if one{format!("{surface}:")}else{match language{"fr"=>format!("« {surface} » peut désigner les sens suivants :"),"de"=>format!("„{surface}“ hat folgende mögliche Bedeutungen:"),"ja"=>format!("「{surface}」には次の意味の候補があります："),_=>format!("‘{surface}’ has these possible source-attested meanings:")}};
  let header=heading;let mut lines=Vec::new();let mut readings=Vec::new();
  for id in order{if !budget.take(c)?{inv.coverage=false;unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalSenseDeferred":id}));continue;}
   let mut row=sense_rows.remove(&id).unwrap();let concept=row["originalConcept"].clone();let original=&concept["originalSynset"];let definition=original["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");if definition.is_empty(){inv.coverage=false;unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalSenseMissingDefinition":id}));continue;}
   let labels=match concept_labels(language,&concept,foreign,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{inv.coverage=false;vec![]},Err(e)=>return Err(e)};
   let mut relations=Vec::new();let mut categories=BTreeSet::<String>::new();
   for kind in ["hypernym","instance_hypernym","mero_part","mero_member","mero_substance","entails","causes","similar","also","attribute","domain_topic","exemplifies"]{for target in original[kind].as_array().into_iter().flatten().filter_map(Value::as_str){
    if !budget.take(c)?{inv.coverage=false;unresolved.push(json!({"actualOriginalSense":id,"actualOriginalDeferredRelationKind":kind,"actualOriginalDeferredRelationTarget":target}));continue;}
    let Some(other)=english.original_concept(target,c)?else{continue;};let names=match concept_labels(language,&other,foreign,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{inv.coverage=false;vec![]},Err(e)=>return Err(e)};
    if matches!(kind,"hypernym"|"instance_hypernym"){categories.extend(names.iter().cloned());}
    let edge=json!({"actualSourceConcept":id,"actualTargetConcept":target,"actualOriginalRelationKind":kind,"actualTargetOriginalConcept":other,"actualOriginalTargetLanguageLabels":names,"actualOriginalSourceEdgeNotWorldFact":true});if !budget.keep(&edge)?{inv.coverage=false;continue;}relations.push(edge);
   }}
   let mut text=String::new();if !labels.is_empty()&&language!="en"{text.push_str(&render_list(language,&labels));text.push_str(" — ");}if !categories.is_empty()&&(language!="en"||!matches!(intent["kind"].as_str(),Some("definition"|"comparison"))){text.push_str(&category_line(language,&categories.into_iter().collect::<Vec<_>>()));text.push(' ');}text.push_str(&original_gloss(language,&definition));
   row["actualExactOriginalDefinition"]=json!(definition);row["actualOriginalTargetLanguageLabels"]=json!(labels);row["actualOriginalTypedConceptRelations"]=json!(relations);row["actualContextualRankProposal"]=json!(rank_of(&ranking,&id));row["actualSourceSenseSelectionEstablished"]=json!(false);row["actualOriginalConceptSourceQuoteNotTranslated"]=json!(language!="en");row["text"]=json!(text);
   if !budget.keep(&row)?{inv.coverage=false;unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalSenseSurfaceDeferred":id}));continue;}lines.push(if one{text}else{format!("{}. {text}",lines.len()+1)});readings.push(row);
  }
  if !lines.is_empty(){let content=if one{format!("{header} {}",lines.join(" "))}else{format!("{header}\n{}",lines.join("\n"))};paragraphs.push(content);}
  if !prior.is_empty(){paragraphs.push(match language{"fr"=>"Les premiers sens sont compatibles avec un élément établi dans notre conversation ; cela ne fixe pas ton intention.","de"=>"Die ersten Bedeutungen sind mit einem zuvor belegten Gesprächskontext vereinbar; deine genaue Bedeutung ist damit nicht festgelegt.","ja"=>"先の意味の候補は以前の会話の根拠と一致しますが、意図した意味を確定するものではありません。",_=>"The first meanings are compatible with earlier conversation evidence, but that does not establish your intended meaning."}.into());}
  if !inv.unmapped.is_empty(){unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalUnmappedForeignSenses":inv.unmapped}));}
  if !inv.coverage||!inv.whole{unresolved.push(json!({"actualOriginalTerm":term,"actualOriginalLexicalScopeComplete":inv.coverage&&inv.whole,"actualOriginalNominalModifierScopeNotAssumed":!inv.whole}));}
  concepts.push(json!({"originalTerm":term,"actualOriginalLookupForm":inv.lookup,"sourceSenseCandidates":readings,"actualOriginalSenseCandidateCount":count,"actualOriginalSenseInventoryComplete":inv.coverage,"actualWholeOriginalNominalRepresented":inv.whole,"actualContextRankProposal":ranking,"actualContextCategoryEvidence":prior,"actualOriginalSenseSelectionEstablished":one,"actualOriginalUniqueSourceLexicalCandidate":one,"actualOwnerContextualSenseNotIndependentlyConfirmed":true,"actualSourceSenseSelectionNotDerivedFromRanking":true}));
 }
 if paragraphs.is_empty(){return Ok(false);}
 let mut comparisons=Vec::<Value>::new();let mut comparison_complete=true;
 let mut focused_contrast=Value::Null;
 if intent["kind"]=="comparison"&&intent["completeSourceCoverage"]==true{
  match conceptual_contrast::focused(model,graph,&concepts,english,&mut budget,c){
   Ok(Some((surface,evidence)))=>{focused_contrast=evidence;paragraphs=vec![surface];},
   Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)
  }
 }

 if intent["kind"]=="comparison"{
  // Compare all original concept pairs. Source hierarchy distances are
  // computed on independently reopened lexical nodes with actual source
  // paths; no arbitrary depth/number limit or distributional similarity
  // substitutes for the original lexical graph.
  for i in 0..concepts.len(){for j in i+1..concepts.len(){let a=&concepts[i];let b=&concepts[j];let left=a["sourceSenseCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let right=b["sourceSenseCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);if left.is_empty()||right.is_empty(){comparison_complete=false;continue;}let mut nearest_labels=BTreeSet::new();let mut same=false;
   for x in left{for y in right{if !budget.take(c)?{comparison_complete=false;continue;}let(Some(aid),Some(bid))=(x["synset"].as_str(),y["synset"].as_str())else{continue;};if aid==bid{same=true;let row=json!({"actualFirstOriginalSense":aid,"actualSecondOriginalSense":bid,"actualSameOriginalConceptIdentity":true,"actualNotUniversalContextEquivalence":true});if budget.keep(&row)?{comparisons.push(row);}else{comparison_complete=false;}continue;}
    if !ancestors.contains_key(aid){ancestors.insert(aid.into(),ancestry(aid,english,&mut budget,c)?);}if !ancestors.contains_key(bid){ancestors.insert(bid.into(),ancestry(bid,english,&mut budget,c)?);}
    let pa=&ancestors[aid];let pb=&ancestors[bid];comparison_complete&=pa.complete&&pb.complete;let nearest=pa.paths.iter().filter_map(|(id,path)|pb.paths.get(id).map(|p|(id,path,p))).min_by_key(|(_,p,q)|p.len().saturating_add(q.len()));
    if let Some((id,path,other))=nearest{let Some(concept)=english.original_concept(id,c)?else{continue;};let names=match concept_labels(language,&concept,foreign,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{comparison_complete=false;vec![]},Err(e)=>return Err(e)};nearest_labels.extend(names.iter().cloned());let row=json!({"actualFirstOriginalSense":aid,"actualSecondOriginalSense":bid,"actualCommonOriginalConcept":concept,"actualFirstExactOriginalAncestry":path,"actualSecondExactOriginalAncestry":other,"actualClosestSharedOriginalAncestorEstablished":pa.complete&&pb.complete,"actualOriginalTargetLanguageLabels":names,"actualSourceConceptComparisonNotContextMeaningProof":true});if budget.keep(&row)?{comparisons.push(row);}else{comparison_complete=false;}}
   }}
   let names=vec![a["actualOriginalLookupForm"].as_str().unwrap_or("").to_owned(),b["actualOriginalLookupForm"].as_str().unwrap_or("").to_owned()];
   if same||left.len()==1&&right.len()==1&&!nearest_labels.is_empty(){paragraphs.push(comparison_line(language,&names,&nearest_labels.into_iter().collect::<Vec<_>>(),same));}
   else if !nearest_labels.is_empty(){/* Keep the exact pairwise relations in evidence; no common category is asserted over competing meanings. */}
   else if comparison_complete{paragraphs.push(match language{"fr"=>format!("Les relations d’origine examinées ne relient pas directement {} ; cela ne prouve pas qu’ils soient sans rapport.",render_list(language,&names)),"de"=>format!("Die untersuchten Originalbeziehungen verbinden {} nicht direkt; daraus folgt keine allgemeine Beziehungslosigkeit.",render_list(language,&names)),"ja"=>format!("調べた原資料では {} の直接の関係は確定していません。無関係だと証明したわけではありません。",render_list(language,&names)),_=>format!("The examined source relations do not establish an exact shared sense or category for {}. That does not prove unrelated meanings.",render_list(language,&names))});}
  }}
 }
 if (focused_contrast.is_null()&&concepts.iter().any(|r|r["actualExactOwnerDefinedConcept"].is_null()&&r["actualOriginalSenseSelectionEstablished"]!=true))||intent["completeSourceCoverage"]!=true{paragraphs.push(uncertain(language).into());}
 if !unresolved.is_empty()||!comparison_complete{paragraphs.push(gap(language).into());}
 let text=paragraphs.join("\n\n");let all_terms=concepts.len()==terms.len();let resolved=all_terms&&unresolved.is_empty()&&comparison_complete&&intent["completeSourceCoverage"]==true&&concepts.iter().all(|r|r["actualExactOwnerDefinedConcept"].is_object()||r["actualOriginalSenseSelectionEstablished"]==true);
 let record=json!({"schema":SCHEMA,"originalSource":s.source,"originalUtterance":s.text,"actualOriginalSourceLanguage":language,"sourceIntent":intent,"concepts":concepts,"sourceSenseComparisons":comparisons,"actualOriginalLinkedSourceContrast":focused_contrast,"actualOriginalConceptualScopeComplete":resolved,"actualOriginalAllRequestedTermsAddressed":all_terms,"actualOriginalComparisonSearchComplete":comparison_complete,"actualUnresolvedOriginalConceptualObligations":unresolved,"originalLexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"actualOriginalContextConceptsNotWorldObservations":true,"sourceMeaningNotWorldObservation":true,"actualResponseTextSha256":asterion_store::persistence::hash(text.as_bytes()),"externalEffectsAuthorized":false});
 if crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(4)>memory/2{return Ok(false);}
 s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceIntent":record["sourceIntent"],"sourceObligationContract":record["sourceIntent"]["originalSourceObligationContract"]});s.interpretations=json!([{"meaning":s.meaning,"originalSource":s.source,"sourceConceptualEvidence":record}]);s.answers=json!({"status":"source-conceptual-conversation-answered","conceptualConversation":record,"actualOriginalConceptualScopeComplete":resolved,"actualWholeOriginalMeaningNotAssumed":!resolved,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"native-original-multilingual-conceptual-graph-inquiry"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language.into();experience(s,"language.native-conceptual-turn",work.saturating_sub(budget.remaining),resolved.then_some(true),Value::Null);Ok(true)
}
