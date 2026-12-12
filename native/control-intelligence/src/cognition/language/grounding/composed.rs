//! Opt-in application to an original utterance, not a command interpreter.
//! Only a uniquely parsed, closed, single proposition can supply arguments.
//! The program sees its ordered operands, never the source, tree or evidence.
//! Input: model, text, language and lexeme. Optional tree/programDigest pins
//! constrain the selected proof only after parsing; manual input is excluded.
//! Output: result is the raw computation. composition.truth alone applies
//! polarity. Neither is inserted into working memory or asserted as fact.
use super::*;

const SCHEMA:&str="asterion.control.grounded-composition/1";

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Cursor {
    schema:String,binding:String,source_work:u64,
    // Before interpretation, inner is the parser cursor. Once the source is
    // retained it can only be the independently bound application cursor.
    source:Option<Witness>,inner:Option<Value>,digest:String,
}

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Witness { tree:Value,evidence:Vec<String> }

impl Cursor {
    fn seal(&mut self)->Result<(),String>{
        self.digest.clear();
        self.digest=digest("control-grounded-composition-state",&serde_json::to_value(&*self).map_err(|e|e.to_string())?)?;
        Ok(())
    }
    fn open(request:&Value,binding:String)->Result<Self,String>{
        let Some(checkpoint)=request.get("checkpoint") else {
            return Ok(Self{schema:SCHEMA.into(),binding,source_work:0,source:None,inner:None,digest:String::new()});
        };
        let mut state:Self=serde_json::from_value(checkpoint.clone()).map_err(|e|format!("E_LANGUAGE_GROUNDING: composition cursor: {e}"))?;
        let expected=state.digest.clone();state.seal()?;
        if state.schema!=SCHEMA||state.binding!=binding||state.digest!=expected {
            return Err("E_LANGUAGE_GROUNDING: changed or corrupted composition continuation".into());
        }
        Ok(state)
    }
    fn report(mut self,mut result:Value,reused:bool,parse_work:u64)->Result<Value,String>{
        result["stage"]=json!(if self.source.is_some(){"apply"}else{"parse"});
        result["sourceParseReused"]=json!(reused);
        result["sourceWork"]=json!(self.source_work);
        result["sourceWorkThisGrant"]=json!(parse_work);
        result["executionPerformed"]=json!(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)>0);
        result["externalEffectsAuthorized"]=json!(false);
        result["worldFactVerified"]=json!(false);
        result["generalLanguageQualified"]=json!(false);
        // Only the authenticated host may restore this cursor. The seal is
        // corruption detection, not a grant or an independent attestation.
        result["checkpoint"]=if result["state"]=="suspended"{
            self.seal()?;serde_json::to_value(self).map_err(|e|e.to_string())?
        }else{Value::Null};
        Ok(result)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Claim { act:String,atoms:Vec<Relation> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Relation { predicate:Value,arguments:Vec<Value>,#[serde(default)] negative:bool }

fn closed(lexeme:&str,atom:&Relation)->bool {
    let checked=crate::cognition::semantic::Atom{predicate:lexeme.into(),arguments:atom.arguments.clone(),negative:atom.negative};
    if checked.validate(true).is_err(){return false;}
    let mut pending=atom.arguments.iter().collect::<Vec<_>>();
    while let Some(value)=pending.pop(){
        if value["kind"]=="unresolved-lexical-reference"{return false;}
        match value {
            Value::Object(map)=>pending.extend(map.values()),
            Value::Array(values)=>pending.extend(values),
            _=>{}
        }
    }
    true
}

pub(super) fn apply(request:&Value,model:&LanguageModel,cancel:&AtomicBool)->Result<Value,String>{
    let (source,language,lexeme)=(text(request,"text")?,text(request,"language")?,text(request,"lexeme")?);
    if request.get("input").is_some()||request.get("tree").is_some_and(|v|!v.is_object()){
        return Err("E_LANGUAGE_GROUNDING: the parsed claim alone supplies input; a tree can only pin its derivation".into());
    }
    let binding=digest("control-grounded-composition-input",&json!({"model":model.revision,"text":source,
        "language":language,"lexeme":lexeme,"pin":request["programDigest"],"tree":request["tree"]}))?;
    let mut state=Cursor::open(request,binding)?;
    let reused=state.source.is_some();
    let mut grant=request.get("grant").cloned().unwrap_or(json!({}));
    if !grant.is_object(){return Err("E_LANGUAGE_GROUNDING: grant record required".into());}
    let amount=|name:&str,default:u64|grant.get(name).map(|v|v.as_u64().filter(|n|*n>0)
        .ok_or_else(||format!("E_LANGUAGE_GROUNDING: positive {name} grant required"))).unwrap_or(Ok(default));
    let memory=amount("memoryBytes",64<<20)?;
    let work=amount("work",100_000)?;
    let steps=amount("steps",4096)?;
    let mut spent=0;
    let retained=bytes(request)?.saturating_add(bytes(model)?);
    let mut verified=None;
    let unavailable=|needed:u64|json!({"state":"suspended","blocker":{"kind":"memory","minimumMemoryBytes":needed.saturating_add(1)}});
    if state.source.is_none(){
        let reserve=retained.saturating_add(bytes(&state)?);
        if reserve>=memory{return state.report(unavailable(reserve),reused,spent);}
        grant["memoryBytes"]=json!(memory-reserve);
        // Do not let a caller's tree, concept pin or guessed meaning prune
        // alternative parses. Only the original text and language enter here.
        let mut q=json!({"model":model,"language":language,"text":source,"grant":grant});
        if let Some(limits)=request.get("limits"){q["limits"]=limits.clone();}
        if let Some(cp)=state.inner.take(){q["checkpoint"]=cp;}
        let mut parsed=super::super::parse(&q,cancel)?;
        spent=parsed["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_GROUNDING: source work receipt")?;
        state.source_work=parsed["progress"]["totalWork"].as_u64().ok_or("E_LANGUAGE_GROUNDING: cumulative source work")?;
        if parsed["state"]=="suspended"{
            let cp=parsed["checkpoint"].take();
            if cp.is_null(){return Err("E_LANGUAGE_GROUNDING: missing parse continuation".into());}
            state.inner=Some(cp);
            return state.report(json!({"state":"suspended","blocker":{"kind":parsed["suspension"]},
                "policyBoundary":parsed["policyBoundary"]}),reused,spent);
        }
        let interpretations=array(&parsed,"interpretations")?;
        if parsed["state"]!="understood"||parsed["completeSearch"]!=true||interpretations.len()!=1{
            let status=if interpretations.len()>1||parsed["state"]=="ambiguous"{"ambiguous-operational-meaning"}
                else if parsed["state"]=="understood"{"unresolved"}else{text(&parsed,"state")?};
            return state.report(json!({"state":status,"interpretations":interpretations,
                "policyBoundary":parsed["policyBoundary"]}),reused,spent);
        }
        let interpretation=&interpretations[0];
        let tree=&interpretation["tree"];
        let replay=verify_tree(model,tree)?;
        if request.get("tree").is_some_and(|pin|pin!=tree)||replay!=interpretation["meaning"]{
            return Err("E_LANGUAGE_GROUNDING: supplied tree or semantic replay differs from the original source".into());
        }
        verified=Some(replay);
        state.source=Some(Witness{tree:tree.clone(),evidence:serde_json::from_value(interpretation["evidence"].clone())
            .map_err(|e|format!("E_LANGUAGE_GROUNDING: derivation evidence: {e}"))?});
    }
    let reserve=retained.saturating_add(bytes(&state)?);
    if reserve>=memory{return state.report(unavailable(reserve),reused,spent);}
    let witness=state.source.as_ref().ok_or("E_LANGUAGE_GROUNDING: missing source witness")?;
    let tree=&witness.tree;
    let root=array(tree,"nodes")?.iter().find(|n|n["id"]==tree["root"]).ok_or("E_LANGUAGE_GROUNDING: missing root")?;
    let unresolved=|reason:&str|json!({"state":"unresolved","reason":reason});
    let replay=match verified{Some(meaning)=>meaning,None=>verify_tree(model,tree)?};
    let Ok(claim)=serde_json::from_value::<Claim>(replay) else{
        return state.report(unresolved("unsupported semantic scope"),reused,spent);
    };
    let [atom]=claim.atoms.as_slice() else{return state.report(unresolved("one proposition required"),reused,spent);};
    if !matches!(claim.act.as_str(),"assert"|"query")||!closed(lexeme,atom){
        return state.report(unresolved("closed assertion or query required"),reused,spent);
    }
    let Some(rows)=model.lexical_meanings.get(lexeme) else{return state.report(unresolved("unknown concept"),reused,spent);};
    let [row]=rows.as_slice() else{return state.report(json!({"state":"ambiguous-operational-meaning"}),reused,spent);};
    let concept=&row.value;
    if root["lexeme"]!=lexeme||root["controlLexicalMeaning"]!=*concept||atom.predicate!=*concept
        ||request.get("programDigest").is_some_and(|pin|pin!=&concept["programDigest"]){
        return Err("E_LANGUAGE_GROUNDING: the acquired root predicate differs from the selected concept".into());
    }
    if concept["kind"]!="executable-concept"||text(concept,"evidenceDigest").is_err()||row.sources.is_empty()
        ||!row.sources.iter().all(|s|witness.evidence.contains(s))
        ||!witness.evidence.iter().all(|s|model.evidence.contains(s)){
        return state.report(unresolved("source-bound executable evidence required"),reused,spent);
    }
    let analysis=engineering::analyze_program(&concept["program"],None)?;
    if analysis["pure"]!=true||analysis["lexicallyClosed"]!=true||analysis["sourceDigest"]!=concept["programDigest"]{
        return Err("E_LANGUAGE_GROUNDING: changed or non-isolated program".into());
    }
    if spent>=work{return state.report(json!({"state":"suspended","blocker":{"kind":"work"}}),reused,spent);}
    grant["steps"]=json!(steps.min(work-spent));grant["memoryBytes"]=json!(memory-reserve);
    let mut call=json!({"lexeme":lexeme,"programDigest":concept["programDigest"],"input":atom.arguments,"grant":grant});
    if let Some(inner)=state.inner.take(){
        let machine=&inner["machine"]["state"];
        if machine["program"]!=concept["program"]||machine["input"]!=call["input"]{
            return Err("E_LANGUAGE_GROUNDING: continuation no longer belongs to the replayed proposition".into());
        }
        call["checkpoint"]=inner;
    }
    let mut result=apply_input(&call,model,cancel)?;
    result["blocker"]=reserved_blocker(result["blocker"].take(),reserve);
    if result["state"]=="suspended"{state.inner=Some(result["checkpoint"].take());}
    let truth=if result["state"]=="completed"{
        if let Some(value)=result["result"].as_bool(){json!(value^atom.negative)}
        else{result["state"]=json!("unresolved");result["reason"]=json!("predicate did not produce a truth value");Value::Null}
    }else{Value::Null};
    result["composition"]=json!({"act":claim.act,"negative":atom.negative,"truth":truth,"worldFactVerified":false,
        "modelRevision":model.revision,"treeDigest":digest("control-grounded-derivation",tree)?,
        "evidenceDigest":concept["evidenceDigest"],"evidence":witness.evidence});
    state.report(result,reused,spent)
}
