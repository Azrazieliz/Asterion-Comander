//! Original multimodal role concept alignment for the exact owner clause.
//! The existing native complete lexical and nominal-dependency alignment is
//! reused for source cues and conditional learned role proposals. Ambiguous
//! lexical overlap may prioritize inspection, never establish a referent.
use super::*;
use crate::cognition::workspace::visual_context_graph::SourceRoleConceptAligner;
#[derive(Clone)]struct SourceRole{id:String,label:String,witness:Value,languages:Vec<String>}
#[derive(Clone)]struct RequestRole{raw:String,lexical:String,argument:String,witness:Value}
fn source_languages(o:&Value,authority:&str)->Vec<String>{
 let actual=o["sourceAttributes"].as_array().into_iter().flatten().filter_map(|a|a["actualOriginalSourceLanguage"].as_str()).filter(|x|matches!(*x,"en"|"fr"|"de"|"ja")).map(str::to_owned).collect::<BTreeSet<_>>();
 if !actual.is_empty(){return actual.into_iter().collect();}if authority.contains("class-hypothesis")||authority.contains("model-semantic")||authority.contains("crop-conditional-phrase"){return vec!["en".into()];}vec![]
}
fn source_candidates(scene:&Value)->Vec<SourceRole>{
 let mut out=Vec::new();let mut seen=BTreeSet::<String>::new();for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){if !valid(o)||crate::cognition::workspace::visual_context_graph::source_identity_is_prose_content(o){continue;}
  for q in o["sourceCues"].as_array().into_iter().flatten(){if !crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,q)||q["sourceFacts"].as_array().is_none_or(|a|a.is_empty()){continue;}let Some(t)=q["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};let authority=q["authority"].as_str().unwrap_or("");let w=json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceCue":q});let pin=asterion_store::persistence::hash(w.to_string().as_bytes());if seen.insert(pin){out.push(SourceRole{id:id.clone(),label:t.into(),witness:w,languages:source_languages(o,authority)});}}
 }
 for q in scene["conceptCandidates"].as_array().into_iter().flatten(){let(Some(id),Some(t),Some(auth))=(q["occurrence"].as_str(),q["phrase"].as_str(),q["authority"].as_str())else{continue;};let o=&scene["occurrences"][id];if !valid(o)||q["sourceFacts"].as_array().is_none_or(|a|a.is_empty())||auth=="conditional-native-learned-original-source-property-value"{continue;}
  // Exact original source role/class hypotheses, including independently
  // acquired structural or cross-source roles, remain conditional.
  if !auth.contains("class-hypothesis")&&!auth.contains("crop-conditional-phrase")&&!auth.contains("conditional-phrase-hypothesis")&&!auth.contains("learned-corresponding-role")&&!auth.contains("validated-structural-role")&&!auth.contains("structural-glyph-role-reference")&&!auth.contains("source-symbol-attachment-role")&&!auth.contains("text-and-structural-region-association")&&q["qualifiedPriorReference"].as_str().is_none(){continue;}
  let w=json!({"actualOriginalSourceOccurrenceId":id,"actualConditionalSourceRoleCandidate":q});let pin=asterion_store::persistence::hash(w.to_string().as_bytes());if seen.insert(pin){out.push(SourceRole{id:id.into(),label:t.into(),witness:w,languages:source_languages(o,auth)});}
 }
 let focus=scene["objectiveInterpretation"]["selectedOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();out.sort_by_key(|r|std::cmp::Reverse(focus.contains(r.id.as_str())));out
}
fn determiner(t:&Value)->bool{t["partOfSpeech"]=="DET"&&t["observedStructuralTag"].as_str().is_some_and(|tag|(tag.contains("Definite=Def")||tag.contains("Definite=Ind"))&&!tag.contains("PronType=Tot")&&!tag.contains("PronType=Neg")&&!tag.contains("PronType=Dem")&&!tag.contains("Poss=Yes")&&!tag.contains("PronType=Prs"))}
/// Strip only an originally acquired ordinary article. Every lexical
/// modifier, connector, quantifier and understood nominal dependency is
/// otherwise retained; no standalone inferred head replaces its phrase.
fn role(s:&Interaction,cl:&Clause,tokens:&[Value],a:usize,b:usize,argument:Option<&str>,original:&Value)->Option<RequestRole>{
 if a<cl.start||b>cl.end||a>=b{return None;}let raw=s.text.get(a..b)?;let mut lexical=tokens.iter().filter_map(|t|{let(x,y)=span(&t["originalSpan"])?;let actual=s.text.get(x..y)?;(x>=a&&y<=b&&t["originalText"]==actual).then_some((x,y,t))}).collect::<Vec<_>>();lexical.sort_by_key(|r|r.0);
 if lexical.is_empty()||!lexical.iter().any(|r|matches!(r.2["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))){return None;}let mut at=a;for(x,y,_)in &lexical{if *x<at||!s.text.get(at..*x)?.chars().all(char::is_whitespace){return None;}at=*y;}if !s.text.get(at..b)?.chars().all(char::is_whitespace){return None;}
 let dropped=lexical.iter().take_while(|r|determiner(r.2)).count();let semantic=&lexical[dropped..];let start=semantic.first()?.0;let end=semantic.last()?.1;let phrase=s.text.get(start..end)?;
 if phrase.trim().is_empty()||!semantic.iter().any(|r|matches!(r.2["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))){return None;}
 let argument=argument.unwrap_or(phrase);if norm(argument)!=norm(phrase)&&norm(argument)!=norm(raw){
  // A native canonical operand may differ from the actual uttered phrase.
  // Bind it only through the exact owner participant receipt, while still
  // aligning the complete original phrase, not that canonical literal.
  let original_head=original["sourceHeadSurface"].as_str();if original["grammaticalRoleNotWorldFact"]!=true||original["entity"]!=argument||!semantic.iter().any(|r|matches!(r.2["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&r.2["originalText"].as_str()==original_head){return None;}
 }
 let witness=json!({"originalText":raw,"originalSpan":[a,b],"actualNativeArgumentSourceText":argument,"actualOriginalOwnerRoleLexicalPhrase":phrase,"actualExactOriginalOwnerRoleLexicalSpan":[start,end],"actualOriginalNativeScopedRole":original,"actualOriginalNominalRoleTokens":semantic.iter().map(|r|r.2).collect::<Vec<_>>(),"actualOriginalOrdinaryArticleTokensExcluded":lexical[..dropped].iter().map(|r|r.2).collect::<Vec<_>>(),"actualNoOriginalLexicalModifierOrConnectorDropped":true});
 Some(RequestRole{raw:raw.into(),lexical:phrase.into(),argument:argument.into(),witness})
}
fn request_roles(s:&Interaction,cl:&Clause,contract:&Value)->Vec<RequestRole>{
 let mut out=BTreeMap::<(String,usize,usize),RequestRole>::new();let tokens=contract["actualOriginalStructuralObligationContract"]["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 for r in cl.structure.as_array().into_iter().flatten(){let scope=if r.get("actualNativeOriginalOperationScope").is_some(){&r["actualNativeOriginalOperationScope"]}else{r};for rr in scope["actualOriginalScope"]["originalArgumentRoles"].as_array().into_iter().flatten(){let Some((a,b))=span(&rr["originalSpan"])else{continue;};if let Some(row)=role(s,cl,tokens,a,b,None,rr){out.insert((row.argument.clone(),a,b),row);}}}
 for p in cl.native["sourceRoleParticipants"].as_array().into_iter().flatten(){if p["grammaticalRoleNotWorldFact"]!=true{continue;}let Some((mut a,mut b))=span(&p["originalSourceSpan"])else{continue;};if cl.native["actualOriginalClauseLocalInputSpan"]==json!([cl.start,cl.end])&&b<=cl.end-cl.start{a+=cl.start;b+=cl.start;}let Some(argument)=p["entity"].as_str()else{continue;};if let Some(row)=role(s,cl,tokens,a,b,Some(argument),p){out.insert((row.argument.clone(),a,b),row);}}
 out.into_values().collect()
}
/// The native scene executive consumes the same original full-role
/// evidence before ordinary question binding. No additional language
/// parsing, discarded modifier or newly inferred label is required.
pub(super) fn original_request_role_plan(s:&Interaction,cl:&Clause,contract:&Value)->Vec<Value>{request_roles(s,cl,contract).into_iter().map(|r|r.witness).collect()}
pub(super) fn acquire(s:&Interaction,scene:&Value,clauses:&mut [Clause],contract:&Value,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let Some(language)=SourceRoleConceptAligner::current_role_request_language(s)else{return Ok(());};let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut remaining=grant["work"].as_u64().unwrap_or(10000)/6;let mut aligner=SourceRoleConceptAligner::role_only(memory/3);let labels=source_candidates(scene);if labels.is_empty(){return Ok(());}
 let n=clauses.len();let source_sha=asterion_store::persistence::hash(s.text.as_bytes());for(i,cl)in clauses.iter_mut().enumerate(){if cl.negative{continue;}if let Some(rows)=cl.structure.as_array_mut(){rows.retain(|v|v.get("actualNativeOriginalMultilingualSourceRoleReferenceAlternatives").is_none());}let roles=request_roles(s,cl,contract);if roles.is_empty(){continue;}
  let mut comparisons=0u64;let mut deferred=0usize;let mut qualified=BTreeMap::<String,Vec<Value>>::new();let mut inspection=BTreeMap::<String,Vec<Value>>::new();let mut bytes=0u64;let mut local=remaining/(n-i).max(1)as u64;let before=local;let rcount=roles.len();
  for(j,owner)in roles.iter().enumerate(){let mut role_work=local/(rcount-j).max(1)as u64;let initial=role_work;for (k,source) in labels.iter().enumerate(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original scoped multimedia role grounding".into());}if role_work==0{deferred=deferred.saturating_add(labels.len()-k);break;}role_work-=1;if norm(&source.label)==norm(&owner.raw)||norm(&source.label)==norm(&owner.lexical){continue;}comparisons+=1;
    let alignment=match aligner.role_reference_alignment(&source.label,&source.languages,&owner.lexical,&language,&mut role_work,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{deferred+=1;continue;},Err(e)=>return Err(e)};if alignment.is_null(){continue;}
    let exact=alignment["actualCompleteOriginalRoleConceptAndNominalScopeQualified"]==true;let row=json!({"actualOriginalNativeRole":owner.witness,"actualSourceReferentWitness":source.witness,"conditionalOriginalSourceRoleLabel":source.label,"actualOriginalRequestRoleLanguage":language,"actualOriginalRequestSource":s.source,"actualOriginalRequestSha256":source_sha,"actualOriginalOwnerRoleLexicalPhrase":owner.lexical,"actualOriginalNativeArgumentLiteral":owner.argument,"actualCompleteOriginalRoleConceptAndNominalScopeQualified":exact,"actualOriginalScopedRoleConceptAlignment":alignment,"actualOriginalSourceLexicalReferenceCandidateOnly":true,"actualLexicalOverlapOnlyInspectionNotSourceReferentProof":!exact,"physicalIdentityOrIndependentSourceClassEstablished":false});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>memory/10{deferred+=1;continue;}bytes+=cost;if exact{qualified.entry(source.id.clone()).or_default().push(row);}else{inspection.entry(source.id.clone()).or_default().push(row);}
   }local=local.saturating_sub(initial.saturating_sub(role_work));}
  remaining=remaining.saturating_sub(before.saturating_sub(local));let row=json!({"schema":"asterion.control.native-original-scoped-multimedia-role-reference/2","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalRequestSource":s.source,"actualOriginalRequestSha256":source_sha,"actualNativeOriginalMultilingualSourceRoleReferenceAlternatives":qualified,"actualOriginalUnresolvedLexicalRoleInspectionAlternatives":inspection,"actualOriginalRoleConceptComparisons":comparisons,"actualResourceDeferredOriginalRoleReferenceComparisons":deferred,"actualOriginalSourceLexicalReferenceNotWorldFact":true});
  if let Some(rows)=cl.structure.as_array_mut(){rows.push(row);}else{cl.structure=json!([cl.structure,row]);}
 }
 Ok(())
}
