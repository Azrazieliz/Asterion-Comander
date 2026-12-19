//! Source transformations for a single explicitly selected project revision.
//! The caller owns persistence. A failed requirement discards all edits.
use super::*;
use std::sync::atomic::Ordering;
mod selection;
mod examples;

fn binding(word:&str)->bool{
    let mut chars=word.chars();
    chars.next().is_some_and(|c|c=='_'||c.is_ascii_alphabetic())&&
        chars.all(|c|c=='_'||c.is_ascii_alphanumeric())&&
        !matches!(word,"False"|"None"|"True"|"and"|"as"|"assert"|"async"|"await"|"break"|"class"|"continue"|
        "def"|"del"|"elif"|"else"|"except"|"finally"|"for"|"from"|"global"|"if"|"import"|"in"|"is"|
        "lambda"|"nonlocal"|"not"|"or"|"pass"|"raise"|"return"|"try"|"while"|"with"|"yield"|"__debug__")
}
fn unquote(text:&str)->&str{
    let value=text.trim();
    for q in ["\u{60}\u{60}\u{60}","\u{60}","\"","'"]{
        if let Some(body)=value.strip_prefix(q).and_then(|b|b.strip_suffix(q)){return body;}
    }
    value
}
fn checked(cancel:&AtomicBool)->Result<(),String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source edit interrupted".into());}
    Ok(())
}
fn rename(src:&str,old:&str,new:&str,python:bool,cancel:&AtomicBool)->Result<(String,usize),String>{
    if !binding(old)||!binding(new)||old==new{return Err("Expected two distinct identifier names".into());}
    let bytes=src.as_bytes();
    let mut at=0;let mut last=0;let mut count=0;let mut out=String::new();
    while at<bytes.len(){
        checked(cancel)?;
        let rest=&src[at..];
        if (python&&rest.starts_with('#'))||(!python&&rest.starts_with("//")){
            at+=rest.find('\n').unwrap_or(rest.len());continue;
        }
        if !python&&rest.starts_with("/*"){
            at+=rest[2..].find("*/").ok_or("Unterminated block comment")?+4;continue;
        }
        let ch=rest.chars().next().unwrap();
        if matches!(ch,'\''|'"'|'\u{60}'){
            let delimiter=if rest.starts_with("'''")||rest.starts_with("\"\"\""){&rest[..3]}else{&rest[..1]};
            at+=delimiter.len();
            loop{
                if at>=bytes.len(){return Err("Unterminated string".into());}
                if src[at..].starts_with(delimiter){at+=delimiter.len();break;}
                if bytes[at]==b'\\'{at+=1;}
                at+=src[at..].chars().next().ok_or("Incomplete escape")?.len_utf8();
            }
            continue;
        }
        if ch.is_alphanumeric()||ch=='_'||ch=='$'{
            let end=at+rest.find(|c:char|!(c.is_alphanumeric()||c=='_'||c=='$')).unwrap_or(rest.len());
            let token=&src[at..end];
            if token==new{return Err(format!("The new identifier {new} already occurs in code"));}
            if token==old{
                out.push_str(&src[last..at]);out.push_str(new);last=end;count+=1;
            }
            at=end;
        }else{at+=ch.len_utf8();}
    }
    if count==0{return Err(format!("No code identifier named {old}"));}
    out.push_str(&src[last..]);Ok((out,count))
}
fn python_selection(source:&str,requirement:&str)->Result<Option<(String,Value)>,String>{
    let Some(result)=selection::synthesize(requirement)else{return Ok(None);};
    let evidence=&result["evidence"];let spec=&evidence["contract"];
    let name=spec["function"].as_str().ok_or("Missing function identity")?;
    let arg=spec["parameter"].as_str().ok_or("Missing parameter identity")?;
    let signature=format!("def {name}({arg}):");
    let prefix=format!("def {name}(");
    let mut start=None;let mut stop=source.len();let mut offset=0;let mut prior="";
    let mut body=false;
    for line in source.split_inclusive('\n'){
        let clean=line.trim_end();
        if clean.starts_with(&prefix){
            if start.is_some()||clean!=signature||prior.starts_with('@'){return Err("Ambiguous, decorated or incompatible Python signature".into());}
            start=Some(offset);
        }else if start.is_some()&&stop==source.len()&&!clean.is_empty(){
            if clean.starts_with(char::is_whitespace){body=true;stop=source.len();}
            else{stop=offset;}
        }
        if !clean.is_empty(){prior=clean;}
        offset+=line.len();
    }
    let Some(start)=start else{return Err(format!("No matching top-level {signature} in the selected source"));};
    if !body||source.contains("\"\"\"")||source.contains("'''")||source.contains("\\\n"){
        return Err("Cannot delimit this Python function safely".into());
    }
    let newline=if source.contains("\r\n"){"\r\n"}else{"\n"};
    let generated=evidence["synthesizedSource"].as_str().ok_or("Missing synthesized implementation")?.replace('\n',newline);
    let end=source[..stop].trim_end().len();
    let revised=format!("{}{}{}",&source[..start],generated,&source[end..]);
    Ok(Some((revised,json!({"change":"python-selection","function":name,"contract":spec,
        "comparedInputs":evidence["independentlyComparedInputs"],"sourceDecoded":evidence["conditionRoundTripVerified"]}))))
}
fn operation(src:&str,file:&str,requirement:&str,cancel:&AtomicBool)->Result<(String,Value),String>{
    let python=file.to_ascii_lowercase().ends_with(".py");
    let line=requirement.trim();
    if python{
        if let Some(change)=python_selection(src,line)?{return Ok(change);}
    }
    let line=line.strip_suffix('.').unwrap_or(line);
    let low=line.to_ascii_lowercase();
    let line=if low.starts_with("please "){line[7..].trim_start()}else{line};
    let low=line.to_ascii_lowercase();
    if low.starts_with("rename "){
        let at=low.find(" to ").filter(|i|*i>7).ok_or("Specify the old and new names")?;
        let mut old=line[7..at].trim();
        for kind in ["function ","variable ","method ","class ","identifier "]{
            if let Some(name)=old.strip_prefix(kind){old=name;break;}
        }
        let old=unquote(old);let new=unquote(&line[at+4..]);
        let (new_src,n)=rename(src,old,new,python,cancel)?;
        return Ok((new_src,json!({"change":"rename","from":old,"to":new,"tokens":n})));
    }
    for (verb,connector,all) in [("replace all "," with ",true),("replace "," with ",false),("change "," to ",false)]{
        if !low.starts_with(verb){continue;}
        let (at,_)=low.match_indices(connector).find(|(i,_)|*i>=verb.len()).ok_or("Missing replacement text")?;
        let before=unquote(&line[verb.len()..at]);let after=unquote(&line[at+connector.len()..]);
        if before.is_empty()||before==after{return Err("Expected a nonempty, changed source span".into());}
        let n=src.matches(before).count();
        if n==0||(!all&&n!=1){return Err(format!("The requested source span has {n} matches"));}
        return Ok((src.replace(before,after),json!({"change":"replace","spans":n})));
    }
    Err("No complete source transformation matches this requirement".into())
}
pub(super) fn edit(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let original=q["source"].as_str().ok_or("E_INPUT: project source")?;
    let file=q["filename"].as_str().ok_or("E_INPUT: source filename")?;
    let requirements=q["requirements"].as_str().ok_or("E_INPUT: source requirements")?;
    let base=asterion_store::persistence::hash(original.as_bytes());
    if q["baseRevision"]!=base{return Err("E_REVISION: project source changed".into());}
    let mut current=original.to_string();let mut operations=vec![];
    let repair=match examples::skill_request(original,file,requirements){
        Ok(Some(plan))=>{
            let Some(skill)=q.get("resolvedProjectSkill")else{
                return Ok(json!({"state":"requires-skill","objectiveComplete":false,"baseRevision":base,"plan":plan}));
            };
            examples::reuse(original,file,&plan,skill,cancel).map(Some)
        },
        Ok(None)=>examples::repair(q,original,file,requirements,cancel),
        Err(error)=>Err(error),
    };
    match repair{
        Ok(Some((next,proof)))=>{operations.push(proof);current=next;},
        Ok(None)=>{},
        Err(detail)=>{checked(cancel)?;return Ok(json!({"state":"unresolved","objectiveComplete":false,
            "detail":detail,"baseRevision":base}));}
    }
    if operations.is_empty(){for (i,line) in requirements.lines().enumerate(){
        checked(cancel)?;
        if line.trim().is_empty(){continue;}
        match operation(&current,file,line,cancel){
            Ok((next,proof))=>{operations.push(proof);current=next;},
            Err(detail)=>return Ok(json!({"state":"unresolved","objectiveComplete":false,
                "failedRequirement":i+1,"detail":detail,"baseRevision":base}))
        }
    }}
    checked(cancel)?;
    if current==original||current.trim().is_empty(){
        return Ok(json!({"state":"unresolved","objectiveComplete":false,"detail":"No source change"}));
    }
    let revision=asterion_store::persistence::hash(current.as_bytes());
    Ok(json!({"state":"edited","baseRevision":base,"revision":revision,"source":current,
        "changes":operations,"codeExecuted":false,"objectiveComplete":true}))
}
