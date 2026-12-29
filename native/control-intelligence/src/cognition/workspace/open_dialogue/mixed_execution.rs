//! Execute independently established ordinary discourse speech acts in
//! their original source order. Contiguous correction/assertion scopes are
//! revised atomically, followed by native proof queries that see their
//! actual accepted state. No action authorization or new world assertion
//! is obtained from a question or unresolved source factor.
use super::*;
const FIELD:&str="nativeMixedDialogueExecution";
const SCHEMA:&str="asterion.control.native-mixed-dialogue-execution/1";
fn pin(body:&Value)->Result<Value,String>{Ok(json!({"body":body,"digest":digest("control.native-mixed-dialogue-execution",body)?}))}
fn store(s:&mut Interaction,b:&Value)->Result<(),String>{s.discourse[FIELD]=pin(b)?;Ok(())}
fn body(s:&Interaction)->Result<Option<Value>,String>{let Some(r)=s.discourse.get(FIELD)else{return Ok(None);};if r["digest"]!=digest("control.native-mixed-dialogue-execution",&r["body"])?||r["body"]["schema"]!=SCHEMA{return Err("E_INTEGRITY: native mixed discourse execution".into());}let b=r["body"].clone();if b["originalTextSha256"]!=asterion_store::persistence::hash(b["originalText"].as_str().unwrap_or("").as_bytes())||b["requestTextSha256"]!=asterion_store::persistence::hash(b["requestText"].as_str().unwrap_or("").as_bytes())||b["cursor"].as_u64().unwrap_or(u64::MAX)>=b["operations"].as_array().map_or(0,Vec::len)as u64||b["results"].as_array().map_or(0,Vec::len)as u64!=b["cursor"].as_u64().unwrap_or(u64::MAX){return Err("E_INTEGRITY: original mixed discourse execution scope".into());}Ok(Some(b))}
fn span(v:&Value)->Option<[u64;2]>{Some([v[0].as_u64()?,v[1].as_u64()?])}
fn vars(meaning:&Value)->BTreeSet<String>{meaning["atoms"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"mixed query variable").ok()).flat_map(|a|a.arguments.into_iter().flat_map(|v|semantic::variables(&v)).collect::<Vec<_>>()).collect()}
fn make_operation(rows:&[Value],scope:&Value,source_body:&Value,refs:&[Value],bindings:&Bindings,roots:&BTreeSet<String>)->Result<Value,String>{
 let act=rows.first().and_then(|r|r["act"].as_str()).ok_or("E_STATE: mixed source speech act")?;if !matches!(act,"assert"|"query")||rows.iter().any(|r|r["act"]!=act){return Err("E_STATE: mixed operation scope".into());}
 let mut atoms=vec![];let mut seen=BTreeSet::new();let mut participants=vec![];let mut targets=vec![];let mut factors=vec![];let mut new_assertions=vec![];let mut local_corrections=vec![];let mut local_span:Option<[u64;2]>=None;
 for row in rows{for atom in decode::<Vec<Atom>>(&row["atoms"],"original mixed source operation")?{atom.validate(act=="assert")?;if seen.insert(atom.key()){if act=="assert"&&row["supersedesFacts"].as_array().is_none_or(Vec::is_empty){new_assertions.push(atom.clone());}atoms.push(atom);}}
  participants.extend(row["sourceRoleParticipants"].as_array().into_iter().flatten().cloned());targets.extend(row["supersedesFacts"].as_array().into_iter().flatten().cloned());factors.push(row["actualOriginalClauseFactor"].clone());if row["actualSourceLocalCorrection"].is_object(){local_corrections.push(row["actualSourceLocalCorrection"].clone());}
  if let Some([a,b])=span(&row["actualOriginalSentenceSpan"]){local_span=Some(local_span.map_or([a,b],|[lo,hi]|[lo.min(a),hi.max(b)]));}
 }
 if atoms.is_empty(){return Err("E_STATE: mixed original operation has no source propositions".into());}
 let v=atoms.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();if act=="query"&&v.len()==1{let key=v.iter().next().unwrap();for a in &mut atoms{for arg in &mut a.arguments{if arg["var"]==key.as_str(){*arg=json!({"var":"answer"});}}}for p in &mut participants{if p["entity"]["var"]==key.as_str(){p["entity"]=json!({"var":"answer"});}}}
 let language=rows.last().and_then(|r|r["actualOriginalClauseLanguage"].as_str()).or_else(||source_body["originalLanguage"].as_str()).unwrap_or("en");
 let mut meaning=json!({"act":act,"atoms":atoms,"composition":SCHEMA,"coordination":"conjunction","sourceRoleParticipants":participants,"groundedDiscourseReferences":refs,"actualFactorizedJointDiscourse":{"originalSource":source_body["source"],"originalTextSha256":source_body["textSha256"],"actualSelectedSourceClauseFactors":factors,"actualResolvedOccurrenceBindings":bindings,"actualOriginalScope":scope,"actualDistinctQueryOccurrenceVariables":v,"actualNoCartesianExpansion":true},"openOriginalText":source_body["text"],"clarifiedBy":{"source":source_body["source"],"originalTextSha256":source_body["textSha256"],"referenceSources":roots,"schema":SCHEMA}});
 if !local_corrections.is_empty(){meaning["actualOriginalUtteranceCorrections"]=json!(local_corrections);}if !targets.is_empty(){meaning["supersedesFacts"]=json!(targets);meaning["crossContextCorrection"]=json!({"originalText":source_body["text"],"originalSource":source_body["source"],"language":language,"actualOriginalClauseFactors":factors,"target":{"batchTargets":targets},"targetRevalidated":true,"priorWorldFactReplacedOnly":true,"referenceSources":roots,"ownerConfirmedReading":targets.iter().all(|t|t["actualOwnerConfirmedCorrectionChoice"]==true),"externalEffectsAuthorized":false});if !new_assertions.is_empty(){meaning["actualJointCorrectionAndAssertion"]=json!({"actualOriginalIndependentAssertionAtoms":new_assertions,"actualOriginalCorrectionTargets":targets,"actualAllOriginalSourceClausesCovered":true,"actualAtomicRevisionScope":true});}}
 let id=digest("control.exact-mixed-source-operation",&json!([source_body["source"],source_body["textSha256"],local_span,language,meaning]))?;meaning["actualMixedSourceOperationDigest"]=json!(id);
 Ok(json!({"operationDigest":id,"originalSpeechAct":act,"language":language,"actualOriginalOperationSpan":local_span,"meaning":meaning,"actualOriginalResolvedClauses":rows}))
}
// The source stream is partitioned by force, preserving the original
// sequence. Adjacent questions with shared result variables retain one
// joined query; independent language groups can use their own realization.
pub(super) fn begin(s:&mut Interaction,source_body:&Value,scope:&Value,clauses:Vec<Value>,refs:&[Value],bindings:&Bindings,roots:&BTreeSet<String>)->Result<(),String>{
 let mut groups=Vec::<Vec<Value>>::new();for row in clauses{let join=groups.last().is_some_and(|g|{let prev=g.last().unwrap();prev["act"]==row["act"]&&(row["act"]=="assert"||
        prev["actualOriginalSentenceSpan"].is_array()&&prev["actualOriginalSentenceSpan"]==row["actualOriginalSentenceSpan"]||
        g.iter().any(|v|!vars(v).is_disjoint(&vars(&row))))});if join{groups.last_mut().unwrap().push(row);}else{groups.push(vec![row]);}}
 let operations=groups.iter().map(|g|make_operation(g,scope,source_body,refs,bindings,roots)).collect::<Result<Vec<_>,_>>()?;if operations.is_empty(){return Err("E_STATE: mixed original dialogue operations".into());}
 let b=json!({"schema":SCHEMA,"originalSource":source_body["source"],"originalText":source_body["text"],"originalTextSha256":source_body["textSha256"],"actualOriginalScope":scope,"requestSource":s.source,"requestText":s.text,"requestTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"requestOffset":s.source_text_origin_offset,"requestLanguage":s.language,"projectIdentity":super::super::meaning_context::project_identity(s),"operations":operations,"cursor":0,"results":[],"actualSourceSequenceNotReordered":true,"externalEffectsAuthorized":false});
 load(s,b,0)
}
fn localize_participant_spans(meaning:&mut Value,offset:u64){if let Some(participants)=meaning["sourceRoleParticipants"].as_array_mut(){for p in participants{if let Some([a,b])=span(&p["originalSourceSpan"]){if a>=offset&&b>=a{p["actualWholeSourceRoleSpan"]=json!([a,b]);p["originalSourceSpan"]=json!([a-offset,b-offset]);p.as_object_mut().map(|m|m.remove("actualOriginalRoleSpanAbsolute"));}}}}}
fn load(s:&mut Interaction,mut b:Value,index:usize)->Result<(),String>{
 let op=b["operations"].get(index).ok_or("E_STATE: mixed source operation cursor")?.clone();let mut meaning=op["meaning"].clone();
 let request=b["requestText"].as_str().ok_or("E_STATE: mixed original request")?;let original=b["originalText"].as_str().ok_or("E_STATE: mixed original source")?;let base=b["requestOffset"].as_u64().unwrap_or(0);
 // Preserve actual source attribution on delayed owner selection: the
 // selector remains current source text; original clauses are pinned via
 // clarifiedBy rather than falsely attributed to the selector's bytes.
 if b["requestSource"]==b["originalSource"]&&request==original{if let Some([a,z])=span(&op["actualOriginalOperationSpan"]){let raw=original.get(a as usize..z as usize).ok_or("E_INTEGRITY: mixed operation source span")?;s.text=raw.into();s.source_text_origin_offset=base.saturating_add(a);localize_participant_spans(&mut meaning,a);}else{s.text=request.into();s.source_text_origin_offset=base;}}else{s.text=request.into();s.source_text_origin_offset=base;}
 s.language=op["language"].as_str().unwrap_or("en").into();s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualIndependentOriginalMixedOperation":op["operationDigest"]}]);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.revision_receipt=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;s.phase="interpret".into();s.image_projection=None;s.plan=Value::Null;s.capability_plans=Value::Null;b["cursor"]=json!(index);store(s,&b)
}
pub(super) fn valid(s:&Interaction)->bool{let Ok(Some(b))=body(s)else{return !s.discourse.get(FIELD).is_some();};let i=b["cursor"].as_u64().unwrap_or(u64::MAX)as usize;let op=&b["operations"][i];if b["requestSource"]!=s.source||b["projectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||op["operationDigest"]!=s.meaning["actualMixedSourceOperationDigest"]{return false;}
 let request=b["requestText"].as_str().unwrap_or("");let original=b["originalText"].as_str().unwrap_or("");let base=b["requestOffset"].as_u64().unwrap_or(0);if b["requestSource"]==b["originalSource"]&&request==original{if let Some([a,z])=span(&op["actualOriginalOperationSpan"]){return original.get(a as usize..z as usize)==Some(s.text.as_str())&&s.source_text_origin_offset==base.saturating_add(a);}}request==s.text&&s.source_text_origin_offset==base}
fn relation(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn exact_atoms(op:&Value)->Vec<Atom>{
    let mut out=decode::<Vec<Atom>>(&op["meaning"]["atoms"],"mixed operation exact dependencies").unwrap_or_default();
    for row in op["meaning"]["supersedesFacts"].as_array().into_iter().flatten(){
        for key in ["priorAtom","replacementAtom"]{if let Ok(atom)=decode::<Atom>(&row[key],"mixed correction dependence"){out.push(atom);}}
    }
    out
}
fn entities(atoms:&[Atom])->BTreeSet<String>{
    fn values(v:&Value,out:&mut BTreeSet<String>){
        match v{Value::String(text)=>{out.insert(text.clone());},
            Value::Array(a)=>for item in a{values(item,out);},
            Value::Object(o)if !o.contains_key("var")=>for item in o.values(){values(item,out);},_=>{}}
    }
    let mut out=BTreeSet::new();for a in atoms{for v in &a.arguments{values(v,&mut out);}}out
}
/// Later independent read-only questions may still be evaluated against
/// the actual retained context when an earlier assertion fails. Never
/// assume the failed statement, correction or its dependent conclusion.
fn prior_failed_dependencies(s:&Interaction,b:&Value,op:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
    let failed=b["results"].as_array().into_iter().flatten().filter(|r|r["resolved"]!=true&&r["actualOriginalOperation"]["originalSpeechAct"]=="assert").collect::<Vec<_>>();
    if failed.is_empty(){return Ok(vec![]);}
    if op["originalSpeechAct"]!="query"{return Ok(failed.iter().map(|r|json!({"actualFailedOperationDigest":r["operationDigest"],"actualReason":"subsequent-statement-after-unresolved-revision"})).collect());}
    let current=exact_atoms(op);if current.is_empty(){return Ok(failed.iter().map(|r|json!({"actualFailedOperationDigest":r["operationDigest"],"actualReason":"unresolved-current-query-representation"})).collect());}
    let entities_now=entities(&current);
    let mut required=current.iter().map(relation).collect::<BTreeSet<_>>();
    let mut work=required.iter().cloned().collect::<Vec<_>>();
    let mut by_conclusion=BTreeMap::<(String,usize),Vec<&Rule>>::new();
    for rule in &s.knowledge.rules{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed original dependency selection".into());}
        by_conclusion.entry(relation(&rule.conclusion)).or_default().push(rule);
    }
    while let Some(sig)=work.pop(){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed original dependency selection".into());}
        for r in by_conclusion.get(&sig).into_iter().flatten(){for premise in &r.premises{
            let dep=relation(premise);if required.insert(dep.clone()){work.push(dep);}
        }}
    }
    let has_current_reference=op["actualOriginalResolvedClauses"].as_array().into_iter().flatten().any(|cl|{
        cl["sourcePragmaticRoleReferences"].as_array().into_iter().flatten().any(|r|r["sourceRoots"].as_array().into_iter().flatten().any(|v|v==&b["originalSource"]))||
        cl["multilingualDiscourseReferences"].as_array().into_iter().flatten().any(|r|r["evidence"]["sourceRoots"].as_array().into_iter().flatten().any(|v|v==&b["originalSource"]))
    });
    let mut blocked=Vec::new();
    for row in failed{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed original dependency selection".into());}
        let atoms=exact_atoms(&row["actualOriginalOperation"]);let source_entities=entities(&atoms);
        let same_entity=entities_now.intersection(&source_entities).cloned().collect::<Vec<_>>();
        let needed=atoms.iter().map(relation).filter(|r|required.contains(r)).collect::<BTreeSet<_>>();
        if atoms.is_empty()||has_current_reference||!same_entity.is_empty()||!needed.is_empty(){
            blocked.push(json!({"actualFailedOperationDigest":row["operationDigest"],"actualSharedOriginalEntityRoles":same_entity,
                "actualRequiredNativeRelationSignatures":needed,"actualOriginalContextReferencePresent":has_current_reference,
                "actualFailedStatementNeverAssumed":true}));
        }
    }
    Ok(blocked)
}
fn scope_ledger(b:&Value,rows:&[Value],halted:bool)->Result<Value,String>{
    let original=b["originalText"].as_str().ok_or("E_INTEGRITY: exact mixed original objective")?;
    let mut ledger=Vec::new();
    for row in rows{
        let op=&row["actualOriginalOperation"];
        let Some([a,z])=span(&op["actualOriginalOperationSpan"])else{continue;};
        let Some(text)=original.get(a as usize..z as usize)else{continue;};
        let verified=row["resolved"]==true&&row["actualNativeOperationProofDigest"].as_str().is_some_and(|p|
            digest("control.mixed-native-original-operation-outcome",&json!([row["operationDigest"],row["meaning"],row["answer"],row["actualOperationKnowledgeRevision"],row["revision"],row["responses"]])).is_ok_and(|pin|pin==p));
        let state=if verified{"fulfilled"}else if row["answer"]["status"]=="conditional"{"conditional"}else if row["actualDeferredOriginalDependencyOperation"]==true{"deferred"}else{"unresolved"};
        ledger.push(json!({"originalSpan":[a,z],"originalClauseSha256":asterion_store::persistence::hash(text.as_bytes()),
            "nativeMeaningDigest":digest("control.exact-mixed-operation-meaning",&row["meaning"])?,
            "state":state,"originalEvidenceDigests":if verified{json!([row["actualNativeOperationProofDigest"]])}else{json!([])},
            "actualOriginalOperationDigest":row["operationDigest"],"actualOriginalOperationProofAtItsOriginalTurn":true,
            "actualOriginalOperationOutcomeNotExternalWorldTruth":true}));
    }
    let complete=!halted&&ledger.len()==b["operations"].as_array().map_or(0,Vec::len)&&!ledger.is_empty()&&ledger.iter().all(|r|r["state"]=="fulfilled");
    Ok(json!({"schema":"asterion.control.native-original-source-obligation-outcomes/1",
        "actualOriginalObjectiveSource":b["originalSource"],"actualOriginalObjectiveSha256":b["originalTextSha256"],
        "actualOriginalSourceObligationOutcomes":ledger,"actualAllOriginalSourceObligationsFulfilled":complete,
        "actualOriginalMixedProofIsSourceAtTime":true,"externalEffectsAuthorized":false}))
}
fn finish(s:&mut Interaction,b:&Value,halted:bool)->Result<(),String>{
 let rows=b["results"].as_array().ok_or("E_STATE: source mixed results")?;let mut responses=Vec::new();for row in rows{for r in row["responses"].as_array().into_iter().flatten(){if r["text"].as_str().is_some(){responses.push(r.clone());}}}
 if halted{responses.push(json!({"text":"I did not continue the later clauses because they would require an unresolved effect or authorization."}));}
 let ledger=scope_ledger(b,rows,halted)?;
 let deferred=rows.iter().filter(|r|r["actualDeferredOriginalDependencyOperation"]==true).count();
 if deferred>0{let original=b["originalText"].as_str().unwrap_or("");let unresolved=rows.iter().filter(|r|r["actualDeferredOriginalDependencyOperation"]==true)
    .filter_map(|r|span(&r["actualOriginalOperation"]["actualOriginalOperationSpan"]).and_then(|[a,z]|original.get(a as usize..z as usize))).collect::<Vec<_>>();
    let detail=unresolved.join(" | ");
    let text=match b["requestLanguage"].as_str(){Some("fr")=>format!("Je n’ai pas supposé la correction ou l’affirmation non résolue pour les passages suivants : {detail}"),
      Some("de")=>format!("Für die folgenden Abschnitte habe ich die ungeklärte Aussage oder Korrektur nicht vorausgesetzt: {detail}"),
      Some("ja")=>format!("未解決の訂正や発言を前提にせず、次の部分を保留しました：{detail}"),_=>format!("I didn't assume the unresolved earlier statement for these parts: {detail}")};
    responses.push(json!({"text":text,"basis":"exact-mixed-unresolved-original-dependencies"}));
 }
 if responses.is_empty(){responses.push(json!({"text":"I could not produce a verified response to these original clauses."}));}
 let revisions=rows.iter().filter(|r|!r["revision"].is_null()).map(|r|r["revision"].clone()).collect::<Vec<_>>();s.text=b["requestText"].as_str().unwrap_or("").into();s.source_text_origin_offset=b["requestOffset"].as_u64().unwrap_or(0);s.language=b["requestLanguage"].as_str().unwrap_or("en").into();s.meaning=json!({"act":"native-mixed-discourse","actualOriginalSource":b["originalSource"],"actualOriginalTextSha256":b["originalTextSha256"],"actualOriginalScope":b["actualOriginalScope"],"actualIndependentSpeechActOperations":b["operations"],"actualSourceSequenceNotReordered":true});s.interpretations=Value::Array(rows.iter().map(|r|json!({"meaning":r["meaning"],"actualOperationDigest":r["operationDigest"]})).collect());
 s.answers=json!({"status":if !halted&&rows.iter().all(|r|r["resolved"]==true){"mixed-discourse-answered"}else{"mixed-discourse-partial"},"actualMixedDialogueResults":rows,"allOriginalOperationsResolved":!halted&&rows.len()==b["operations"].as_array().map_or(0,Vec::len)&&rows.iter().all(|r|r["resolved"]==true),"actualLaterOperationsDeferred":if halted{b["operations"].as_array().map(|r|r.len().saturating_sub(rows.len())).unwrap_or(0)}else{0},"actualCorrectionReceipts":revisions,"actualSourceSequenceNotReordered":true,"externalEffectsAuthorized":false});
 if b["requestSource"]==b["originalSource"]&&b["requestText"]==b["originalText"]{s.answers["actualOriginalSourceObligationOutcomeLedger"]=ledger;}
 else{s.answers["actualRetainedOriginalMixedOutcomeLedger"]=ledger;}
 s.answers["actualDependentOriginalOperationsDeferred"]=json!(deferred);
 s.revision_receipt=json!({"actualMixedSourceRevisions":revisions});s.responses=responses;s.response_meanings.clear();s.response_index=0;s.pending=None;s.blocker=Value::Null;if halted{s.plan=Value::Null;s.capability_plans=Value::Null;}s.phase="done".into();clear(s);Ok(())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){return Ok(());}let Some(mut b)=body(s)?else{return Ok(());};if !valid(s){return Err("E_INTEGRITY: mixed source operation continuation changed".into());}
 let i=b["cursor"].as_u64().unwrap_or(0)as usize;let op=b["operations"][i].clone();let phase=s.phase.clone();let act=op["originalSpeechAct"].as_str().unwrap_or("");
 // Each actual accepted source operation contributes to the same retained
 // meaning graph before a later source operation is interpreted.
 super::super::meaning_context::observe(s,grant,c);dialogue::retain_mixed_operation_history(s);if act=="assert"{dialogue::source_revision_observe(s);}
 let resolved=phase=="done"&&super::super::objective_executive::local_proof_complete(s);
 let proof=if resolved{json!(digest("control.mixed-native-original-operation-outcome",&json!([op["operationDigest"],s.meaning,s.answers,s.knowledge.revision,s.revision_receipt,s.responses]))?)}else{Value::Null};
 let row=json!({"operationDigest":op["operationDigest"],"actualOriginalOperation":op,"meaning":s.meaning,"answer":s.answers,"responses":s.responses,"phase":phase,"resolved":resolved,"actualNativeOperationProofDigest":proof,"actualOperationKnowledgeRevision":s.knowledge.revision,"revision":s.revision_receipt,"blocker":s.blocker,"actualUnexecutedOperationPlan":if phase=="awaiting-action"{s.plan.clone()}else{Value::Null},"externalEffectsAuthorized":false});
 b["results"].as_array_mut().ok_or("E_STATE: mixed result cursor")?.push(row);
 if phase=="awaiting-action"{return finish(s,&b,true);}
 let total=b["operations"].as_array().map_or(0,Vec::len);
 for next in i+1..total{
     if c.load(Ordering::Acquire){return Err("E_CANCELLED: mixed original continuation".into());}
     let operation=b["operations"][next].clone();
     let blocked=prior_failed_dependencies(s,&b,&operation,c)?;
     if blocked.is_empty(){return load(s,b,next);}
     // Preserve an exact original deferred row. Later independent read
     // questions still run against the actual native world state.
     b["results"].as_array_mut().ok_or("E_STATE: mixed result cursor")?.push(json!({
       "operationDigest":operation["operationDigest"],"actualOriginalOperation":operation,"meaning":operation["meaning"],
       "answer":{"status":"mixed-original-dependent-scope-deferred","actualUnresolvedOriginalDependencies":blocked},
       "responses":[],"phase":"deferred","resolved":false,"actualDeferredOriginalDependencyOperation":true,
       "actualOperationKnowledgeRevision":s.knowledge.revision,"revision":Value::Null,"externalEffectsAuthorized":false}));
 }
 finish(s,&b,false)
}
pub(super) fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|d|d.remove(FIELD));}
