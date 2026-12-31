//! Native document composition from original selected material rather than
//! requiring an earlier tool receipt. The common request contract, source
//! provenance, actual clause relationships and owned office codec form one
//! ordinary production path. A document draft does not certify cited facts.
use super::*;
#[path="source_document_authoring/meaning.rs"] mod meaning;
const PLAN:&str="asterion.control.original-source-document-composition/1";
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn bounds(text:&str,span:&Value)->Option<(usize,usize)>{
 let a=usize::try_from(span[0].as_u64()?).ok()?;let b=usize::try_from(span[1].as_u64()?).ok()?;
 (a<b&&text.get(a..b).is_some()).then_some((a,b))
}
fn normalized(text:&str)->String{
 text.split(|ch:char|!ch.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")
}
fn contains_term(norm:&str,term:&str)->bool{
 if term.is_empty(){return false;}
 let boundary=|x:usize|x==0||norm.as_bytes().get(x-1)==Some(&b' ');
 norm.match_indices(term).any(|(i,part)|boundary(i)&&(i+part.len()==norm.len()||norm.as_bytes().get(i+part.len())==Some(&b' ')))||
 term.chars().any(|c|matches!(c as u32,0x3040..=0x30ff|0x3400..=0x9fff))&&norm.contains(term)
}
fn scope_ontology()->Value{
 let mut anchors=["create","compose","write","produce","draft","prepare","author","generate"].into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
 anchors.extend(["document","report","manual","handbook","guide","article","essay","memorandum","proposal","letter","spreadsheet","workbook","presentation","slideshow"].into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"})));
 json!([{"operationId":"compose-editable-source-document","requiresOriginalArgumentRole":true,"anchorConcepts":anchors}])
}
fn intent(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !s.evidence.has_original_document_scope()||!s.meaning.is_null(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let language=super::source_requested_operation::language_for_structure(s,grant)?;
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
 let Some(model)=model else{return Ok(None);};let selection=super::source_requested_operation::select(s,model,&scope_ontology(),grant,c)?;
 if selection["actualOriginalOperationGroundingComplete"]!=true||selection["actualOtherPrimaryRequestedOperationPresent"]!=false{return Ok(None);}
 let Some(operations)=selection["actualQualifiedRequestedOperationScopes"].as_array()else{return Ok(None);};
 let [request]=operations.as_slice()else{return Ok(None);};if request["actualRequestedNativeOperation"]!="compose-editable-source-document"||super::source_requested_operation::operation_is_explanatory_inquiry(request){return Ok(None);}
 let scope=&request["actualOriginalSourceOwnedOperationScope"];let contract=&selection["actualOriginalRequestContract"];
 let Some(candidate)=scope["candidateOperations"].as_array().into_iter().flatten().find(|r|r["operationId"]==request["actualRequestedNativeOperation"])else{return Ok(None);};
 let artifact=candidate["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().filter(|w|w["actualSourceRole"]!="predicate"&&w["nativeOntologyPartOfSpeech"]=="n"&&w["actualSourceRole"]!="modifier").filter_map(|w|bounds(&s.text,&w["actualOriginalRoleSpan"]).map(|span|(span,w))).collect::<Vec<_>>();
 if artifact.is_empty(){return Ok(None);}
 // Exact acquired noun roles, not an incidental mention elsewhere in
 // the objective, select additional editable conventional representations.
 let mut formats=BTreeSet::<String>::new();for(_,witness)in &artifact{if witness["sharedOriginalLexicalConceptIds"].as_array().is_none_or(|v|v.is_empty()){continue;}match witness["nativeOntologyConcept"].as_str(){Some("spreadsheet"|"workbook")=>{formats.insert("xlsx".into());},Some("presentation"|"slideshow")=>{formats.insert("pptx".into());},_=>{}}}
 let Some(clause)=contract["candidateObligations"].as_array().into_iter().flatten().find(|r|r["clauseId"]==scope["originalClauseId"])else{return Ok(None);};
 let mut topics=BTreeMap::<(usize,usize),Value>::new();
 for role in clause["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|r["role"].as_str().is_some_and(|p|p!="subject"&&!p.starts_with("nsubj"))){
  let Some((a,b))=bounds(&s.text,&role["originalSpan"])else{continue;};
  for token in contract["sourceTokens"].as_array().into_iter().flatten(){
   let Some((x,y))=bounds(&s.text,&token["originalSpan"])else{continue;};
   if x<a||y>b||artifact.iter().any(|((p,q),_)|x>=*p&&y<=*q)||!matches!(token["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"ADJ"|"NUM")){continue;}
   // Format and content are distinct original grammatical roles. Every
   // unrecognized modifier remains an explicit objective obligation.
   topics.entry((x,y)).or_insert(json!({"actualOriginalSpan":[x,y],"actualOriginalTopicText":&s.text[x..y],"actualOriginalRole":role["role"],"actualOriginalToken":token}));
  }
 }
 Ok(Some(json!({"actualOriginalRequestContract":contract,"actualAuthoringOperation":request,"actualOriginalArtifactRoles":artifact.iter().map(|(span,row)|json!({"span":[span.0,span.1],"witness":row})).collect::<Vec<_>>(),
 "actualRequestedEditableOfficeFormats":formats,"actualCandidateContentRoles":topics.into_values().collect::<Vec<_>>(),"actualOriginalModifierObligations":scope["actualOriginalModifierObligations"],"actualResponseLanguage":language,"actualSourceScopeOnly":true,"externalEffectsAuthorized":false})))
}
#[derive(Clone)]struct Paragraph{begin:usize,end:usize,heading:Option<(String,usize,usize)>,role_phrases:BTreeSet<String>,witnesses:Vec<Value>,topic_matches:Vec<usize>,semantic_topic_witnesses:Vec<Value>}
fn paragraphs(text:&str)->Vec<Paragraph>{
 let mut rows=Vec::new();let mut at=0;let mut pending=None;let mut heading=None::<(String,usize,usize)>;
 let emit=|rows:&mut Vec<Paragraph>,start:usize,end:usize,heading:&Option<(String,usize,usize)>|{
   let raw=&text[start..end];let trimmed=raw.trim();if trimmed.is_empty(){return;}
   let a=start+raw.find(trimmed).unwrap_or(0);let b=a+trimmed.len();
   rows.push(Paragraph{begin:a,end:b,heading:heading.clone(),role_phrases:BTreeSet::new(),witnesses:vec![],topic_matches:vec![],semantic_topic_witnesses:vec![]});
 };
 for line in text.split_inclusive('\n'){
  let page=line.trim();
  // Only actual source markup decides section hierarchy. Unmarked body
  // remains a paragraph; visual style or section meaning is not invented.
  let marked=page.strip_prefix('#').and_then(|v|{let v=v.trim_start_matches('#');v.starts_with(' ').then(||v.trim())}).filter(|v|!v.is_empty());
  if page.is_empty()||marked.is_some(){if let Some(start)=pending.take(){emit(&mut rows,start,at,&heading);}if let Some(title)=marked{let start=at+line.find(title).unwrap_or(0);heading=Some((title.to_owned(),start,start+title.len()));}}
  else if pending.is_none(){pending=Some(at);}
  at+=line.len();
 }
 if let Some(start)=pending{emit(&mut rows,start,text.len(),&heading);}
 rows
}
fn block(kind:&str,text:impl Into<String>)->Value{json!({"kind":kind,"text":text.into()})}
fn heading(level:u64,text:impl Into<String>)->Value{json!({"kind":"heading","level":level,"text":text.into()})}
fn identity(s:&Interaction,docs:&[(&str,&str,String,&str)])->Result<String,String>{
 digest("control.original-source-document-inventory",&json!([s.source,sha(&s.text),docs.iter().map(|(root,hash,scope,_)|json!([root,hash,scope])).collect::<Vec<_>>()]))
}
fn derive(s:&Interaction,request:&Value,docs:&[(&str,&str,String,&str)],grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);
 let source_extent=docs.iter().map(|r|r.3.len()as u64).fold(0u64,u64::saturating_add);
 if source_extent.saturating_mul(12)>memory{return Err(format!("E_RESOURCE: source-native editable document material memory needs {} bytes",source_extent.saturating_mul(12)));}
 let topics=request["actualCandidateContentRoles"].as_array().cloned().unwrap_or_default();
 let terms=topics.iter().map(|r|normalized(r["actualOriginalTopicText"].as_str().unwrap_or(""))).collect::<Vec<_>>();
 let required=source_extent.saturating_mul(3u64.saturating_add(terms.len()as u64)).saturating_add(s.knowledge.bases.len()as u64).saturating_add(256);
 if work<required{return Ok(json!({"state":"suspended","minimumWork":required}));}work-=required;
 let mut proof_extent=0u64;let mut discourse=Vec::<Vec<Paragraph>>::new();for (_,_,_,text) in docs{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source document composition".into());}discourse.push(paragraphs(text));}
 let source_index=docs.iter().enumerate().map(|(i,d)|(d.0,i)).collect::<BTreeMap<_,_>>();
 // Semantic role relevance, including acquired cross-language concepts,
 // extends literal topic matching without making a source claim true.
 let mandatory_copy=source_extent.saturating_add(discourse.iter().map(|rows|rows.len()as u64*64).sum::<u64>());
 let available_semantic_work=work.saturating_sub(mandatory_copy);
 let mut matcher=if topics.is_empty()||available_semantic_work==0{None}else{match super::super::source_native_goal_role_relevance::Matcher::acquire_scoped(&s.text,request["actualResponseLanguage"].as_str(),memory/2,available_semantic_work/3,c){
  Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_UNSUPPORTED")=>None,Err(e)=>return Err(e)
 }};
 // Reopen actual scoped source relations, preserving every attached
 // participant name and original clause span. They can support selection
 // and organization, not an assertion that the source claim is true.
 for fact in &s.knowledge.bases{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source document relations".into());}
  if fact.atom.predicate!="source_attributed_scoped_clause"||!fact.valid.contains(s.time){continue;}
  let Some(root)=fact.atom.arguments.first().and_then(Value::as_str)else{continue;};let Some(&i)=source_index.get(root)else{continue;};
  let Some(pin)=s.evidence.exact_attributed_document_clause(fact)?else{continue;};
  let Some((a,b))=bounds(docs[i].3,&pin["actualOriginalDocumentClauseSpan"])else{continue;};
  let rows=&mut discourse[i];let p=rows.partition_point(|p|p.end<=a);let Some(row)=rows.get_mut(p).filter(|p|p.begin<=a&&b<=p.end)else{continue;};
  let Some(body)=fact.atom.arguments.get(1)else{continue;};
  for role in body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){
    if let Some(phrase)=role["actualOriginalRolePhrase"].as_str().filter(|v|!v.trim().is_empty()){
      let phrase=normalized(phrase);if !phrase.is_empty(){row.role_phrases.insert(phrase);}
    }
  }
  proof_extent=proof_extent.saturating_add(super::json_wire_extent(&pin).saturating_mul(8));if proof_extent.saturating_add(source_extent.saturating_mul(12))>memory{return Err(format!("E_RESOURCE: native source document relation witness memory needs {} bytes",proof_extent.saturating_add(source_extent.saturating_mul(12))));}
  if let Some(matcher)=matcher.as_mut(){
   match matcher.attributed_clause(body,c){
    Ok(Some(matches))=>for witness in matches["actualOriginalRoleMeaningCandidates"].as_array().into_iter().flatten(){
     if witness["unambiguousOriginalLexicalConceptAgreement"]!=true||witness["actualMatchedOriginalSourceRoleAlternatives"].as_array().is_none_or(|v|v.len()!=1){continue;}
     if let Some(i)=topics.iter().position(|topic|topic["actualOriginalSpan"]==witness["actualOriginalGoalRoleSpan"]){
      let mapped=json!({"actualOriginalTopicOrdinal":i,"actualOriginalSourceClauseWitness":pin,"actualOriginalAcquiredTopicConceptWitness":witness,"actualSameParticipantIdentityNotEstablished":true});
      let bytes=super::json_wire_extent(&mapped).saturating_mul(8);if proof_extent.saturating_add(bytes).saturating_add(source_extent.saturating_mul(12))>memory{continue;}
      proof_extent=proof_extent.saturating_add(bytes);if !row.topic_matches.contains(&i){row.topic_matches.push(i);}row.semantic_topic_witnesses.push(mapped);
     }
    },Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_UNSUPPORTED")=>{},Err(e)=>return Err(e),
   }
  }
  row.witnesses.push(pin);
 }
 work=work.saturating_sub(matcher.as_ref().map_or(0,|m|m.used()));
 let mut selected=Vec::new();let mut unresolved=Vec::new();let mut role_coverage=BTreeSet::<usize>::new();let mut source_inventory=Vec::new();let mut linked_roles=vec![BTreeSet::<String>::new();docs.len()];
 for (i,rows) in discourse.iter_mut().enumerate(){for row in rows{
   let norm=normalized(&docs[i].3[row.begin..row.end]);row.topic_matches.extend(terms.iter().enumerate().filter(|(_,term)|contains_term(&norm,term)).map(|(j,_)|j));row.topic_matches.sort_unstable();row.topic_matches.dedup();
   if topics.is_empty()||!row.topic_matches.is_empty(){role_coverage.extend(row.topic_matches.iter().copied());linked_roles[i].extend(row.role_phrases.iter().cloned());}
 }}
 let source_title=discourse.iter().flatten().find_map(|p|p.heading.as_ref().map(|(title,_,_)|title.clone()));
 let title=if role_coverage.is_empty(){source_title.unwrap_or_else(||s.text.trim().to_owned())}else{
    role_coverage.iter().filter_map(|i|topics.get(*i).and_then(|r|r["actualOriginalTopicText"].as_str())).collect::<Vec<_>>().join(" ")
 };
 let mut blocks=vec![block("title",title),block("subtitle",match request["actualResponseLanguage"].as_str(){Some("fr")=>"Document de travail fondé sur les sources sélectionnées",Some("de")=>"Arbeitsdokument aus den ausgewählten Quellen",Some("ja")=>"選択した原資料に基づく文書案",_=>"Working document based on the selected original material"})];
 let has_grounded_topic=topics.is_empty()||!role_coverage.is_empty();
 // A single dependency extension is from actual role membership of a
 // directly selected passage; no transitive lexical drift through an
 // arbitrary common word. Same-role context is attributed, not merged.
 for (i,((root,hash,scope,text),rows)) in docs.iter().zip(&discourse).enumerate(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source document sections".into());}
    let mut previous_heading=None::<(String,usize,usize)>;let mut heading_index=None::<usize>;let start=selected.len();
    let mut numbered=false;
    for (j,p) in rows.iter().enumerate(){
       let raw=&text[p.begin..p.end];let direct=topics.is_empty()||!p.topic_matches.is_empty();
       let role_link=has_grounded_topic&&!p.role_phrases.is_disjoint(&linked_roles[i]);
       if !direct&&!role_link{continue;}
       let consume=raw.len()as u64+64; if consume>work{return Ok(json!({"state":"suspended","minimumWork":required.saturating_add(source_extent.saturating_mul(2)).saturating_add(consume)}));}work-=consume;
       if !numbered{blocks.push(heading(1,format!("S{} · {}",i+1,match request["actualResponseLanguage"].as_str(){Some("fr")=>"Source sélectionnée",Some("de")=>"Ausgewählte Quelle",Some("ja")=>"選択した資料",_=>"Selected source"})));numbered=true;}
       if p.heading!=previous_heading{heading_index=None;if let Some((title,_,_))=&p.heading{heading_index=Some(blocks.len());blocks.push(heading(2,title.clone()));}previous_heading=p.heading.clone();}
       let reference=format!("[S{}:{}]",i+1,j+1);let block_index=blocks.len();
       blocks.push(block("quote",format!("{reference} {raw}")));
       selected.push(json!({"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":hash,"actualOriginalSourceScopeDigest":scope,"actualOriginalByteSpan":[p.begin,p.end],"actualOriginalTextSha256":sha(raw),"actualDocumentBlockIndex":block_index,"actualCitation":reference,
       "actualOriginalHeading":p.heading.as_ref().map(|(title,a,b)|json!({"actualOriginalTitle":title,"actualOriginalHeadingByteSpan":[a,b],"actualDocumentHeadingBlockIndex":heading_index})),"actualDirectRequestedRoleMatch":direct,"actualLinkedSourceRolePhrase":role_link,"actualParticipantIdentityEstablished":false,"actualExactNativeClauseWitnesses":p.witnesses,"actualOriginalSemanticTopicRelevanceWitnesses":p.semantic_topic_witnesses,"sourceTruthIndependentlyEstablished":false}));
    }
    source_inventory.push(json!({"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":hash,"actualOriginalSourceScopeDigest":scope,"actualOriginalParagraphCount":rows.len(),"actualSelectedParagraphCount":selected.len()-start,"actualOriginalSourceNotCompletelyReproduced":selected.len()-start<rows.len()}));
 }
 for (i,r) in topics.iter().enumerate(){if !role_coverage.contains(&i){unresolved.push(r.clone());}}
 let language=request["actualResponseLanguage"].as_str().unwrap_or("en");
 let synthesis=meaning::compose(s,&selected,&mut blocks,language,grant,work,c)?;
 let title=match request["actualResponseLanguage"].as_str(){Some("fr")=>"Sources et portée",Some("de")=>"Quellen und Umfang",Some("ja")=>"原資料と範囲",_=>"Sources and scope"};blocks.push(heading(1,title));
 for (i,row) in source_inventory.iter().enumerate(){blocks.push(block("paragraph",format!("S{} · {} · SHA-256 {}",i+1,row["actualOriginalSourceRoot"].as_str().unwrap_or(""),row["actualOriginalSourceSha256"].as_str().unwrap_or(""))));}
 if !unresolved.is_empty(){let label=match request["actualResponseLanguage"].as_str(){Some("fr")=>"Éléments demandés non établis par les sources",Some("de")=>"Nicht belegte angeforderte Inhalte",Some("ja")=>"原資料で確認できない要求内容",_=>"Requested content not established in the selected material"};blocks.push(heading(2,label));for role in &unresolved{blocks.push(block("paragraph",role["actualOriginalTopicText"].as_str().unwrap_or("").to_owned()));}}
 let body=json!({"schema":PLAN,"originalSource":s.source,"originalObjectiveSha256":sha(&s.text),"originalSourceInventoryDigest":identity(s,docs)?,"originalRequest":request,"actualOriginalSourceInventory":source_inventory,"actualSelectedOriginalPassages":selected,
 "actualUnresolvedRequestedContentRoles":unresolved,"actualOriginalSourceSemanticFindings":synthesis,"document":{"schema":"asterion.document/1","blocks":blocks},"actualDocumentSectionsDerivedFromOriginalMaterial":true,"actualOriginalContentNotInvented":true,
 "independentProfessionalQualityEstablished":false,"actualOriginalObjectiveFulfillmentEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(json!({"state":"planned","body":body,"digest":digest("control.source-document-authoring-plan",&body)?}))
}
fn validate(s:&Interaction,record:&Value,docs:&[(&str,&str,String,&str)])->Result<bool,String>{
 let b=&record["body"];if b["schema"]!=PLAN||b["originalSource"]!=s.source||b["originalObjectiveSha256"]!=sha(&s.text)||b["originalSourceInventoryDigest"]!=identity(s,docs)?||record["digest"]!=digest("control.source-document-authoring-plan",b)?||b["externalEffectsAuthorized"]!=false{return Ok(false);}
 let source=docs.iter().map(|r|(r.0,r)).collect::<BTreeMap<_,_>>();let Some(blocks)=b["document"]["blocks"].as_array()else{return Ok(false);};
 let facts=s.knowledge.bases.iter().map(|f|(f.id.as_str(),f)).collect::<BTreeMap<_,_>>();let topics=b["originalRequest"]["actualCandidateContentRoles"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 for row in b["actualSelectedOriginalPassages"].as_array().into_iter().flatten(){
    let Some(doc)=row["actualOriginalSourceRoot"].as_str().and_then(|v|source.get(v).copied())else{return Ok(false);};
    let Some((a,z))=bounds(doc.3,&row["actualOriginalByteSpan"])else{return Ok(false);};let text=&doc.3[a..z];
    let Some(block)=row["actualDocumentBlockIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).and_then(|v|blocks.get(v))else{return Ok(false);};
    if row["actualOriginalSourceSha256"]!=doc.1||row["actualOriginalSourceScopeDigest"]!=doc.2||row["actualOriginalTextSha256"]!=sha(text)||block["kind"]!="quote"||block["text"]!=format!("{} {text}",row["actualCitation"].as_str().unwrap_or("")){return Ok(false);}
    for mapping in row["actualOriginalSemanticTopicRelevanceWitnesses"].as_array().into_iter().flatten(){
        let pin=&mapping["actualOriginalSourceClauseWitness"];let lexical=&mapping["actualOriginalAcquiredTopicConceptWitness"];
        let Some(topic)=mapping["actualOriginalTopicOrdinal"].as_u64().and_then(|v|usize::try_from(v).ok()).and_then(|i|topics.get(i))else{return Ok(false);};
        let Some(fact)=pin["actualOriginalFactId"].as_str().and_then(|id|facts.get(id).copied())else{return Ok(false);};
        if !fact.valid.contains(s.time)||s.evidence.exact_attributed_document_clause(fact)?.as_ref()!=Some(pin)||
            !row["actualExactNativeClauseWitnesses"].as_array().is_some_and(|v|v.contains(pin))||
            pin["actualSourceRoot"]!=doc.0||pin["actualOriginalDocumentSha256"]!=doc.1||
            !bounds(doc.3,&pin["actualOriginalDocumentClauseSpan"]).is_some_and(|(x,y)|a<=x&&y<=z)||
            lexical["actualOriginalGoalRoleSpan"]!=topic["actualOriginalSpan"]||
            bounds(&s.text,&topic["actualOriginalSpan"]).and_then(|(x,y)|s.text.get(x..y))!=lexical["exactOriginalGoalRoleText"].as_str()||
            lexical["unambiguousOriginalLexicalConceptAgreement"]!=true||
            lexical["actualOriginalSharedConceptWitnesses"].as_array().is_none_or(|v|v.len()!=1)||
            mapping["actualSameParticipantIdentityNotEstablished"]!=true{return Ok(false);}
        let Some(body)=fact.atom.arguments.get(1)else{return Ok(false);};
        let Some([role])=lexical["actualMatchedOriginalSourceRoleAlternatives"].as_array().map(Vec::as_slice)else{return Ok(false);};
        let term=normalized(lexical["actualOriginalServiceFieldLabelTerm"].as_str().unwrap_or(""));
        if !contains_term(&normalized(role["actualOriginalSourceRoleText"].as_str().unwrap_or("")),&term){return Ok(false);}
        let exact_role=if role["actualOriginalSourceStructuralRole"]=="predicate"{
            role["actualOriginalSourceRoleSpan"]==body["actualOriginalPredicateSpan"]&&role["actualOriginalSourceRoleText"]==body["actualOriginalPredicateSurface"]
        }else{body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten().any(|r|r["role"]==role["actualOriginalSourceStructuralRole"]&&r["actualOriginalRoleHeadSpan"]==role["actualOriginalSourceRoleSpan"]&&r["actualOriginalRolePhrase"]==role["actualOriginalSourceRoleText"])};
        if !exact_role{return Ok(false);}
    }
    if let Some(h)=row.get("actualOriginalHeading").filter(|v|v.is_object()){
        let Some((a,z))=bounds(doc.3,&h["actualOriginalHeadingByteSpan"])else{return Ok(false);};let title=&doc.3[a..z];
        let Some(block)=h["actualDocumentHeadingBlockIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).and_then(|v|blocks.get(v))else{return Ok(false);};
        if h["actualOriginalTitle"]!=title||block["kind"]!="heading"||block["text"]!=title{return Ok(false);}
    }
 }
 if !meaning::validate(s,b["actualSelectedOriginalPassages"].as_array().map(Vec::as_slice).unwrap_or(&[]),blocks,b["originalRequest"]["actualResponseLanguage"].as_str().unwrap_or("en"),&b["actualOriginalSourceSemanticFindings"])?{return Ok(false);}
 Ok(true)
}
fn markdown(blocks:&[Value])->String{
 let mut docs=String::new();for b in blocks{
   let text=b["text"].as_str().unwrap_or("").replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;");
   match b["kind"].as_str(){Some("title")=>docs.push_str(&format!("# {text}")),Some("heading")=>docs.push_str(&format!("{} {text}","#".repeat(b["level"].as_u64().unwrap_or(1)as usize+1))),
      Some("quote")=>for line in text.lines(){docs.push_str("> ");docs.push_str(line);docs.push('\n');},_=>docs.push_str(&text)}
   docs.push_str("\n\n");
 }docs
}
pub(super) fn attempt(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let resuming=s.phase=="integration-document-report"&&s.answers["actualSourceDocumentAuthoringIntent"].is_object();
 if !resuming&&(s.phase=="integration-document-report"||!s.evidence.has_original_document_scope()){return Ok(false);}
 let original=if resuming{s.answers["actualSourceDocumentAuthoringIntent"].clone()}else{let Some(v)=intent(s,grant,c)?else{return Ok(false);};v};
 if let Some(language)=original["actualResponseLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")){s.language=language.to_owned();}
 let docs=s.evidence.explanatory_prose_document_refs()?;if docs.is_empty(){if resuming{return Err("E_SOURCE: selected original document material no longer present".into());}return Ok(false);}
 let plan=if resuming&&s.pending.as_ref().is_some_and(|v|v["body"]["schema"]==PLAN){s.pending.as_ref().unwrap().clone()}else{derive(s,&original,&docs,grant,c)?};
 if plan["state"]=="suspended"{
    let requested=plan["minimumWork"].as_u64().unwrap_or(1);
    s.answers=json!({"status":"original-native-document-resource-suspended","actualSourceDocumentAuthoringIntent":original,"externalEffectsAuthorized":false});
    s.phase="integration-document-report".into();s.blocker=json!({"kind":"primitive-grant","requestedWorkspaceWork":requested,"requestedPrimitiveWork":requested,"renewableByPrimitiveGrant":true});return Ok(true);
 }
 if !validate(s,&plan,&docs)?{return Err("E_INTEGRITY: original native document section/source correspondence changed".into());}
 let document=&plan["body"]["document"];let blocks=document["blocks"].as_array().ok_or("E_INTEGRITY: actual document block model")?;
 let (text_bytes,paragraph_count,xml_extent)=super::super::integration_report::block_extent(blocks);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["primitiveWork"].as_u64().or_else(||grant["work"].as_u64()).unwrap_or(0);
 let mut required=text_bytes.saturating_mul(2).saturating_add(xml_extent.saturating_mul(12)).saturating_add(blocks.len()as u64);
 let mut resident=super::interaction_admission_extent(s)?.saturating_mul(8).saturating_add(super::json_wire_extent(&plan).saturating_mul(8));
 let formats=original["actualRequestedEditableOfficeFormats"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|matches!(*v,"xlsx"|"pptx")).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut office_projection=Value::Null;let mut office=None;let mut office_scratch=0u64;
 if !formats.is_empty(){match super::super::integration_office::prepare_document(&plan,&formats,memory.saturating_sub(resident),c){
  Ok((prepared,projection))=>{required=required.saturating_add(prepared.required_work);resident=resident.saturating_add(prepared.retained_bytes.saturating_mul(2)).saturating_add(super::json_wire_extent(&projection).saturating_mul(8));office_scratch=prepared.retained_bytes.saturating_mul(3);office_projection=projection;office=Some(prepared);},
  Err(e) if e.starts_with("E_RESOURCE")=>{s.answers=json!({"status":"original-native-document-resource-suspended","actualSourceDocumentAuthoringIntent":original,"externalEffectsAuthorized":false});s.pending=Some(plan);s.phase="integration-document-report".into();s.blocker=json!({"kind":"memory-grant","detail":e,"minimumMemoryBytes":memory.saturating_mul(2),"actualVerifiedNativeCompositionRetained":true});return Ok(true);},Err(e)=>return Err(e)
 }}
 let minimum_memory=resident.saturating_add(xml_extent.saturating_mul(12)).saturating_add(office_scratch);if minimum_memory>memory{
    s.answers=json!({"status":"original-native-document-resource-suspended","actualSourceDocumentAuthoringIntent":original,"externalEffectsAuthorized":false});
    s.pending=Some(plan);s.phase="integration-document-report".into();s.blocker=json!({"kind":"memory-grant","minimumMemoryBytes":minimum_memory});return Ok(true);
 }
 if work<required{
    s.answers=json!({"status":"original-native-document-resource-suspended","actualSourceDocumentAuthoringIntent":original,"externalEffectsAuthorized":false});
    s.pending=Some(plan);s.phase="integration-document-report".into();s.blocker=json!({"kind":"primitive-grant","requestedPrimitiveWork":required,"requestedWorkspaceWork":required,"actualVerifiedNativeCompositionRetained":true,"renewableByPrimitiveGrant":true});return Ok(true);
 }
 let program=json!({"schema":"asterion.codec/1","format":"docx","input":"document","maximumTextBytes":text_bytes.max(1),"maximumParagraphs":paragraph_count.max(1),"maximumOutputBytes":xml_extent.max(1)});
 let mut budget=asterion_store::owned_inference::Budget::new(memory.saturating_sub(resident),work);
 let encoded=asterion_store::owned_codec::encode(&program,&json!({"document":document}),&mut budget,c).map_err(|e|e.to_string())?;
 let md=markdown(blocks);let mut artifacts=vec![json!({"filename":"source-document.docx","mime":encoded["mime"],"sha256":encoded["sha256"],"bytes":encoded["bytes"]["nativeBytes"]}),json!({"filename":"source-document.md","mime":"text/markdown","sha256":sha(&md),"source":md})];
 if let Some(prepared)=office{artifacts.extend(super::super::integration_office::encode_prepared(prepared,&mut budget,c)?);}
 let office_receipt=if formats.is_empty(){Value::Null}else{let body=json!({"actualOriginalDocumentPlanSha256":plan["digest"],"actualRequestedFormats":formats,"actualOriginalOfficeProjection":office_projection,"actualEncodedArtifactDigests":artifacts.iter().skip(2).map(|a|json!([a["filename"],a["sha256"]])).collect::<Vec<_>>(),"actualRenderedArtifactInspected":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});json!({"body":body,"digest":digest("control.source-original-office-projection",&body)?})};
 let candidate=json!({"schema":"asterion.control.source-evidence-document/1","state":"native-document-created","originalObjective":s.text,"sourceRoot":s.source,"document":document,"actualOriginalAuthoringPlan":plan,
 "actualConventionalDocumentEncoded":true,"actualEditableOfficeArtifactsEncoded":!formats.is_empty(),"actualOriginalSourceOfficeProjection":office_receipt,"sourceReceiptDigests":docs.iter().map(|r|r.1).collect::<Vec<_>>(),
 "generatedArtifacts":artifacts,
 "actualCompleteOriginalObjectiveFulfillmentEstablished":false,"independentProfessionalQualityEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let count=plan["body"]["actualSelectedOriginalPassages"].as_array().map_or(0,Vec::len);let missing=plan["body"]["actualUnresolvedRequestedContentRoles"].as_array().map_or(0,Vec::len);
 let findings=plan["body"]["actualOriginalSourceSemanticFindings"]["rows"].as_array().map_or(0,Vec::len);
 let language=original["actualResponseLanguage"].as_str().unwrap_or("en").to_owned();
 let mut response=match language.as_str(){ "fr"=>format!("J’ai créé un document Word modifiable et une version Markdown à partir de {count} passages originaux cités. {missing} rôles de contenu restent non établis. Le document reste un brouillon non publié."),
 "de"=>format!("Ein bearbeitbarer Word-Entwurf und eine Markdown-Version enthalten {count} zitierte Originalabschnitte. {missing} Inhaltsrollen sind nicht belegt. Der Entwurf wurde nicht veröffentlicht."),
 "ja"=>format!("原資料の{count}箇所を引用した編集可能なWord文書とMarkdown文書を作成しました。未確認の内容範囲は{missing}件です。公開していません。"),
 _=>format!("I created an editable Word draft and Markdown version from {count} cited original passages. {missing} requested content roles remain unestablished. The draft has not been published.")};
 if findings>0{response.push_str(&match language.as_str(){"fr"=>format!(" La synthèse contient aussi {findings} affirmations reformulées et attribuées à leurs sources."),"de"=>format!(" Hinzu kommen {findings} umformulierte, den Originalquellen zugeordnete Aussagen."),"ja"=>format!(" 原資料に帰属する{findings}件の要点も含まれます。"),_=>format!(" It also contains {findings} reformulated, source-attributed findings.")});}
 if !formats.is_empty(){let names=formats.iter().map(|v|if v=="xlsx"{"XLSX"}else{"PPTX"}).collect::<Vec<_>>().join(", ");response.push_str(&match language.as_str(){"fr"=>format!(" Versions modifiables créées : {names}. La mise en page n’a pas été inspectée."),"de"=>format!(" Bearbeitbare Ausgabeformate erstellt: {names}. Das Layout wurde nicht geprüft."),"ja"=>format!(" 編集可能な形式 {names} も作成しました。レイアウトは検査していません。"),_=>format!(" I also created editable {names} output from the exact selected material. I haven't inspected the rendered layout.")});}
 s.language=language;s.meaning=json!({"act":"construct-original-native-document","composition":"original-source-document-composition/1","utteranceSource":s.source,"actualOriginalAuthoringIntent":original,"operandSources":docs.iter().map(|r|r.0).collect::<Vec<_>>(),"externalEffectsAuthorized":false});
 s.answers=json!({"status":"original-native-document-created","candidate":candidate,"actualOriginalObjectiveFulfillmentEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":response,"basis":"actual-original-source-document-office-codec"}));s.pending=None;s.blocker=Value::Null;s.phase="done".into();
 experience(s,"integration.original-document-source-composition",budget.work,None,Value::Null);Ok(true)
}

/// Verify that the actual source-native editable draft exists and is still
/// bound to the exact selected material. This is artifact availability, not
/// independent quality, completeness or authorization.
pub(super) fn verified_candidate(s:&Interaction)->bool{
 let v=&s.answers["candidate"];if v["schema"]!="asterion.control.source-evidence-document/1"||v["state"]!="native-document-created"||v["sourceRoot"]!=s.source||
    v["originalObjective"]!=s.text||v["publicationAuthorized"]!=false||v["externalEffectsAuthorized"]!=false||v["actualConventionalDocumentEncoded"]!=true{return false;}
 let Ok(docs)=s.evidence.explanatory_prose_document_refs()else{return false;};let plan=&v["actualOriginalAuthoringPlan"];
 if !validate(s,plan,&docs).unwrap_or(false)||v["document"]!=plan["body"]["document"]{return false;}
 let Some(blocks)=v["document"]["blocks"].as_array()else{return false;};let Some(artifacts)=v["generatedArtifacts"].as_array()else{return false;};
 let [doc,md,extra @ ..]=artifacts.as_slice()else{return false;};if doc["filename"]!="source-document.docx"||md["filename"]!="source-document.md"||doc["mime"]!="application/vnd.openxmlformats-officedocument.wordprocessingml.document"||md["mime"]!="text/markdown"{return false;}
 let text=markdown(blocks);if md["source"]!=text||md["sha256"]!=sha(&text){return false;}
 fn zip_pin(artifact:&Value)->bool{let Some(bytes)=artifact["bytes"].as_array().filter(|v|v.len()>=4)else{return false;};if bytes[0]!=80||bytes[1]!=75||bytes[2]!=3||bytes[3]!=4{return false;}use sha2::{Digest,Sha256};let mut hash=Sha256::new();for b in bytes{let Some(byte)=b.as_u64().and_then(|v|u8::try_from(v).ok())else{return false;};hash.update([byte]);}artifact["sha256"]==format!("{:x}",hash.finalize())}
 if !zip_pin(doc){return false;}let formats=plan["body"]["originalRequest"]["actualRequestedEditableOfficeFormats"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if formats.is_empty(){return extra.is_empty();}if extra.len()!=formats.len()||v["actualEditableOfficeArtifactsEncoded"]!=true{return false;}
 let receipt=&v["actualOriginalSourceOfficeProjection"];let b=&receipt["body"];if receipt["digest"].as_str()!=digest("control.source-original-office-projection",b).ok().as_deref()||b["actualOriginalDocumentPlanSha256"]!=plan["digest"]||b["actualRequestedFormats"]!=json!(formats)||b["actualEncodedArtifactDigests"]!=json!(extra.iter().map(|a|json!([a["filename"],a["sha256"]])).collect::<Vec<_>>())||b["externalEffectsAuthorized"]!=false||b["publicationAuthorized"]!=false{return false;}
 let mut seen=BTreeSet::new();for a in extra{let format=match(a["filename"].as_str(),a["mime"].as_str()){(Some("source-workbook.xlsx"),Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))=>"xlsx",(Some("source-presentation.pptx"),Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"))=>"pptx",_=>return false};if !formats.contains(format)||!seen.insert(format)||!zip_pin(a){return false;}}
 if formats.contains("xlsx")&&b["actualOriginalOfficeProjection"]["xlsx"]["actualExactOriginalDocumentBlockCount"]!=json!(blocks.len()){return false;}
 if formats.contains("pptx"){let layout=&b["actualOriginalOfficeProjection"]["pptx"];let Some(rows)=layout["actualSourceBlockFragments"].as_array()else{return false;};let mut ends=vec![0usize;blocks.len()];for row in rows{let Some(i)=row["blockIndex"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|i|*i<blocks.len())else{return false;};let text=blocks[i]["text"].as_str().unwrap_or("");let Some((a,z))=bounds(text,&row["byteSpan"])else{return false;};if a!=ends[i]||row["originalTextSha256"]!=sha(&text[a..z]){return false;}ends[i]=z;}if blocks.iter().zip(ends).any(|(block,end)|block["text"].as_str().is_none_or(|text|text.len()!=end)){return false;}}
 seen==formats
}
