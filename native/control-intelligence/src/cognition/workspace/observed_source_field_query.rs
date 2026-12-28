//! Productive lookup over exact admitted connector observations. The live
//! schema supplies field roles; native original-language structure and
//! lexical evidence bind the request. A field value is not a world fact.
use super::*;
use super::super::super::relational_observation::{Source,EvidenceFact};
const WORK:&str="source-observed-field-proof";
fn words(raw:&str)->Vec<String>{
    let mut result=Vec::new();let mut word=String::new();let mut lower=false;
    for ch in raw.chars(){if !ch.is_alphanumeric(){if !word.is_empty(){result.push(std::mem::take(&mut word));}lower=false;continue;}
        if ch.is_uppercase()&&lower&&!word.is_empty(){result.push(std::mem::take(&mut word));}lower=ch.is_lowercase();for n in ch.to_lowercase(){word.push(n);}}
    if !word.is_empty(){result.push(word);}result
}
fn leaf(path:&str)->String{path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn parent(path:&str)->&str{path.rsplit_once('/').map_or("",|(p,_)|p)}
fn span(v:&Value,text:&str)->Option<[usize;2]>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some([a,b])}
fn exact_field<'a>(source:&Source,f:&'a EvidenceFact)->Option<(&'a str,&'a Value)>{
    if f.predicate!="tool_observed_field"||f.arguments.first()?.as_str()!=Some(source.id.as_str())||f.sources.len()!=1||f.sources[0]!=source.root{return None;}
    let path=f.arguments.get(1)?.as_str()?;let value=f.arguments.get(2)?;
    (source.payload.pointer(path)==Some(value)&&!value.is_object()&&!value.is_array()&&!value.is_null()).then_some((path,value))
}
fn contains_phrase(role:&str,phrase:&str)->bool{
    let role=words(role);let phrase=words(phrase);!phrase.is_empty()&&role.windows(phrase.len()).any(|s|s==phrase.as_slice())
}
fn covers(word:&str,roles:&BTreeSet<String>)->bool{roles.contains(word)}
struct Candidate<'a>{source:&'a Source,fact:&'a EvidenceFact,path:&'a str,value:&'a Value,field_roles:BTreeSet<String>,entity_roles:BTreeSet<String>,entity_pins:Vec<String>,field_witnesses:Vec<Value>}
fn selected_question(contract:&Value)->Option<Value>{
    let rows=contract["candidateObligations"].as_array()?;let primary=control_language_structure::discourse::requested_content_clauses(contract).into_iter().filter(|r|super::super::source_requested_operation::primary_scope(r,rows)).collect::<Vec<_>>();
    let [row]=primary.as_slice()else{return None;};
    if row["negativeDirectiveSignal"]==true||row["directiveMorphology"]==true||!contract["actualOriginalRequestSentenceSegments"].as_array().is_some_and(|s|s.len()==1&&s[0]["questionPunctuation"]==true){return None;}
    Some(row.clone())
}
fn exact_role_words(original:&str,row:&Value)->BTreeSet<String>{
    row["originalArgumentRoles"].as_array().into_iter().flatten().filter_map(|r|span(&r["originalSpan"],original)).flat_map(|[a,b]|words(&original[a..b])).collect()
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if s.blocker["actualSourceFieldRoleInventoryIncomplete"]==true{s.blocker=Value::Null;}
    let mut spent=0;let result=answer_measured(s,grant,c,&mut spent);
    if result.as_ref().is_ok_and(|r|*r){experience(s,"integration.observed-field-recall",spent,Some(true),Value::Null);}else{s.total_work=s.total_work.saturating_add(spent);}
    result
}
fn answer_measured(s:&mut Interaction,grant:&Value,c:&AtomicBool,cost:&mut u64)->Result<bool,String>{
    if !s.meaning.is_null()||!s.text.trim_end().ends_with(['?','？']){return Ok(false);}
    let inputs=super::super::observed_relational_dialogue::actual_inputs(s,false);if inputs.is_empty(){return Ok(false);}
    let language=super::super::source_requested_operation::language_for_structure(s,grant)?;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);
    let structure=if language=="en"{control_language_structure::embedded::model(memory/3).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/3).ok().flatten().map(|p|&p.model)};
    let Some(model)=structure else{return Ok(false);};let contract=super::super::source_requested_operation::request_contract(s,model,memory/2,c)?;
    let Some(row)=selected_question(&contract)else{return Ok(false);};
    let role_words=exact_role_words(&s.text,&row);let role_texts=row["originalArgumentRoles"].as_array().into_iter().flatten().filter_map(|r|span(&r["originalSpan"],&s.text)).map(|[a,b]|s.text[a..b].to_owned()).collect::<Vec<_>>();
    if role_words.is_empty(){return Ok(false);}
    let required_scan=inputs.iter().map(|(_,facts)|facts.len()as u64).fold(0,u64::saturating_add);
    if required_scan.saturating_mul(6)>work{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":required_scan.saturating_mul(6),"actualSourceFieldRoleInventoryIncomplete":true});return Ok(false);}
    let mut families=BTreeMap::<String,BTreeSet<String>>::new();let mut slots=Vec::new();let mut records=BTreeMap::<(&str,&str,&str),Vec<(&EvidenceFact,&str,&Value)>>::new();let mut extent=0u64;
    for (source,facts) in &inputs{for fact in facts{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native observed source field selection".into());}
        *cost=cost.saturating_add(1);if *cost>work/6{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":cost.saturating_mul(6),"actualSourceFieldRoleInventoryIncomplete":true});return Ok(false);}
        let Some((path,value))=exact_field(source,fact)else{continue;};let field=leaf(path);let terms=words(&field).into_iter().collect::<BTreeSet<_>>();if terms.is_empty(){continue;}
        extent=extent.saturating_add((path.len()+field.len()+256)as u64);if extent>memory/12{s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent.saturating_mul(12),"actualSourceFieldRoleInventoryIncomplete":true});return Ok(false);}
        families.entry(field.clone()).or_insert(terms);records.entry((&source.root,&source.id,parent(path))).or_default().push((fact,path,value));slots.push((source,fact,path,value,field));
    }}
    let mut role_matches=BTreeMap::<String,(BTreeSet<String>,Vec<Value>)>::new();
    for (family,terms) in &families{if terms.iter().all(|w|covers(w,&role_words)){role_matches.insert(family.clone(),(terms.clone(),vec![json!({"actualExactOriginalFieldRoleTerms":terms,"actualOriginalQuestionClause":row["clauseId"]})]));}}
    if role_matches.is_empty(){
        // Build lexical anchors from the actual admitted schema, not a
        // service-specific field inventory. Only exact or unique source
        // senses can qualify this as a possible field role.
        let ontology=families.iter().map(|(field,terms)|json!({"operationId":field,"anchorConcepts":terms.iter().flat_map(|term|["n","a"].into_iter().map(move |pos|json!({"lemma":term,"partOfSpeech":pos,"sourceRole":"argument"}))).collect::<Vec<_>>()})).collect::<Vec<_>>();
        let prior=super::super::objective_executive::source_work(s,WORK).cloned();
        let result=match control_language_structure::operation_grounding::acquire(model,&s.text,&contract,&json!(ontology),prior.as_ref(),work/3,memory/3,c){Ok(r)=>r,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
        *cost=cost.saturating_add(result["actualWorkThisGrant"].as_u64().unwrap_or(0));if result["complete"]!=true{
            super::super::objective_executive::retain_source_work(s,WORK,result.get("checkpoint").filter(|p|p.is_object()).cloned());
            s.blocker=result["blocker"].clone();if !s.blocker.is_object(){s.blocker=json!({"kind":"renewable-work-grant","minimumWork":work.saturating_mul(2).max(1)});}s.blocker["actualSourceFieldRoleInventoryIncomplete"]=json!(true);return Ok(false);
        }super::super::objective_executive::retain_source_work(s,WORK,None);
        for clause in result["actualNativeOperationReadings"].as_array().into_iter().flatten().filter(|r|r["originalClauseId"]==row["clauseId"]){
            for candidate in clause["candidateOperations"].as_array().into_iter().flatten(){
                let Some(field)=candidate["operationId"].as_str()else{continue;};if !families.contains_key(field){continue;}
                let witnesses=candidate["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().filter(|r|r["actualOriginalRoleAttachment"]!="competing-original-structural-role-head"&&(r["exactSourceConceptLabel"]==true||r["uniqueOriginalSourceSense"]==true)).cloned().collect::<Vec<_>>();
                let observed=witnesses.iter().filter_map(|r|span(&r["actualOriginalRoleSpan"],&s.text)).flat_map(|[a,b]|words(&s.text[a..b])).collect::<BTreeSet<_>>();
                let anchors=witnesses.iter().filter_map(|r|r["nativeOntologyConcept"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
                if !observed.is_empty()&&families[field].is_subset(&anchors){role_matches.insert(field.to_owned(),(observed,witnesses));}
            }
        }
    }
    let mut candidates=Vec::new();
    for (source,fact,path,value,field) in slots{
        let Some((field_roles,field_witnesses))=role_matches.get(&field)else{continue;};let mut entity_roles=BTreeSet::new();let mut entity_pins=Vec::new();
        // Every actual observed scalar sibling is a possible instance
        // identity. Never require known provider id/name/repository keys.
        for &(other,p,v) in records.get(&(source.root.as_str(),source.id.as_str(),parent(path))).into_iter().flatten(){
            *cost=cost.saturating_add(1);if *cost>work{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":cost.saturating_mul(2),"actualSourceFieldRoleInventoryIncomplete":true});return Ok(false);}
            if p==path{continue;}
            let literal=v.as_str().map(str::to_owned).or_else(||v.is_number().then(||v.to_string()));let Some(literal)=literal else{continue;};
            if role_texts.iter().any(|r|contains_phrase(r,&literal)){let w=words(&literal);if !w.is_empty(){entity_roles.extend(w);entity_pins.push(other.id.clone());}}
        }
        candidates.push(Candidate{source,fact,path,value,field_roles:field_roles.clone(),entity_roles,entity_pins,field_witnesses:field_witnesses.clone()});
    }
    // A strict structural role match dominates a weaker exact field
    // occurrence only if it resolves additional original identity roles.
    // Equal competing candidates are not decided by position or provider.
    let best=candidates.iter().map(|r|r.entity_roles.len()).max().unwrap_or(0);
    candidates.retain(|r|r.entity_roles.len()==best);candidates.sort_by(|a,b|(&a.source.root,&a.source.id,a.path).cmp(&(&b.source.root,&b.source.id,b.path)));
    candidates.dedup_by(|a,b|a.source.root==b.source.root&&a.source.id==b.source.id&&a.path==b.path);
    let [selected]=candidates.as_slice()else{
        if !candidates.is_empty(){s.discourse["actualUnresolvedObservedSourceFieldAlternatives"]=json!({"originalOwnerSource":s.source,"originalQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes()),"candidateOriginalSourceFields":candidates.iter().map(|r|json!({"source":r.source.root,"sourceSha256":r.source.sha,"path":r.path,"fieldRoleWitnesses":r.field_witnesses,"identifiedRoleTerms":r.entity_roles})).collect::<Vec<_>>(),"actualOriginalFieldBindingNotUnique":true,"externalEffectsAuthorized":false});}
        return Ok(false);
    };
    let source=selected.source;let mut covered=selected.field_roles.clone();covered.extend(selected.entity_roles.iter().cloned());covered.extend(words(&source.capability));
    let unresolved=contract["sourceTokens"].as_array().into_iter().flatten().filter(|t|matches!(t["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"NUM"|"ADJ"|"ADV"|"VERB"))&&!t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int"))).filter_map(|t|span(&t["originalSpan"],&s.text)).filter(|[a,b]|words(&s.text[*a..*b]).iter().any(|w|!covered.contains(w))).collect::<Vec<_>>();
    let complete=unresolved.is_empty()&&!row["attachedModifierHypotheses"].as_array().is_some_and(|r|r.iter().any(|m|m["negativePolaritySignal"]==true||m["scopeOrAttachmentSignal"]==true));
    let proof=json!({"schema":"asterion.control.native-observed-source-field-proof/1","originalQuestionSource":s.source,"originalQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceRoot":source.root,"originalReceiptSha256":source.sha,"requestId":source.id,"actualExactOriginalFieldPointer":selected.path,"actualObservedFieldValue":selected.value,"actualObservedFactId":selected.fact.id,"actualEntitySourceFactIds":selected.entity_pins,"actualNativeSourceRoleWitnesses":selected.field_witnesses,"actualUnresolvedOriginalContentSpans":unresolved,"actualFullOriginalReadInterpretationEstablished":complete,"providerSourceTruthIndependentlyEstablished":false,"additionalToolInvocation":false,"externalEffectsAuthorized":false});
    let pin=digest("control.exact-observed-source-field-proof",&proof)?;let label=leaf(selected.path);let value=selected.value.as_str().map(str::to_owned).unwrap_or_else(||selected.value.to_string());
    let text=match language.as_str(){"fr"=>format!("La réponse observée indique {label} : {value}."),"de"=>format!("Die beobachtete Antwort enthält {label}: {value}."),"ja"=>format!("観測された応答の {label} は {value} です。"),_=>format!("The observed source reports {label}: {value}.")};
    s.meaning=json!({"act":"query","composition":"native-observed-source-field-role-query/1","utteranceSource":s.source,"operandSources":[source.root],"actualOriginalQuestionRole":row,"externalEffectsAuthorized":false});
    s.answers=json!({"status":"integration-observation-supported","sourceRoot":source.root,"requestId":source.id,"originalReceiptSha256":source.sha,"observedField":selected.path,"observedValue":selected.value,"actualNativeObservedSourceFieldProof":proof,"actualOriginalSourceObligationOutcomeLedger":{"schema":"asterion.control.native-original-source-obligation-outcomes/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceObligationOutcomes":[{"originalSpan":[0,s.text.len()],"originalClauseSha256":asterion_store::persistence::hash(s.text.as_bytes()),"nativeMeaningDigest":pin,"state":if complete{"fulfilled"}else{"conditional"},"originalEvidenceDigests":[pin]}],"actualAllOriginalSourceObligationsFulfilled":complete},"worldTruthEstablished":false,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":text,"basis":"exact-native-observed-source-role-proof"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;
    Ok(true)
}
