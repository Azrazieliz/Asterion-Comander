//! Social turn understanding grounded in the original lexical graph.
//! A wholly covered conventional speech act is not a request for computation
//! or a factual assertion. No phrase-to-answer lookup or external model.
use super::*;
pub(super) fn recover(s:&mut Interaction,memory:u64,cancel:&AtomicBool)->Result<bool,String>{
    if !matches!(s.language.as_str(),"en"|"auto")||!s.meaning.is_null()||s.text.trim_end().ends_with('?'){return Ok(false);}
    let phrase=s.text.trim().trim_end_matches(['.','!']).trim();
    if phrase.is_empty()||phrase.split_whitespace().count()>4||!phrase.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||matches!(c,'-'|'\''|'’')){return Ok(false);}
    let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;
    if memory<minimum{return Ok(false);}
    let mut lexical=control_language_structure::lexical_knowledge::Bank::new(memory);
    // These are general speech-act roles, not enumerated surface phrases.
    // The complete original phrase must entail the role in the reference graph.
    let mut matches=Vec::new();
    for role in ["greeting","farewell","gratitude"]{
        match lexical.noun_entailment(phrase,role,"",cancel){
            Ok(e) if e["allOriginalSensesCovered"]==true&&e["originalSourceSenseCount"].as_u64().unwrap_or(0)>0=>matches.push((role,e)),
            Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)
        }
    }
    // Source definitions distinguish an expression of appreciation from
    // the feeling itself. A bare conventional expression has no complement
    // that would support an alternative relational sense.
    if matches.is_empty(){
        let lookup=match lexical.lookup(phrase,None,"",cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
        for sense in lookup["senses"].as_array().into_iter().flatten(){
            let words=sense["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str)
                .flat_map(|x|x.split(|c:char|!c.is_alphabetic())).map(str::to_lowercase).collect::<BTreeSet<_>>();
            if (words.contains("expression")||words.contains("acknowledgment"))&&
                (words.contains("gratitude")||words.contains("appreciation")||words.contains("thankfulness")){
                matches.push(("gratitude",json!({"basis":"original expression-of-appreciation definition","originalLexicalSense":sense})));
            }
        }
        matches.dedup_by(|a,b|a.0==b.0);
    }
    // A phrase attested as both a greeting and farewell supports a reciprocal
    // salutation in either context; no ungrounded choice between them needed.
    let compatible=matches.len()==2&&matches.iter().any(|r|r.0=="greeting")&&matches.iter().any(|r|r.0=="farewell");
    let (role,evidence)=if compatible{("salutation",json!({"compatibleRoles":matches}))}
        else if let [(role,evidence)]=matches.as_slice(){(*role,evidence.clone())}else{return Ok(false);};
    // An ordinary reciprocal speech act is realized from the source phrase
    // and its role. It neither asserts knowledge nor performs an action.
    let mut chars=phrase.chars();
    let first=chars.next().unwrap();let surface=format!("{}{}",first.to_uppercase(),chars.as_str());
    let reply=match role{
        "salutation"=>format!("{surface}!"),
        "greeting"=>format!("{surface}! What can I help you with?"),
        "farewell"=>format!("{surface}. Talk to you later."),
        "gratitude"=>"You're welcome.".into(),
        _=>return Ok(false),
    };
    s.objective_analysis=json!({"schema":"asterion.control.source-backed-social-act/1","originalUtterance":s.text,"speechAct":role,
        "sourceCoverage":"whole original phrase","sourceEvidence":evidence,"responsePolicy":"reciprocal social turn",
        "worldFactsAsserted":false,"externalEffectsAuthorized":false});
    s.meaning=json!({"act":"source-social-act","utteranceSource":s.source,"speechAct":role});
    s.answers=json!({"status":"source-social-act-answered","socialAct":s.objective_analysis,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":reply,"speechAct":role}));
    s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    experience(s,"language.source-backed-social-act",1,Some(true),Value::Null);Ok(true)
}
