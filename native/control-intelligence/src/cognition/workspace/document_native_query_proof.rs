//! Original document comprehension and actual question inference use the
//! existing semantic ReasonState and exact conjunctive query engine. Source
//! relevance is merely an acquisition plan; a native answer needs a current
//! original query interpretation and a real source-attributed derivation.
use super::*;
const SCHEMA:&str="asterion.control.document-original-query-proof/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cursor{
    schema:String,original_source:String,original_text_sha256:String,original_source_offset:u64,
    source_pins:BTreeMap<String,(String,String)>,original_reading:Value,queries:Vec<Atom>,
    fact_pins:BTreeMap<String,Value>,rule_pins:BTreeMap<String,Value>,state:ReasonState,
    query_checkpoint:Option<Value>,source_meaning_inventory_incomplete:bool,
    #[serde(default)] proof_closure_ready:bool,
    #[serde(default)] replayed_question:Option<Value>,
    #[serde(default)] source_admission:Option<SourceAdmission>,
    // Existing ordinary foreign native interpretation can require renewable
    // role acquisition. Keep its exact source/question-bound continuation.
    #[serde(default,skip_serializing_if="Option::is_none")] foreign_question_cursor:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] foreign_question_language:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct SourceAdmission{
    plan_digest:String,focused_keys:Vec<String>,clause_count:usize,receipt_index:usize,item_index:usize,
    facts:Vec<Fact>,rules:Vec<Rule>,physical_extent:u64,
}
fn plan_pin(plan:&Value)->Result<String,String>{
    let clauses=digest("control.document-original-proof-clause-receipts",&plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"])?;
    let focused=digest("control.document-original-proof-focused-receipts",&plan["actualCanonicalFocusedSemanticReceipts"])?;
    digest("control.document-original-proof-admission", &json!([plan["actualOriginalRequestContract"]["originalObjective"],plan["actualOriginalRequestContract"]["originalStructuralScopeGraph"]["originalSourceSha256"],clauses,focused]))
}
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn exact_receipt(rows:&[(&str,&str,String,&str)],r:&Value)->Option<Value>{
    let root=r["actualOriginalSourceRoot"].as_str()?;let a=usize::try_from(r["exactOriginalClauseByteSpan"][0].as_u64()?).ok()?;let b=usize::try_from(r["exactOriginalClauseByteSpan"][1].as_u64()?).ok()?;
    let raw=r["exactOriginalClauseText"].as_str()?;let read=&r["actualIndependentNativeSemanticReading"];
    let (_,source_hash,scope,text)=rows.iter().find(|(rr,ss,dd,_)|*rr==root&&r["actualOriginalSourceSha256"]==*ss&&r["actualOriginalSourceScopeDigest"]==dd.as_str())?;
    if a>=b||text.get(a..b)!=Some(raw)||r["exactOriginalClauseSha256"]!=sha(raw)||r["sourceMeaningState"]!="conditional-native-reading"||
       r["externalEffectsAuthorized"]!=false||read["actualSource"]!=root||read["externalEffectsAuthorized"]!=false||r["sourceClaimTruthIndependentlyEstablished"]!=false{return None;}
    Some(json!({"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":source_hash,"actualOriginalSourceScopeDigest":scope,"exactOriginalClauseByteSpan":[a,b],"exactOriginalClauseSha256":r["exactOriginalClauseSha256"]}))
}
pub(super) fn valid(s:&Interaction,local:bool)->Result<bool,String>{
    let Some(c)=&s.document_query_proof else{return Ok(s.phase!="document-original-query-proof");};
    if c.schema!=SCHEMA||c.original_source!=s.source||s.phase!="document-original-query-proof"{return Ok(false);}
    let exact=if let Some(replay)=&c.replayed_question{
        replay["currentReferenceSha256"]==sha(&s.text)&&replay["currentReferenceSource"]==s.source&&replay["currentReferenceByteOffset"].as_u64()==Some(s.source_text_origin_offset)&&
        !replay["originalQuestionSource"].as_str().unwrap_or("").is_empty()&&replay["originalQuestionSha256"]==c.original_text_sha256&&
        s.meaning["originalReplayedDocumentQuestion"]["source"]==replay["originalQuestionSource"]&&s.meaning["originalReplayedDocumentQuestion"]["originalText"].as_str().is_some_and(|text|sha(text)==c.original_text_sha256)&&
        s.meaning["originalReplayedDocumentQuestion"]["exactSourceScopeRevalidated"]==true
    }else{c.original_text_sha256==sha(&s.text)&&c.original_source_offset==s.source_text_origin_offset};
    if !exact{return Ok(false);}
    if c.foreign_question_language.as_ref().is_some_and(|l|!matches!(l.as_str(),"fr"|"de"|"ja"))||
        c.foreign_question_cursor.is_some()&&(c.foreign_question_language.is_none()||!c.queries.is_empty()||c.source_admission.is_some()){return Ok(false);}
    let refs=s.evidence.explanatory_document_refs()?;
    if !c.source_pins.iter().all(|(root,(pin,scope))|refs.iter().any(|(rr,ss,dd,_)|*rr==root.as_str()&&*ss==pin.as_str()&&dd==scope)){return Ok(false);}
    if !local{
        c.state.validate_resume()?;
        if let Some(admission)=&c.source_admission{
            let plan=&s.answers["crossFormatOriginalDocumentRoleReading"];if admission.plan_digest!=plan_pin(plan)?||admission.receipt_index>admission.clause_count.saturating_add(admission.focused_keys.len())||admission.facts.len()!=c.fact_pins.len()||admission.rules.len()!=c.rule_pins.len(){return Ok(false);}
        }
    }
    Ok(true)
}
pub(super) fn begin(s:&mut Interaction,plan:&Value,_grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: document original proof acquisition".into());}
    if s.document_query_proof.is_some()||plan["actualOriginalRequestContract"]["originalObjective"]!=s.text||plan["actualOriginalRequestContract"]["originalStructuralScopeGraph"]["originalSourceSha256"]!=sha(&s.text){return Ok(false);}
    let refs=s.evidence.explanatory_document_refs()?;if refs.is_empty(){return Ok(false);}
    let source_pins=refs.iter().map(|(root,hash,scope,_)|(root.to_string(),(hash.to_string(),scope.clone()))).collect::<BTreeMap<_,_>>();
    let clause_count=plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"].as_array().map_or(0,Vec::len);
    let focused_keys=plan["actualCanonicalFocusedSemanticReceipts"].as_object().into_iter().flatten().map(|(k,_)|k.clone()).collect::<Vec<_>>();
    if clause_count==0&&focused_keys.is_empty(){return Ok(false);}
    let admission=SourceAdmission{plan_digest:plan_pin(plan)?,focused_keys,clause_count,receipt_index:0,item_index:0,facts:vec![],rules:vec![],physical_extent:0};
    s.document_query_proof=Some(Cursor{schema:SCHEMA.into(),original_source:s.source.clone(),original_text_sha256:sha(&s.text),original_source_offset:s.source_text_origin_offset,
        original_reading:Value::Null,queries:vec![],source_pins,fact_pins:BTreeMap::new(),rule_pins:BTreeMap::new(),state:ReasonState::new(vec![],vec![])?,
        query_checkpoint:None,source_meaning_inventory_incomplete:false,proof_closure_ready:false,replayed_question:None,source_admission:Some(admission),foreign_question_cursor:None,foreign_question_language:None});
    s.phase="document-original-query-proof".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
/// Progressively admit each exact original source atom/rule. A physical
/// grant suspends the source cursor instead of silently turning an
/// arbitrary first subset of documents into the entire proof universe.
fn admit_chunk(s:&mut Interaction,cursor:&mut Cursor,available:u64,work:&mut u64,c:&AtomicBool)->Result<bool,String>{
    let Some(next)=cursor.source_admission.as_mut()else{return Ok(true);};
    let refs=s.evidence.explanatory_document_refs()?;let plan=&s.answers["crossFormatOriginalDocumentRoleReading"];
    let receipts=&plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"];let focused=&plan["actualCanonicalFocusedSemanticReceipts"];
    let count=next.clause_count.saturating_add(next.focused_keys.len());let limit=*work/2;let mut spent=0u64;let mut need=None;
    while next.receipt_index<count&&spent<limit{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: document original proof acquisition".into());}
        let receipt=if next.receipt_index<next.clause_count{&receipts[next.receipt_index]}else{&focused[&next.focused_keys[next.receipt_index-next.clause_count]]};
        let Some(pin)=exact_receipt(&refs,receipt)else{cursor.source_meaning_inventory_incomplete=true;next.receipt_index+=1;next.item_index=0;spent+=1;continue;};
        let root=pin["actualOriginalSourceRoot"].as_str().ok_or("E_INTEGRITY: exact original clause source")?.to_owned();
        let meaning=&receipt["actualIndependentNativeSemanticReading"]["meaning"];
        if meaning["act"]=="assert"{
            let atoms=meaning["atoms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if next.item_index>=atoms.len(){next.receipt_index+=1;next.item_index=0;spent+=1;continue;}
            let raw=&atoms[next.item_index];
            if let Ok(atom)=decode::<Atom>(raw,"original document query source atom"){
                if atom.validate(true).is_ok()&&atom.predicate!="source_attributed_scoped_clause"{
                    let id=digest("control.exact-document-source-atom",&json!([pin,atom]))?;
                    if !cursor.fact_pins.contains_key(&id){
                        let bytes=super::serialized_extent(&atom)?.saturating_add(super::serialized_extent(&pin)?).saturating_mul(8).saturating_add(512);
                        if next.physical_extent.saturating_add(bytes)>available/3{need=Some(next.physical_extent.saturating_add(bytes).saturating_mul(3));break;}
                        next.physical_extent=next.physical_extent.saturating_add(bytes);cursor.fact_pins.insert(id.clone(),pin);
                        next.facts.push(Fact{id,atom,epistemic:Epistemic::Hypothesis,sources:vec![root],valid:Interval::default()});
                    }
                }else{cursor.source_meaning_inventory_incomplete=true;}
            }else{cursor.source_meaning_inventory_incomplete=true;}
            next.item_index+=1;spent+=1;continue;
        }
        if meaning["act"]=="rule"{
            if let (Ok(premises),Ok(conclusion))=(decode::<Vec<Atom>>(&meaning["premises"],"original document rule premises"),decode::<Atom>(&meaning["conclusion"],"original document rule conclusion")){
                if !premises.is_empty(){
                    let id=digest("control.exact-document-source-rule",&json!([pin,premises,conclusion]))?;
                    if !cursor.rule_pins.contains_key(&id){
                        let rule=Rule{id:id.clone(),premises,conclusion,sources:vec![root],epistemic:Epistemic::Hypothesis};
                        if semantic::validate_rule(&rule).is_ok(){
                            let bytes=super::serialized_extent(&rule)?.saturating_add(super::serialized_extent(&pin)?).saturating_mul(8).saturating_add(512);
                            if next.physical_extent.saturating_add(bytes)>available/3{need=Some(next.physical_extent.saturating_add(bytes).saturating_mul(3));break;}
                            next.physical_extent=next.physical_extent.saturating_add(bytes);cursor.rule_pins.insert(id,pin);next.rules.push(rule);
                        }else{cursor.source_meaning_inventory_incomplete=true;}
                    }
                }else{cursor.source_meaning_inventory_incomplete=true;}
            }else{cursor.source_meaning_inventory_incomplete=true;}
        }else{cursor.source_meaning_inventory_incomplete=true;}
        next.receipt_index+=1;next.item_index=0;spent+=1;
    }
    drop(refs);s.total_work=s.total_work.saturating_add(spent);*work=work.saturating_sub(spent);
    if let Some(need)=need{s.blocker=json!({"kind":"memory","minimumMemoryBytes":super::interaction_admission_extent(s)?.saturating_mul(8).saturating_add(need),"actualOriginalDocumentSourceAdmissionRetained":true});return Ok(false);}
    if next.receipt_index<count{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":2,"actualOriginalDocumentSourceAdmissionRetained":true,"originalReceiptIndex":next.receipt_index,"originalReceiptCount":count});return Ok(false);}
    let admitted=cursor.source_admission.take().ok_or("E_STATE: source admission cursor")?;
    cursor.state=ReasonState::new(admitted.facts,admitted.rules)?;Ok(true)
}
/// The current owner reference and the original question are different
/// sources. A discourse replay may resume the same proof only after its
/// source packet has been revalidated by document_question_dialogue.
pub(super) fn bind_replayed_question(s:&mut Interaction,original:&str,original_source:&str)->Result<(),String>{
    let Some(cursor)=s.document_query_proof.as_mut()else{return Ok(());};
    if cursor.original_source!=s.source||cursor.original_text_sha256!=sha(original)||s.meaning["originalReplayedDocumentQuestion"]["exactSourceScopeRevalidated"]!=true{return Err("E_INTEGRITY: original document replay binding".into());}
    cursor.replayed_question=Some(json!({"currentReferenceSource":s.source,"currentReferenceSha256":sha(&s.text),"currentReferenceByteOffset":s.source_text_origin_offset,"originalQuestionSource":original_source,"originalQuestionSha256":sha(original)}));Ok(())
}
fn result_pins(c:&Cursor,answer:&Value,opposing:&[&Value],time:Option<i64>)->Result<(Vec<String>,bool),String>{
    let mut targets=BTreeSet::<String>::new();let by_id=c.state.beliefs.iter().flatten().map(|b|(b.id.as_str(),b)).collect::<BTreeMap<_,_>>();let mut complete=true;
    let mut collect=|e:&Value|->Result<bool,String>{
        let Some(b)=e["belief"].as_str().and_then(|id|by_id.get(id)).copied()else{return Ok(false);};
        if !b.valid.contains(time)||decode::<Atom>(&e["atom"],"actual attributed proof atom").is_ok_and(|atom|atom==b.atom)==false||e["sources"]!=json!(b.sources)||b.bases.is_empty(){return Ok(false);}
        let mut valid=true;
        for base in &b.bases{if let Some(pin)=c.fact_pins.get(base){targets.insert(digest("control.document-current-proof-source-pin",pin)?);}else{valid=false;}}
        for rule in &b.rules_used{if let Some(pin)=c.rule_pins.get(rule){targets.insert(digest("control.document-current-proof-rule-pin",pin)?);}else{valid=false;}}
        Ok(valid)
    };
    for row in answer["conditionalSolutions"].as_array().into_iter().flatten(){
        let Ok(bindings)=decode::<Bindings>(&row["bindings"],"attributed proof joined source bindings")else{complete=false;continue;};
        let Some(witnesses)=row["evidence"].as_array().filter(|v|v.len()==c.queries.len())else{complete=false;continue;};
        for(q,e)in c.queries.iter().zip(witnesses){
            let want=semantic::substitute_atom(q,&bindings)?;
            if want.validate(true).is_err()||e["atom"]!=json!(want){complete=false;}complete&=collect(e)?;
        }
        for e in row["contraryEvidence"].as_array().into_iter().flatten(){complete&=collect(e)?;}
    }
    for e in opposing{complete&=collect(e)?;}Ok((targets.into_iter().collect(),complete))
}
fn structural_document_surface(atom:&Atom)->String{
 // This is the exact retained structured proposition, not a guessed
 // lexical translation or an independent claim about the world.
 format!("{}{}({})",if atom.negative{"¬"}else{""},atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    if !valid(s,true)?{return Err("E_REVISION: original document proof scope changed".into());}
    let mut cursor=s.document_query_proof.take().ok_or("E_STATE: missing native document proof")?;
    let outcome=(||->Result<(),String>{
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let parent=super::interaction_admission_extent(s)?.saturating_mul(8);
    let available=memory.saturating_sub(parent);let mut work=grant["work"].as_u64().unwrap_or(0);
    if !admit_chunk(s,&mut cursor,available,&mut work,c)?{return Ok(());}
    if cursor.queries.is_empty(){
        if cursor.state.bases.is_empty(){s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"no-exact-native-source-atoms","originalSourceInventoryIncomplete":cursor.source_meaning_inventory_incomplete});s.phase="done".into();s.blocker=Value::Null;return Ok(());}
        let held=cursor.state.exact_wire_extent()?.saturating_mul(8).saturating_add(super::serialized_extent(&cursor.fact_pins)?.saturating_mul(8)).saturating_add(super::serialized_extent(&cursor.rule_pins)?.saturating_mul(8))
             .saturating_add(super::serialized_extent(&cursor.original_reading)?.saturating_mul(2))
            .saturating_add(cursor.foreign_question_cursor.as_ref().map(|value|super::serialized_extent(value)).transpose()?.unwrap_or(0).saturating_mul(2));
        if available<=held||work==0{s.blocker=json!({"kind":if available<=held{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":parent.saturating_add(held).saturating_add(1),"minimumWork":1,"actualOriginalDocumentSourceAdmissionRetained":true});return Ok(());}
        let encoded=encode(&cursor.state)?;
        let language=if let Some(language)=&cursor.foreign_question_language{language.clone()}else if cursor.replayed_question.is_some(){s.language.clone()}else{super::source_requested_operation::language_for_structure(s,grant)?};
        let original=if cursor.replayed_question.is_some(){s.meaning["originalReplayedDocumentQuestion"]["originalText"].as_str().ok_or("E_INTEGRITY: original replay text")?}else{&s.text};
        let source=cursor.replayed_question.as_ref().and_then(|r|r["originalQuestionSource"].as_str()).unwrap_or(&s.source);
        let mut reading=if cursor.original_reading.is_object(){Some(cursor.original_reading.clone())}else if cursor.foreign_question_language.is_some(){None}else{
            match super::document_open_reading_in_language(original,source,&s.model,Some(&encoded),true,Some(&language),available.saturating_sub(held),c){
                Ok(result)=>result,
                Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalDocumentSourceAdmissionRetained":true,"detail":e});return Ok(());},Err(e)=>return Err(e)
            }
        };
        // The lower native document question path already uses this same
        // ordinary factorized multilingual interpreter. A direct reading
        // that is unresolved is not the ceiling of the integrated proof.
        if reading.is_none()&&matches!(language.as_str(),"fr"|"de"|"ja"){
            cursor.foreign_question_language=Some(language.clone());
            let request=json!({"question":original,"source":source,"language":language,"model":s.model,"knowledge":encoded,
                "cursor":cursor.foreign_question_cursor,"grant":{"memoryBytes":available.saturating_sub(held),"work":work}});
            let foreign=match super::document_foreign_query::acquire(&request,c){
                Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalDocumentSourceAdmissionRetained":true,"detail":e});return Ok(());},Err(e)=>return Err(e)
            };
            let used=foreign["actualWorkThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);work=work.saturating_sub(used);
            match foreign["state"].as_str(){
                Some("completed")=>{reading=Some(foreign["reading"].clone());cursor.foreign_question_cursor=None;cursor.foreign_question_language=None;}
                Some("suspended")=>{
                    cursor.foreign_question_cursor=Some(foreign["cursor"].clone());
                    s.blocker=if foreign["blocker"].is_null(){json!({"kind":"renewable-work-grant","scope":"original multilingual source question"})}else{foreign["blocker"].clone()};
                    return Ok(());
                }
                _=>{s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"no-qualified-original-multilingual-source-query","actualOriginalMultilingualSourceAssessment":foreign});s.phase="done".into();s.blocker=Value::Null;return Ok(());}
            }
        }
        let Some(mut reading)=reading else{s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"no-native-original-query-representation"});s.phase="done".into();s.blocker=Value::Null;return Ok(());};
        if reading["actualSource"]!=source||reading["sharedStructuralInterpreter"]!=true||reading["externalEffectsAuthorized"]!=false||!matches!(reading["meaning"]["act"].as_str(),Some("query"|"count-query")){s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"no-qualified-original-query-representation"});s.phase="done".into();s.blocker=Value::Null;return Ok(());}
        let mut queries=decode::<Vec<Atom>>(&reading["meaning"]["atoms"],"exact original document query")?;if queries.is_empty()||queries.iter().any(|a|a.validate(false).is_err()){s.phase="done".into();s.blocker=Value::Null;return Ok(());}
        // Complete direct foreign readings previously never used the
        // independently attested predicate mapping of the lower native
        // document query. Bind it against the exact admitted source
        // vocabulary, retaining every original atom and proof of unchanged
        // polarity and argument order. No answer bindings choose meaning.
        if reading["actualCompleteOriginalSourceReading"]==true&&reading.get("actualExactScopedLexicalIdentityMappings").is_none()&&queries.iter().any(|a|a.predicate.split_once(':').is_some_and(|(l,p)|matches!(l,"fr"|"de"|"ja")&&!p.contains(':'))){
            cursor.original_reading=reading.clone();
            let mapped=match super::document_foreign_query::map_lexical_query(&queries,&cursor.state,available.saturating_sub(held),c){
                Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalDocumentSourceAdmissionRetained":true,"actualOriginalNativeQuestionReadingRetained":true,"detail":e});return Ok(());},Err(e)=>return Err(e)
            };
            let Some((canonical,mappings))=mapped else{s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"no-qualified-shared-source-predicate-mapping","actualOriginalQueryReading":reading});s.phase="done".into();s.blocker=Value::Null;return Ok(());};
            reading["actualOriginalPreMappingQueryAtoms"]=json!(queries);
            reading["actualExactScopedLexicalIdentityMappings"]=json!(mappings);
            reading["meaning"]["atoms"]=json!(canonical);queries=canonical;
        }
        if let Some(excluded)=reading["meaning"].get("excludedBinding").filter(|v|!v.is_null()){if query::validate_exclusion(&queries,Some(excluded)).is_err(){
            s.answers["actualOriginalDocumentProofAcquisition"]=json!({"state":"unresolved","reason":"native original exclusion scope could not yet compile","actualOriginalQueryReading":reading});s.phase="done".into();s.blocker=Value::Null;return Ok(());
        }}
        if s.language=="auto"{if let Some(lang)=reading["actualOriginalSourceLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")){s.language=lang.into();}}
        cursor.original_reading=reading;cursor.queries=queries;
    }
    if !cursor.proof_closure_ready{
        let reason=cursor.state.advance_native(work,available,&cursor.queries,c)?;let used=reason["progress"]["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);work=work.saturating_sub(used);
        if reason["complete"]==true{cursor.proof_closure_ready=true;}else{if reason["state"]=="blocked"{s.answers["actualOriginalDocumentQueryProofBlocker"]=reason;s.phase="done".into();s.blocker=Value::Null;return Ok(());}
            s.blocker=json!({"kind":reason["suspensionReason"],"actualOriginalDocumentProofRetained":true});return Ok(());}
    }
    // Query continuations preserve all compatible binding tuples and their
    // explicit opposing source evidence; no guessed source entity joins.
    let branch_bytes=cursor.state.exact_wire_extent()?.saturating_mul(8).saturating_add(super::serialized_extent(&cursor.fact_pins)?.saturating_mul(8)).saturating_add(super::serialized_extent(&cursor.rule_pins)?.saturating_mul(8));
    let query_memory=available.saturating_sub(branch_bytes);
    if query_memory==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(branch_bytes).saturating_add(1),"actualOriginalDocumentProofRetained":true});return Ok(());}
    let result=query::execute(&cursor.state,&cursor.queries,s.time,cursor.query_checkpoint.as_ref(),&json!({"work":work,"memoryBytes":query_memory}),query::Projection::SourceConditional,cursor.original_reading["meaning"].get("excludedBinding").filter(|v|!v.is_null()),c)?;
    let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
    if result["complete"]!=true{cursor.query_checkpoint=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();return Ok(());}
    let answer=&result["answer"];
    // For a ground conjunct, an explicitly witnessed opposite is evidence
    // of refutation within these sources, not an inference from absence.
    // Open-variable opposites cannot refute an existential/open query.
    let mut opposite_ground=Vec::new();let mut ground_conflict=false;
    for (atom,summary) in cursor.queries.iter().zip(answer["conjuncts"].as_array().into_iter().flatten()){
        if atom.arguments.iter().any(|term|!semantic::variables(term).is_empty()){continue;}
        let conditional=summary["conditional"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let same=conditional.iter().any(|e|e["supportsRequestedPolarity"]==true)||summary["positive"].as_array().is_some_and(|v|!v.is_empty());
        let contrary=conditional.iter().filter(|e|e["supportsRequestedPolarity"]==false).chain(summary["negative"].as_array().into_iter().flatten()).collect::<Vec<_>>();
        ground_conflict|=same&&!contrary.is_empty();opposite_ground.extend(contrary);
    }
    let(pins,all_witnesses_exact)=result_pins(&cursor,answer,&opposite_ground,s.time)?;
    let rows=answer["conditionalSolutions"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let opposition=ground_conflict||rows.iter().any(|row|row["contraryEvidence"].as_array().is_some_and(|v|!v.is_empty()))||answer["conflicts"].as_array().is_some_and(|v|!v.is_empty());
    let mut statements=Vec::new();let mut seen=BTreeSet::new();let mut complete_surfaces=true;let mut distinct_bindings=BTreeSet::new();
    for row in rows{let Ok(bindings)=decode::<Bindings>(&row["bindings"],"exact document query bindings")else{complete_surfaces=false;continue;};
        distinct_bindings.insert(row["bindings"].to_string());
        let mut clauses=Vec::new();
        for atom in &cursor.queries{let atom=semantic::substitute_atom(atom,&bindings)?;if atom.validate(true).is_err(){complete_surfaces=false;continue;}
            let text=dialogue::realize_document_conclusion(s,&json!(atom),grant,c)?.filter(|v|!v.trim().is_empty()).unwrap_or_else(||structural_document_surface(&atom));clauses.push(text);
        }
        let text=if !clauses.is_empty(){clauses.join("; ")}else if !bindings.is_empty(){bindings.iter().map(|(role,value)|format!("{role}: {}",value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string()))).collect::<Vec<_>>().join("; ")}else{String::new()};
        if !text.is_empty()&&seen.insert(text.clone()){statements.push(text);}
    }
    if !opposite_ground.is_empty(){
        for e in &opposite_ground{
            let Ok(atom)=decode::<Atom>(&e["atom"],"exact explicitly opposing document atom")else{continue;};
            if atom.validate(true).is_err(){continue;}
            let text=dialogue::realize_document_conclusion(s,&json!(atom),grant,c)?.filter(|v|!v.trim().is_empty()).unwrap_or_else(||structural_document_surface(&atom));if seen.insert(text.clone()){statements.push(text);}
        }
    }
    let refuted=rows.is_empty()&&!opposite_ground.is_empty()&&!opposition;
    let proof_established=answer["closureComplete"]==true&&cursor.original_reading["actualCompleteOriginalSourceReading"]==true&&all_witnesses_exact&&complete_surfaces&&!pins.is_empty()&&(!rows.is_empty()||refuted)&&!statements.is_empty()&&!opposition;
    let count=if cursor.original_reading["meaning"]["act"]=="count-query"&&proof_established&&!distinct_bindings.is_empty()&&cursor.queries.iter().any(|q|q.arguments.iter().any(|v|!semantic::variables(v).is_empty())){
        Some(json!({"actualDistinctAttributedSourceBindingCount":distinct_bindings.len(),"actualCountScope":"admitted original source conditional proof closure","actualCompleteDocumentCountEstablished":false,"sourceTruthIndependentlyEstablished":false}))
    }else{None};
    let proof=json!({"schema":"asterion.control.original-document-attributed-query-proof/1","actualOriginalQuestionSource":cursor.replayed_question.as_ref().and_then(|r|r["originalQuestionSource"].as_str()).unwrap_or(&s.source),"actualOriginalQuestionSha256":cursor.original_text_sha256,"actualCurrentDiscourseReference":cursor.replayed_question,
        "actualOriginalNativeQuestionReading":cursor.original_reading,"actualOriginalQuestionAtoms":cursor.queries,"actualOriginalSourcePins":cursor.source_pins,
        "actualNativeConditionalQueryResult":answer,"actualOriginalSourceEvidenceDigests":pins,"actualAllJoinedOriginalProofWitnessesRevalidated":all_witnesses_exact,"actualCompleteGroundedQuerySurfacesRetained":complete_surfaces,"actualAttributedCountProjection":count,"actualRetainedSourceMeaningInventoryIncomplete":cursor.source_meaning_inventory_incomplete,
        "actualAttributedQueryProofEstablished":proof_established,"actualExplicitSourceRefutation":refuted,"actualExplicitSourceOpposition":opposition,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    s.answers["actualOriginalDocumentNativeQueryProof"]=proof.clone();
    if !statements.is_empty(){
        let prefix=match(s.language.as_str(),opposition){("fr",true)=>"Les déclarations des sources se contredisent : ",("fr",false)=>"Selon les relations établies dans les documents sélectionnés : ",("de",true)=>"Die Quellenaussagen widersprechen sich: ",("de",false)=>"Aus den belegten Zusammenhängen der ausgewählten Quellen: ",("ja",true)=>"情報源には矛盾があります：",("ja",false)=>"選択された資料内の関係から：",(_,true)=>"The original source readings conflict: ",_=>"The selected original sources support this attributed result: "};
        let narrative=if let Some(count)=&count{let n=count["actualDistinctAttributedSourceBindingCount"].as_u64().unwrap_or(0);let note=match s.language.as_str(){"fr"=>format!("{n} associations distinctes sont étayées par les passages admis ; ce n’est pas un décompte exhaustif du document."),"de"=>format!("{n} verschiedene Zuordnungen sind durch die aufgenommenen Quellen belegt; dies ist keine vollständige Dokumentzählung."),"ja"=>format!("採用した情報源は {n} 件の異なる対応を裏付けます。文書全体の網羅的な件数ではありません。"),_=>format!("{n} distinct bindings are supported by the admitted original passages; this is not an exhaustive document count.")};format!("{note}\n{}",statements.join("\n"))}else{statements.join("\n")};
        s.responses.insert(0,json!({"text":format!("{prefix}{narrative}"),"basis":"exact-native-original-document-query-proof","sourceTruthIndependentlyEstablished":false}));
    }
    // This proof concerns what the reviewed sources establish. It does not
    // prove the underlying world or a complete exhaustive source survey.
    let span=[0,s.text.len()];let state=if opposition{"conflicting"}else if proof_established{"conditional"}else{"unresolved"};
    s.answers["actualOriginalSourceObligationOutcomeLedger"]=json!({"schema":"asterion.control.native-original-source-obligation-outcomes/1","actualOriginalObjectiveSource":s.source,
        "actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceObligationOutcomes":[{"obligationId":digest("control.exact-original-document-question",&json!([s.source,s.text]))?,
        "originalSpan":span,"originalClauseSha256":sha(&s.text),"nativeMeaningDigest":digest("control.original-document-question-meaning",&proof["actualOriginalNativeQuestionReading"])?,
        "state":state,"originalEvidenceDigests":pins,"compatibleBindingTuples":rows}],"actualAllOriginalSourceObligationsFulfilled":false,
        "sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    s.phase="done".into();s.blocker=Value::Null;Ok(())
    })();
    if s.phase=="document-original-query-proof"{s.document_query_proof=Some(cursor);}outcome
}
