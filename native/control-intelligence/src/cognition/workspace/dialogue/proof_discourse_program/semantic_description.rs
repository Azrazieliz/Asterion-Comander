//! An honest natural-language description of an admitted semantic scope
//! when a full independent grammatical realization remains unavailable.
//! Source concept/role identities, original nominal expressions, polarity,
//! and actual nested qualifiers remain distinct. This is not a substitute
//! for exact native surface replay or a world assertion.
use super::*;
fn quoted(lang:&str,text:&str)->String{match lang{"fr"=>format!("« {text} »"),"de"=>format!("„{text}“"),"ja"=>format!("「{text}」"),_=>format!("“{text}”")}}
fn list(lang:&str,items:&[String])->String{if items.len()<2{return items.first().cloned().unwrap_or_default();}let last=items.last().unwrap();let prefix=items[..items.len()-1].join(if lang=="ja"{"、"}else{", "});match lang{"fr"=>format!("{prefix} et {last}"),"de"=>format!("{prefix} und {last}"),"ja"=>format!("{prefix}、{last}"),_=>format!("{prefix} and {last}")}}
fn label(lang:&str,kind:&str)->&'static str{match (lang,kind){
 ("fr","subject")=>"ce qui est en premier plan",("de","subject")=>"das Subjekt der Aussage",("ja","subject")=>"主語",(_,"subject")=>"the subject",
 ("fr","object")=>"ce sur quoi porte la relation",("de","object")=>"das Bezugsobjekt",("ja","object")=>"対象",(_,"object")=>"the object",
 ("fr","indirect-object")=>"le destinataire ou objet indirect",("de","indirect-object")=>"das indirekte Objekt",("ja","indirect-object")=>"間接目的語",(_,"indirect-object")=>"the indirect object",
 ("fr","temporal")=>"le cadre temporel",("de","temporal")=>"der zeitliche Rahmen",("ja","temporal")=>"時間条件",(_,"temporal")=>"the temporal scope",
 ("fr","location")=>"le lieu",("de","location")=>"der Ort",("ja","location")=>"場所",(_,"location")=>"the location",
 ("fr","oblique")=>"un autre rôle lié",("de","oblique")=>"eine weitere Bezugsrolle",("ja","oblique")=>"付随する役割",(_,"oblique")=>"an additional related role",
 ("fr","unknown-role")=>"un rôle qui reste à identifier",("de","unknown-role")=>"eine noch nicht bestimmte Rolle",("ja","unknown-role")=>"未確定の役割",(_,"unknown-role")=>"a role still to be identified",
 ("fr","unknown-term")=>"une entité non encore identifiée",("de","unknown-term")=>"eine noch nicht identifizierte Entität",("ja","unknown-term")=>"まだ特定できていない対象",(_,"unknown-term")=>"an entity not yet identified",
 ("fr","unexpressed")=>"une partie de la description d’origine reste à exprimer",("de","unexpressed")=>"ein Teil der ursprünglichen Beschreibung konnte noch nicht ausgedrückt werden",("ja","unexpressed")=>"元の説明の一部はまだ表現できていません",(_,"unexpressed")=>"part of the original description remains unexpressed",
 ("fr","modifier")=>"les précisions d’origine",("de","modifier")=>"die ursprünglichen Einschränkungen",("ja","modifier")=>"元の修飾条件",(_,"modifier")=>"the original qualifications",
 ("fr","embedded")=>"les propositions subordonnées",("de","embedded")=>"die untergeordneten Aussagen",("ja","embedded")=>"埋め込まれた命題",(_,"embedded")=>"the embedded propositions",
 ("fr","modal")=>"les opérateurs modaux d’origine",("de","modal")=>"die ursprünglichen Modaloperatoren",("ja","modal")=>"元の様相演算子",(_,"modal")=>"the original modal operators",
 ("fr","negative")=>"La négation porte sur cette relation.",("de","negative")=>"Die Verneinung bezieht sich auf diese Beziehung.",("ja","negative")=>"否定はこの関係にかかっています。",(_,"negative")=>"The negation applies to this relation.",
 ("fr","lexical")=>"le concept lexical d’origine",("de","lexical")=>"der ursprüngliche lexikalische Begriff",("ja","lexical")=>"元の語彙概念",(_,"lexical")=>"the original lexical concept",
 ("fr","qualifier")=>"Précisions",("de","qualifier")=>"Einschränkungen",("ja","qualifier")=>"限定条件",(_,"qualifier")=>"Qualifications",
 ("fr","source-description")=>"description sémantique de la proposition, faute d’une formulation grammaticale complète",("de","source-description")=>"semantische Beschreibung der Aussage, da noch keine vollständige grammatische Formulierung verfügbar ist",("ja","source-description")=>"完全な文法的表現が得られていないための意味記述",(_,"source-description")=>"a semantic description of the proposition, pending a complete grammatical realization",
 _=>kind_label(lang)
}}
fn kind_label(lang:&str)->&'static str{match lang{"fr"=>"un rôle de la relation","de"=>"eine Rolle der Beziehung","ja"=>"関係の役割",_=>"a role of the relation"}}
fn identity(lang:&str,v:&Value)->Option<String>{let words=v["alternatives"].as_array()?.iter().filter_map(Value::as_str).filter(|v|!v.is_empty()).map(|v|quoted(lang,v)).collect::<Vec<_>>();(!words.is_empty()).then(||words.join(" / "))}
fn tree(lang:&str,v:&Value)->Option<String>{let head=identity(lang,&v["lexicalIdentity"])?;let mut parts=vec![];for child in v["children"].as_array().into_iter().flatten(){parts.push(tree(lang,child)?);}if parts.is_empty(){Some(head)}else{Some(format!("{head} ({})",list(lang,&parts)))}}
fn term(s:&Interaction,v:&Value)->Option<String>{
 if let Some(raw)=v.as_str().filter(|v|!v.is_empty()){return Some(addressed(s,raw));}
 if v.is_number()||v.is_boolean(){return Some(v.to_string());}
 if v["var"].is_string(){return Some(label(&s.language,"unknown-term").into());}
 if v["descriptionHead"].is_object(){let head=identity(&s.language,&v["descriptionHead"])?;let mut qualifiers=vec![];for child in v["descriptionConstraints"].as_array().into_iter().flatten(){qualifiers.push(tree(&s.language,child)?);}return Some(if qualifiers.is_empty(){head}else{format!("{head} ({})",list(&s.language,&qualifiers))});}
 None
}
fn concept_label(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{
 let lang=&s.language;let (source_label,source_lang,concepts)=if a.predicate=="source_scoped_predication"&&a.arguments.len()==2{let p=&a.arguments[0];(p["lemma"].as_str().unwrap_or(""),p["language"].as_str().unwrap_or(""),p["originalConceptIds"].as_array().map(Vec::as_slice).unwrap_or(&[]))}else if let Some(owner)=super::super::source_lexeme_context::surface_label(s,&a.predicate){return Ok((quoted(lang,owner["lexicalLabel"].as_str().unwrap_or(&a.predicate)),json!({"actualOwnerConceptLexicalEvidence":owner})));}
 else{let (source,lemma)=a.predicate.split_once(':').filter(|(l,_)|matches!(*l,"en"|"fr"|"de"|"ja")).unwrap_or(("en",a.predicate.as_str()));(lemma,source,&[][..])};
 let original=quoted(lang,source_label);if source_lang==lang||concepts.len()!=1||!matches!(lang.as_str(),"en"|"fr"|"de"|"ja"){return Ok((original,json!({"actualOriginalConceptLabel":source_label,"originalLanguage":source_lang,"actualLexicalMeaningAlternatives":concepts,"targetLanguageTranslationEstablished":false})));}
 let Some(synset)=concepts[0].as_str()else{return Ok((original,Value::Null));};let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok((original,Value::Null));}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let concept=match english.original_concept(synset,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};let Some(concept)=concept else{return Ok((original,Value::Null));};
 let mut candidates=BTreeSet::new();let mut evidence=vec![];
 if lang=="en"{for member in concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){candidates.insert(member.replace('_'," "));}evidence.push(concept);}
 else if let Some(ili)=concept["originalSynset"]["ili"].as_str(){let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let rows=match bank.target_sense_candidates(lang,synset,ili,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};for r in rows{if let Some(form)=r["foreignLemma"].as_str(){candidates.insert(form.into());evidence.push(r);}}}
 let actual=if candidates.len()==1{let label=candidates.first().unwrap();format!("{} ({original})",quoted(lang,label))}else{original};
 Ok((actual,json!({"actualOriginalSourceConceptLabel":source_label,"actualOriginalUniqueConceptId":synset,"actualTargetLanguageConceptLabelAlternatives":candidates,"actualSourceLexicalConceptWitnesses":evidence,"actualLabelOnlyNotPredicateRoleTransfer":true,"targetLanguageTranslationEstablished":false})))
}
pub(super) fn describe(s:&Interaction,a:&Atom,query:bool,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let lang=s.language.as_str();let (predicate,lexical)=concept_label(s,a,grant,c)?;let mut roles=vec![];let mut qualifiers=vec![];let mut missing=false;
 if a.predicate=="source_scoped_predication"&&a.arguments.len()==2{let frame=&a.arguments[1];for row in frame["roles"].as_array().into_iter().flatten(){let role=row["role"].as_str().unwrap_or("");let operand=&row["operand"];let role_value=term(s,&operand["term"]);let value=if let Some(t)=role_value{t}else{missing=true;label(lang,"unexpressed").into()};
   let base=role.split(':').next().unwrap_or(role);let mut text=format!("{}: {value}",label(lang,base));if let Some((_,encoded))=role.split_once(':'){if let Ok(cases)=serde_json::from_str::<Vec<Value>>(encoded){let names=cases.iter().filter_map(|v|identity(lang,v)).collect::<Vec<_>>();if names.len()!=cases.len(){missing=true;}if !names.is_empty(){text.push_str(&format!(" ({})",list(lang,&names)));}}else{missing=true;}}
   roles.push(text);
  }
  let scope=&frame["scope"];for (field,kind) in [("mandatorySourceModifiers","modifier"),("mandatoryEmbeddedClauseScopes","embedded"),("particleOperators","modifier"),("auxiliaryOperators","modal")]{let rows=scope[field].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut words=vec![];for row in rows{let rendered=match field{"mandatorySourceModifiers"=>tree(lang,row),"mandatoryEmbeddedClauseScopes"=>tree(lang,&row["actualEmbeddedSourceScope"]),"auxiliaryOperators"=>identity(lang,&row["operator"]),_=>identity(lang,row)};if let Some(v)=rendered{words.push(v);}else{missing=true;}}if !words.is_empty(){qualifiers.push(format!("{}: {}",label(lang,kind),list(lang,&words)));}}
  if scope["tenseAlternatives"].as_array().is_some_and(|v|!v.is_empty())||scope["aspectAlternatives"].as_array().is_some_and(|v|!v.is_empty()){
   let mut features=vec![];for field in ["tenseAlternatives","aspectAlternatives"]{for value in scope[field].as_array().into_iter().flatten().filter_map(Value::as_str){let name=match(lang,value){("fr","Past")=>"passé",("de","Past")=>"Vergangenheit",("ja","Past")=>"過去",(_,"Past")=>"past",("fr","Pres")=>"présent",("de","Pres")=>"Gegenwart",("ja","Pres")=>"現在",(_,"Pres")=>"present",("fr","Fut")=>"futur",("de","Fut")=>"Zukunft",("ja","Fut")=>"未来",(_,"Fut")=>"future",("fr","Perf")=>"aspect accompli",("de","Perf")=>"vollendeter Aspekt",("ja","Perf")=>"完了相",(_,"Perf")=>"perfective/perfect aspect",("fr","Prog")=>"aspect progressif",("de","Prog")=>"Verlaufsaspekt",("ja","Prog")=>"進行相",(_,"Prog")=>"progressive aspect",_=>{missing=true;continue;}};features.push(name.to_owned());}}if !features.is_empty(){qualifiers.push(list(lang,&features));}}
 }else{
  // Native unary/binary argument orientation is shared, but arbitrary
  // extra relation arguments do not acquire an invented semantic role.
  for(i,arg)in a.arguments.iter().enumerate(){let value=term(s,arg).unwrap_or_else(||{missing=true;label(lang,"unexpressed").into()});roles.push(format!("{}: {value}",label(lang,if a.arguments.len()<=2&&i==0{"subject"}else if a.arguments.len()==2&&i==1{"object"}else{"oblique"})));}
 }
 let scope=if roles.is_empty(){label(lang,"unexpressed").into()}else{list(lang,&roles)};
 let mut text=match(lang,query){("fr",true)=>format!("La question concerne {predicate}, avec {scope}."),("fr",false)=>format!("La proposition concerne {predicate}, avec {scope}."),("de",true)=>format!("Die Frage betrifft {predicate}, mit {scope}."),("de",false)=>format!("Die Aussage betrifft {predicate}, mit {scope}."),("ja",true)=>format!("{predicate} に関する質問で、{scope} です。"),("ja",false)=>format!("{predicate} に関する命題で、{scope} です。"),(_,true)=>format!("The question concerns {predicate}, with {scope}."),_=>format!("The proposition concerns {predicate}, with {scope}.")};
 if a.negative{text.push(' ');text.push_str(label(lang,"negative"));}
 if !qualifiers.is_empty(){text.push(' ');text.push_str(label(lang,"qualifier"));text.push_str(": ");text.push_str(&list(lang,&qualifiers));text.push('.');}
 if missing||!query{text.push_str(" (");text.push_str(label(lang,if missing{"unexpressed"}else{"source-description"}));text.push(')');}
 Ok(json!({"text":text,"actualOriginalMeaning":a,"actualSourceConceptLabelEvidence":lexical,"actualNativeSemanticRoleDescriptionOnly":true,"actualCompleteGrammaticalRealizationEstablished":false,"actualSomeOriginalQualifierUnexpressed":missing,"sourceScopeNotAWorldAssertion":query,"actualSourceAttributedSurfaceNotGeneratedGrammar":true}))
}
