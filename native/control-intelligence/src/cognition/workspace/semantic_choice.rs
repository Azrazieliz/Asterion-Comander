//! An owner may select one of several independently replayed acquired
//! readings. Selection resolves meaning, not action authority, and never
//! manufactures a new lexical training witness.
use super::*;
const FIELD:&str="pendingAcquiredMeaning";
const SCHEMA:&str="asterion.control.acquired-meaning-clarification/1";
pub(super) fn admissible(meaning:&Value)->bool{
    matches!(meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))&&atoms(meaning).is_ok()
}
pub(super) fn label(meaning:&Value)->Result<String,String>{
    let rows=atoms(meaning)?;let mut parts=vec![];
    for atom in rows{
        let roles=atom.arguments.iter().map(|arg|{
            if let Some(text)=arg.as_str(){text.to_owned()}
            else if let Some(var)=arg["var"].as_str(){format!("which {}",var.replace('_'," "))}
            else{arg.to_string()}
        }).collect::<Vec<_>>();
        let name=atom.predicate.replace('_'," ");
        parts.push(format!("{}{} ({})",if atom.negative{"not "}else{""},name,roles.join(", ")));
    }
    let kind=match meaning["act"].as_str(){Some("count-query")=>"Count",Some("alternative-query")=>"Compare alternatives for",_=>"Ask about"};
    Ok(format!("{kind} {}",parts.join(" and ")))
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
pub(super) fn offer(s:&mut Interaction,result:&Value)->Result<bool,String>{
    if result["state"]!="ambiguous"||result["completeSearch"]!=true{return Ok(false);}
    let Some(readings)=result["interpretations"].as_array()else{return Ok(false);};
    let mut meanings=BTreeSet::new();let mut choices=vec![];let mut sources=BTreeSet::from([s.source.clone()]);
    for reading in readings{
        if reading["surfaceReplayed"]!=true&&reading["editorialReplay"]["originalRestored"]!=true{return Ok(false);}
        let meaning=&reading["meaning"];if !admissible(meaning){return Ok(false);}
        let pin=digest("control.acquired-choice-meaning",meaning)?;if !meanings.insert(pin.clone()){continue;}
        sources.extend(reading["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        choices.push(json!({"label":label(meaning)?,"meaningDigest":pin,"interpretation":reading}));
    }
    if choices.len()<2{return Ok(false);}
    let mut label_counts=BTreeMap::<String,usize>::new();for row in &choices{*label_counts.entry(nonempty(row,"label")?).or_default()+=1;}
    // If the displayed semantics cannot discriminate the alternatives, ask
    // for a rephrasing rather than offer misleadingly identical buttons.
    if label_counts.values().any(|&count|count!=1){return Ok(false);}
    choices.sort_by_key(|row|row["label"].as_str().unwrap_or("").to_owned());
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"modelRevision":s.model["revision"],"language":s.language,"time":s.time,
        "originalUtteranceDigest":digest("control.acquired-choice-original",&json!(s.text))?,"choices":choices,"sourceDependencies":sources});
    let digest=digest("control.acquired-choice",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    lexical_context::clear_pending(s);goal_input::clear(s);
    s.discourse[FIELD]=json!({"body":body,"digest":digest});
    let public=choices.iter().enumerate().map(|(i,row)|json!({"option":i+1,"label":row["label"]})).collect::<Vec<_>>();
    let mut response=String::from("I found more than one supported reading. Which did you mean?");
    for row in &public{response.push_str(&format!("\n{}. {}",row["option"],row["label"].as_str().unwrap_or("")));}
    response.push_str("\nYou can reply with the option number or restate the request.");
    s.meaning=Value::Null;s.answers=json!({"status":"acquired-meaning-ambiguous","options":public,"externalEffectsAuthorized":false});
    s.capability_plans["pendingSemanticChoices"]=json!(public);s.responses.push(json!({"text":response}));
    reject(s,"acquired-meaning-clarification",json!({"options":public,"originalSource":s.source,"originalUtterancePreserved":true}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};
    let body=&record["body"];
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.acquired-choice",body)?{return Err("E_EVIDENCE: pending acquired meaning identity changed".into());}
    let choices=body["choices"].as_array().filter(|rows|rows.len()>1).ok_or("E_EVIDENCE: missing acquired meanings")?;
    let labels=choices.iter().map(|row|row["label"].clone()).collect::<Vec<_>>();
    let Some(index)=dialogue::select_option(&s.text,&labels)else{clear(s);return Ok(false);};
    if body["modelRevision"]!=s.model["revision"]{
        clear(s);reject(s,"acquired-meaning-revoked",json!({"needsNewRequest":true}));return Ok(true);
    }
    let choice=&choices[index];let proof=&choice["interpretation"];let meaning=&proof["meaning"];
    if !admissible(meaning)||choice["meaningDigest"]!=digest("control.acquired-choice-meaning",meaning)?||
        proof["surfaceReplayed"]!=true&&proof["editorialReplay"]["originalRestored"]!=true{return Err("E_EVIDENCE: selected acquired proof changed".into());}
    let needed=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(8).saturating_add(crate::cognition::engineering::resident_bytes(choice)?.saturating_mul(4));
    if needed>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed});return Ok(true);}
    s.meaning=meaning.clone();s.meaning["composition"]=json!("owner-selected-acquired-meaning/1");
    s.meaning["clarifiedBy"]=json!({"schema":SCHEMA,"source":body["originalSource"],"referenceSources":body["sourceDependencies"],"option":index+1});
    let mut selected=proof.clone();selected["meaning"]=s.meaning.clone();selected["surfaceReplayed"]=json!(false);selected["surfaceScope"]=json!("original-owner-utterance");
    selected["originalAcquiredMeaningDigest"]=choice["meaningDigest"].clone();selected["ownerSelected"]=json!(true);
    s.interpretations=json!([selected]);if let Some(language)=body["language"].as_str().filter(|lang|*lang!="auto").or_else(||{let tree=&proof["tree"];tree["nodes"].as_array().into_iter().flatten().find(|node|node["id"]==tree["root"]).and_then(|node|node["features"]["language"].as_str())}){s.language=language.into();}
    s.time=decode(&body["time"],"original acquired meaning time")?;
    clear(s);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="interpret".into();experience(s,"language.owner-meaning-clarification",1,Some(true),Value::Null);Ok(true)
}
