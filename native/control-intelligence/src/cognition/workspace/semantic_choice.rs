//! An owner may select one of several independently replayed acquired
//! readings. Selection resolves meaning, not action authority, and never
//! manufactures a new lexical training witness.
use super::*;
#[path="semantic_choice/answer_invariance.rs"] mod answer_invariance;
#[path="semantic_choice/retained_ambiguity.rs"] mod retained_ambiguity;
pub(super) fn take_current_qualified_portfolios(s:&mut Interaction)->Vec<Value>{retained_ambiguity::take_current(s)}
pub(super) fn reassess_qualified_portfolio(s:&mut Interaction,portfolio:&Value,state:&Value,grant:&Value,work:u64,c:&AtomicBool)->Result<Option<(Value,u64)>,String>{retained_ambiguity::advance(s,portfolio,state,grant,work,c)}
pub(super) fn qualified_portfolio_demands(s:&Interaction,portfolio:&Value)->Result<(Vec<Atom>,bool),String>{retained_ambiguity::required_demand(s,portfolio)}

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
pub(super) fn offer(s:&mut Interaction,result:&Value)->Result<bool,String>{offer_prepared(s,result,&BTreeMap::new())}
/// Use exact current proof before asking a redundant meaning question.
pub(super) fn offer_with_context(s:&mut Interaction,result:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let assessed=match answer_invariance::evaluate(s,result,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};if assessed.as_ref().is_some_and(|r|r["invariantAnswerDelivered"]==true){return Ok(true);}
 let mut labels=BTreeMap::new();
 if matches!(s.language.as_str(),"en"|"auto")&&grant["work"].as_u64().unwrap_or(0)>=512&&result["interpretations"].as_array().is_some_and(|v|(2..=4).contains(&v.len())){
  for row in result["interpretations"].as_array().into_iter().flatten(){let meaning=&row["meaning"];let tree=&row["tree"];let source_language=tree["nodes"].as_array().into_iter().flatten().find(|n|n["id"]==tree["root"]).and_then(|n|n["features"]["language"].as_str());if meaning["act"]!="query"||!meaning["excludedBinding"].is_null()||s.language=="auto"&&source_language!=Some("en"){continue;}let a=atoms(meaning).unwrap_or_default();let [atom]=a.as_slice()else{continue;};
   if let Some(surface)=match dialogue::realize_ambiguity_query(s,atom,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}{if surface["exactRoleAndPolarityReplay"]==true&&surface["speechForcePreserved"]==true{labels.insert(digest("control.acquired-choice-meaning",meaning)?,json!({"text":surface["text"],"exactOriginalMeaningRoleWitnesses":surface["independentSemanticRoleReplay"]["sourceRoleWitnesses"],"actualNativeSurfaceReplayDigest":digest("control.source-ambiguity-query-surface",&surface)?,"exactRoleAndPolarityReplay":true,"speechForcePreserved":true}));}}
  }
 }
 if !offer_prepared(s,result,&labels)?{return Ok(false);}
 if let Some(assessment)=assessed{let lang=assessment["language"].as_str().unwrap_or("en");let mut lines=vec![];
  let choices=&s.discourse[FIELD]["body"]["choices"];for c in assessment["conditionalCases"].as_array().into_iter().flatten(){if let Some(row)=choices.as_array().into_iter().flatten().find(|r|r["meaningDigest"]==c["meaningDigest"]){if let(Some(label),Some(content))=(row["label"].as_str(),c["content"].as_str()){lines.push(format!("{label} — {content}"));}}}
  if !lines.is_empty(){let intro=match lang{"fr"=>"Les éléments actuels permettent de distinguer ces interprétations :","de"=>"Die aktuellen Belege unterscheiden diese Lesarten:","ja"=>"現在の根拠では解釈ごとに次の結果になります。",_=>"Here is what the evidence establishes for the different readings:"};let prefix=format!("{intro}\n{}\n\n",lines.join("\n"));if let Some(response)=s.responses.last_mut(){let previous=response["text"].as_str().unwrap_or("").to_owned();response["text"]=json!(format!("{prefix}{previous}"));}s.answers["actualConditionalMeaningProofs"]=assessment;}
 }
 Ok(true)
}
pub(super) fn assess_acquired_read_only(s:&mut Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 match answer_invariance::evaluate_assessed(s,rows,grant,cancel){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
pub(super) fn assess_open_structural(s:&mut Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 match answer_invariance::evaluate_structural(s,rows,grant,cancel){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>return Err(e)}
}
fn offer_prepared(s:&mut Interaction,result:&Value,labels:&BTreeMap<String,Value>)->Result<bool,String>{
    if result["state"]!="ambiguous"||result["completeSearch"]!=true{return Ok(false);}
    let Some(readings)=result["interpretations"].as_array()else{return Ok(false);};
    let mut meanings=BTreeSet::new();let mut choices=vec![];let mut sources=BTreeSet::from([s.source.clone()]);
    for reading in readings{
        if reading["surfaceReplayed"]!=true&&reading["editorialReplay"]["originalRestored"]!=true{return Ok(false);}
        let meaning=&reading["meaning"];if !admissible(meaning){return Ok(false);}
        let pin=digest("control.acquired-choice-meaning",meaning)?;if !meanings.insert(pin.clone()){continue;}
        sources.extend(reading["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        let generated=labels.get(&pin);let display=generated.and_then(|v|v["text"].as_str()).map(str::to_owned).unwrap_or(label(meaning)?);choices.push(json!({"label":display,"meaningDigest":pin,"interpretation":reading,"exactNativeQuerySurface":generated}));
    }
    if choices.len()<2{return Ok(false);}
    let mut label_counts=BTreeMap::<String,usize>::new();for row in &choices{*label_counts.entry(nonempty(row,"label")?).or_default()+=1;}
    // If the displayed semantics cannot discriminate the alternatives, ask
    // for a rephrasing rather than offer misleadingly identical buttons.
    if label_counts.values().any(|&count|count!=1){return Ok(false);}
    choices.sort_by_key(|row|row["label"].as_str().unwrap_or("").to_owned());
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"modelRevision":s.model["revision"],"language":s.language,"time":s.time,
        "originalUtteranceDigest":digest("control.acquired-choice-original",&json!(s.text))?,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOriginOffset":s.source_text_origin_offset,"choices":choices,"sourceDependencies":sources});
    let digest=digest("control.acquired-choice",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    lexical_context::clear_pending(s);goal_input::clear(s);
    s.discourse[FIELD]=json!({"body":body,"digest":digest});
    let public=choices.iter().enumerate().map(|(i,row)|json!({"option":i+1,"label":row["label"]})).collect::<Vec<_>>();
    let native_languages=choices.iter().filter_map(|row|{let proof=&row["interpretation"];let tree=&proof["tree"];tree["nodes"].as_array()?.iter().find(|n|n["id"]==tree["root"]).and_then(|n|n["features"]["language"].as_str())}).collect::<BTreeSet<_>>();
    let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.as_str()}else if native_languages.len()==1{native_languages.first().copied().unwrap_or("en")}else{"en"};
    let mut response=match language{"fr"=>"Plusieurs interprétations sont possibles. Laquelle vouliez-vous dire ?","de"=>"Mehrere Lesarten sind möglich. Welche meinst du?","ja"=>"複数の解釈が考えられます。どの意味ですか？",_=>"I found more than one supported reading. Which did you mean?"}.to_owned();
    for row in &public{response.push_str(&format!("\n{}. {}",row["option"],row["label"].as_str().unwrap_or("")));}
    response.push_str(match language{"fr"=>"\nVous pouvez répondre par le numéro ou reformuler la demande.","de"=>"\nDu kannst die Nummer nennen oder die Frage anders formulieren.","ja"=>"\n番号で答えるか、質問を言い換えてください。",_=>"\nYou can reply with the option number or restate the request."});
    if s.language=="auto"&&native_languages.len()==1{s.language=language.to_owned();}s.meaning=Value::Null;s.answers=json!({"status":"acquired-meaning-ambiguous","options":public,"externalEffectsAuthorized":false});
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
    s.meaning["clarifiedBy"]=json!({"schema":SCHEMA,"source":body["originalSource"],"referenceSources":body["sourceDependencies"],"option":index+1,"originalTextSha256":body["originalTextSha256"],"actualOriginalSourceOriginOffset":body["actualOriginalSourceOriginOffset"],"actualOriginalSelectedMeaningDigest":choice["meaningDigest"]});
    let mut selected=proof.clone();selected["meaning"]=s.meaning.clone();selected["surfaceReplayed"]=json!(false);selected["surfaceScope"]=json!("original-owner-utterance");
    selected["originalAcquiredMeaningDigest"]=choice["meaningDigest"].clone();selected["ownerSelected"]=json!(true);
    s.interpretations=json!([selected]);if let Some(language)=body["language"].as_str().filter(|lang|*lang!="auto").or_else(||{let tree=&proof["tree"];tree["nodes"].as_array().into_iter().flatten().find(|node|node["id"]==tree["root"]).and_then(|node|node["features"]["language"].as_str())}){s.language=language.into();}
    s.time=decode(&body["time"],"original acquired meaning time")?;
    clear(s);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="interpret".into();experience(s,"language.owner-meaning-clarification",1,Some(true),Value::Null);Ok(true)
}
