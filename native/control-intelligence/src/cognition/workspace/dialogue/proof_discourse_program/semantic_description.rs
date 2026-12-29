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
fn attachment(lang:&str,role:&str)->String{
 let relation=role.split(':').next().unwrap_or(role);
 let text=match(lang,relation){
  ("fr","nsubj"|"csubj")=>"sujet",("de","nsubj"|"csubj")=>"Subjekt",("ja","nsubj"|"csubj")=>"主語",(_,"nsubj"|"csubj")=>"subject",
  ("fr","obj"|"iobj")=>"objet",("de","obj"|"iobj")=>"Objekt",("ja","obj"|"iobj")=>"目的語",(_,"obj"|"iobj")=>"object",
  ("fr","advcl")=>"condition ou circonstance subordonnée",("de","advcl")=>"untergeordnete Bedingung oder nähere Umstände",("ja","advcl")=>"従属節の条件・状況",(_,"advcl")=>"subordinate circumstance or condition",
  ("fr","ccomp"|"xcomp")=>"contenu subordonné",("de","ccomp"|"xcomp")=>"eingebetteter Inhalt",("ja","ccomp"|"xcomp")=>"埋め込まれた内容",(_,"ccomp"|"xcomp")=>"embedded content",
  ("fr","amod"|"acl"|"nmod"|"advmod")=>"précision",("de","amod"|"acl"|"nmod"|"advmod")=>"Bestimmung",("ja","amod"|"acl"|"nmod"|"advmod")=>"修飾条件",(_,"amod"|"acl"|"nmod"|"advmod")=>"qualification",
  ("fr","mark"|"case"|"cc")=>"lien d’origine",("de","mark"|"case"|"cc")=>"ursprüngliche Verknüpfung",("ja","mark"|"case"|"cc")=>"元の接続表現",(_,"mark"|"case"|"cc")=>"original connector",
  ("fr","neg")=>"négation",("de","neg")=>"Verneinung",("ja","neg")=>"否定",(_,"neg")=>"negation",
  ("fr","aux"|"cop")=>"opérateur grammatical",("de","aux"|"cop")=>"grammatischer Operator",("ja","aux"|"cop")=>"文法演算子",(_,"aux"|"cop")=>"grammatical operator",
  _=>return quoted(lang,role)
 };
 if role!=relation{format!("{text} ({})",quoted(lang,role))}else{text.into()}
}
fn format_feature(lang:&str,feature:&str)->String{
 let translated=match(lang,feature){
  ("fr","Polarity=Neg")=>"négation",("de","Polarity=Neg")=>"Verneinung",("ja","Polarity=Neg")=>"否定",(_,"Polarity=Neg")=>"negative polarity",
  ("fr","Tense=Past")=>"passé",("de","Tense=Past")=>"Vergangenheit",("ja","Tense=Past")=>"過去",(_,"Tense=Past")=>"past",
  ("fr","Tense=Pres")=>"présent",("de","Tense=Pres")=>"Gegenwart",("ja","Tense=Pres")=>"現在",(_,"Tense=Pres")=>"present",
  ("fr","Tense=Fut")=>"futur",("de","Tense=Fut")=>"Zukunft",("ja","Tense=Fut")=>"未来",(_,"Tense=Fut")=>"future",
  _=>return quoted(lang,feature)
 };translated.into()
}
fn tree(lang:&str,v:&Value)->Option<String>{
 let head=identity(lang,&v["lexicalIdentity"])?;let mut parts=vec![];
 for feature in v["sourceGrammaticalFeatures"].as_array().into_iter().flatten().filter_map(Value::as_str){parts.push(format_feature(lang,feature));}
 for child in v["children"].as_array().into_iter().flatten(){let relation=child["relation"].as_str()?;parts.push(format!("{}: {}",attachment(lang,relation),tree(lang,child)?));}
 if let Some(var)=v.get("actualRequestedNestedRole").filter(|r|r["var"].is_string()){parts.push(format!("{} ({})",label(lang,"unknown-term"),quoted(lang,var["var"].as_str()?)));}
 if parts.is_empty(){Some(head)}else{Some(format!("{head} ({})",list(lang,&parts)))}
}
/// Recursively express an unfamiliar typed value as a record or ordered
/// group, preserving the original field names, exact scalar values and
/// structural nesting. A generic record is not interpreted as an entity,
/// a proposition, or a known role merely because it has similar keys.
fn structural_term(s:&Interaction,v:&Value)->String{
 let lang=s.language.as_str();
 fn render(lang:&str,v:&Value)->String{
  if let Some(name)=v.as_object().filter(|o|o.len()==1).and_then(|o|o.get("var")).and_then(Value::as_str){return format!("{} ({})",label(lang,"unknown-term"),quoted(lang,name));}
  match v{
   Value::String(raw)=>quoted(lang,raw),
   Value::Null=>match lang{"fr"=>"valeur nulle","de"=>"Nullwert","ja"=>"null値",_=>"null value"}.into(),
   Value::Bool(v)=>match(lang,*v){("fr",true)=>"vrai",("fr",false)=>"faux",("de",true)=>"wahr",("de",false)=>"falsch",("ja",true)=>"真",("ja",false)=>"偽",(_,true)=>"true",(_,false)=>"false"}.into(),
   Value::Number(v)=>v.to_string(),
   Value::Array(values)=>{
    let contents=values.iter().enumerate().map(|(i,v)|format!("{}: {}",i+1,render(lang,v))).collect::<Vec<_>>().join("; ");
    match lang{"fr"=>format!("liste ordonnée [{contents}]"),"de"=>format!("geordnete Liste [{contents}]"),"ja"=>format!("順序付きリスト［{contents}］"),_=>format!("ordered list [{contents}]")}
   },
   Value::Object(fields)=>{
    let contents=fields.iter().map(|(field,value)|format!("{}: {}",quoted(lang,field),render(lang,value))).collect::<Vec<_>>().join("; ");
    match lang{"fr"=>format!("structure {{{contents}}}"),"de"=>format!("Struktur {{{contents}}}"),"ja"=>format!("構造［{contents}］"),_=>format!("record {{{contents}}}")}
   }
  }
 }
 render(lang,v)
}
fn term(s:&Interaction,v:&Value)->Option<String>{
 let lang=&s.language;
 if let Some(raw)=v.as_str().filter(|v|!v.is_empty()){return Some(addressed(s,raw));}
 if v.is_number()||v.is_boolean(){return Some(v.to_string());}
 if let Some(name)=v.as_object().filter(|o|o.len()==1).and_then(|o|o.get("var")).and_then(Value::as_str){return Some(format!("{} ({})",label(lang,"unknown-term"),quoted(lang,name)));}
 if let Some(g)=v.get("nominalCoordination"){
  let members=g["members"].as_array()?.iter().map(|member|operand_text(s,member)).collect::<Option<Vec<_>>>()?;if members.is_empty(){return None;}
  let operator=g["operator"].as_str().unwrap_or("");let text=match(lang.as_str(),operator){
   ("fr","all")=>format!("le groupe formé par {}",list(lang,&members)),("de","all")=>format!("die gemeinsame Gruppe aus {}",list(lang,&members)),("ja","all")=>format!("{}のまとまり",list(lang,&members)),(_,"all")=>format!("the group comprising {}",list(lang,&members)),
   ("fr","any")=>format!("l’une des possibilités : {}",members.join(" ou ")),("de","any")=>format!("eine der Alternativen: {}",members.join(" oder ")),("ja","any")=>format!("いずれか：{}",members.join(" または ")),(_,"any")=>format!("one of the alternatives: {}",members.join(" or ")),
   _=>{let markers=g["originalAttachmentSequence"].as_array().into_iter().flatten().flat_map(|edge|edge["actualOriginalConnectorTerms"].as_array().into_iter().flatten()).map(|r|tree(lang,r)).collect::<Option<Vec<_>>>()?;match lang.as_str(){"fr"=>format!("groupe dont le lien reste incertain : {} ({})",members.join("; "),markers.join("; ")),"de"=>format!("Gruppe mit noch ungeklärter Verknüpfung: {} ({})",members.join("; "),markers.join("; ")),"ja"=>format!("接続関係が未確定のまとまり：{}（{}）",members.join("、"),markers.join("、")),_=>format!("group whose connection is unresolved: {} ({})",members.join("; "),markers.join("; "))}}
  };return Some(text);
 }
 if v["descriptionHead"].is_object(){let head=identity(lang,&v["descriptionHead"])?;let mut qualifiers=vec![];for child in v["descriptionConstraints"].as_array().into_iter().flatten(){qualifiers.push(format!("{}: {}",attachment(lang,child["relation"].as_str()?),tree(lang,child)?));}return Some(if qualifiers.is_empty(){head}else{format!("{head} ({})",list(lang,&qualifiers))});}
 None
}
fn operand_text(s:&Interaction,op:&Value)->Option<String>{
 let lang=&s.language;let term_value=&op["term"];let mut text=term(s,term_value).unwrap_or_else(||structural_term(s,term_value));
 // Constraints belonging to a named/resolved participant are not
 // lost merely because its canonical identity is a scalar rather
 // than a description term.
 if term_value.get("descriptionHead").is_none(){let mut qualifiers=vec![];for child in op["constraints"].as_array().into_iter().flatten(){qualifiers.push(format!("{}: {}",attachment(lang,child["relation"].as_str()?),tree(lang,child)?));}if !qualifiers.is_empty(){text.push_str(&format!(" ({})",list(lang,&qualifiers)));}}
 if let Some(mode)=op["mode"].as_str().filter(|v|!matches!(*v,"named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal"|"definite-description"|"existential-description")){text=format!("{}: {text}",quoted(lang,mode));}
 if matches!(op["mode"].as_str(),Some("definite-description"|"existential-description")){
  let definite=op["mode"]=="definite-description";let mode=match(lang.as_str(),definite){("fr",true)=>"description définie",("fr",false)=>"description existentielle",("de",true)=>"bestimmte Beschreibung",("de",false)=>"Existenzbeschreibung",("ja",true)=>"定記述",("ja",false)=>"存在記述",(_,true)=>"definite description",(_,false)=>"existential description"};text=format!("{mode}: {text}");
 }
 Some(text)
}
fn concept_label(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{
 let lang=&s.language;let (source_label,source_lang,concepts)=if a.predicate=="source_scoped_predication"&&a.arguments.len()==2{let p=&a.arguments[0];(p["lemma"].as_str().unwrap_or(""),p["language"].as_str().unwrap_or(""),p["originalConceptIds"].as_array().map(Vec::as_slice).unwrap_or(&[]))}else if let Some(owner)=super::super::source_lexeme_context::surface_label(s,&a.predicate){return Ok((quoted(lang,owner["lexicalLabel"].as_str().unwrap_or(&a.predicate)),json!({"actualOwnerConceptLexicalEvidence":owner})));}
 else{let (source,lemma)=a.predicate.split_once(':').filter(|(l,_)|matches!(*l,"en"|"fr"|"de"|"ja")).unwrap_or(("en",a.predicate.as_str()));(lemma,source,&[][..])};
 let original=quoted(lang,source_label);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut ids=concepts.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut original_inventory=Value::Null;
 // A flat relation may be understood correctly without carrying a
 // lexical concept ID. Reopen its complete independent original source
 // inventory only for labeling across languages. This does not qualify
 // thematic roles or silently select among different possible concepts.
 if source_lang!=lang&&ids.is_empty()&&a.predicate!="source_scoped_predication"&&matches!(source_lang,"en"|"fr"|"de"|"ja")&&memory/4>=control_language_structure::lexical_knowledge::minimum_verification_memory()?{
  let inventory=(||->Result<Option<(BTreeSet<String>,Value)>,String>{if source_lang=="en"{let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let original=bank.original_candidates(source_label,"v",c)?;return Ok(Some((original.keys().cloned().collect(),json!({"actualOriginalEnglishSenseInventory":original}))));}
   let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/3);let source=bank.source_lemma_evidence(source_lang,source_label,Some("VERB"),c)?;if source["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
   let mapped=source["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();let independent=bank.english_senses(source_lang,source_label,Some("VERB"),c)?;let ids=independent.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if ids!=mapped{return Ok(None);}Ok(Some((ids,json!({"actualCompleteOriginalForeignSenseInventory":source,"actualIndependentInterlingualSenseEvidence":independent}))))})();
  match inventory{Ok(Some((observed,evidence)))=>{ids=observed;original_inventory=evidence;},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
 }
 if source_lang==lang||ids.len()!=1||!matches!(lang.as_str(),"en"|"fr"|"de"|"ja"){return Ok((original,json!({"actualOriginalConceptLabel":source_label,"originalLanguage":source_lang,"actualLexicalMeaningAlternatives":ids,"actualExactOriginalLexicalInventory":original_inventory,"targetLanguageTranslationEstablished":false})));}
 let Some(synset)=ids.first().map(String::as_str)else{return Ok((original,Value::Null));};if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok((original,Value::Null));}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let concept=match english.original_concept(synset,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};let Some(concept)=concept else{return Ok((original,Value::Null));};
 let mut candidates=BTreeSet::new();let mut evidence=vec![];
 if lang=="en"{for member in concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){candidates.insert(member.replace('_'," "));}evidence.push(concept);}
 else if let Some(ili)=concept["originalSynset"]["ili"].as_str(){let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let rows=match bank.target_sense_candidates(lang,synset,ili,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};for r in rows{if let Some(form)=r["foreignLemma"].as_str(){candidates.insert(form.into());evidence.push(r);}}}
 let actual=if candidates.len()==1{let label=candidates.first().unwrap();format!("{} ({original})",quoted(lang,label))}else if !candidates.is_empty(){let intro=match lang.as_str(){"fr"=>"termes possibles","de"=>"mögliche Bezeichnungen","ja"=>"表現の候補",_=>"possible terms"};let variants=candidates.iter().map(|v|quoted(lang,v)).collect::<Vec<_>>().join(" / ");format!("{original} ({intro}: {variants})")}else{original};
 Ok((actual,json!({"actualOriginalSourceConceptLabel":source_label,"actualOriginalUniqueConceptId":synset,"actualExactOriginalLexicalInventory":original_inventory,"actualTargetLanguageConceptLabelAlternatives":candidates,"actualSourceLexicalConceptWitnesses":evidence,"actualLabelOnlyNotPredicateRoleTransfer":true,"targetLanguageTranslationEstablished":false})))
}
pub(super) fn describe(s:&Interaction,a:&Atom,query:bool,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let lang=s.language.as_str();let (predicate,lexical)=concept_label(s,a,grant,c)?;let mut roles=vec![];let mut qualifiers=vec![];let mut missing=false;
 if a.predicate=="source_scoped_predication"&&a.arguments.len()==2{let frame=&a.arguments[1];if !frame["roles"].is_array(){missing=true;roles.push(structural_term(s,&frame["roles"]));}for row in frame["roles"].as_array().into_iter().flatten(){let role=row["role"].as_str().unwrap_or("");let operand=&row["operand"];let role_value=operand_text(s,operand);let value=role_value.unwrap_or_else(||structural_term(s,operand));
   let base=role.split(':').next().unwrap_or(role);let role_name=if matches!(base,"subject"|"object"|"indirect-object"|"temporal"|"location"|"oblique"){label(lang,base).to_owned()}else{format!("{} ({})",kind_label(lang),quoted(lang,base))};let mut text=format!("{role_name}: {value}");if let Some((_,encoded))=role.split_once(':'){if let Ok(cases)=serde_json::from_str::<Vec<Value>>(encoded){let names=cases.iter().filter_map(|v|identity(lang,v)).collect::<Vec<_>>();if names.len()!=cases.len(){text.push_str(&format!(" ({})",structural_term(s,&json!(cases))));}if !names.is_empty(){text.push_str(&format!(" ({})",list(lang,&names)));}}else{text.push_str(&format!(" ({})",quoted(lang,encoded)));}}
   roles.push(text);
  }
  let scope=&frame["scope"];if let Some(sc)=scope.as_object(){for(field,value)in sc{if matches!(field.as_str(),"mandatorySourceModifiers"|"mandatoryEmbeddedClauseScopes"|"particleOperators"|"auxiliaryOperators"|"tenseAlternatives"|"aspectAlternatives"){continue;}if !value.is_null()&&value.as_array().is_none_or(|v|!v.is_empty())&&value.as_object().is_none_or(|v|!v.is_empty()){qualifiers.push(format!("{}: {}",quoted(lang,field),structural_term(s,value)));}}}else{missing=true;qualifiers.push(structural_term(s,scope));}for (field,kind) in [("mandatorySourceModifiers","modifier"),("mandatoryEmbeddedClauseScopes","embedded"),("particleOperators","modifier"),("auxiliaryOperators","modal")]{let rows=scope[field].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut words=vec![];for row in rows{let rendered=match field{"mandatorySourceModifiers"=>tree(lang,row),"mandatoryEmbeddedClauseScopes"=>row["role"].as_str().zip(tree(lang,&row["actualEmbeddedSourceScope"])).map(|(r,text)|format!("{}: {text}",attachment(lang,r))),"auxiliaryOperators"=>identity(lang,&row["operator"]).map(|text|{let mut qualifiers=vec![];for (field,feature) in [("actualMorphologicalAspect","Aspect"),("actualMood","Mood")]{if let Some(v)=row[field].as_str(){qualifiers.push(format_feature(lang,&format!("{feature}={v}")));}}if qualifiers.is_empty(){text}else{format!("{text} ({})",list(lang,&qualifiers))}}),_=>identity(lang,row)};if let Some(v)=rendered{words.push(v);}else{words.push(structural_term(s,row));}}if !words.is_empty(){qualifiers.push(format!("{}: {}",label(lang,kind),list(lang,&words)));}}
  if scope["tenseAlternatives"].as_array().is_some_and(|v|!v.is_empty())||scope["aspectAlternatives"].as_array().is_some_and(|v|!v.is_empty()){
   for field in ["tenseAlternatives","aspectAlternatives"]{let mut features=vec![];for value in scope[field].as_array().into_iter().flatten().filter_map(Value::as_str){let name=match(lang,value){("fr","Past")=>"passé",("de","Past")=>"Vergangenheit",("ja","Past")=>"過去",(_,"Past")=>"past",("fr","Pres")=>"présent",("de","Pres")=>"Gegenwart",("ja","Pres")=>"現在",(_,"Pres")=>"present",("fr","Fut")=>"futur",("de","Fut")=>"Zukunft",("ja","Fut")=>"未来",(_,"Fut")=>"future",("fr","Perf")=>"aspect accompli",("de","Perf")=>"vollendeter Aspekt",("ja","Perf")=>"完了相",(_,"Perf")=>"perfective/perfect aspect",("fr","Prog")=>"aspect progressif",("de","Prog")=>"Verlaufsaspekt",("ja","Prog")=>"進行相",(_,"Prog")=>"progressive aspect",_=>{features.push(format!("{}: {}",quoted(lang,field),quoted(lang,value)));continue;}};features.push(name.to_owned());}if !features.is_empty(){let kind=match(lang,field){("fr","tenseAlternatives")=>"temps possible",("fr",_)=>"aspect possible",("de","tenseAlternatives")=>"mögliches Tempus",("de",_)=>"möglicher Aspekt",("ja","tenseAlternatives")=>"時制の候補",("ja",_)=>"相の候補",(_,"tenseAlternatives")=>"possible tense",_=>"possible aspect"};qualifiers.push(format!("{kind}: {}",features.join(" / ")));}}}
 }else{
  // Native unary/binary argument orientation is shared, but arbitrary
  // extra relation arguments do not acquire an invented semantic role.
  for(i,arg)in a.arguments.iter().enumerate(){let value=term(s,arg).unwrap_or_else(||structural_term(s,arg));roles.push(format!("{}: {value}",if a.arguments.len()<=2&&i==0{label(lang,"subject").into()}else if a.arguments.len()==2&&i==1{label(lang,"object").into()}else{let position=match lang{"fr"=>"argument à la position","de"=>"Argument an Position","ja"=>"引数位置",_=>"argument at position"};format!("{position} {}",i+1)}));}
 }
 let scope=if roles.is_empty(){label(lang,"unexpressed").into()}else{list(lang,&roles)};
 let mut text=match(lang,query){("fr",true)=>format!("La question concerne {predicate}, avec {scope}."),("fr",false)=>format!("La proposition concerne {predicate}, avec {scope}."),("de",true)=>format!("Die Frage betrifft {predicate}, mit {scope}."),("de",false)=>format!("Die Aussage betrifft {predicate}, mit {scope}."),("ja",true)=>format!("{predicate} に関する質問で、{scope} です。"),("ja",false)=>format!("{predicate} に関する命題で、{scope} です。"),(_,true)=>format!("The question concerns {predicate}, with {scope}."),_=>format!("The proposition concerns {predicate}, with {scope}.")};
 if a.negative{text.push(' ');text.push_str(label(lang,"negative"));}
 if !qualifiers.is_empty(){text.push(' ');text.push_str(label(lang,"qualifier"));text.push_str(": ");text.push_str(&list(lang,&qualifiers));text.push('.');}
 if missing||!query{text.push_str(" (");text.push_str(label(lang,if missing{"unexpressed"}else{"source-description"}));text.push(')');}
 Ok(json!({"text":text,"actualOriginalMeaning":a,"actualSourceConceptLabelEvidence":lexical,"actualNativeSemanticRoleDescriptionOnly":true,"actualStructuredParticipantGroupsAndQualifierAttachmentsPreserved":!missing,"actualEmbeddedPropositionsNotAssertedSeparately":true,"actualUnfamiliarTypedValuesPreservedAsStructuralDescriptions":true,"actualUnresolvedRoleSemanticsNotInferred":true,"actualCompleteGrammaticalRealizationEstablished":false,"actualSomeOriginalQualifierUnexpressed":missing,"sourceScopeNotAWorldAssertion":query,"actualSourceAttributedSurfaceNotGeneratedGrammar":true}))
}
