//! Preserve acquired clause meanings and independently evaluate proven
//! read-only questions without conflating variables or granting effects.
use super::*;

const SCHEMA:&str="asterion.control.compound-query-work/1";
fn is_read_only(meaning:&Value)->bool{
    (matches!(meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))&&meaning["atoms"].as_array().is_some_and(|atoms|!atoms.is_empty()))||(meaning["act"]=="scoped-quantified-query"&&meaning["readings"].as_array().is_some_and(|v|(1..=4).contains(&v.len())))
}
fn clause_meaning(row:&Value)->Option<&Value>{
    if row["interpretations"].as_array()?.len()!=1{return None;}
    let interpretation=&row["interpretations"][0];let meaning=interpretation.get("meaning")?;
    if row["verifiedSingleMeaning"]==true&&row["state"]=="understood"{return Some(meaning);}
    if row["state"]=="source-inferred-query"&&row["sourceInferredSingleMeaning"]==true&&row["verifiedSingleMeaning"]==false&&interpretation["independentlyAssessedFrame"]==true&&meaning["composition"]=="independently-learned-semantic-frame/1"&&is_read_only(meaning){return Some(meaning);}None
}
pub(super) fn eligible_read_only_recovery(s:&Interaction,receipt:&Value)->bool{
    if receipt["complete"]!=true||receipt["originalSurfacePreserved"]!=true||receipt["schema"]!="asterion.control.compound-language/1"{return false;}
    let Some(rows)=receipt["clauses"].as_array().filter(|rows|rows.len()>1)else{return false;};
    if !receipt["boundaries"].as_array().is_some_and(|rows|rows.iter().all(|row|row["text"].as_str().is_some_and(|text|text.trim().is_empty()))){return false;}
    rows.iter().all(|row|{
        let start=row["startByte"].as_u64().and_then(|n|usize::try_from(n).ok());let end=row["endByte"].as_u64().and_then(|n|usize::try_from(n).ok());
        start.zip(end).and_then(|(a,b)|s.text.get(a..b)).is_some_and(|text|text.trim_end().ends_with('?')&&Some(text)==row["text"].as_str())&&
            clause_meaning(row).is_none_or(is_read_only)
    })
}
/// A query's source identity survives independently validated role
/// projection. The checkpoint must still replay the exact original clause
/// rather than accepting arbitrary new current meaning.
fn same_clause_meaning(original:&Value,current:&Value)->bool{
 if original==current{return true;}
 let Some(receipts)=current["roleEquivalenceTransfer"].as_array().filter(|v|!v.is_empty())else{return false;};
 let mut restored=current.clone();
 let Some(atoms)=restored["atoms"].as_array_mut()else{return false;};
 let mut seen=BTreeSet::new();
 for receipt in receipts{
  if receipt["sourceDisjointValidated"]!=true||receipt["originalAtom"].is_null()||receipt["transformedAtom"].is_null(){return false;}
  let mut matching=atoms.iter_mut().enumerate().filter(|(i,a)|!seen.contains(i)&&**a==receipt["transformedAtom"]);
  let Some((i,atom))=matching.next()else{return false;};*atom=receipt["originalAtom"].clone();seen.insert(i);
 }
 restored.as_object_mut().map(|m|m.remove("roleEquivalenceTransfer"));
 restored==*original
}
pub(super) fn valid(s:&Interaction)->bool{
    if s.compound.is_null(){return true;}
    if s.compound["schema"]!=SCHEMA{return false;}
    let Some(rows)=s.compound["receipt"]["clauses"].as_array()else{return false;};
    let Some(cursor)=s.compound["cursor"].as_u64().and_then(|n|usize::try_from(n).ok())else{return false;};
    if cursor>=rows.len()||s.compound["results"].as_array().is_none_or(|r|r.len()!=cursor){return false;}
    rows.iter().all(|row|{
        let start=row["startByte"].as_u64().and_then(|n|usize::try_from(n).ok());
        let end=row["endByte"].as_u64().and_then(|n|usize::try_from(n).ok());
        start.zip(end).and_then(|(a,b)|s.text.get(a..b)).is_some_and(|text|Some(text)==row["text"].as_str()&&
            (row["sourceInferredSingleMeaning"]!=true||row["interpretations"][0]["originalClauseSha256"]==asterion_store::persistence::hash(text.as_bytes())))&&clause_meaning(row).is_some_and(is_read_only)
    })&&clause_meaning(&rows[cursor]).is_some_and(|original|same_clause_meaning(original,&s.meaning))
}
fn load(s:&mut Interaction,index:usize)->Result<(),String>{
    let row=s.compound["receipt"]["clauses"].get(index).ok_or("E_LANGUAGE_INVARIANT: compound clause cursor")?.clone();
    let meaning=clause_meaning(&row).filter(|m|is_read_only(m)).ok_or("E_LANGUAGE_INVARIANT: compound query meaning")?.clone();
    if meaning["act"]!="scoped-quantified-query"{atoms(&meaning)?;}
    let tree=&row["interpretations"][0]["tree"];
    if let Some(language)=tree["nodes"].as_array().into_iter().flatten().find(|node|node["id"]==tree["root"]).and_then(|node|node["features"]["language"].as_str()){s.language=language.into();}
    s.compound["cursor"]=json!(index);
    s.meaning=meaning;s.interpretations=row["interpretations"].clone();s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;
    s.response_meanings.clear();s.response_index=0;s.responses.clear();s.plan=Value::Null;s.capability_plans=Value::Null;
    s.image_projection=None;s.phase="interpret".into();Ok(())
}
/// A complete set of independently acquired ground state objectives can
/// be assessed together through the existing symbolic planner. A connective
/// that specifies ordering, selection, conditions or any unrepresented
/// constraint is not silently discarded to create this conjunction.
fn ground_goal_set(receipt:&Value)->Result<Option<Vec<Atom>>,String>{
    if receipt["fullyUnderstood"]!=true{return Ok(None);}
    let rows=receipt["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound goal clauses")?;
    let mut goals=vec![];let mut seen=BTreeSet::new();
    for row in rows{
        let Some(meaning)=clause_meaning(row)else{return Ok(None);};
        if meaning["act"]!="goal"||meaning.as_object().is_none_or(|fields|fields.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"))){return Ok(None);}
        for atom in atoms(meaning)?{
            if atom.validate(true).is_err(){return Ok(None);}
            if seen.insert(atom.key()){goals.push(atom);}
        }
    }
    Ok((!goals.is_empty()).then_some(goals))
}
fn ordered_goal_set(receipt:&Value)->Result<Option<Vec<Vec<Atom>>>,String>{
    if receipt["complete"]!=true||receipt["originalSurfacePreserved"]!=true{return Ok(None);}
    let Some(rows)=receipt["clauses"].as_array().filter(|v|v.len()>1)else{return Ok(None);};
    let mut stages=vec![];
    for (i,row) in rows.iter().enumerate(){
        let text=row["text"].as_str().unwrap_or("").trim_start().to_ascii_lowercase();
        if i>0&&!text.starts_with("then ")&&!text.starts_with("after that, "){return Ok(None);}
        let Some(meaning)=clause_meaning(row)else{return Ok(None);};
        if meaning["act"]!="goal"||meaning.as_object().is_none_or(|fields|fields.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"))){return Ok(None);}
        let goals=atoms(meaning)?;
        if goals.is_empty()||goals.iter().any(|a|a.validate(true).is_err()){return Ok(None);}
        stages.push(goals);
    }
    Ok(Some(stages))
}
pub(super) fn begin(s:&mut Interaction,result:&Value)->Result<(),String>{
    begin_mode(s,result["compoundInterpretation"].clone(),true)
}
pub(super) fn retain_partial(s:&mut Interaction,receipt:Value)->Result<(),String>{
    begin_mode(s,receipt,false)
}
fn begin_mode(s:&mut Interaction,receipt:Value,allow_general_objective:bool)->Result<(),String>{
    let rows=receipt["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound comprehension receipt")?;
    let verified=rows.iter().filter(|row|clause_meaning(row).is_some()).count();
    let all_query=(receipt["fullyUnderstood"]==true||receipt["allReadOnlyClausesInterpretable"]==true)&&rows.iter().all(|row|clause_meaning(row).is_some_and(is_read_only));
    s.pending=None;goal_input::clear(s);lexical_context::clear_pending(s);
    if let Some(stages)=ordered_goal_set(&receipt)?{
        s.meaning=json!({"act":"goal","atoms":stages.last().unwrap(),"orderedMilestones":stages,
            "composition":"source-ordered-compound-goal/1","compoundInterpretation":receipt,
            "proposalOnly":true,"crossClauseOrderEstablished":true,"externalEffectsAuthorized":false});
        s.interpretations=Value::Array(rows.iter().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
        s.phase="interpret".into();s.blocker=Value::Null;return Ok(());
    }
    if let Some(goals)=ground_goal_set(&receipt)?{
        s.meaning=json!({"act":"goal","atoms":goals,"composition":"acquired-compound-goal/1","compoundInterpretation":receipt,
            "proposalOnly":true,"crossClauseOrderEstablished":false,"externalEffectsAuthorized":false});
        s.interpretations=Value::Array(rows.iter().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
        s.phase="interpret".into();s.blocker=Value::Null;return Ok(());
    }
    if all_query{
        s.compound=json!({"schema":SCHEMA,"receipt":receipt,"cursor":0,"results":[]});
        load(s,0)
    }else{
        // Partially acquired clauses are not a completed engineering
        // objective. When the exact reviewed capability catalog is
        // present, let the learned discourse path formulate a candidate
        // over the entire original text and retain this earlier receipt.
        let learned_read_only=eligible_read_only_recovery(s,&receipt)&&s.learning.source_semantic.active_independent_bank(&s.model["revision"]);
        if allow_general_objective&&((learned_read_only&&objective_understanding::begin(s,false))||objective_understanding::begin(s,true)){
            s.objective_analysis["acquiredCompoundReceipt"]=receipt;return Ok(());
        }
        let unknown=rows.iter().filter(|row|clause_meaning(row).is_none()).filter_map(|row|row["text"].as_str()).collect::<Vec<_>>();
        let mut text=if unknown.is_empty(){
            format!("I identified {} separate instructions, but haven't established how their effects or constraints combine.",verified)
        }else if verified==0{"I couldn't establish a reliable meaning for these clauses.".into()}
        else{format!("I could interpret {verified} of {} clauses independently, but the remaining meaning is uncertain.",rows.len())};
        if !unknown.is_empty(){
            let known=rows.iter().filter(|row|clause_meaning(row).is_some()).filter_map(|row|row["text"].as_str()).collect::<Vec<_>>();
            if !known.is_empty(){text.push_str("\nUnderstood: ");text.push_str(&known.join(" | "));}
            text.push_str("\nPlease clarify: ");text.push_str(&unknown.join(" | "));
        }
        s.meaning=json!({"act":"compound-comprehension","receipt":receipt});
        s.answers=json!({"status":if unknown.is_empty(){"compound-interpretation-ready"}else{"compound-comprehension-partial"},"understoodClauses":verified,"clauseCount":rows.len(),"compoundInterpretation":receipt,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;Ok(())
    }
}
pub(super) fn active(s:&Interaction)->bool{!s.compound.is_null()}
pub(super) fn advance(s:&mut Interaction)->Result<(),String>{
    if !active(s)||!matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){return Ok(());}
    let cursor=s.compound["cursor"].as_u64().ok_or("E_LANGUAGE_INVARIANT: compound cursor")? as usize;
    let clause=s.compound["receipt"]["clauses"][cursor].clone();let phase=s.phase.clone();
    let answer=std::mem::take(&mut s.answers);let responses=std::mem::take(&mut s.responses);let blocker=std::mem::take(&mut s.blocker);
    let status=answer["status"].as_str().unwrap_or("");let answered=phase=="done"&&matches!(status,"supported"|"refuted"|"counted"|"alternatives"|"conditional");
    let row=json!({"clause":clause,"meaning":s.meaning,"answer":answer,"responses":responses,"blocker":blocker,"phase":phase,"answered":answered,"externalEffectsAuthorized":false});
    s.compound["results"].as_array_mut().ok_or("E_LANGUAGE_INVARIANT: compound results")?.push(row);
    let count=s.compound["receipt"]["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound clauses")?.len();
    if cursor+1<count{return load(s,cursor+1);}
    let mut compound=std::mem::take(&mut s.compound);let receipt=std::mem::take(&mut compound["receipt"]);let rows=std::mem::take(&mut compound["results"]);
    let mut all=true;let mut inferred=false;
    for row in rows.as_array().ok_or("E_LANGUAGE_INVARIANT: compound result rows")?{
        all&=row["answered"]==true;inferred|=row["clause"]["sourceInferredSingleMeaning"]==true;
        let question=row["clause"]["text"].as_str().unwrap_or("");
        s.responses.push(json!({"text":question}));
        let mut any=false;
        for response in row["responses"].as_array().into_iter().flatten(){if response["text"].as_str().is_some(){any=true;s.responses.push(response.clone());}}
        if !any{s.responses.push(json!({"text":"I couldn't establish an answer from the currently available evidence."}));}
    }
    s.meaning=json!({"act":"compound-comprehension","receipt":receipt});
    s.interpretations=Value::Array(receipt["clauses"].as_array().into_iter().flatten().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
    s.answers=json!({"status":"compound-answered","clauses":rows,"allAnswered":all,"containsSourceInferredReadings":inferred,"clauseCount":count,"crossClauseVariableBindingAssumed":false,"externalEffectsAuthorized":false});s.response_meanings.clear();s.response_index=0;
    s.pending=None;s.blocker=Value::Null;s.plan=Value::Null;s.capability_plans=Value::Null;s.phase="done".into();Ok(())
}
