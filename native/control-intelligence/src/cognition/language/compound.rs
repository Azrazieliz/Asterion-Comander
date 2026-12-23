//! Compose independently witnessed utterance clauses without a phrase table.
//! Complete single-utterance parses always take precedence. Segmentation is
//! reversible surface evidence, not inference of causality or authorization.
use super::*;

const SCHEMA:&str="asterion.control.compound-language-checkpoint/1";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Span{start:usize,end:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{
    schema:String,binding:String,spans:Vec<Span>,cursor:usize,
    readings:Vec<Value>,pending:Option<Value>,work:u64,digest:String,
}
fn seal(state:&mut State)->Result<(),String>{state.digest.clear();state.digest=digest("control.compound-language",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())}
fn binding(q:&Value)->Result<String,String>{digest("control.compound-language-input",&json!({"text":q["text"],"modelRevision":q["model"]["revision"],"language":q["language"],"editorialReplay":q["editorialReplay"],"rootCategory":q["rootCategory"]}))}
fn spent(result:&Value,key:&str)->Result<u64,String>{result["progress"][key].as_u64().ok_or_else(||format!("E_LANGUAGE_INVARIANT: missing compound parse work {key}"))}
fn spans(text:&str)->Vec<Span>{
    let mut result=vec![];let mut start=0;let mut quotes=None;let mut stack=vec![];let mut escaped=false;
    let push=|rows:&mut Vec<Span>,start:usize,end:usize|{
        let raw=&text[start..end];let trimmed=raw.trim();if !trimmed.is_empty(){let left=raw.len()-raw.trim_start().len();rows.push(Span{start:start+left,end:start+left+trimmed.len()});}
    };
    for (offset,c) in text.char_indices(){
        let end=offset+c.len_utf8();let previous=text[..offset].chars().next_back();let next=text[end..].chars().next();
        if let Some(quote)=quotes{if escaped{escaped=false;}else if c=='\\'{escaped=true;}else if c==quote{quotes=None;}continue;}
        if matches!(c,'"'|'\x60')||(c=='\''&&!previous.is_some_and(char::is_alphanumeric)&&next.is_some_and(|c|!c.is_whitespace())){quotes=Some(c);continue;}
        match c{'('|'['|'{'=>{stack.push(c);continue;},')'|']'|'}'=>{let want=match c{')'=>'(',']'=>'[',_=>'{'};if stack.pop()!=Some(want){return vec![];}continue;},_=>{}}
        if !stack.is_empty(){continue;}
        let boundary=matches!(c,'.'|'?'|'!'|';')&&next.is_none_or(char::is_whitespace);
        if boundary{push(&mut result,start,end);start=end;}
        else if c=='\n'{push(&mut result,start,offset);start=end;}
    }
    if quotes.is_some()||!stack.is_empty(){return vec![];}
    push(&mut result,start,text.len());result
}
fn response(state:&mut State,grant_work:u64,suspension:Option<&str>,raw:&str)->Result<Value,String>{
    let complete=state.cursor==state.spans.len();
    let understood=state.readings.iter().filter(|row|row["state"]=="understood").count();
    let fully=complete&&understood==state.spans.len();
    let status=if !complete{"suspended"}else if fully{"compound-understood"}else{"compound-partial"};
    let checkpoint=if complete{Value::Null}else{seal(state)?;serde_json::to_value(&*state).map_err(|e|e.to_string())?};
    let mut boundaries=vec![];let mut last=0;
    for span in &state.spans{if last<span.start{boundaries.push(json!({"startByte":last,"endByte":span.start,"text":&raw[last..span.start]}));}last=span.end;}
    if last<raw.len(){boundaries.push(json!({"startByte":last,"endByte":raw.len(),"text":&raw[last..]}));}
    Ok(json!({"state":status,"interpretations":[],"compoundInterpretation":{"schema":"asterion.control.compound-language/1","clauses":state.readings,"clauseCount":state.spans.len(),"understoodClauses":understood,"complete":complete,"fullyUnderstood":fully,"originalSurfacePreserved":true,"boundaries":boundaries,"relation":"ordered-surface-clauses","crossClauseIntentEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false},"checkpoint":checkpoint,"completeSearch":complete,
        "suspension":suspension,"progress":{"grantWork":grant_work,"totalWork":state.work,"clausesProcessed":state.cursor},"generalLanguageQualified":false,"worldFactsAsserted":false}))
}
pub(super) fn parse(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let raw=text(q,"text")?;let grant=q["grant"]["work"].as_u64().unwrap_or(100000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let old=q.get("checkpoint").filter(|cp|cp["schema"]==SCHEMA);
    if q["compoundComprehension"]!=true{if old.is_some(){return Err("E_LANGUAGE_CHECKPOINT: compound comprehension no longer requested".into());}return parser::parse_single(q,cancel);}
    let planned=spans(raw);
    let pin=binding(q)?;let mut used=0;
    let mut state=if let Some(cp)=old{
        let mut state:State=serde_json::from_value(cp.clone()).map_err(|e|format!("E_LANGUAGE_CHECKPOINT: compound clauses {e}"))?;let expected=state.digest.clone();seal(&mut state)?;
        if state.digest!=expected||state.schema!=SCHEMA||state.binding!=pin||state.spans!=planned||state.cursor!=state.readings.len()||state.cursor>state.spans.len(){return Err("E_LANGUAGE_CHECKPOINT: compound source or state changed".into());}state
    }else{
        let base=parser::parse_single(q,cancel)?;
        if base["state"]!="unresolved"||base["completeSearch"]!=true||!base["interpretations"].as_array().is_some_and(Vec::is_empty)||planned.len()<2{return Ok(base);}
        used=spent(&base,"grantWork")?;if used>grant{return Err("E_LANGUAGE_INVARIANT: base parse exceeded compound grant".into());}
        State{schema:SCHEMA.into(),binding:pin,spans:planned,cursor:0,readings:vec![],pending:None,work:spent(&base,"totalWork")?,digest:String::new()}
    };
    let mut suspension=None;
    while state.cursor<state.spans.len(){
        if cancel.load(Ordering::Acquire){suspension=Some("interrupted");break;}
        let remaining=grant.saturating_sub(used);if remaining==0{suspension=Some("renewable-work-grant");break;}
        let retained=(serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(6).saturating_add(4096);
        if retained>=memory{suspension=Some("memory");break;}
        let span=&state.spans[state.cursor];let source=&raw[span.start..span.end];
        let mut request=q.clone();request["text"]=json!(source);request["grant"]["work"]=json!(remaining);request["grant"]["memoryBytes"]=json!(memory-retained);
        let object=request.as_object_mut().ok_or("E_LANGUAGE: compound request object")?;object.remove("checkpoint");object.remove("compoundComprehension");
        if let Some(cp)=&state.pending{request["checkpoint"]=cp.clone();}
        let result=parser::parse_single(&request,cancel)?;
        let actual=spent(&result,"grantWork")?;let work=if result["state"]!="suspended"{actual.max(1)}else{actual};
        used=used.checked_add(work).filter(|used|*used<=grant).ok_or("E_LANGUAGE_INVARIANT: compound work grant exceeded")?;
        state.work=state.work.checked_add(work).ok_or("E_LANGUAGE_RESOURCE: compound work count")?;
        if result["state"]=="suspended"{state.pending=Some(result["checkpoint"].clone());suspension=Some("clause-parse");break;}
        let readings=result["interpretations"].as_array().ok_or("E_LANGUAGE_INVARIANT: clause interpretations")?;
        let verified=result["state"]=="understood"&&readings.len()==1&&(readings[0]["surfaceReplayed"]==true||readings[0]["editorialReplay"]["originalRestored"]==true);
        let row=json!({"startByte":span.start,"endByte":span.end,"text":source,"state":if verified{"understood"}else{result["state"].as_str().filter(|state|*state!="understood").unwrap_or("unresolved")},"interpretations":readings,"completeSearch":result["completeSearch"],"verifiedSingleMeaning":verified});
        state.pending=None;state.readings.push(row);state.cursor+=1;
        if work==0&&state.cursor<state.spans.len(){suspension=Some("renewable-work-grant");break;}
    }
    response(&mut state,used,suspension,raw)
}
