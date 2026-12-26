//! Acquire independent behavior cases from ordinary original conversation,
//! observed retained native Work, and separately authored original text or
//! structured reference observations. Discovery maps exact original spans to
//! actual output roles; it does not manufacture an expected answer.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: original behavior case acquisition {k}"))}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: independent original case acquisition".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn leaf(s:&str)->String{s.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>1&&!matches!(*w,"the"|"and"|"for"|"with"|"that"|"this"|"was"|"are")).map(str::to_owned).collect()}
fn kind(v:&Value)->&'static str{if v.is_string(){"string"}else if v.is_boolean(){"boolean"}else if v.is_number(){"number"}else if v.is_array(){"array"}else if v.is_object(){"record"}else{"null"}}
fn usable_path(p:&str)->bool{!p.is_empty()&&!p.split('/').any(|k|matches!(k,"externalEffectsAuthorized"|"publicationAuthorized"|"activationAuthorized"|"checkpoint"|"context"|"receipt"|"actualNativeExecutionReceipt"|"state"|"status"|"complete"|"objectiveComplete"|"passed"|"digest"))}
#[derive(Clone)]
struct Port{path:String,kind:String,observed_sha:String}
fn ports(v:&Value,path:&str,out:&mut Vec<Port>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>10||out.len()>512{return Ok(());}
    if usable_path(path){out.push(Port{path:path.into(),kind:kind(v).into(),observed_sha:sha(&v.to_string())});}
    if let Some(m)=v.as_object(){for(k,v)in m{let p=format!("{path}/{}",esc(k));if usable_path(&p){ports(v,&p,out,depth+1,c)?;}}}
    if let Some(a)=v.as_array(){for(i,v)in a.iter().enumerate().take(24){ports(v,&format!("{path}/{i}"),out,depth+1,c)?;}}
    Ok(())
}
#[derive(Clone)]
struct Oracle{source:Value,role:String,value:Value,witness:Value,explicit_comparison:Option<String>}
fn json_values(v:&Value,path:&str,source:&Value,out:&mut Vec<Oracle>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>10||out.len()>1024{return Ok(());}
    if usable_path(path)&&!v.is_null(){
        let role=leaf(path);
        out.push(Oracle{source:source.clone(),role,value:v.clone(),witness:json!({"originalPointer":path,"originalValueSha256":sha(&v.to_string()),
            "originalValueDerivedBy":"literal structured source projection"}),explicit_comparison:None});
    }
    if let Some(m)=v.as_object(){for(k,v)in m{let p=format!("{path}/{}",esc(k));if usable_path(&p)||path.is_empty(){json_values(v,&p,source,out,depth+1,c)?;}}}
    if let Some(a)=v.as_array(){for(i,v)in a.iter().enumerate().take(64){json_values(v,&format!("{path}/{i}"),source,out,depth+1,c)?;}}
    Ok(())
}
fn literal(raw:&str)->(Value,&'static str){
    let x=raw.trim();
    if let Ok(v)=serde_json::from_str::<Value>(x){return (v,"original-literal-json");}
    if x.eq_ignore_ascii_case("true"){return (json!(true),"original-literal-boolean");}
    if x.eq_ignore_ascii_case("false"){return (json!(false),"original-literal-boolean");}
    if x.len()>=2&&((x.starts_with('\'')&&x.ends_with('\''))||(x.starts_with('"')&&x.ends_with('"'))){
        return (json!(&x[1..x.len()-1]),"original-quoted-text");
    }
    (json!(x),"original-literal-text")
}
fn text_values(raw:&str,source:&Value,out:&mut Vec<Oracle>,c:&AtomicBool)->R<()>{
    // Use literal original assertions, never model-generated interpretations
    // as expected output. Generic relation syntax and explicit comparison
    // phrasing nominate reviewable mappings from natural-language evidence.
    // Negations and corrections without an expected literal stay unresolved.
    let mut start=0usize;
    for line in raw.split_inclusive('\n'){
        stop(c)?;let clean=line.trim();if clean.is_empty(){start+=line.len();continue;}
        let offset=start+(line.len()-line.trim_start().len());
        let lower=clean.to_ascii_lowercase();
        let mut candidate=None;
        for(marker,comparison)in [
            (" must contain ","contains"),(" should contain ","contains"),(" must mention ","contains"),(" should mention ","contains"),
            (" must equal ","equals"),(" should equal ","equals"),(" should be ","equals"),(" must be ","equals"),
            (" should return ","equals"),(" must return ","equals"),(" is equal to ","equals"),(" equals ","equals"),
            (" is ","equals"),(" = ","equals"),(": ","equals")
        ]{
            if let Some(ix)=lower.find(marker){
                let subject=clean[..ix].trim();
                if subject.is_empty()||words(subject).iter().any(|w|matches!(w.as_str(),"not"|"never"|"instead")){continue;}
                let rhs=&clean[ix+marker.len()..];
                if rhs.trim().is_empty(){continue;}
                candidate=Some((subject,ix+marker.len(),rhs,comparison));break;
            }
        }
        if candidate.is_none()&&source["sourceKind"]=="owner-authored-original-correction"&&
            source["boundOriginalCaseId"].as_str().is_some_and(|x|!x.is_empty()){
            for prefix in ["no, ","actually, ","correction: "]{
                if lower.starts_with(prefix){
                    let rhs=&clean[prefix.len()..];
                    if rhs.split_whitespace().count()<=8&&!rhs.contains('?')&&!rhs.contains(": ")&&!rhs.contains(" should ")&&!rhs.contains(" meant "){
                        candidate=Some(("answer",prefix.len(),rhs,"equals"));
                    }
                    break;
                }
            }
        }
        if let Some((role,at,rhs,comparison))=candidate{
            let trimmed=rhs.trim();
            let lex=if trimmed.ends_with('.')&&!trimmed.starts_with('"')&&!trimmed.starts_with('\''){&trimmed[..trimmed.len()-1]}else{trimmed};
            // Don't treat multi-sentence explanations or explicit commands
            // as an expected literal output. Original authors can state an
            // exact quote, numeric value, or direct short declarative value.
            if !lex.is_empty()&&lex.len()<=1024&&(!lex.contains(". ")||lex.starts_with('"'))&&
                !lex.to_ascii_lowercase().starts_with("not ")&&!lex.to_ascii_lowercase().starts_with("never "){
                let (value,parse)=literal(lex);
                let from=offset+at+(rhs.len()-rhs.trim_start().len());let to=from+lex.len();
                if raw.get(from..to)!=Some(lex){return Err("E_INTEGRITY: original text value span changed".into());}
                out.push(Oracle{source:source.clone(),role:role.to_owned(),value,
                    witness:json!({"originalByteSpan":{"start":from,"end":to},"originalLiteralText":lex,
                        "originalLiteralSha256":sha(lex),"originalValueDerivedBy":parse,"originalAssertionSubject":role}),
                    explicit_comparison:Some(comparison.into())});
            }
        }
        start+=line.len();
    }
    Ok(())
}
fn oracle_inventory(q:&Value,c:&AtomicBool)->R<Vec<Oracle>>{
    let mut out=Vec::new();let mut ids=BTreeSet::new();
    let forbidden:BTreeSet<_>=q["candidateConstructionSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let forbidden_pins:BTreeSet<_>=q["candidateConstructionSourceSha256"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    for row in q["originalOracleEvidence"].as_array().into_iter().flatten(){
        stop(c)?;
        let id=st(row,"sourceId")?;let pin=st(row,"sourceSha256")?;let raw=st(row,"originalText")?;
        let exposed=forbidden.contains(id)||forbidden_pins.contains(pin);
        if !ids.insert(id)||sha(raw)!=pin||raw.len()>512*1024||
            row["originalSelected"]!=true||row["hostOriginalEvidenceRevalidated"]!=true||row["sourceScopeDigest"].as_str().is_none_or(|x|x.len()!=64)||
            row["independentAuthorshipReviewed"]!=true||row["externalEffectsAuthorized"]!=false||
            row["providerReportedOnly"]==true{return Err("E_SCOPE: separately selected independent original authored or measured oracle evidence required".into());}
        let source=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":row["sourceScopeDigest"],"sourceKind":row["sourceKind"],
            "boundOriginalCaseId":row["boundOriginalCaseId"],"hostOriginalEvidenceRevalidated":row["hostOriginalEvidenceRevalidated"],
            "independentAuthorshipReviewed":true,"exposedToCandidateConstruction":exposed});
        if let Ok(v)=serde_json::from_str::<Value>(raw){
            if let Some(role)=row["originalObservedRole"].as_str(){
                out.push(Oracle{source:source.clone(),role:role.into(),value:v.clone(),witness:json!({"originalPointer":"","originalValueSha256":sha(&v.to_string()),
                    "originalValueDerivedBy":"exact original observed value"}),explicit_comparison:Some("equals".into())});
            }
            if v.is_object()||v.is_array(){json_values(&v,"",&source,&mut out,0,c)?;}
            else if row["sourceKind"]=="original-authored-reference-document"&&
                row["boundOriginalCaseId"].as_str().is_some_and(|s|!s.is_empty())&&row["originalObservedRole"].is_null(){
                out.push(Oracle{source,role:"answer".into(),value:v.clone(),witness:json!({"originalPointer":"","originalValueSha256":sha(&v.to_string()),
                    "originalValueDerivedBy":"exact selected original literal answer document"}),explicit_comparison:Some("equals".into())});
            }
        }else{
            let before=out.len();text_values(raw,&source,&mut out,c)?;
            if out.len()==before&&row["sourceKind"]=="original-authored-reference-document"&&
                row["boundOriginalCaseId"].as_str().is_some_and(|s|!s.is_empty())&&raw.trim().len()<=256&&!raw.trim().contains('\n'){
                let text=raw.trim();let a=raw.len()-raw.trim_start().len();
                out.push(Oracle{source,role:"answer".into(),value:json!(text),witness:json!({"originalByteSpan":{"start":a,"end":a+text.len()},
                    "originalLiteralText":text,"originalLiteralSha256":sha(text),"originalValueDerivedBy":"exact selected short original authored answer"}),
                    explicit_comparison:Some("equals".into())});
            }
        }
        if out.len()>1024{return Err("E_RESOURCE: narrow original independent oracle evidence".into());}
    }
    Ok(out)
}
fn document_objective_spans(raw:&str)->Vec<(usize,usize)>{
    // Literal original questions or directive paragraphs. This preserves
    // authored wording and byte spans rather than synthesizing a new test
    // objective from a document's topic. Retain ambiguity for review.
    let mut spans=Vec::new();let mut offset=0usize;
    for block in raw.split_inclusive('\n'){
        let trim=block.trim();let at=offset+(block.len()-block.trim_start().len());
        if !trim.is_empty()&&trim.len()<=8192{
            let words=words(trim);
            if trim.ends_with('?')||words.iter().any(|w|matches!(w.as_str(),"must"|"should"|"required"|"requirement"|"objective"|"implement"|"explain"|"compare"|"design"|"create"|"derive"|"calculate"|"diagnose"|"identify")){
                spans.push((at,at+trim.len()));
            }
        }
        offset+=block.len();if spans.len()>=32{break;}
    }
    if spans.is_empty()&&raw.trim().len()<=8192&&!raw.trim().is_empty(){
        let a=raw.len()-raw.trim_start().len();spans.push((a,a+raw.trim().len()));
    }
    spans
}
fn input_inventory(q:&Value,c:&AtomicBool)->R<BTreeMap<String,Value>>{
    let mut inputs=BTreeMap::new();
    for row in q["observedOriginalInputs"].as_array().into_iter().flatten(){
        stop(c)?;let id=st(row,"caseId")?;
        let source=&row["originalInputWitness"];
        if source["hostOriginalEvidenceRevalidated"]!=true||row["externalEffectsAuthorized"]!=false||
            source["sourceSha256"].as_str().is_none_or(|x|x.len()!=64)||source["sourceId"].as_str().is_none(){return Err("E_SCOPE: exact retained original behavior input required".into());}
        let raw=st(row,"originalInputBytes")?;
        if sha(raw)!=st(source,"sourceSha256")?{return Err("E_INTEGRITY: exact original input projection bytes changed".into());}
        let parsed:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: retained original input projection")?;
        if let Some(document)=row["originalObjectiveDocumentText"].as_str(){
            if parsed["originalObjectiveDocumentText"]!=document||document.len()>512*1024{
                return Err("E_INTEGRITY: original selected objective document projection changed".into());
            }
            let spans=document_objective_spans(document);
            if spans.is_empty(){
                inputs.insert(id.into(),json!({"caseId":id,"domain":"unresolved","originalCaseObjective":"Original source objective document",
                    "originalInputWitness":source,"unresolvedOriginalExecutor":"No bounded clearly authored behavior objective found",
                    "actualOriginalOutputRoleInventory":[]}));
            }
            for(a,b)in spans{
                let objective=document.get(a..b).ok_or("E_INTEGRITY: original source objective span")?;
                let key=format!("{id}:{a}:{b}");
                let mut witness=source.clone();witness["originalObjectiveByteSpan"]=json!({"start":a,"end":b});
                witness["originalObjectiveTextSha256"]=json!(sha(objective));
                inputs.insert(key.clone(),json!({"caseId":key,"domain":"conversation","request":{"operation":"cognition.interact","turns":[{"text":objective,"language":"en"}]},
                    "originalCaseObjective":objective,"originalInputWitness":witness,"actualPriorObservationDigest":Value::Null,
                    "actualOriginalOutputRoleInventory":[{"path":"/answer","kind":"string","actualPriorValueSha256":""}],
                    "originalFailureObservationDigest":Value::Null}));
                if inputs.len()>64{return Err("E_RESOURCE: select narrower authored original objective document".into());}
            }
            continue;
        }
        if (row["request"].is_object()&&parsed["request"]!=row["request"])||(row["turns"].is_array()&&parsed["turns"]!=row["turns"]){
            return Err("E_INTEGRITY: original selected input projection changed".into());
        }
        let (domain,request)=match super::independent_intelligence_suite::original_request(row){
            Ok(v)=>v,
            Err(e)=>{
                inputs.insert(id.to_owned(),json!({"caseId":id,"domain":"unresolved","originalCaseObjective":row["originalCaseObjective"],
                    "originalInputWitness":source,"unresolvedOriginalExecutor":e,"actualOriginalOutputRoleInventory":[]}));
                continue;
            }
        };
        let actual=&row["actualPriorObservation"];
        let mut output_ports=Vec::new();ports(actual,"",&mut output_ports,0,c)?;
        // A completed or failed ordinary answer may be empty; retain the
        // actual ordinary output interface without inventing its value.
        if domain=="conversation"&&!output_ports.iter().any(|p|p.path=="/answer"){
            output_ports.push(Port{path:"/answer".into(),kind:"string".into(),observed_sha:String::new()});
        }
        let ports=output_ports.iter().map(|p|json!({"path":p.path,"kind":p.kind,"actualPriorValueSha256":p.observed_sha})).collect::<Vec<_>>();
        let row=json!({"caseId":id,"domain":domain,"request":request,"originalCaseObjective":row["originalCaseObjective"],"originalInputWitness":source,
            "actualPriorObservationDigest":sha(&actual.to_string()),"actualOriginalOutputRoleInventory":ports,
            "originalFailureObservationDigest":row["originalFailureObservationDigest"]});
        if inputs.insert(id.to_owned(),row).is_some(){return Err("E_SCOPE: duplicate original behavior input identity".into());}
        if inputs.len()>64{return Err("E_RESOURCE: bounded current original behavior case acquisition".into());}
    }
    Ok(inputs)
}
fn bindings(q:&Value,inputs:&BTreeMap<String,Value>,oracles:&[Oracle],c:&AtomicBool)->R<Vec<Value>>{
    let mut result=Vec::new();
    for (id,input) in inputs{
        stop(c)?;
        let objective=words(input["originalCaseObjective"].as_str().unwrap_or(""));
        for oracle in oracles{
            let bound=oracle.source["boundOriginalCaseId"].as_str();
            if bound.is_some_and(|x|!x.is_empty()&&x!=id&&!id.starts_with(&format!("{x}:"))){continue;}
            if oracle.source["sourceId"]==input["originalInputWitness"]["sourceId"]||oracle.source["sourceSha256"]==input["originalInputWitness"]["sourceSha256"]||
                oracle.source["sourceSha256"]==input["originalInputWitness"]["originalDocumentSha256"]{continue;}
            let role_words=words(&oracle.role);
            let semantic_overlap=objective.intersection(&role_words).count();
            if bound.is_none_or(|x|x.is_empty())&&semantic_overlap==0{continue;}
            for p in input["actualOriginalOutputRoleInventory"].as_array().unwrap(){
                let ptr=st(p,"path")?;let shape=st(p,"kind")?;
                let role=leaf(ptr);let role_overlap=role_words.intersection(&words(&role)).count();
                let exact=canon(&oracle.role)==canon(&role);
                let generic_answer=input["domain"]=="conversation"&&ptr=="/answer"&&
                    ((bound==Some(id.as_str())&&(role_words.contains("answer")||role_words.contains("reply")||role_words.contains("response")))||
                    semantic_overlap>=2);
                if !exact&&role_overlap==0&&!generic_answer{continue;}
                let mut expected=oracle.value.clone();let comparison=oracle.explicit_comparison.as_deref().unwrap_or("equals");
                // A textual ordinary answer may be the exact original
                // authored numeric or boolean literal. Bind its observed
                // source spelling, not a generated textual conversion.
                if shape=="string"&&kind(&expected)!="string"{
                    if let Some(raw)=oracle.witness["originalLiteralText"].as_str(){expected=json!(raw);}
                }
                if kind(&expected)!=shape{
                    // Explicitly authored "must contain" original literal
                    // may map to a text/array output. Never make an implicit
                    // type conversion or numeric-string approximation.
                    if comparison!="contains"||!matches!(shape,"string"|"array")||
                        shape=="string"&&!expected.is_string(){continue;}
                }
                // A direct authored factual claim supplies a possible
                // exact expected answer. Do not turn it into a weaker
                // substring success unless the original author said contain.
                if comparison=="contains"&&shape=="string"&&!expected.is_string(){continue;}
                let a=json!({"outputPointer":ptr,"comparison":comparison,"expected":expected});
                if !super::independent_intelligence_suite::assertion(&a)?{continue;}
                let mut row=json!({"originalCaseId":id,"originalDomain":input["domain"],"proposedAssertion":a,
                    "originalOracleWitness":oracle.witness,"originalOracleSource":oracle.source,
                    "actualPriorOutputRole":p,"originalInputWitness":input["originalInputWitness"],
                    "semanticCorrespondenceScore":if exact{100}else{role_overlap*10+semantic_overlap*3+if bound.is_some(){20}else{0}},
                    "literalCorrespondenceRequiresExplicitReview":true,"expectedValueInvented":false,"actualPriorOutputUsedAsOracle":false});
                row["bindingDigest"]=json!(sha(&row.to_string()));result.push(row);
                if result.len()>1024{return Err("E_RESOURCE: narrow original behavior oracle role mapping extent".into());}
            }
        }
    }
    result.sort_by(|a,b|b["semanticCorrespondenceScore"].as_u64().cmp(&a["semanticCorrespondenceScore"].as_u64()).then_with(||a["bindingDigest"].as_str().cmp(&b["bindingDigest"].as_str())));
    result.truncate(256);Ok(result)
}
pub(super) fn acquire(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    let inputs=input_inventory(q,c)?;let oracles=oracle_inventory(q,c)?;let choices=bindings(q,&inputs,&oracles,c)?;
    let complete=q["candidateConstructionProvenanceComplete"]==true;
    let scope=sha(&json!([objective,&inputs,&choices,q["candidateConstructionSourceIds"],q["candidateConstructionSourceSha256"],complete]).to_string());
    let mut groups=BTreeMap::<(String,String),Vec<&Value>>::new();
    for row in &choices{
        groups.entry((st(row,"originalCaseId")?.to_owned(),st(&row["proposedAssertion"],"outputPointer")?.to_owned())).or_default().push(row);
    }
    let automatic=groups.values().filter_map(|rows|{
        // An explicitly associated original source and one exact typed role
        // is deterministic. If more than one different expectation fits,
        // leave it for correspondence review even if one rank looks higher.
        let first=*rows.first()?;
        if first["semanticCorrespondenceScore"].as_u64()!=Some(100)||first["originalOracleSource"]["boundOriginalCaseId"].as_str().is_none_or(|x|x.is_empty())||
            rows.iter().any(|r|r["proposedAssertion"]!=first["proposedAssertion"]){return None;}
        first["bindingDigest"].as_str().map(str::to_owned)
    }).collect::<Vec<_>>();
    let unresolved=inputs.iter().filter(|(id,_)|!choices.iter().any(|r|r["originalCaseId"]==id.as_str()))
        .map(|(id,r)|json!({"originalCaseId":id,"domain":r["domain"],"originalCaseObjective":r["originalCaseObjective"],
            "missing":if r.get("unresolvedOriginalExecutor").is_some(){"actual original input has no isolated pure native executor yet"}else{"separately authored exact observable expected behavior or unresolved original role correspondence"},
            "actualOriginalExecutorBlocker":r["unresolvedOriginalExecutor"],
            "expectedAnswerNotInvented":true})).collect::<Vec<_>>();
    let Some(review)=q["selectedOriginalBindingDigests"].as_array()else{
        return Ok(json!({"state":"review-acquired-original-behavior-case-bindings","scopeDigest":scope,
            "actualOriginalInputs":inputs,"originalOracleBindingChoices":choices,"uniquelyEstablishedOriginalBindingDigests":automatic,
            "underdeterminedCases":unresolved,
            "generatedExpectationsUsedAsOracle":false,"externalEffectsAuthorized":false}));
    };
    if q["caseAcquisitionScopeDigest"]!=scope||review.is_empty()||q["independentOracleAuthorshipAndScopeReviewed"]!=true{
        return Err("E_SCOPE: exact original input and independent literal oracle correspondence review required".into());
    }
    let mut selected=BTreeMap::<String,Vec<&Value>>::new();let mut seen=BTreeSet::new();
    for pin in review{
        let pin=pin.as_str().ok_or("E_TYPE: reviewed original behavior binding")?;
        if !seen.insert(pin){return Err("E_SCOPE: duplicate original reviewed behavior binding".into());}
        let row=choices.iter().find(|r|r["bindingDigest"]==pin).ok_or("E_SCOPE: original behavior binding not reviewed or no longer available")?;
        selected.entry(st(row,"originalCaseId")?.to_owned()).or_default().push(row);
    }
    let construction:BTreeSet<_>=q["candidateConstructionSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let construction_pins:BTreeSet<_>=q["candidateConstructionSourceSha256"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut cases=Vec::new();let mut domains=BTreeSet::new();let mut fresh=BTreeSet::new();let mut oracle_ids=BTreeSet::new();let mut all_oracle_ids=BTreeSet::new();
    let mut missing=unresolved;
    for (id,input) in &inputs{
        let Some(rows)=selected.get(id)else{
            if !missing.iter().any(|r|r["originalCaseId"]==id.as_str()){missing.push(json!({"originalCaseId":id,"domain":input["domain"],
                "missing":"original independent oracle mapping not yet reviewed","expectedAnswerNotInvented":true}));}
            continue;
        };
        let mut assertions=Vec::new();let mut witnesses=Vec::new();let mut roles=BTreeMap::<String,Value>::new();let mut oracle_fresh=true;let mut case_oracle_ids=BTreeSet::new();
        for r in rows{
            let a=r["proposedAssertion"].clone();let ptr=st(&a,"outputPointer")?;
            if let Some(old)=roles.insert(ptr.into(),a.clone()){
                if old!=a{return Err("E_EVIDENCE: selected independently authored expected values conflict at same observable output role".into());}
                continue;
            }
            assertions.push(a);witnesses.push(json!({"source":r["originalOracleSource"],"originalWitness":r["originalOracleWitness"],"reviewedMappingDigest":r["bindingDigest"]}));
            let original_oracle=st(&r["originalOracleSource"],"sourceId")?.to_owned();
            all_oracle_ids.insert(original_oracle.clone());
            if r["originalOracleSource"]["exposedToCandidateConstruction"]==true{oracle_fresh=false;}
            else{case_oracle_ids.insert(original_oracle);}
        }
        let domain=st(input,"domain")?;domains.insert(domain);
        let source=&input["originalInputWitness"];
        let fresh_input=!construction.contains(st(source,"sourceId")?)&&!construction_pins.contains(st(source,"sourceSha256")?)&&
            !source["originalTaskId"].as_str().is_some_and(|id|construction.contains(id))&&
            !source["originalDocumentSha256"].as_str().is_some_and(|pin|construction_pins.contains(pin))&&
            !source["originalQuestionTextSha256"].as_str().is_some_and(|pin|construction_pins.contains(pin));
        let fresh_case=complete&&fresh_input&&oracle_fresh;
        if fresh_case{fresh.insert(domain);oracle_ids.extend(case_oracle_ids);}
        let mut case=json!({"caseId":id,"domain":domain,"request":input["request"],"originalCaseObjective":input["originalCaseObjective"],
            "independentAssertions":assertions,"originalInputWitness":source,"independentOriginalOracleWitness":witnesses,
            "reportedOriginalFailureObservationDigest":input["originalFailureObservationDigest"],"originalInputSourceDisjointFromCandidateConstruction":fresh_input,
            "originalOracleSourceDisjointFromCandidateConstruction":oracle_fresh,"freshIndependentCase":fresh_case,
            "knownConstructionExposedRegressionCase":!fresh_input||!oracle_fresh,
            "candidateAuthoredAcceptance":false,"externalEffectsAuthorized":false});
        case["caseDigest"]=json!(sha(&case.to_string()));cases.push(case);
    }
    let required=["conversation","perception","software-engineering","native-workflow"];
    let missing_domains=required.iter().filter(|d|!domains.contains(**d)).map(|d|json!({"domain":d,"missing":"independent original observed behavior"})).collect::<Vec<_>>();
    let missing_fresh=required.iter().filter(|d|!fresh.contains(**d)).map(|d|json!({"domain":d,"missing":"fresh original observed behavior input"})).collect::<Vec<_>>();
    let body=json!({"schema":"asterion.control.independent-whole-intelligence-suite/1","originalObjective":objective,"cases":cases,
        "coveredDomains":domains,"freshInputDomains":fresh,"missingDomains":missing_domains,"missingFreshInputDomains":missing_fresh,
        "distinctIndependentOracleSources":oracle_ids,"allOriginalOracleSources":all_oracle_ids,"missingOriginalOutcomeEvidence":missing,"sourceCaseAcquisitionScopeDigest":scope,
        "candidateConstructionProvenanceComplete":complete,"candidateConstructionSourceIds":q["candidateConstructionSourceIds"],
        "candidateConstructionSourceSha256":q["candidateConstructionSourceSha256"],"knownConstructionExposedCasesAreRegressionOnly":true,
        "independentOracleAuthorshipReviewed":true,"candidateConstructionSourcesExcludedFromIndependentOracle":true,
        "sourceOracleLabelsInventedByCandidate":false,"wholeIntelligenceCoverageEstablished":false,"externalEffectsAuthorized":false});
    let suite=seal(&body);let projected=super::independent_intelligence_suite::project_inputs(&json!({"suite":suite}),c)?;
    Ok(json!({"state":"review-frozen-original-intelligence-behavior-suite","suite":suite,"inputSuite":projected["inputSuite"],
        "derivedFromOriginalRetainedConversationAndWorkEvidence":true,"externalEffectsAuthorized":false}))
}
