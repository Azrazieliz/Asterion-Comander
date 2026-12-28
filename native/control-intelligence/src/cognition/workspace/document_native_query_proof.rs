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
    if c.schema!=SCHEMA||c.original_source!=s.source||c.original_text_sha256!=sha(&s.text)||c.original_source_offset!=s.source_text_origin_offset||s.phase!="document-original-query-proof"{return Ok(false);}
    let refs=s.evidence.explanatory_document_refs()?;
    if !c.source_pins.iter().all(|(root,(pin,scope))|refs.iter().any(|(rr,ss,dd,_)|*rr==root.as_str()&&*ss==pin.as_str()&&dd==scope)){return Ok(false);}
    if !local{c.state.validate_resume()?;}
    Ok(true)
}
pub(super) fn begin(s:&mut Interaction,plan:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if s.document_query_proof.is_some()||plan["actualOriginalRequestContract"]["originalObjective"]!=s.text||plan["actualOriginalRequestContract"]["originalStructuralScopeGraph"]["originalSourceSha256"]!=sha(&s.text){return Ok(false);}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let parent=super::interaction_admission_extent(s)?.saturating_mul(8);
    let Some(available)=memory.checked_sub(parent).filter(|v|*v>0)else{return Ok(false);};
    let refs=s.evidence.explanatory_document_refs()?;if refs.is_empty(){return Ok(false);}
    let mut facts=Vec::<Fact>::new();let mut rules=Vec::<Rule>::new();let mut fact_pins=BTreeMap::new();let mut rule_pins=BTreeMap::new();let mut source_pins=BTreeMap::new();let mut inventory_incomplete=false;
    let mut used=0u64;let mut extent=0u64;let work=grant["work"].as_u64().unwrap_or(0);
    let receipts=plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten().chain(plan["actualCanonicalFocusedSemanticReceipts"].as_object().into_iter().flatten().map(|(_,v)|v));
    'admit:for receipt in receipts{if c.load(Ordering::Acquire){return Err("E_CANCELLED: document original proof acquisition".into());}if used>=work/4{inventory_incomplete=true;break;}used+=1;
        let Some(pin)=exact_receipt(&refs,receipt)else{continue;};let root=pin["actualOriginalSourceRoot"].as_str().ok_or("E_INTEGRITY: exact original clause source")?.to_owned();
        source_pins.insert(root.clone(),(pin["actualOriginalSourceSha256"].as_str().unwrap_or("").into(),pin["actualOriginalSourceScopeDigest"].as_str().unwrap_or("").into()));
        let meaning=&receipt["actualIndependentNativeSemanticReading"]["meaning"];
        if meaning["act"]=="assert"{
            for raw in meaning["atoms"].as_array().into_iter().flatten(){if used>=work/4{inventory_incomplete=true;break 'admit;}used+=1;
                let Ok(atom)=decode::<Atom>(raw,"original document query source atom")else{continue;};
                if atom.validate(true).is_err()||atom.predicate=="source_attributed_scoped_clause"{continue;}
                let id=digest("control.exact-document-source-atom",&json!([pin,atom]))?;
                if fact_pins.contains_key(&id){continue;}
                let bytes=super::serialized_extent(&atom)?.saturating_add(super::serialized_extent(&pin)?).saturating_mul(8).saturating_add(512);
                if extent.saturating_add(bytes)>available/3{inventory_incomplete=true;break 'admit;}extent+=bytes;
                fact_pins.insert(id.clone(),pin.clone());facts.push(Fact{id,atom,epistemic:Epistemic::Hypothesis,sources:vec![root.clone()],valid:Interval::default()});
            }
        }else if meaning["act"]=="rule"{
            let(Ok(premises),Ok(conclusion))=(decode::<Vec<Atom>>(&meaning["premises"],"original document rule premises"),decode::<Atom>(&meaning["conclusion"],"original document rule conclusion"))else{continue;};
            if premises.is_empty(){continue;}
            let id=digest("control.exact-document-source-rule",&json!([pin,premises,conclusion]))?;
            if rule_pins.contains_key(&id){continue;}let rule=Rule{id:id.clone(),premises,conclusion,sources:vec![root.clone()],epistemic:Epistemic::Hypothesis};
            if semantic::validate_rule(&rule).is_err(){continue;}
            let bytes=super::serialized_extent(&rule)?.saturating_add(super::serialized_extent(&pin)?).saturating_mul(8).saturating_add(512);
            if extent.saturating_add(bytes)>available/3{inventory_incomplete=true;break;}extent+=bytes;
            rule_pins.insert(id,pin);rules.push(rule);
        }
    }
    drop(refs);s.total_work=s.total_work.saturating_add(used);
    if facts.is_empty(){return Ok(false);}
    let state=ReasonState::new(facts,rules)?;let encoded=encode(&state)?;
    let language=super::source_requested_operation::language_for_structure(s,grant)?;
    let reading=match super::document_open_reading_in_language(&s.text,&s.source,&s.model,Some(&encoded),true,Some(&language),available.saturating_sub(extent),c){
        Ok(Some(v))=>v,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
    if reading["actualSource"]!=s.source||reading["sharedStructuralInterpreter"]!=true||reading["externalEffectsAuthorized"]!=false||reading["meaning"]["act"]!="query"{return Ok(false);}
    let queries=decode::<Vec<Atom>>(&reading["meaning"]["atoms"],"exact original document query")?;if queries.is_empty()||queries.iter().any(|a|a.validate(false).is_err()){return Ok(false);}
    // The branch has only currently exact original attributed source facts
    // and rules, never the owner's goal, world beliefs or historical answers.
    s.document_query_proof=Some(Cursor{schema:SCHEMA.into(),original_source:s.source.clone(),original_text_sha256:sha(&s.text),original_source_offset:s.source_text_origin_offset,
        original_reading:reading,queries,source_pins,fact_pins,rule_pins,state,query_checkpoint:None,source_meaning_inventory_incomplete:inventory_incomplete,proof_closure_ready:false});
    s.phase="document-original-query-proof".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
fn result_pins(c:&Cursor,answer:&Value)->Result<Vec<String>,String>{
    let mut targets=BTreeSet::<String>::new();let by_id=c.state.beliefs.iter().flatten().map(|b|(b.id.as_str(),b)).collect::<BTreeMap<_,_>>();
    for row in answer["conditionalSolutions"].as_array().into_iter().flatten(){
        for e in row["evidence"].as_array().into_iter().flatten(){if let Some(id)=e["belief"].as_str(){
            if let Some(b)=by_id.get(id).copied(){for base in &b.bases{if let Some(pin)=c.fact_pins.get(base){targets.insert(digest("control.document-current-proof-source-pin",pin)?);}}
                for rule in &b.rules_used{if let Some(pin)=c.rule_pins.get(rule){targets.insert(digest("control.document-current-proof-rule-pin",pin)?);}}}
        }}
    }Ok(targets.into_iter().collect())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    if !valid(s,true)?{return Err("E_REVISION: original document proof scope changed".into());}
    let mut cursor=s.document_query_proof.take().ok_or("E_STATE: missing native document proof")?;
    let outcome=(||->Result<(),String>{
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let parent=super::interaction_admission_extent(s)?.saturating_mul(8);
    let available=memory.saturating_sub(parent);let mut work=grant["work"].as_u64().unwrap_or(0);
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
    let result=query::execute(&cursor.state,&cursor.queries,s.time,cursor.query_checkpoint.as_ref(),&json!({"work":work,"memoryBytes":query_memory}),query::Projection::SourceConditional,None,c)?;
    let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
    if result["complete"]!=true{cursor.query_checkpoint=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();return Ok(());}
    let answer=&result["answer"];let pins=result_pins(&cursor,answer)?;
    let rows=answer["conditionalSolutions"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let opposition=rows.iter().any(|row|row["contraryEvidence"].as_array().is_some_and(|v|!v.is_empty()))||answer["conflicts"].as_array().is_some_and(|v|!v.is_empty());
    let mut statements=Vec::new();let mut seen=BTreeSet::new();
    for row in rows{let Ok(bindings)=decode::<Bindings>(&row["bindings"],"exact document query bindings")else{continue;};
        let mut clauses=Vec::new();
        for atom in &cursor.queries{let atom=semantic::substitute_atom(atom,&bindings)?;if atom.validate(true).is_err(){continue;}
            if let Some(text)=dialogue::realize_document_conclusion(s,&json!(atom),grant,c)?{clauses.push(text);}
        }
        let text=if !clauses.is_empty(){clauses.join("; ")}else if !bindings.is_empty(){bindings.iter().map(|(role,value)|format!("{role}: {}",value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string()))).collect::<Vec<_>>().join("; ")}else{String::new()};
        if !text.is_empty()&&seen.insert(text.clone()){statements.push(text);}
    }
    let proof_established=answer["closureComplete"]==true&&!pins.is_empty()&&!rows.is_empty()&&!statements.is_empty()&&!opposition;
    let proof=json!({"schema":"asterion.control.original-document-attributed-query-proof/1","actualOriginalQuestionSource":s.source,"actualOriginalQuestionSha256":sha(&s.text),
        "actualOriginalNativeQuestionReading":cursor.original_reading,"actualOriginalQuestionAtoms":cursor.queries,"actualOriginalSourcePins":cursor.source_pins,
        "actualNativeConditionalQueryResult":answer,"actualOriginalSourceEvidenceDigests":pins,"actualRetainedSourceMeaningInventoryIncomplete":cursor.source_meaning_inventory_incomplete,
        "actualAttributedQueryProofEstablished":proof_established,"actualExplicitSourceOpposition":opposition,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    s.answers["actualOriginalDocumentNativeQueryProof"]=proof.clone();
    if !statements.is_empty(){
        let prefix=match(s.language.as_str(),opposition){("fr",true)=>"Les déclarations des sources se contredisent : ",("fr",false)=>"Selon les relations établies dans les documents sélectionnés : ",("de",true)=>"Die Quellenaussagen widersprechen sich: ",("de",false)=>"Aus den belegten Zusammenhängen der ausgewählten Quellen: ",("ja",true)=>"情報源には矛盾があります：",("ja",false)=>"選択された資料内の関係から：",(_,true)=>"The original source readings conflict: ",_=>"The selected original sources support this attributed result: "};
        s.responses.insert(0,json!({"text":format!("{prefix}{}",statements.join("\n")),"basis":"exact-native-original-document-query-proof","sourceTruthIndependentlyEstablished":false}));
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
